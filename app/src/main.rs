#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types))]
#![cfg_attr(test, allow(clippy::disallowed_methods, clippy::disallowed_types))]

mod about;
mod browser;
mod capture;
mod details;
mod explorer;
mod icon;
mod menu;
mod palette;
mod sidebar;
mod style;
mod suspects;
mod table;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, pos2, vec2, Align2, Rect};
use scanner::{Node, Progress, ScanError};

use browser::{Browser, Outcome};
use capture::Stopped;
use details::Problem;
use sidebar::Found;
use suspects::Store;
use table::{Columns, Widths, ROW_HEIGHT};

/// The name of the root row of a scan of the usual suspects.
const SUSPECTS: &str = "Usual suspects";

/// What an empty path field says, with the usual suspects in the tree and otherwise.
const SUSPECTS_SHOWN: &str = "Showing usual suspects. Type a path to scan it instead.";
const TYPE_PATH: &str = "Type a path to scan.";

/// The id of the toolbar's menu.
const MENU: &str = "toolbar menu";

/// The choices of the theme switch, in reading order.
const THEMES: [(egui::ThemePreference, &str); 3] = [
    (egui::ThemePreference::Light, "Light"),
    (egui::ThemePreference::Dark, "Dark"),
    (egui::ThemePreference::System, "System"),
];

fn main() -> eframe::Result {
    capture::remember_panics();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([880.0, 420.0])
            .with_icon(icon::draw(256)),
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Disk Usage",
        options,
        Box::new(|creation| {
            style::apply(&creation.egui_ctx);
            palette::apply(&creation.egui_ctx);
            Ok(Box::new(App::new(Store::user())))
        }),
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
    result: Receiver<Result<Node, Stopped>>,
    started: Instant,
    /// The scanned path or paths, for the details of an error.
    target: String,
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
                size += node_at(tree, index).size;
                folder = Some(index);
            }
        }
        size
    }
}

/// What the rows of the tree asked for while they were drawn.
#[derive(Default)]
struct RowActions {
    toggled: Option<Vec<usize>>,
    /// The clicked row, and the button.
    clicked: Option<(Vec<usize>, egui::PointerButton)>,
    reveal: Option<PathBuf>,
    add: Option<Vec<usize>>,
    copy: Option<String>,
}

/// What the folder picker is open for.
#[derive(Clone, Copy)]
enum Picking {
    Target,
    Suspect,
}

struct App {
    drives: Vec<PathBuf>,
    /// The path in the path field. Empty after a scan of the usual suspects.
    target: PathBuf,
    /// The target that such a scan took out of the field.
    last_target: PathBuf,
    browser: Option<(Browser, Picking)>,
    scan: Option<Scan>,
    tree: Option<Node>,
    expanded: HashSet<Vec<usize>>,
    selection: Selection,
    disk: Option<(u64, u64)>,
    reveal_selected: bool,
    scroll: (f32, f32),
    rows: Vec<Row>,
    /// A message, or after a scan the lines of `summary`.
    status: String,
    /// The used space of a scanned drive that the scan did not see.
    unseen: Option<String>,
    /// A failure that leaves the results on screen.
    notice: Option<Problem>,
    /// Why the last scan stopped.
    failure: Option<Problem>,
    /// Whether the About window is up, and the icon it shows once loaded.
    about: bool,
    icon: Option<egui::TextureHandle>,
    store: Option<Store>,
    suspects: Vec<PathBuf>,
    suspects_error: Option<Problem>,
    /// What the scans of this run said about the listed paths.
    found: HashMap<PathBuf, Found>,
    /// A short note in the panel, and until when it shows.
    hint: Option<(&'static str, f64)>,
    /// Until when the copy button of the panel shows a check mark.
    copied: Option<f64>,
}

impl App {
    fn new(store: Option<Store>) -> Self {
        let drives = drives();
        let mut app = Self {
            target: drives.first().cloned().unwrap_or_default(),
            last_target: drives.first().cloned().unwrap_or_default(),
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
            unseen: None,
            notice: None,
            failure: None,
            about: false,
            icon: None,
            store,
            suspects: Vec::new(),
            suspects_error: None,
            found: HashMap::new(),
            hint: None,
            copied: None,
        };
        app.update_suspects("read", Store::load);
        app
    }

    fn start_scan(&mut self, ctx: &egui::Context) {
        let target = self.target.clone();
        let name = target.display().to_string();
        self.start(ctx, name, None, move |progress| {
            scanner::scan(&target, progress)
        });
    }

    fn start_suspects_scan(&mut self, ctx: &egui::Context) {
        let paths = self.suspects.clone();
        let names: Vec<_> = paths.iter().map(|p| p.display().to_string()).collect();
        self.start(ctx, names.join(", "), Some(paths.len()), move |progress| {
            scanner::scan_list(SUSPECTS, &paths, progress)
        });
        // The field must not name a path that is not the one in the tree.
        let target = std::mem::take(&mut self.target);
        if target.is_absolute() {
            self.last_target = target;
        }
    }

    /// Puts the target back after a scan of the usual suspects that gave no tree.
    fn restore_target(&mut self) {
        if self.target.as_os_str().is_empty() {
            self.target.clone_from(&self.last_target);
        }
    }

    /// Where the folder picker opens.
    fn browse_from(&self) -> PathBuf {
        if self.target.as_os_str().is_empty() {
            self.last_target.clone()
        } else {
            self.target.clone()
        }
    }

    /// Whether the tree, or the scan that will replace it, is of the usual suspects.
    fn shows_suspects(&self) -> bool {
        match &self.scan {
            Some(scan) => scan.listed.is_some(),
            None => self.tree.as_ref().is_some_and(|t| t.name == SUSPECTS),
        }
    }

    fn start(
        &mut self,
        ctx: &egui::Context,
        target: String,
        listed: Option<usize>,
        work: impl FnOnce(&Progress) -> Result<Node, ScanError> + Send + 'static,
    ) {
        let progress = Arc::new(Progress::default());
        let (sender, result) = mpsc::channel();
        let worker_progress = progress.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(capture::run(|| work(&worker_progress)));
            ctx.request_repaint();
        });
        if let Some(tree) = self.tree.take() {
            // If no thread can start, the tree is freed here.
            let _ = drop_in_background(tree);
        }
        self.rows.clear();
        self.expanded.clear();
        self.selection = Selection::default();
        self.disk = None;
        self.unseen = None;
        self.notice = None;
        self.failure = None;
        self.scan = Some(Scan {
            progress,
            result,
            started: Instant::now(),
            target,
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
            Err(TryRecvError::Disconnected) => Err(Stopped::Panic(
                "The scan thread ended without a result.".into(),
            )),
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
                let whole = scan.listed.is_none() && self.drives.iter().any(|d| *d == tree.name);
                self.unseen = disk
                    .filter(|_| whole)
                    .and_then(|(total, free)| unseen_line(total, free, tree.size));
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
                self.update_sizes();
            }
            Err(stopped) => {
                self.failure = stopped.problem(&scan.target);
                if self.failure.is_none() {
                    self.status = ScanError::Cancelled.to_string();
                }
                self.restore_target();
            }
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
            ui.add_enabled_ui(idle, |ui| self.drive_picker(ui));
            // Laid out from the right, so that the path field takes what the buttons leave.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.menu_button(ui);
                ui.separator();
                self.scan_buttons(ui, idle);
                ui.add_enabled_ui(idle, |ui| self.target_field(ui));
            });
        });
        if let Some(scan) = &self.scan {
            let p = &scan.progress;
            ui.horizontal(|ui| {
                ui.spinner();
                let mut parts = vec![
                    format_number(p.dirs.load(Relaxed), "folder"),
                    format_number(p.files.load(Relaxed), "file"),
                    format_size(p.bytes.load(Relaxed)),
                ];
                parts.extend(unopened(p.denied.load(Relaxed)));
                ui.label(format!("Scanning: {}", parts.join(", ")));
            });
        } else if self.tree.is_some() {
            self.usage(ui);
        }
    }

    fn drive_picker(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_id_salt("drive")
            .selected_text("Drives")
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
    }

    /// The menu at the right edge, with the theme switch and About.
    fn menu_button(&mut self, ui: &mut egui::Ui) {
        let id = egui::Id::unique(MENU);
        let open = egui::Popup::is_id_open(ui.ctx(), id);
        let mut button = egui::Button::new("").min_size(vec2(32.0, 28.0));
        if open {
            button = button.fill(palette::of(ui.visuals()).selected);
        }
        let response = ui.add(button);
        // Painted, as the default fonts may lack the glyph.
        let color = ui.style().interact(&response).fg_stroke.color;
        let center = response.rect.center();
        for y in [-5.0, 0.0, 5.0] {
            let line = Rect::from_center_size(center + vec2(0.0, y), vec2(14.0, 2.0));
            ui.painter().rect_filled(line, 1.0, color);
        }
        menu::popup(&response, id, |ui| self.menu(ui));
        if !open {
            response.on_hover_text("Menu");
        }
    }

    /// The rows of the menu; returns whether one was chosen.
    fn menu(&mut self, ui: &mut egui::Ui) -> bool {
        let mut done = false;
        menu::heading(ui, "Theme");
        // Kept for this run only.
        let chosen = ui.ctx().options(|options| options.theme_preference);
        for (theme, name) in THEMES {
            if menu::choice(ui, name, chosen == theme).clicked() {
                ui.ctx().set_theme(theme);
                done = true;
            }
        }
        menu::separator(ui);
        if menu::indented_item(ui, "About").clicked() {
            self.about = true;
            done = true;
        }
        done
    }

    /// Cancel and Scan, added from the right.
    fn scan_buttons(&mut self, ui: &mut egui::Ui, idle: bool) {
        if !idle && ui.button("Cancel").clicked() {
            // The workers can be blocked in a slow read, so the window does not wait for them.
            if let Some(scan) = self.scan.take() {
                scan.progress.cancel();
                self.status = ScanError::Cancelled.to_string();
                self.restore_target();
            }
        }
        let scan = style::primary_button(ui, "Scan", 88.0);
        if ui
            .add_enabled(idle && self.target.is_absolute(), scan)
            .clicked()
        {
            self.browser = None;
            self.start_scan(ui.ctx());
        }
    }

    /// The folder button and the path field, added from the right.
    fn target_field(&mut self, ui: &mut egui::Ui) {
        if ui.button("Choose folder…").clicked() {
            self.browser = Some((Browser::new(self.browse_from()), Picking::Target));
        }
        let mut text = self.target.to_string_lossy().into_owned();
        let hint = if self.shows_suspects() {
            SUSPECTS_SHOWN
        } else {
            TYPE_PATH
        };
        let muted = palette::of(ui.visuals()).muted;
        let field = egui::TextEdit::singleline(&mut text)
            .hint_text(egui::RichText::new(hint).color(muted))
            .desired_width(ui.available_width())
            .margin(vec2(8.0, 5.0));
        if ui.add(field).changed() {
            self.target = PathBuf::from(text);
        }
    }

    /// The disk line of the last scan and, for a disk of known size, its bar.
    fn usage(&self, ui: &mut egui::Ui) {
        let headline = self.status.lines().next().unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.label(status_text(ui, headline));
            if let Some(unseen) = &self.unseen {
                ui.label(format!("· {unseen}")).on_hover_text(
                    "Used space minus the scan's total. It can include items the app has no \
                     access to, skipped links and system data. The scan can't tell which.",
                );
            }
        });
        if let Some((total, free)) = self.disk.filter(|disk| disk.0 > 0) {
            let size = vec2(ui.available_width(), 8.0);
            let (track, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            table::bar(ui, track, total.saturating_sub(free) as f32 / total as f32);
        }
    }

    /// Scan counts on the left, the selection or its hint on the right.
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let counts: Vec<&str> = self.status.lines().skip(1).collect();
            let colors = palette::of(ui.visuals());
            let counts = egui::RichText::new(counts.join(" · ")).small();
            ui.label(counts.color(colors.muted));
            ui.separator();
            let selection = egui::RichText::new(self.selection_summary()).small();
            let several = self.selection.picked.len() > 1;
            ui.label(if several {
                selection.strong()
            } else {
                selection.color(colors.muted)
            });
        });
        if let Some(notice) = &self.notice {
            details::notice(ui, notice);
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let menu = egui::Popup::is_id_open(ctx, egui::Id::unique(MENU));
        let window = self.about || self.browser.is_some() || details::is_open(ctx);
        if menu || window || ctx.egui_wants_keyboard_input() {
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
        let share = |total: u64| table::percent((size as f64 / total.max(1) as f64) as f32);
        let mut text = format!(
            "{} selected: {} · {} of scan",
            format_count(count as u64),
            format_size(size),
            share(tree.size)
        );
        if let Some((total, _)) = self.disk {
            text.push_str(&format!(" · {} of disk", share(total)));
        }
        text
    }

    fn tree_view(&mut self, ui: &mut egui::Ui) {
        let Some(tree) = &self.tree else {
            return;
        };
        let mut actions = RowActions::default();

        ui.spacing_mut().item_spacing.y = 0.0;
        let widths = Widths::measure(ui, &format_count(tree.files));
        table::header(ui, &widths);
        let reveal_selected = std::mem::take(&mut self.reveal_selected);
        let mut area = style::scroll_area()
            .auto_shrink(false)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible);
        if let Some(offset) = self.offset_to_cursor().filter(|_| reveal_selected) {
            area = area.vertical_scroll_offset(offset);
        }

        let output = area.show_rows(ui, ROW_HEIGHT, self.rows.len(), |ui, range| {
            for (position, row) in range.clone().zip(&self.rows[range]) {
                self.show_row(ui, tree, &widths, (position, row), &mut actions);
            }
        });
        self.scroll = (output.state.clamped_offset().y, output.inner_rect.height());
        self.apply(ui, actions);
    }

    /// The scroll offset that brings the cursor's row into view, if it is out of it.
    fn offset_to_cursor(&self) -> Option<f32> {
        let position = self
            .rows
            .iter()
            .position(|row| Some(&row.index) == self.selection.cursor.as_ref())?;
        let top = position as f32 * ROW_HEIGHT;
        let (offset, view) = self.scroll;
        if top < offset {
            Some(top)
        } else {
            (top + ROW_HEIGHT > offset + view).then_some(top + ROW_HEIGHT - view)
        }
    }

    fn show_row(
        &self,
        ui: &mut egui::Ui,
        tree: &Node,
        widths: &Widths,
        (position, row): (usize, &Row),
        actions: &mut RowActions,
    ) {
        let (node, path) = resolve(tree, &row.index);
        // Added before the cells, so that the buttons in the row stay on top. Its id is that of the
        // row, so that an open menu does not move to another one.
        let (_, rect) = ui.allocate_space(vec2(ui.available_width(), ROW_HEIGHT));
        let id = ui.scope_id().with(("row", &row.index));
        let mut response = ui.interact(rect, id, egui::Sense::click());
        self.row_background(ui, rect, position, row);

        let colors = palette::of(ui.visuals());
        let columns = Columns::new(rect, widths);
        let missing = node.problem == Some(io::ErrorKind::NotFound);
        let muted = node.denied || node.problem.is_some();
        let color = if muted { colors.muted } else { colors.strong };

        let indent = columns.name.left() + row.index.len() as f32 * 18.0;
        let slot = |left: f32| Rect::from_min_size(pos2(left, rect.top()), vec2(18.0, ROW_HEIGHT));
        if node.is_dir && !node.children.is_empty() {
            let at = slot(indent).intersect(columns.name);
            let toggle = self.folder_toggle(ui, at, row, actions);
            if toggle.secondary_clicked() {
                response |= toggle;
            }
        }
        if indent + 36.0 < columns.name.right() {
            // What a missing path was is not known; most listed paths are folders.
            table::icon(ui, slot(indent + 18.0), node.is_dir || missing, muted);
        }

        let area = Rect::from_min_max(pos2(indent + 40.0, rect.top()), columns.name.right_bottom());
        if area.is_positive() {
            response |= if row.index.len() == 1 && tree.name == SUSPECTS {
                listed_name(ui, area, &path, row, note(node), color)
            } else if row.index.is_empty() && path.is_absolute() {
                root_name(ui, area, &path, note(node), color)
            } else {
                item_name(ui, area, node, row, color)
            };
        }
        for button in [egui::PointerButton::Primary, egui::PointerButton::Secondary] {
            if response.clicked_by(button) {
                actions.clicked = Some((row.index.clone(), button));
            }
        }
        // The root of the usual suspects is not a path.
        if path.is_absolute() {
            response.context_menu(|ui| row_menu(ui, &path, row, actions));
        }

        let right = Align2::RIGHT_CENTER;
        if missing {
            table::text(ui, columns.size, right, table::NOT_FOUND, color, false);
            return;
        }
        let value = format_size(node.size);
        table::text(ui, columns.size, right, &value, color, false);
        table::share(ui, columns.share, widths, row.fraction, color);
        if let Some(value) = files_cell(node) {
            table::text(ui, columns.files, right, &value, color, false);
        }
    }

    /// Marks a selected or hovered row, and stripes every other one.
    fn row_background(&self, ui: &egui::Ui, rect: Rect, position: usize, row: &Row) {
        let colors = palette::of(ui.visuals());
        if self.selection.picked.contains(&row.index) {
            ui.painter().rect_filled(rect, 4.0, colors.selected);
        } else if ui.rect_contains_pointer(rect) {
            ui.painter().rect_filled(rect, 4.0, colors.hover);
        } else if position % 2 == 1 {
            ui.painter().rect_filled(rect, 0.0, colors.stripe);
        }
    }

    /// The arrow that opens and closes a folder.
    fn folder_toggle(
        &self,
        ui: &mut egui::Ui,
        at: Rect,
        row: &Row,
        actions: &mut RowActions,
    ) -> egui::Response {
        let id = ui.scope_id().with(("toggle", &row.index));
        let toggle = ui.interact(at, id, egui::Sense::click());
        let icon = if self.expanded.contains(&row.index) {
            "⏷"
        } else {
            "⏵"
        };
        let colors = palette::of(ui.visuals());
        let tint = if toggle.hovered() {
            colors.strong
        } else {
            colors.muted
        };
        table::text(ui, at, Align2::CENTER_CENTER, icon, tint, true);
        if toggle.clicked() {
            actions.toggled = Some(row.index.clone());
        }
        toggle
    }

    /// Carries out what the rows asked for, once they are no longer borrowed.
    fn apply(&mut self, ui: &egui::Ui, actions: RowActions) {
        if let Some((index, button)) = actions.clicked {
            let modifiers = ui.input(|i| click_modifiers(i, button));
            let secondary = button == egui::PointerButton::Secondary;
            // A right click on a selected row keeps the selection for the menu.
            if !(secondary && self.selection.picked.contains(&index)) {
                let toggle = modifiers.command || modifiers.ctrl;
                self.selection
                    .click(&self.rows, index, modifiers.shift && !secondary, toggle);
            }
            ui.ctx().request_repaint();
        }
        let added = actions
            .add
            .zip(self.tree.as_ref())
            .map(|(index, tree)| self.selection.paths(tree, &index));
        if let Some(index) = actions.toggled {
            if !self.expanded.remove(&index) {
                self.expanded.insert(index);
            }
            self.rebuild_rows();
        }
        if let Some(text) = actions.copy {
            ui.ctx().copy_text(text);
        }
        if let Some(path) = actions.reveal {
            if let Err(e) = explorer::reveal(&path) {
                let text = format!("{} failed: {e}", explorer::LABEL);
                let path = path.display().to_string();
                self.notice = Some(Problem::new(text, "Path", &path, &e.to_string()));
            }
        }
        if let Some(paths) = added {
            self.add_suspects(ui.ctx(), &paths);
        }
    }
}

/// The keys held during a click with `button` in this frame. The keys at the end of the frame can
/// differ, as a fast click and the release of its key can fall into one frame.
fn click_modifiers(input: &egui::InputState, button: egui::PointerButton) -> egui::Modifiers {
    let released = input.events.iter().rev().find_map(|event| match event {
        egui::Event::PointerButton {
            button: released,
            pressed: false,
            modifiers,
            ..
        } if *released == button => Some(*modifiers),
        _ => None,
    });
    // A click from the keyboard has no such event.
    released.unwrap_or(input.modifiers)
}

/// The name of a row, cut at the end if it is too long.
fn item_name(
    ui: &mut egui::Ui,
    area: Rect,
    node: &Node,
    row: &Row,
    color: egui::Color32,
) -> egui::Response {
    let builder = egui::UiBuilder::new()
        .id_salt(&row.index)
        .max_rect(area)
        .layout(egui::Layout::left_to_right(egui::Align::Center));
    let mut name = node.name.to_string_lossy().into_owned();
    name.push_str(note(node));
    let label = egui::Label::new(egui::RichText::new(name).color(color))
        .truncate()
        .selectable(false)
        .sense(egui::Sense::click());
    ui.new_child(builder).add(label)
}

/// The path of the scanned drive or folder, cut in the middle so that its last folder stays.
fn root_name(
    ui: &mut egui::Ui,
    area: Rect,
    path: &Path,
    note: &str,
    color: egui::Color32,
) -> egui::Response {
    let full = path.display().to_string();
    let galley = table::path_and_note(ui, &full, note, area.width(), color, false);
    let at = Align2::LEFT_CENTER.align_size_within_rect(galley.size(), area);
    ui.painter().galley(at.min, galley, color);
    let response = ui.interact(at, ui.scope_id().with("root"), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &full));
    response.on_hover_text(full)
}

/// The name of a listed path, then its folder, as many of them have the same start.
fn listed_name(
    ui: &mut egui::Ui,
    area: Rect,
    path: &Path,
    row: &Row,
    note: &str,
    color: egui::Color32,
) -> egui::Response {
    let (mut name, parent) = sidebar::split_entry(path);
    name.push_str(note);
    let at = table::name_and_parent(ui, area, &name, &parent, color);
    let id = ui.scope_id().with(("listed", &row.index));
    let response = ui.interact(at, id, egui::Sense::click());
    let full = path.display().to_string();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &full));
    response.on_hover_text(full)
}

/// The context menu of a row in the tree.
fn row_menu(ui: &mut egui::Ui, path: &Path, row: &Row, actions: &mut RowActions) {
    menu::begin(ui, 190.0);
    if menu::item(ui, explorer::LABEL).clicked() {
        actions.reveal = Some(path.to_path_buf());
        ui.close();
    }
    if menu::item(ui, "Copy full path").clicked() {
        actions.copy = Some(clipboard_path(path));
        ui.close();
    }
    if menu::item(ui, "Add to usual suspects").clicked() {
        actions.add = Some(row.index.clone());
        ui.close();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

impl App {
    /// Draws one frame of the window.
    fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = &ui.ctx().clone();
        self.poll_scan();
        let colors = palette::of(&ctx.global_style().visuals);
        // Panels leave the strip of their separator line unpainted.
        ui.painter().rect_filled(ui.max_rect(), 0.0, colors.chrome);
        let chrome = egui::Frame::new().fill(colors.chrome);
        // A panel adds a point for its separator line, so that side is one point narrower.
        let margin = egui::Margin::symmetric(12, 8);
        let (mut toolbar, mut status, mut side) = (margin, egui::Margin::symmetric(12, 4), margin);
        (toolbar.bottom, status.top, side.right) = (7, 3, 11);
        egui::Panel::top("toolbar")
            .frame(chrome.inner_margin(toolbar))
            .show(ui, |ui| self.toolbar(ui));
        self.handle_keys(ctx);
        if self.tree.is_some() {
            egui::Panel::bottom("status")
                .frame(chrome.inner_margin(status))
                .show(ui, |ui| self.status_bar(ui));
        }
        egui::Panel::left("suspects")
            .frame(chrome.inner_margin(side))
            .default_size(230.0)
            .size_range(sidebar::MIN_WIDTH..=360.0)
            .show(ui, |ui| self.suspects_panel(ui));
        let content = egui::Frame::central_panel(&ctx.global_style()).inner_margin(8);
        egui::CentralPanel::default().frame(content).show(ui, |ui| {
            if self.tree.is_some() {
                self.tree_view(ui);
            } else if let Some(problem) = &self.failure {
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() / 2.0 - 32.0).max(0.0));
                    ui.label(&problem.text);
                    details::button(ui, problem);
                });
            } else if self.scan.is_none() {
                ui.centered_and_justified(|ui| {
                    ui.label(&self.status);
                });
            }
        });
        if let Some((browser, picking)) = &mut self.browser {
            let picking = *picking;
            match browser.show(ctx) {
                Outcome::Open => {}
                Outcome::Closed => self.browser = None,
                Outcome::Picked(dir) => {
                    self.browser = None;
                    match picking {
                        Picking::Target => self.target = dir,
                        Picking::Suspect => self.add_suspects(ctx, &[dir]),
                    }
                }
            }
        }
        if self.about {
            let icon = self.icon.get_or_insert_with(|| {
                let side = about::ICON * ctx.pixels_per_point();
                let icon = icon::draw(side.round() as u32);
                let size = [icon.width as usize, icon.height as usize];
                let image = egui::ColorImage::from_rgba_unmultiplied(size, &icon.rgba);
                ctx.load_texture("icon", image, egui::TextureOptions::LINEAR)
            });
            self.about = !about::show(ctx, icon);
        }
        details::show(ctx);
        if self.scan.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

/// The Files column: a folder's file count; files leave it blank.
fn files_cell(node: &Node) -> Option<String> {
    node.is_dir.then(|| format_count(node.files))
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

/// What follows the name of an item that could not be read. A missing one says so in its size.
fn note(node: &Node) -> &'static str {
    match node.problem {
        Some(io::ErrorKind::NotFound) => "",
        _ if node.denied => " (access denied)",
        Some(_) => " (cannot be read)",
        None => "",
    }
}

/// Frees a tree away from the window, as a large one takes a while. Nodes are freed as deep as the
/// folders go, so the thread needs more than the default stack.
fn drop_in_background(tree: Node) -> io::Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(move || drop(tree))
}

fn node_at<'a>(root: &'a Node, index: &[usize]) -> &'a Node {
    index.iter().fold(root, |node, &i| &node.children[i])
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

/// What stands before the free space in the disk line.
const TOTAL: &str = " GB total. ";

/// Splits a status into the text before the free space of the disk line, that part and the rest.
fn split_free(status: &str) -> Option<(&str, &str, &str)> {
    let line = status.lines().next()?;
    if !line.starts_with("Disk Usage: ") {
        return None;
    }
    let start = line.find(TOTAL)? + TOTAL.len();
    let (head, tail) = status.split_at(line.len());
    Some((&head[..start], &head[start..], tail))
}

fn status_text(ui: &egui::Ui, status: &str) -> egui::WidgetText {
    let Some((before, free, after)) = split_free(status) else {
        return status.into();
    };
    let green = palette::of(ui.visuals()).green;
    let text = ui.visuals().text_color();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    for (part, color) in [(before, text), (free, green), (after, text)] {
        let mut format = egui::TextFormat::simple(font.clone(), color);
        // As plain labels in the same row are.
        format.valign = egui::Align::Center;
        job.append(part, 0.0, format);
    }
    job.into()
}

/// The disk's use in whole GB and percent; free is what keeps both adding up to the total.
fn disk_line(total: u64, free: u64) -> String {
    let used = total.saturating_sub(free);
    let used_gb = used >> 30;
    let total_gb = total >> 30;
    let used_percent = (used as f64 / total as f64 * 100.0).round() as u64;
    let percent =
        |part: u64, rounded: u64| match table::percent((part as f64 / total as f64) as f32) {
            tiny if tiny.starts_with('<') => tiny,
            _ => format!("{rounded}%"),
        };
    format!(
        "Disk Usage: {used_gb} GB ({}) out of {total_gb}{TOTAL}{} GB free ({})",
        percent(used, used_percent),
        total_gb - used_gb,
        percent(total - used, 100 - used_percent)
    )
}

/// Used space that a scan of a whole drive did not see, if it is at least 1 GB and 1% of the used.
fn unseen_line(total: u64, free: u64, scanned: u64) -> Option<String> {
    let used = total.saturating_sub(free);
    let unseen = used.saturating_sub(scanned);
    (unseen >= (1 << 30).max(used / 100))
        .then(|| format!("{} GB couldn't be scanned", format_count(unseen >> 30)))
}

fn summary(totals: &Totals) -> String {
    let disk = match totals.disk {
        Some((total, free)) if total > 0 => disk_line(total, free),
        _ => "Disk: size unknown".into(),
    };
    let first = totals.suspects.as_ref().map_or(disk, Listed::line);
    format!(
        "{first}\nScanned: {} in {}, {:.1} s{}",
        format_size(totals.size),
        format_number(totals.files, "file"),
        totals.seconds,
        skipped(totals),
    )
}

/// The denied count, which can include files, unless it is zero.
fn unopened(count: u64) -> Option<String> {
    (count > 0).then(|| format!("{} couldn't be opened", format_number(count, "item")))
}

/// What the scan left out, as a line of its own; empty if nothing.
fn skipped(totals: &Totals) -> String {
    let links =
        (totals.links > 0).then(|| format!("{} skipped", format_number(totals.links, "link")));
    let errors = (totals.errors > 0).then(|| format_number(totals.errors, "other error"));
    let parts: Vec<_> = [unopened(totals.denied), links, errors]
        .into_iter()
        .flatten()
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("\n{}", parts.join(" · "))
    }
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

/// A count with its unit, which takes an "s" unless there is one.
fn format_number(count: u64, unit: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{} {unit}{plural}", format_count(count))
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
mod tests;
