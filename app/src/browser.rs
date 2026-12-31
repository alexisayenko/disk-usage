//! In-app folder picker. The native Windows dialog is not used because it can modify files.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use eframe::egui::{self, vec2, RichText};

use crate::details::{self, Problem};
use crate::{palette, style, table};

const EMPTY: &str = "No subfolders here.";
const READING: &str = "Reading…";
/// How many seconds a folder can take before the list says so, as most are read at once.
const QUIET: f64 = 0.2;

const WIDTH: f32 = 500.0;
const LIST_HEIGHT: f32 = 300.0;
/// The height of everything but the list, with some space around the window.
const AROUND_LIST: f32 = 250.0;
const CHOOSE_WIDTH: f32 = 160.0;
const CLOSE_WIDTH: f32 = 96.0;

pub struct Browser {
    dir: PathBuf,
    folders: Vec<PathBuf>,
    error: Option<Problem>,
    reading: Option<Reading>,
}

/// A folder being read in the background, as a slow or disconnected drive can take long.
struct Reading {
    result: Receiver<Result<Vec<PathBuf>, String>>,
    /// The time of the window at the start, in seconds.
    since: f64,
}

pub enum Outcome {
    Open,
    Closed,
    Picked(PathBuf),
}

impl Browser {
    pub fn new(ctx: &egui::Context, dir: PathBuf) -> Self {
        let mut browser = Self {
            dir: PathBuf::new(),
            folders: Vec::new(),
            error: None,
            reading: None,
        };
        browser.go(ctx, dir);
        browser
    }

    /// Shows `dir` and starts to read it. The answer for a folder left before is dropped with its
    /// channel.
    fn go(&mut self, ctx: &egui::Context, dir: PathBuf) {
        self.folders.clear();
        self.error = None;
        self.dir.clone_from(&dir);
        let (sender, result) = mpsc::channel();
        self.reading = Some(Reading {
            result,
            since: ctx.input(|i| i.time),
        });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(subfolders(&dir));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        let Some(reading) = &self.reading else {
            return;
        };
        let result = match reading.result.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("The folder couldn't be read.".into()),
        };
        self.reading = None;
        match result {
            Ok(folders) => self.folders = folders,
            Err(text) => {
                let folder = self.dir.display().to_string();
                self.error = Some(Problem::new(text.clone(), "Folder", &folder, &text));
            }
        }
    }

    #[cfg(test)]
    pub fn is_reading(&self) -> bool {
        self.reading.is_some()
    }

    /// Shows the window: "Close", Esc or a click outside closes it without a choice.
    pub fn show(&mut self, ctx: &egui::Context) -> Outcome {
        self.poll();
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(20);
        let modal = egui::Modal::new(egui::Id::unique("Choose folder"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(WIDTH);
                let color = palette::of(ui.visuals()).strong;
                ui.label(RichText::new("Choose folder").heading().color(color));
                ui.add_space(6.0);
                self.path(ui);
                let up = egui::Button::new("Up");
                let parent = self.dir.parent().map(PathBuf::from);
                let up = ui.add_enabled(parent.is_some(), up).clicked();
                let next = self.list(ui).or(parent.filter(|_| up));
                ui.add_space(10.0);
                let outcome = self.buttons(ui);
                if let Some(dir) = next {
                    self.go(ui.ctx(), dir);
                }
                outcome
            });
        match modal.inner {
            Outcome::Open if modal.should_close() => Outcome::Closed,
            outcome => outcome,
        }
    }

    /// The current folder in one line, so that nothing below it moves.
    fn path(&self, ui: &mut egui::Ui) {
        let path = self.dir.display().to_string();
        let color = ui.visuals().text_color();
        let galley = table::path_and_note(ui, &path, "", ui.available_width(), color, false);
        ui.label(galley).on_hover_text(path);
    }

    /// The subfolders, or why there are none to see; returns the clicked one.
    fn list(&self, ui: &mut egui::Ui) -> Option<PathBuf> {
        let height = (ui.ctx().content_rect().height() - AROUND_LIST).clamp(80.0, LIST_HEIGHT);
        let mut next = None;
        egui::Frame::new()
            .fill(ui.visuals().extreme_bg_color)
            .stroke(ui.visuals().window_stroke)
            .corner_radius(6.0)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_min_size(vec2(ui.available_width(), height));
                if let Some(error) = &self.error {
                    details::notice(ui, error);
                } else if let Some(reading) = &self.reading {
                    reading.show(ui);
                } else if self.folders.is_empty() {
                    let muted = palette::of(ui.visuals()).muted;
                    ui.label(RichText::new(EMPTY).color(muted));
                } else {
                    next = self.folder_rows(ui, height);
                }
            });
        next
    }

    fn folder_rows(&self, ui: &mut egui::Ui, height: f32) -> Option<PathBuf> {
        let mut clicked = None;
        let row = ui.spacing().interact_size.y;
        style::scroll_area()
            .auto_shrink(false)
            .max_height(height)
            .min_scrolled_height(height)
            .show_rows(ui, row, self.folders.len(), |ui, range| {
                for folder in &self.folders[range] {
                    let name = folder.file_name().unwrap_or_default();
                    let name = name.to_string_lossy().into_owned();
                    if ui.selectable_label(false, name).clicked() {
                        clicked = Some(folder.clone());
                    }
                }
            });
        clicked
    }

    /// "Choose this folder" and "Close", centred in one row.
    fn buttons(&self, ui: &mut egui::Ui) -> Outcome {
        let row = CHOOSE_WIDTH + ui.spacing().item_spacing.x + CLOSE_WIDTH;
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - row) / 2.0).max(0.0));
            let choose = style::primary_button(ui, "Choose this folder", CHOOSE_WIDTH);
            let choose = ui.add(choose).clicked();
            let close = egui::Button::new("Close").min_size(vec2(CLOSE_WIDTH, 0.0));
            if ui.add(close).clicked() {
                Outcome::Closed
            } else if choose {
                Outcome::Picked(self.dir.clone())
            } else {
                Outcome::Open
            }
        })
        .inner
    }
}

impl Reading {
    fn show(&self, ui: &mut egui::Ui) {
        let left = self.since + QUIET - ui.input(|i| i.time);
        if left > 0.0 {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(left));
        } else {
            let muted = palette::of(ui.visuals()).muted;
            ui.label(RichText::new(READING).color(muted));
        }
    }
}

/// The folders in `dir` in path order, or why it cannot be read.
fn subfolders(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut folders: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    folders.sort();
    Ok(folders)
}

#[cfg(test)]
mod tests;
