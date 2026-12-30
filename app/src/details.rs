//! Error notices with a "Details" button, and the small window it opens.

use eframe::egui::{self, vec2, Align, Layout, RichText};

use crate::{about, palette};

const WIDTH: f32 = 440.0;
const TEXT_HEIGHT: f32 = 200.0;

/// An error as shown in the window, with the report behind its "Details" button.
#[derive(Clone, Debug)]
pub struct Problem {
    pub text: String,
    pub report: String,
}

impl Problem {
    /// `subject` is what the failed action was about, and `label` names its kind.
    pub fn new(text: String, label: &str, subject: &str, exact: &str) -> Self {
        let report = format!(
            "Disk Usage {}\nSystem: {} {}\n{label}: {subject}\nError: {exact}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
        );
        Self { text, report }
    }
}

/// The report on show and whether it was copied.
type Open = (String, bool);

fn id() -> egui::Id {
    egui::Id::unique("details")
}

pub fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<Open>(id())).is_some()
}

/// The text of a problem with its "Details" button.
pub fn notice(ui: &mut egui::Ui, problem: &Problem) {
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(ui.visuals().error_fg_color, &problem.text);
        button(ui, problem);
    });
}

pub fn button(ui: &mut egui::Ui, problem: &Problem) {
    if ui.button("Details").clicked() {
        let open: Open = (problem.report.clone(), false);
        ui.data_mut(|data| data.insert_temp(id(), open));
        ui.ctx().request_repaint();
    }
}

/// Shows the window while a report is open: "Close", Esc or a click outside closes it.
pub fn show(ctx: &egui::Context) {
    let Some((report, copied)) = ctx.data(|data| data.get_temp::<Open>(id())) else {
        return;
    };
    let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(20);
    let modal = egui::Modal::new(id()).frame(frame).show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.horizontal(|ui| {
            let color = palette::of(ui.visuals()).strong;
            ui.label(RichText::new("Details").heading().color(color));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if about::copy_button(ui, copied, "Copy details").clicked() {
                    ui.ctx().copy_text(report.clone());
                    ui.data_mut(|data| data.insert_temp::<Open>(id(), (report.clone(), true)));
                }
            });
        });
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(ui.visuals().extreme_bg_color)
            .stroke(ui.visuals().window_stroke)
            .corner_radius(6.0)
            .inner_margin(10)
            .show(ui, |ui| {
                crate::style::scroll_area()
                    .max_height(TEXT_HEIGHT)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(&report).wrap().selectable(true));
                    });
            });
        ui.add_space(10.0);
        ui.vertical_centered(|ui| {
            ui.add(egui::Button::new("Close").min_size(vec2(96.0, 0.0)))
                .clicked()
        })
        .inner
    });
    if modal.inner || modal.should_close() {
        ctx.data_mut(|data| data.remove::<Open>(id()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_names_version_system_subject_and_error() {
        let problem = Problem::new("Cannot".into(), "Scanned", "C:\\a", "denied (os error 5)");
        let lines: Vec<_> = problem.report.lines().collect();
        assert_eq!(lines[0], concat!("Disk Usage ", env!("CARGO_PKG_VERSION")));
        assert!(lines[1].contains(std::env::consts::OS));
        assert_eq!(lines[2..], ["Scanned: C:\\a", "Error: denied (os error 5)"]);
    }

    #[test]
    fn esc_closes_the_details_but_not_the_window_below() {
        let ctx = egui::Context::default();
        let image = egui::ColorImage::filled([1, 1], egui::Color32::WHITE);
        let icon = ctx.load_texture("icon", image, egui::TextureOptions::LINEAR);
        let frame = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut close = false;
            let output = ctx.run_ui(input, |ui| {
                close = about::show(ui.ctx(), &icon);
                show(ui.ctx());
            });
            output.drop_without_applying_deltas();
            close
        };
        let escape = || {
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }]
        };
        frame(Vec::new());
        ctx.data_mut(|data| data.insert_temp::<Open>(id(), ("report".into(), false)));
        frame(Vec::new());
        frame(Vec::new());
        assert!(!frame(escape()));
        assert!(!is_open(&ctx));
        frame(Vec::new());
        assert!(frame(escape()));
    }
}
