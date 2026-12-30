//! The About window. Its one link opens the repository (ADR-0011); the button beside it copies the
//! address.

use eframe::egui::{self, vec2, Align, Layout, RichText, TextStyle};

use crate::explorer::{self, REPOSITORY as URL};
use crate::palette;

const READ_ONLY: &str =
    "Read-only: it never creates, changes, moves or deletes what it shows. The \
    one file it writes is its own list of usual suspects, when you add or remove an entry.";

const FACTS: [(&str, &str); 5] = [
    ("Author", "Alex Isayenko"),
    ("License", "MIT. Copyright (c) 2026 Alex Isayenko."),
    ("Made with", "Rust and egui"),
    ("Credit", "Built with Claude (Anthropic)"),
    ("Themes", "One Dark (dark), Nord Snow Storm (light)"),
];

const DISCLAIMER: &str = "Provided \"as is\", without warranty of any kind. The author accepts no \
    liability for any damage or data loss. This software was written by AI and may contain errors.";

/// The width and height of the icon, in points.
pub const ICON: f32 = 64.0;
const WIDTH: f32 = 420.0;
const MARGIN: i8 = 28;
const SECTION: f32 = 12.0;
const LABEL_WIDTH: f32 = 80.0;
const COPY_SIZE: f32 = 28.0;

/// Shows the window and returns whether to close it: "Close", Esc or a click outside.
pub fn show(ctx: &egui::Context, icon: &egui::TextureHandle) -> bool {
    let copied = egui::Id::new("about copied");
    let frame = egui::Frame::popup(&ctx.style()).inner_margin(MARGIN);
    let modal = egui::Modal::new(egui::Id::new("about"))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(WIDTH);
            // Scrolls only in a window too low to hold it all.
            let height = ui.ctx().screen_rect().height() - 2.0 * f32::from(MARGIN) - 16.0;
            egui::ScrollArea::vertical()
                .max_height(height)
                // Without this the area keeps the low height of its first pass.
                .min_scrolled_height(height)
                .show(ui, |ui| {
                    title(ui, icon);
                    ui.add_space(SECTION);
                    read_only_card(ui);
                    ui.add_space(SECTION);
                    facts(ui);
                    ui.add_space(SECTION);
                    address(ui, copied);
                    ui.add_space(SECTION);
                    ui.vertical_centered(|ui| {
                        let muted = palette::of(ui.visuals()).muted;
                        ui.label(RichText::new(DISCLAIMER).small().color(muted));
                        ui.add_space(SECTION);
                        ui.add(egui::Button::new("Close").min_size(vec2(96.0, 0.0)))
                            .clicked()
                    })
                    .inner
                })
                .inner
        });
    let close = modal.inner || modal.should_close();
    if close {
        ctx.data_mut(|data| {
            data.remove::<bool>(copied);
            data.remove::<String>(copied.with("failed"));
        });
    }
    close
}

/// The icon, the name, the version and what the application is for.
fn title(ui: &mut egui::Ui, icon: &egui::TextureHandle) {
    let colors = palette::of(ui.visuals());
    ui.vertical_centered(|ui| {
        ui.add(egui::Image::new((icon.id(), vec2(ICON, ICON))));
        ui.add_space(4.0);
        // The default fonts have no bold face: the name is painted twice, slightly apart.
        let font = egui::FontId::proportional(26.0);
        let name = ui
            .painter()
            .layout_no_wrap("Disk Usage".to_owned(), font, colors.strong);
        let (rect, _) = ui.allocate_exact_size(name.size(), egui::Sense::hover());
        for shift in [0.0, 0.7] {
            ui.painter()
                .galley(rect.min + vec2(shift, 0.0), name.clone(), colors.strong);
        }
        let version = concat!("Version ", env!("CARGO_PKG_VERSION"));
        ui.label(RichText::new(version).small().color(colors.muted));
        ui.add_space(4.0);
        let tagline = "Shows which folders and files take up disk space.";
        ui.label(RichText::new(tagline).color(colors.muted));
    });
}

fn read_only_card(ui: &mut egui::Ui) {
    let colors = palette::of(ui.visuals());
    egui::Frame::new()
        .fill(colors.accent.gamma_multiply(0.12))
        .stroke(egui::Stroke::new(
            1.0_f32,
            colors.accent.gamma_multiply(0.6),
        ))
        .corner_radius(8.0)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(READ_ONLY).color(colors.strong));
        });
}

/// Two columns, the names aligned to the right.
fn facts(ui: &mut egui::Ui) {
    let muted = palette::of(ui.visuals()).muted;
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 0.0;
        ui.spacing_mut().item_spacing = vec2(12.0, 4.0);
        let height = ui.text_style_height(&TextStyle::Body);
        for (name, value) in FACTS {
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(LABEL_WIDTH, height),
                    Layout::right_to_left(Align::TOP),
                    |ui| ui.label(RichText::new(name).color(muted)),
                );
                ui.add(egui::Label::new(value).wrap());
            });
        }
    });
}

/// The repository link with its copy button, centred in one row.
fn address(ui: &mut egui::Ui, copied: egui::Id) {
    let failed = copied.with("failed");
    let font = TextStyle::Small.resolve(ui.style());
    let color = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(URL.to_owned(), font, color);
    let row = text.size().x + ui.spacing().item_spacing.x + COPY_SIZE;
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - row) / 2.0).max(0.0));
        let link = ui
            .link(RichText::new(URL).small())
            .on_hover_text("Open in your browser");
        if link.clicked() {
            if let Err(e) = explorer::open_repository() {
                ui.data_mut(|data| data.insert_temp(failed, e.to_string()));
            }
        }
        let done = ui.data(|data| data.get_temp::<bool>(copied).unwrap_or(false));
        if copy_button(ui, done).clicked() {
            ui.ctx().copy_text(URL.to_owned());
            ui.data_mut(|data| data.insert_temp(copied, true));
        }
    });
    if let Some(error) = ui.data(|data| data.get_temp::<String>(failed)) {
        let text = format!("Cannot open the browser: {error}");
        ui.colored_label(ui.visuals().error_fg_color, text);
    }
}

/// A small button showing two overlapping sheets, or a check mark once the address is copied.
fn copy_button(ui: &mut egui::Ui, done: bool) -> egui::Response {
    let button = egui::Button::new("").min_size(vec2(COPY_SIZE, COPY_SIZE));
    let response = ui.add(button);
    // Painted, as the default fonts may lack the glyphs.
    let visuals = ui.style().interact(&response);
    let stroke = egui::Stroke::new(1.5_f32, visuals.fg_stroke.color);
    let center = response.rect.center();
    let painter = ui.painter();
    if done {
        let points = [vec2(-6.0, 0.0), vec2(-2.0, 4.0), vec2(6.0, -4.0)];
        painter.line(points.map(|point| center + point).to_vec(), stroke);
    } else {
        let sheet = |offset: f32| {
            egui::Rect::from_center_size(center + vec2(offset, offset), vec2(9.0, 11.0))
        };
        painter.rect_stroke(sheet(-2.0), 2.0, stroke, egui::StrokeKind::Middle);
        // Filled, so that it covers the sheet behind.
        painter.rect(
            sheet(2.0),
            2.0,
            visuals.weak_bg_fill,
            stroke,
            egui::StrokeKind::Middle,
        );
    }
    response.on_hover_text(if done { "Copied" } else { "Copy link" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_version_address_and_terms() {
        assert!(!env!("CARGO_PKG_VERSION").is_empty());
        assert_eq!(URL, "https://github.com/alexisayenko/disk-usage");
        let fact = |name| FACTS.iter().find(|fact| fact.0 == name).unwrap().1;
        assert_eq!(fact("Author"), "Alex Isayenko");
        assert!(include_str!("../../LICENSE").contains(fact("Author")));
        assert!(fact("License").starts_with("MIT."));
        assert!(include_str!("../../LICENSE").starts_with("MIT License"));
        assert!(fact("Credit").contains("Claude"));
        assert!(fact("Themes").contains("One Dark"));
        assert!(fact("Themes").contains("Nord Snow Storm"));
        assert!(READ_ONLY.starts_with("Read-only: it never creates"));
        assert!(DISCLAIMER.contains("\"as is\", without warranty of any kind."));
        assert!(DISCLAIMER.contains("no liability for any damage or data loss."));
        assert!(DISCLAIMER.ends_with("written by AI and may contain errors."));
    }

    #[test]
    fn the_copy_button_is_square_and_clickable() {
        let ctx = egui::Context::default();
        let mut rect = egui::Rect::NOTHING;
        let mut frame = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut clicked = false;
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let response = copy_button(ui, false);
                    rect = response.rect;
                    clicked = response.clicked();
                });
            });
            (rect, clicked)
        };
        let (rect, _) = frame(Vec::new());
        assert_eq!(rect.size(), vec2(COPY_SIZE, COPY_SIZE));
        let pos = rect.center();
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(vec![egui::Event::PointerMoved(pos), press(true)]);
        assert!(frame(vec![press(false)]).1);
    }

    /// The size of the window as drawn in a screen of `size`.
    fn drawn(size: egui::Vec2) -> egui::Vec2 {
        let ctx = egui::Context::default();
        crate::style::apply(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..Default::default()
        };
        let mut icon = None;
        // The first frames only measure.
        for _ in 0..4 {
            let _ = ctx.run(input.clone(), |ctx| {
                let icon = icon.get_or_insert_with(|| {
                    let image = egui::ColorImage::new([1, 1], egui::Color32::WHITE);
                    ctx.load_texture("icon", image, egui::TextureOptions::LINEAR)
                });
                assert!(!show(ctx, icon));
            });
        }
        ctx.memory(|memory| memory.area_rect(egui::Id::new("about")))
            .unwrap()
            .size()
    }

    #[test]
    fn fits_the_default_window_without_scrolling() {
        let unbounded = drawn(vec2(1000.0, 2000.0));
        let default = drawn(vec2(1000.0, 700.0));
        assert_eq!(default.y, unbounded.y);
        assert!(default.y <= 700.0, "{default:?}");
        // The smallest window is too low for all of it, so it scrolls instead.
        assert!(drawn(vec2(880.0, 420.0)).y <= 420.0);
    }
}
