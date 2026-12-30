//! In-app folder picker. The native Windows dialog is not used because it can modify files.

use std::fs;
use std::path::PathBuf;

use eframe::egui;

use crate::details::{self, Problem};

pub struct Browser {
    dir: PathBuf,
    folders: Vec<PathBuf>,
    error: Option<Problem>,
}

pub enum Outcome {
    Open,
    Closed,
    Picked(PathBuf),
}

impl Browser {
    pub fn new(dir: PathBuf) -> Self {
        let mut browser = Self {
            dir: PathBuf::new(),
            folders: Vec::new(),
            error: None,
        };
        browser.go(dir);
        browser
    }

    fn go(&mut self, dir: PathBuf) {
        self.folders.clear();
        self.error = None;
        match fs::read_dir(&dir) {
            Ok(entries) => {
                self.folders = entries
                    .filter_map(Result::ok)
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                    .map(|e| e.path())
                    .collect();
                self.folders.sort();
            }
            Err(e) => {
                let (text, folder) = (e.to_string(), dir.display().to_string());
                self.error = Some(Problem::new(text.clone(), "Folder", &folder, &text));
            }
        }
        self.dir = dir;
    }

    pub fn show(&mut self, ctx: &egui::Context, corner: egui::Pos2) -> Outcome {
        let title = egui::Frame::window(&ctx.global_style());
        // Wider on the left, so that the close button does not push the title off the centre.
        let margin = egui::Margin {
            left: 38,
            right: 11,
            top: 10,
            bottom: 10,
        };
        let mut open = true;
        let mut outcome = Outcome::Open;
        let mut next = None;
        egui::Window::new("Choose folder")
            .id(egui::Id::unique("Choose folder"))
            .open(&mut open)
            .collapsible(false)
            .drag_area(egui::WindowDrag::Anywhere)
            .title_frame(title.inner_margin(margin))
            .default_pos(corner + egui::vec2(16.0, 16.0))
            .default_size([514.0, 455.0])
            .show(ctx, |ui| {
                ui.label(self.dir.display().to_string());
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(self.dir.parent().is_some(), egui::Button::new("Up"))
                        .clicked()
                    {
                        next = self.dir.parent().map(PathBuf::from);
                    }
                    if ui.button("Choose this folder").clicked() {
                        outcome = Outcome::Picked(self.dir.clone());
                    }
                });
                if let Some(error) = &self.error {
                    details::notice(ui, error);
                }
                ui.separator();
                let height = ui.spacing().interact_size.y;
                crate::style::scroll_area().auto_shrink(false).show_rows(
                    ui,
                    height,
                    self.folders.len(),
                    |ui, range| {
                        for folder in &self.folders[range] {
                            let name = folder.file_name().unwrap_or_default();
                            let name = name.to_string_lossy().into_owned();
                            if ui.selectable_label(false, name).clicked() {
                                next = Some(folder.clone());
                            }
                        }
                    },
                );
            });
        if let Some(dir) = next {
            self.go(dir);
        }
        if !open {
            return Outcome::Closed;
        }
        outcome
    }
}

#[cfg(test)]
mod tests;
