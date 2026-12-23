#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types))]
#![cfg_attr(test, allow(clippy::disallowed_methods, clippy::disallowed_types))]

mod browser;
mod explorer;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use scanner::{Node, Progress, ScanError};

use browser::{Browser, Outcome};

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
}

struct Row {
    index: Vec<usize>,
    fraction: f32,
}

struct App {
    drives: Vec<PathBuf>,
    target: PathBuf,
    browser: Option<Browser>,
    scan: Option<Scan>,
    tree: Option<Node>,
    expanded: HashSet<Vec<usize>>,
    rows: Vec<Row>,
    status: String,
}

impl App {
    fn new() -> Self {
        let drives = drives();
        Self {
            target: drives.first().cloned().unwrap_or_default(),
            drives,
            browser: None,
            scan: None,
            tree: None,
            expanded: HashSet::new(),
            rows: Vec::new(),
            status: "Pick a drive or folder, then press Scan.".into(),
        }
    }

    fn start_scan(&mut self, ctx: &egui::Context) {
        let target = self.target.clone();
        let progress = Arc::new(Progress::default());
        let (sender, result) = mpsc::channel();
        let worker_progress = progress.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(scanner::scan(&target, &worker_progress));
            ctx.request_repaint();
        });
        self.tree = None;
        self.rows.clear();
        self.expanded.clear();
        self.scan = Some(Scan { progress, result });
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
                self.status = format!(
                    "{} in {} files. Access denied: {}. Other errors: {}. Links not followed: {}.",
                    format_size(tree.size),
                    tree.files,
                    p.denied.load(Relaxed),
                    p.errors.load(Relaxed),
                    p.skipped_links.load(Relaxed),
                );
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
            if ui
                .add_enabled(!idle, egui::Button::new("Cancel"))
                .clicked()
            {
                if let Some(scan) = &self.scan {
                    scan.progress.cancel();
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
                        p.dirs.load(Relaxed),
                        p.files.load(Relaxed),
                        format_size(p.bytes.load(Relaxed)),
                        p.denied.load(Relaxed),
                    ));
                });
            }
            None => {
                ui.label(&self.status);
            }
        }
    }

    fn tree_view(&mut self, ui: &mut egui::Ui) {
        let Some(tree) = &self.tree else {
            return;
        };
        let height = ui.spacing().interact_size.y;
        let mut toggled = None;
        let mut reveal = None;

        egui::ScrollArea::vertical().auto_shrink(false).show_rows(
            ui,
            height,
            self.rows.len(),
            |ui, range| {
                for row in &self.rows[range] {
                    let (node, path) = resolve(tree, &row.index);
                    ui.horizontal(|ui| {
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
                            if node.is_dir && !row.index.is_empty() {
                                name.push(std::path::MAIN_SEPARATOR);
                            }
                            if node.denied {
                                name.push_str(" (access denied)");
                            }
                            let label = egui::Label::new(name)
                                .truncate()
                                .sense(egui::Sense::click());
                            ui.add(label).context_menu(|ui| {
                                if ui.button(explorer::LABEL).clicked() {
                                    reveal = Some(path.clone());
                                    ui.close_menu();
                                }
                            });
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
                        cell(ui, 90.0, height, |ui| {
                            ui.label(format!("{} files", node.files));
                        });
                        if ui.small_button(explorer::LABEL).clicked() {
                            reveal = Some(path.clone());
                        }
                    });
                }
            },
        );

        if let Some(index) = toggled {
            if !self.expanded.remove(&index) {
                self.expanded.insert(index);
            }
            self.rebuild_rows();
        }
        if let Some(path) = reveal {
            if let Err(e) = explorer::reveal(&path) {
                self.status = format!("{} failed: {e}", explorer::LABEL);
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_scan();
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| self.toolbar(ui));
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

fn resolve<'a>(root: &'a Node, index: &[usize]) -> (&'a Node, PathBuf) {
    let mut node = root;
    let mut path = PathBuf::from(&root.name);
    for &i in index {
        node = &node.children[i];
        path.push(&node.name);
    }
    (node, path)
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
