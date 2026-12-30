#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types))]
#![cfg_attr(test, allow(clippy::disallowed_methods, clippy::disallowed_types))]

mod browser;
mod explorer;
mod suspects;

use std::collections::{BTreeSet, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use scanner::{Node, Progress, ScanError};

use browser::{Browser, Outcome};
use suspects::Store;

/// The name of the root row of a scan of the usual suspects.
const SUSPECTS: &str = "Usual suspects";

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Disk Usage",
        options,
        Box::new(|_| Ok(Box::new(App::new()))),
    )
}

#[cfg(windows)]
fn drives() -> Vec<PathBuf> {
    ('A'..='Z')
        .map(|letter| PathBuf::from(format!("{letter}:\\")))
        .filter(|path| path.exists())
        .collect()
}

/// The startup volume, then the other mounted volumes.
#[cfg(target_os = "macos")]
fn drives() -> Vec<PathBuf> {
    let mut volumes: Vec<PathBuf> = std::fs::read_dir("/Volumes")
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        // The startup volume appears here as a symlink to `/`.
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    volumes.sort();
    volumes.insert(0, PathBuf::from("/"));
    volumes
}

struct Scan {
    progress: Arc<Progress>,
    result: Receiver<Result<Node, ScanError>>,
    started: Instant,
    /// How many paths are scanned, for a scan of the usual suspects.
    listed: Option<usize>,
}

struct Row {
    index: Vec<usize>,
    fraction: f32,
}

/// The selected rows, the row a Shift range starts from and the row the keys move.
#[derive(Default)]
struct Selection {
    picked: BTreeSet<Vec<usize>>,
    anchor: Option<Vec<usize>>,
    cursor: Option<Vec<usize>>,
}

impl Selection {
    /// A click on a row: `range` is Shift, `toggle` is Cmd or Ctrl.
    fn click(&mut self, rows: &[Row], index: Vec<usize>, range: bool, toggle: bool) {
        let position = |index: &[usize]| rows.iter().position(|row| row.index == index);
        let start = self.anchor.as_deref().filter(|_| range).and_then(position);
        if let (Some(start), Some(end)) = (start, position(&index)) {
            if !toggle {
                self.picked.clear();
            }
            let span = &rows[start.min(end)..=start.max(end)];
            self.picked.extend(span.iter().map(|row| row.index.clone()));
        } else {
            if !toggle {
                self.picked.clear();
                self.picked.insert(index.clone());
            } else if !self.picked.remove(&index) {
                self.picked.insert(index.clone());
            }
            self.anchor = Some(index.clone());
        }
        self.cursor = Some(index);
    }

    /// Forgets rows that a closed folder has hidden.
    fn keep_visible(&mut self, rows: &[Row]) {
        if self.picked.is_empty() {
            return;
        }
        let visible: HashSet<&[usize]> = rows.iter().map(|row| row.index.as_slice()).collect();
        self.picked
            .retain(|index| visible.contains(index.as_slice()));
    }

    /// The paths a right-click on `row` adds: those of all selected rows if it is one of them.
    fn paths(&self, tree: &Node, row: &[usize]) -> Vec<PathBuf> {
        let selected = self.picked.contains(row);
        let rows = self.picked.iter().map(Vec::as_slice).filter(|_| selected);
        rows.chain((!selected).then_some(row))
            .map(|index| resolve(tree, index).1)
            // The root of the usual suspects is not a path.
            .filter(|path| path.is_absolute())
            .collect()
    }

    /// Bytes in the selected rows; a row inside a selected folder is not added twice.
    fn size(&self, tree: &Node) -> u64 {
        let mut folder: Option<&Vec<usize>> = None;
        let mut size = 0;
        // The set is ordered, so everything inside a folder follows the folder.
        for index in &self.picked {
            if !folder.is_some_and(|folder| index.starts_with(folder)) {
                size += resolve(tree, index).0.size;
                folder = Some(index);
            }
        }
        size
    }
}

struct App {
    drives: Vec<PathBuf>,
    target: PathBuf,
    browser: Option<Browser>,
    scan: Option<Scan>,
    tree: Option<Node>,
    expanded: HashSet<Vec<usize>>,
    selection: Selection,
    disk: Option<(u64, u64)>,
    reveal_selected: bool,
    scroll: (f32, f32),
    rows: Vec<Row>,
    status: String,
    store: Option<Store>,
    suspects: Vec<PathBuf>,
    suspects_error: Option<String>,
}

impl App {
    fn new() -> Self {
        let drives = drives();
        let mut app = Self {
            target: drives.first().cloned().unwrap_or_default(),
            drives,
            browser: None,
            scan: None,
            tree: None,
            expanded: HashSet::new(),
            selection: Selection::default(),
            disk: None,
            reveal_selected: false,
            scroll: (0.0, 0.0),
            rows: Vec::new(),
            status: "Pick a drive or folder, then press Scan.".into(),
            store: Store::user(),
            suspects: Vec::new(),
            suspects_error: None,
        };
        app.update_suspects("read", Store::load);
        app
    }

    /// Runs one operation on the stored list and keeps the list it returns.
    fn update_suspects(
        &mut self,
        action: &str,
        operation: impl FnOnce(&Store) -> io::Result<Vec<PathBuf>>,
    ) {
        let Some(store) = &self.store else {
            self.suspects_error = Some("There is no config folder for the list.".into());
            return;
        };
        match operation(store) {
            Ok(list) => {
                self.suspects = list;
                self.suspects_error = None;
            }
            Err(e) => {
                let file = store.file();
                self.suspects_error = Some(format!("Cannot {action} {}: {e}", file.display()));
            }
        }
    }

    fn start_scan(&mut self, ctx: &egui::Context) {
        let target = self.target.clone();
        self.start(ctx, None, move |progress| scanner::scan(&target, progress));
    }

    fn start_suspects_scan(&mut self, ctx: &egui::Context) {
        let paths = self.suspects.clone();
        self.start(ctx, Some(paths.len()), move |progress| {
            scanner::scan_list(SUSPECTS, &paths, progress)
        });
    }

    fn start(
        &mut self,
        ctx: &egui::Context,
        listed: Option<usize>,
        work: impl FnOnce(&Progress) -> Result<Node, ScanError> + Send + 'static,
    ) {
        let progress = Arc::new(Progress::default());
        let (sender, result) = mpsc::channel();
        let worker_progress = progress.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(work(&worker_progress));
            ctx.request_repaint();
        });
        self.tree = None;
        self.rows.clear();
        self.expanded.clear();
        self.selection = Selection::default();
        self.scan = Some(Scan {
            progress,
            result,
            started: Instant::now(),
            listed,
        });
    }

    fn poll_scan(&mut self) {
        let Some(scan) = &self.scan else {
            return;
        };
        let outcome = match scan.result.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.status = "Scan failed unexpectedly.".into();
                self.scan = None;
                return;
            }
        };
        match outcome {
            Ok(tree) => {
                let p = &scan.progress;
                // The usual suspects can be on several disks.
                let disk = match scan.listed {
                    Some(_) => None,
                    None => fs4::statvfs(&tree.name)
                        .ok()
                        .map(|disk| (disk.total_space(), disk.available_space())),
                };
                self.disk = disk;
                self.status = summary(&Totals {
                    disk,
                    suspects: scan.listed.map(|listed| Listed::new(listed, &tree)),
                    size: tree.size,
                    files: tree.files,
                    seconds: scan.started.elapsed().as_secs_f32(),
                    denied: p.denied.load(Relaxed),
                    links: p.skipped_links.load(Relaxed),
                    errors: p.errors.load(Relaxed),
                });
                self.tree = Some(tree);
                self.expanded = HashSet::from([Vec::new()]);
                self.rebuild_rows();
            }
            Err(e) => self.status = e.to_string(),
        }
        self.scan = None;
    }

    fn rebuild_rows(&mut self) {
        self.rows.clear();
        if let Some(tree) = &self.tree {
            push_rows(tree, &mut Vec::new(), 1.0, &self.expanded, &mut self.rows);
        }
        self.selection.keep_visible(&self.rows);
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let idle = self.scan.is_none();
        ui.horizontal(|ui| {
            ui.add_enabled_ui(idle, |ui| {
                egui::ComboBox::from_id_salt("drive")
                    .selected_text("Drive")
                    .width(70.0)
                    .show_ui(ui, |ui| {
                        for drive in &self.drives {
                            ui.selectable_value(
                                &mut self.target,
                                drive.clone(),
                                drive.display().to_string(),
                            );
                        }
                    });
                let mut text = self.target.to_string_lossy().into_owned();
                if ui
                    .add(egui::TextEdit::singleline(&mut text).desired_width(360.0))
                    .changed()
                {
                    self.target = PathBuf::from(text);
                }
                if ui.button("Choose folder...").clicked() {
                    self.browser = Some(Browser::new(self.target.clone()));
                }
            });
            if ui
                .add_enabled(idle && self.target.is_absolute(), egui::Button::new("Scan"))
                .clicked()
            {
                self.browser = None;
                self.start_scan(ui.ctx());
            }
            if ui.add_enabled(!idle, egui::Button::new("Cancel")).clicked() {
                // The workers can be blocked in a slow read, so the window does not wait for them.
                if let Some(scan) = self.scan.take() {
                    scan.progress.cancel();
                    self.status = ScanError::Cancelled.to_string();
                }
            }
        });
        match &self.scan {
            Some(scan) => {
                let p = &scan.progress;
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!(
                        "Scanning: {} folders, {} files, {}, {} denied",
                        format_count(p.dirs.load(Relaxed)),
                        format_count(p.files.load(Relaxed)),
                        format_size(p.bytes.load(Relaxed)),
                        format_count(p.denied.load(Relaxed)),
                    ));
                });
            }
            None => {
                ui.label(status_text(ui, &self.status));
            }
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        if self.browser.is_some() || ctx.wants_keyboard_input() {
            return;
        }
        let Some(tree) = &self.tree else {
            return;
        };
        let keys = [
            egui::Key::ArrowUp,
            egui::Key::ArrowDown,
            egui::Key::ArrowLeft,
            egui::Key::ArrowRight,
        ];
        let Some(key) = keys
            .into_iter()
            .find(|&key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)))
        else {
            return;
        };
        let extend = matches!(key, egui::Key::ArrowUp | egui::Key::ArrowDown)
            && ctx.input(|i| i.modifiers.shift);
        let cursor = self.selection.cursor.as_deref();
        let next = navigate(tree, &self.rows, cursor, &mut self.expanded, key);
        self.rebuild_rows();
        if let Some(next) = next.filter(|next| Some(next) != self.selection.cursor.as_ref()) {
            self.selection.click(&self.rows, next, extend, false);
        }
        self.reveal_selected = true;
    }

    fn selection_summary(&self) -> String {
        let count = self.selection.picked.len();
        let Some(tree) = self.tree.as_ref().filter(|_| count > 1) else {
            let key = if cfg!(target_os = "macos") {
                "Cmd"
            } else {
                "Ctrl"
            };
            return format!("Shift-click or {key}-click to select several rows.");
        };
        let size = self.selection.size(tree);
        let share = |total: u64| size as f64 / total.max(1) as f64 * 100.0;
        let mut text = format!(
            "{} selected: {} · {:.1}% of scanned",
            format_count(count as u64),
            format_size(size),
            share(tree.size)
        );
        if let Some((total, _)) = self.disk {
            text.push_str(&format!(" · {:.1}% of disk", share(total)));
        }
        text
    }

    fn suspects_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading(SUSPECTS);
        let ready = self.scan.is_none() && !self.suspects.is_empty();
        if ui
            .add_enabled(ready, egui::Button::new("Scan suspects"))
            .clicked()
        {
            self.browser = None;
            self.start_suspects_scan(ui.ctx());
        }
        if let Some(error) = &self.suspects_error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        ui.separator();
        if self.suspects.is_empty() {
            ui.label("Right-click a name in the tree to add it.");
        }
        let mut removed = None;
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                for path in &self.suspects {
                    let label = egui::Label::new(path.display().to_string())
                        .wrap()
                        .selectable(false)
                        .sense(egui::Sense::click());
                    ui.add(label).context_menu(|ui| {
                        if ui.button("Remove").clicked() {
                            removed = Some(path.clone());
                            ui.close_menu();
                        }
                    });
                }
            });
        if let Some(path) = removed {
            self.update_suspects("remove from", |store| store.remove(&path));
        }
    }

    fn tree_view(&mut self, ui: &mut egui::Ui) {
        let Some(tree) = &self.tree else {
            return;
        };
        let height = ui.spacing().interact_size.y;
        let mut toggled = None;
        let mut clicked = None;
        let mut reveal = None;
        let mut add = None;
        let mut copy = None;

        let mut area = egui::ScrollArea::vertical().auto_shrink(false);
        if std::mem::take(&mut self.reveal_selected) {
            let position = self
                .rows
                .iter()
                .position(|row| Some(&row.index) == self.selection.cursor.as_ref());
            if let Some(position) = position {
                let top = position as f32 * (height + ui.spacing().item_spacing.y);
                let (offset, view) = self.scroll;
                if top < offset {
                    area = area.vertical_scroll_offset(top);
                } else if top + height > offset + view {
                    area = area.vertical_scroll_offset(top + height - view);
                }
            }
        }

        let output = area.show_rows(ui, height, self.rows.len(), |ui, range| {
            for row in &self.rows[range] {
                let (node, path) = resolve(tree, &row.index);
                // Registered before the cells, so that the buttons in the row stay on top.
                let rect = egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(ui.available_width(), height),
                );
                let id = ui.id().with(&row.index);
                if ui.interact(rect, id, egui::Sense::click()).clicked() {
                    clicked = Some((row.index.clone(), false));
                }
                if self.selection.picked.contains(&row.index) {
                    let fill = ui.visuals().selection.bg_fill.gamma_multiply(0.45);
                    ui.painter().rect_filled(rect, 4.0, fill);
                }
                ui.horizontal(|ui| {
                    ui.style_mut().interaction.selectable_labels = false;
                    let name_width = (ui.available_width() - 480.0).max(200.0);
                    cell(ui, name_width, height, |ui| {
                        ui.add_space(row.index.len() as f32 * 16.0);
                        if node.is_dir && !node.children.is_empty() {
                            let icon = if self.expanded.contains(&row.index) {
                                "⏷"
                            } else {
                                "⏵"
                            };
                            if ui.small_button(icon).clicked() {
                                toggled = Some(row.index.clone());
                            }
                        } else {
                            ui.add_space(20.0);
                        }
                        let mut name = node.name.to_string_lossy().into_owned();
                        if node.is_dir
                            && !row.index.is_empty()
                            && !name.ends_with(std::path::is_separator)
                        {
                            name.push(std::path::MAIN_SEPARATOR);
                        }
                        name.push_str(note(node));
                        let label = egui::Label::new(name)
                            .truncate()
                            .sense(egui::Sense::click());
                        let label = ui.add(label);
                        if label.clicked() || label.secondary_clicked() {
                            clicked = Some((row.index.clone(), label.secondary_clicked()));
                        }
                        // The root of the usual suspects is not a path.
                        if path.is_absolute() {
                            label.context_menu(|ui| {
                                if ui.button(explorer::LABEL).clicked() {
                                    reveal = Some(path.clone());
                                    ui.close_menu();
                                }
                                if ui.button("Copy full path to clipboard").clicked() {
                                    copy = Some(clipboard_path(&path));
                                    ui.close_menu();
                                }
                                if ui.button("Add to usual suspects").clicked() {
                                    add = Some(row.index.clone());
                                    ui.close_menu();
                                }
                            });
                        }
                    });
                    cell(ui, 90.0, height, |ui| {
                        ui.label(format_size(node.size));
                    });
                    cell(ui, 140.0, height, |ui| {
                        ui.add(
                            egui::ProgressBar::new(row.fraction)
                                .desired_width(130.0)
                                .text(format!("{:.1}%", row.fraction * 100.0)),
                        );
                    });
                    cell(ui, 110.0, height, |ui| {
                        let overall = node.size as f64 / tree.size.max(1) as f64;
                        ui.label(format!("{:.1}% of total", overall * 100.0));
                    });
                    cell(ui, 90.0, height, |ui| {
                        ui.label(format!("{} files", format_count(node.files)));
                    });
                });
            }
        });
        self.scroll = (output.state.offset.y, output.inner_rect.height());

        if let Some((index, secondary)) = clicked {
            let modifiers = ui.input(|i| i.modifiers);
            // A right click on a selected row keeps the selection for the menu.
            if !(secondary && self.selection.picked.contains(&index)) {
                let toggle = modifiers.command || modifiers.ctrl;
                self.selection
                    .click(&self.rows, index, modifiers.shift && !secondary, toggle);
            }
            ui.ctx().request_repaint();
        }
        let added = add.map(|index| self.selection.paths(tree, &index));
        if let Some(index) = toggled {
            if !self.expanded.remove(&index) {
                self.expanded.insert(index);
            }
            self.rebuild_rows();
        }
        if let Some(text) = copy {
            ui.ctx().copy_text(text);
        }
        if let Some(path) = reveal {
            if let Err(e) = explorer::reveal(&path) {
                self.status = format!("{} failed: {e}", explorer::LABEL);
            }
        }
        if let Some(paths) = added {
            self.update_suspects("add to", |store| store.add(&paths));
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_scan();
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| self.toolbar(ui));
        self.handle_keys(ctx);
        egui::SidePanel::left("suspects")
            .default_width(220.0)
            .show(ctx, |ui| self.suspects_panel(ui));
        if self.tree.is_some() {
            egui::TopBottomPanel::bottom("selection").show(ctx, |ui| {
                ui.label(self.selection_summary());
            });
        }
        egui::CentralPanel::default().show(ctx, |ui| self.tree_view(ui));
        if let Some(browser) = &mut self.browser {
            match browser.show(ctx) {
                Outcome::Open => {}
                Outcome::Closed => self.browser = None,
                Outcome::Picked(dir) => {
                    self.target = dir;
                    self.browser = None;
                }
            }
        }
        if self.scan.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

fn cell(ui: &mut egui::Ui, width: f32, height: f32, content: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, height),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(width);
            content(ui);
        },
    );
}

fn push_rows(
    node: &Node,
    index: &mut Vec<usize>,
    fraction: f32,
    expanded: &HashSet<Vec<usize>>,
    rows: &mut Vec<Row>,
) {
    rows.push(Row {
        index: index.clone(),
        fraction,
    });
    if !expanded.contains(index) {
        return;
    }
    for (i, child) in node.children.iter().enumerate() {
        let fraction = if node.size == 0 {
            0.0
        } else {
            (child.size as f64 / node.size as f64) as f32
        };
        index.push(i);
        push_rows(child, index, fraction, expanded, rows);
        index.pop();
    }
}

/// Returns the row to select after an arrow key, opening or closing folders for Left and Right.
fn navigate(
    tree: &Node,
    rows: &[Row],
    selected: Option<&[usize]>,
    expanded: &mut HashSet<Vec<usize>>,
    key: egui::Key,
) -> Option<Vec<usize>> {
    let position = |index: &[usize]| rows.iter().position(|row| row.index == index);
    // A folder closed with the mouse can hide the selection; the nearest visible parent stands in.
    let current = selected.and_then(|index| {
        (0..=index.len())
            .rev()
            .find_map(|length| position(&index[..length]))
    });
    let Some(current) = current else {
        return rows.first().map(|row| row.index.clone());
    };
    let mut index = rows[current].index.clone();
    match key {
        egui::Key::ArrowUp => index = rows[current.saturating_sub(1)].index.clone(),
        egui::Key::ArrowDown => index = rows[(current + 1).min(rows.len() - 1)].index.clone(),
        egui::Key::ArrowLeft => {
            if !expanded.remove(&index) {
                index.pop();
            }
        }
        egui::Key::ArrowRight => {
            let (node, _) = resolve(tree, &index);
            if node.is_dir && !node.children.is_empty() && !expanded.insert(index.clone()) {
                index.push(0);
            }
        }
        _ => {}
    }
    Some(index)
}

/// What follows the name of an item that could not be read.
fn note(node: &Node) -> &'static str {
    match node.problem {
        Some(io::ErrorKind::NotFound) => " (not found)",
        _ if node.denied => " (access denied)",
        Some(_) => " (cannot be read)",
        None => "",
    }
}

fn resolve<'a>(root: &'a Node, index: &[usize]) -> (&'a Node, PathBuf) {
    let mut node = root;
    let mut path = PathBuf::from(&root.name);
    for &i in index {
        node = &node.children[i];
        path.push(&node.name);
    }
    (node, path)
}

/// The path as plain text to paste elsewhere: no `\\?\` prefix, and a trailing separator only on a
/// drive or volume root.
fn clipboard_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    #[cfg(windows)]
    let text = {
        let text = text.replace('/', "\\");
        if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
            format!(r"\\{share}")
        } else {
            match text.strip_prefix(r"\\?\") {
                Some(rest) if rest.get(1..2) == Some(":") => rest.to_owned(),
                _ => text,
            }
        }
    };
    let trimmed = text.trim_end_matches(std::path::MAIN_SEPARATOR);
    if trimmed.is_empty() || trimmed.ends_with(':') {
        format!("{trimmed}{}", std::path::MAIN_SEPARATOR)
    } else {
        trimmed.to_owned()
    }
}

/// How the usual suspects came out: paths listed, shown in the tree and not found.
struct Listed {
    listed: usize,
    shown: usize,
    missing: usize,
}

impl Listed {
    fn new(listed: usize, tree: &Node) -> Self {
        let missing = |node: &&Node| node.problem == Some(io::ErrorKind::NotFound);
        Self {
            listed,
            shown: tree.children.len(),
            missing: tree.children.iter().filter(missing).count(),
        }
    }

    fn line(&self) -> String {
        let mut line = format!("{SUSPECTS}: {} listed", format_count(self.listed as u64));
        let inside = self.listed.saturating_sub(self.shown);
        if inside > 0 {
            let inside = format_count(inside as u64);
            line.push_str(&format!(" · {inside} inside another, counted once"));
        }
        if self.missing > 0 {
            let missing = format_count(self.missing as u64);
            line.push_str(&format!(" · {missing} not found"));
        }
        line
    }
}

struct Totals {
    /// Total and free bytes of the disk that holds the scanned folder.
    disk: Option<(u64, u64)>,
    /// Takes the place of the disk line after a scan of the usual suspects.
    suspects: Option<Listed>,
    size: u64,
    files: u64,
    seconds: f32,
    denied: u64,
    links: u64,
    errors: u64,
}

/// Splits a status into the text before the free space of the disk line, that part and the rest.
fn split_free(status: &str) -> Option<(&str, &str, &str)> {
    let line = status.lines().next()?;
    if !line.starts_with("Disk Usage: ") {
        return None;
    }
    let start = line.find("Giving ")? + "Giving ".len();
    let (head, tail) = status.split_at(line.len());
    Some((&head[..start], &head[start..], tail))
}

fn status_text(ui: &egui::Ui, status: &str) -> egui::WidgetText {
    let Some((before, free, after)) = split_free(status) else {
        return status.into();
    };
    let green = if ui.visuals().dark_mode {
        egui::Color32::from_rgb(110, 205, 130)
    } else {
        egui::Color32::from_rgb(30, 130, 70)
    };
    let text = ui.visuals().text_color();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    for (part, color) in [(before, text), (free, green), (after, text)] {
        job.append(part, 0.0, egui::TextFormat::simple(font.clone(), color));
    }
    job.into()
}

/// The disk's use in whole GB and percent; free is what keeps both adding up to the total.
fn disk_line(total: u64, free: u64) -> String {
    let used = total.saturating_sub(free);
    let used_gb = used >> 30;
    let total_gb = total >> 30;
    let used_percent = (used as f64 / total as f64 * 100.0).round() as u64;
    format!(
        "Disk Usage: {used_gb} GB ({used_percent}%) out of {total_gb} GB total. Giving {} GB free ({}%)",
        total_gb - used_gb,
        100 - used_percent
    )
}

fn summary(totals: &Totals) -> String {
    let disk = match totals.disk {
        Some((total, free)) if total > 0 => disk_line(total, free),
        _ => "Disk: size unknown".into(),
    };
    let first = totals.suspects.as_ref().map_or(disk, Listed::line);
    format!(
        "{first}\nScanned: {} in {} files, {:.1} s\nAccess denied: {} · Links not followed: {} · Other errors: {}",
        format_size(totals.size),
        format_count(totals.files),
        totals.seconds,
        format_count(totals.denied),
        format_count(totals.links),
        format_count(totals.errors),
    )
}

fn format_count(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_has_three_lines() {
        const GB: u64 = 1 << 30;
        let mut totals = Totals {
            disk: Some((200 * GB, 50 * GB)),
            suspects: None,
            size: 144 * GB,
            files: 1_617_643,
            seconds: 12.7,
            denied: 653,
            links: 120_546,
            errors: 0,
        };
        assert_eq!(
            summary(&totals),
            "Disk Usage: 150 GB (75%) out of 200 GB total. Giving 50 GB free (25%)\n\
             Scanned: 144.0 GB in 1,617,643 files, 12.7 s\n\
             Access denied: 653 · Links not followed: 120,546 · Other errors: 0"
        );

        totals.disk = None;
        assert!(summary(&totals).starts_with("Disk: size unknown\n"));

        totals.suspects = Some(Listed {
            listed: 4,
            shown: 3,
            missing: 1,
        });
        assert!(summary(&totals).starts_with(
            "Usual suspects: 4 listed · 1 inside another, counted once · 1 not found\nScanned: "
        ));
    }

    #[test]
    fn disk_line_has_no_decimals_and_adds_up() {
        const TENTH: u64 = (1 << 30) / 10;
        let line = disk_line(4756 * TENTH, 521 * TENTH);
        assert_eq!(
            line,
            "Disk Usage: 423 GB (89%) out of 475 GB total. Giving 52 GB free (11%)"
        );
        let status = format!("{line}\nScanned: ");
        let (before, free, after) = split_free(&status).unwrap();
        assert!(before.ends_with("Giving "));
        assert_eq!(free, "52 GB free (11%)");
        assert_eq!(after, "\nScanned: ");
        assert!(split_free("Disk: size unknown\nScanned: ").is_none());
    }

    #[test]
    fn right_click_adds_the_selection_only_from_inside_it() {
        let root = std::env::temp_dir();
        let full = |name: &str| root.join(name).to_string_lossy().into_owned();
        let tree = node(
            SUSPECTS,
            vec![node(&full("a"), vec![]), node(&full("b"), vec![])],
        );
        let mut selection = Selection::default();
        selection.picked.extend([vec![], vec![0]]);

        // The root is not a path, and its entries are full paths.
        assert_eq!(selection.paths(&tree, &[0]), [root.join("a")]);
        assert_eq!(selection.paths(&tree, &[1]), [root.join("b")]);
        selection.picked.insert(vec![1]);
        assert_eq!(
            selection.paths(&tree, &[1]),
            [root.join("a"), root.join("b")]
        );
    }

    fn node(name: &str, children: Vec<Node>) -> Node {
        Node {
            name: name.into(),
            size: 1,
            files: 1,
            is_dir: !children.is_empty(),
            denied: false,
            problem: None,
            children,
        }
    }

    #[test]
    fn arrows_move_open_and_close() {
        let tree = node("root", vec![node("dir", vec![node("file", vec![])])]);
        let mut expanded = HashSet::from([Vec::new()]);
        let mut selected = None;
        let mut press = |key, expanded: &mut HashSet<Vec<usize>>| {
            let mut rows = Vec::new();
            push_rows(&tree, &mut Vec::new(), 1.0, expanded, &mut rows);
            selected = navigate(&tree, &rows, selected.as_deref(), expanded, key);
            selected.clone().unwrap()
        };
        use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};

        assert_eq!(press(ArrowDown, &mut expanded), Vec::<usize>::new());
        assert_eq!(press(ArrowDown, &mut expanded), vec![0]);
        assert_eq!(press(ArrowDown, &mut expanded), vec![0]);
        assert_eq!(press(ArrowRight, &mut expanded), vec![0]);
        assert_eq!(press(ArrowRight, &mut expanded), vec![0, 0]);
        assert_eq!(press(ArrowLeft, &mut expanded), vec![0]);
        assert_eq!(press(ArrowLeft, &mut expanded), vec![0]);
        assert_eq!(press(ArrowLeft, &mut expanded), Vec::<usize>::new());
        assert_eq!(press(ArrowUp, &mut expanded), Vec::<usize>::new());
    }

    #[test]
    fn shift_selects_a_range_and_toggle_adds_or_removes() {
        let leaf = |name| node(name, vec![]);
        let tree = node("root", vec![node("dir", vec![leaf("file")]), leaf("other")]);
        let expanded = HashSet::from([Vec::new(), vec![0]]);
        let mut rows = Vec::new();
        push_rows(&tree, &mut Vec::new(), 1.0, &expanded, &mut rows);
        let mut selection = Selection::default();
        let picked = |selection: &Selection| selection.picked.iter().cloned().collect::<Vec<_>>();

        selection.click(&rows, vec![0], false, false);
        selection.click(&rows, vec![1], true, false);
        assert_eq!(picked(&selection), [vec![0], vec![0, 0], vec![1]]);
        // The file inside the selected folder is part of the folder's size.
        assert_eq!(selection.size(&tree), 2);

        selection.click(&rows, vec![0], false, true);
        assert_eq!(picked(&selection), [vec![0, 0], vec![1]]);

        selection.click(&rows, vec![1], false, false);
        assert_eq!(picked(&selection), [vec![1]]);

        selection.click(&rows, vec![0, 0], false, true);
        selection.keep_visible(&rows[..2]);
        assert!(picked(&selection).is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn copied_paths_are_plain() {
        let copied = |path: &str| clipboard_path(Path::new(path));
        assert_eq!(copied(r"C:\"), r"C:\");
        assert_eq!(copied("C:/a b/"), r"C:\a b");
        assert_eq!(copied(r"C:\dir\file.txt"), r"C:\dir\file.txt");
        assert_eq!(copied(r"\\?\C:\dir"), r"C:\dir");
        assert_eq!(copied(r"\\?\UNC\server\share\"), r"\\server\share");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn copied_paths_are_plain() {
        let copied = |path: &str| clipboard_path(Path::new(path));
        assert_eq!(copied("/"), "/");
        assert_eq!(copied("/a b/dir/"), "/a b/dir");
    }

    #[test]
    fn counts_have_thousands_separators() {
        assert_eq!(format_count(0), "0");
        assert_eq!(format_count(999), "999");
        assert_eq!(format_count(1000), "1,000");
        assert_eq!(format_count(1_617_397), "1,617,397");
    }
}
