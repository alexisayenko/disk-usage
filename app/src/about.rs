//! The About window, with the license text as a second page. Its web links open the fixed addresses
//! of `explorer::Link` (ADR-0011, ADR-0013); a button copies the address of the repository.

use eframe::egui::{self, vec2, Align, Layout, RichText, TextStyle};

use crate::details::{self, Problem};
use crate::explorer::{self, Link};
use crate::{menu, palette};

const URL: &str = Link::Repository.address();

/// Built in, so nothing is read when it is shown.
const LICENSE: &str = include_str!("../../LICENSE");

const READ_ONLY: &str =
    "Read-only: it never creates, changes, moves or deletes what it shows. The \
    one file it writes is its own list of usual suspects, when you add or remove an entry.";

/// The models that Claude Code used.
const MODELS: &str = "Claude Sonnet 5.6, Claude Opus 5.6";

/// A piece of a value in the facts.
#[derive(Debug, PartialEq)]
enum Piece {
    Text(String),
    Web(&'static str, Link),
    /// Shows the license text.
    License(&'static str),
}

fn facts() -> [(&'static str, Vec<Piece>); 5] {
    let text = |text: &str| Piece::Text(text.to_owned());
    let ai = format!("Claude Code ({MODELS})");
    [
        ("Author", vec![text("Alex Isayenko")]),
        (
            "License",
            vec![
                Piece::License("MIT"),
                text(". Copyright (c) 2026 Alex Isayenko."),
            ],
        ),
        ("Built with", vec![text("Rust and egui")]),
        ("AI", vec![Piece::Text(ai)]),
        (
            "Themes",
            vec![
                Piece::Web("One Dark", Link::OneDark),
                text(" (dark), "),
                Piece::Web("Nord Snow Storm", Link::Nord),
                text(" (light)"),
            ],
        ),
    ]
}

const DISCLAIMER: &str = "Provided \"as is\", without warranty of any kind. The author accepts no \
    liability for any damage or data loss. This software was written by AI and may contain errors.";

/// The width and height of the icon, in points.
pub const ICON: f32 = 64.0;
const WIDTH: f32 = 420.0;
const MARGIN: i8 = 28;
const SECTION: f32 = 12.0;
const LABEL_WIDTH: f32 = 80.0;
pub const COPY_SIZE: f32 = 28.0;

/// What the window remembers while it is open.
fn copied() -> egui::Id {
    egui::Id::unique("about copied")
}

fn failed() -> egui::Id {
    egui::Id::unique("about failed")
}

fn reading() -> egui::Id {
    egui::Id::unique("about license")
}

/// Shows the window and returns whether to close it: "Close", Esc or a click outside. On the
/// license page, "Back" and Esc return to the first page instead.
pub fn show(ctx: &egui::Context, icon: &egui::TextureHandle) -> bool {
    let license = ctx.data(|data| data.get_temp(reading()).unwrap_or(false));
    let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(MARGIN);
    let modal = egui::Modal::new(egui::Id::unique("about"))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(WIDTH);
            // Scrolls only in a window too low to hold it all.
            let height = ui.ctx().content_rect().height() - 2.0 * f32::from(MARGIN) - 16.0;
            if license {
                return license_page(ui, height);
            }
            crate::style::scroll_area()
                .max_height(height)
                // Without this the area keeps the low height of its first pass.
                .min_scrolled_height(height)
                .show(ui, |ui| {
                    title(ui, icon);
                    ui.add_space(SECTION);
                    read_only_card(ui);
                    ui.add_space(SECTION);
                    fact_rows(ui);
                    ui.add_space(SECTION);
                    address(ui);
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
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    if license && (modal.inner || escape) {
        ctx.data_mut(|data| data.remove::<bool>(reading()));
        ctx.request_repaint();
        return false;
    }
    let close = modal.inner || modal.should_close();
    if close {
        ctx.data_mut(|data| {
            data.remove::<bool>(copied());
            data.remove::<Problem>(failed());
            data.remove::<bool>(reading());
        });
    }
    close
}

/// The license without its fixed line breaks, so that it wraps to the window.
fn license_text() -> String {
    let lines: Vec<_> = LICENSE.trim().lines().collect();
    let paragraphs = lines.split(|line| line.is_empty());
    let joined: Vec<_> = paragraphs.map(|lines| lines.join(" ")).collect();
    joined.join("\n\n")
}

/// The license text, which can be selected; returns whether "Back" was clicked.
fn license_page(ui: &mut egui::Ui, height: f32) -> bool {
    let color = palette::of(ui.visuals()).strong;
    ui.label(RichText::new("License").heading().color(color));
    ui.add_space(SECTION);
    // What the heading and the button leave.
    let height = height - 90.0;
    crate::style::scroll_area()
        .id_salt("license")
        .max_height(height)
        .min_scrolled_height(height)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(license_text()).wrap().selectable(true));
        });
    ui.add_space(SECTION);
    ui.vertical_centered(|ui| {
        ui.add(egui::Button::new("Back").min_size(vec2(96.0, 0.0)))
            .clicked()
    })
    .inner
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
fn fact_rows(ui: &mut egui::Ui) {
    let muted = palette::of(ui.visuals()).muted;
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 0.0;
        ui.spacing_mut().item_spacing = vec2(12.0, 4.0);
        let height = ui.text_style_height(&TextStyle::Body);
        for (name, value) in facts() {
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(LABEL_WIDTH, height),
                    Layout::right_to_left(Align::TOP),
                    |ui| ui.label(RichText::new(name).color(muted)),
                );
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    value.into_iter().for_each(|piece| show_piece(ui, piece));
                });
            });
        }
    });
}

fn show_piece(ui: &mut egui::Ui, piece: Piece) {
    match piece {
        Piece::Text(text) => {
            ui.label(text);
        }
        Piece::Web(text, link) => web_link(ui, text.into(), link),
        Piece::License(text) => {
            if ui.link(text).on_hover_text("Show the license").clicked() {
                ui.data_mut(|data| data.insert_temp(reading(), true));
                ui.ctx().request_repaint();
            }
        }
    }
}

/// A link that opens one of the fixed addresses in the browser.
fn web_link(ui: &mut egui::Ui, text: RichText, link: Link) {
    let hint = format!("Open in your browser: {}", link.address());
    if ui.link(text).on_hover_text(hint).clicked() {
        if let Err(e) = explorer::open(link) {
            let text = format!("Cannot open the browser: {e}");
            let problem = Problem::new(text, "Address", link.address(), &e.to_string());
            ui.data_mut(|data| data.insert_temp(failed(), problem));
        }
    }
}

/// The repository link with its copy button, centred in one row.
fn address(ui: &mut egui::Ui) {
    let font = TextStyle::Small.resolve(ui.style());
    let color = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(URL.to_owned(), font, color);
    let row = text.size().x + ui.spacing().item_spacing.x + COPY_SIZE;
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - row) / 2.0).max(0.0));
        web_link(ui, RichText::new(URL).small(), Link::Repository);
        let done = ui.data(|data| data.get_temp::<bool>(copied()).unwrap_or(false));
        if copy_button(ui, done, "Copy link").clicked() {
            ui.ctx().copy_text(URL.to_owned());
            ui.data_mut(|data| data.insert_temp(copied(), true));
        }
    });
    if let Some(problem) = ui.data(|data| data.get_temp::<Problem>(failed())) {
        details::notice(ui, &problem);
    }
}

/// A small button showing two overlapping sheets, or a check mark once the text is copied.
pub fn copy_button(ui: &mut egui::Ui, done: bool, hint: &str) -> egui::Response {
    let button = egui::Button::new("").min_size(vec2(COPY_SIZE, COPY_SIZE));
    let response = ui.add(button);
    // Painted, as the default fonts may lack the glyphs.
    let visuals = ui.style().interact(&response);
    let stroke = egui::Stroke::new(1.5_f32, visuals.fg_stroke.color);
    let center = response.rect.center();
    let painter = ui.painter();
    if done {
        menu::check_mark(painter, center, stroke);
    } else {
        let sheet = |offset: f32| {
            egui::Rect::from_center_size(center + vec2(offset, offset), vec2(9.0, 11.0))
        };
        let kind = egui::StrokeKind::Middle;
        let (back, front) = (sheet(-2.0), sheet(2.0));
        // Only what shows around the front sheet, as a disabled button is see-through.
        let (above, below) = painter.clip_rect().split_top_bottom_at_y(front.top());
        for part in [above, below.with_max_x(front.left())] {
            let painter = painter.with_clip_rect(part);
            painter.rect_stroke(back, 2.0, stroke, kind);
        }
        painter.rect_stroke(front, 2.0, stroke, kind);
    }
    response.on_hover_text(if done { "Copied" } else { hint })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_version_address_and_terms() {
        assert!(!env!("CARGO_PKG_VERSION").is_empty());
        assert_eq!(URL, "https://github.com/alexisayenko/disk-usage");
        let facts = facts();
        let pieces = |name| &facts.iter().find(|fact| fact.0 == name).unwrap().1;
        let fact = |name| -> String {
            let text = |piece: &Piece| match piece {
                Piece::Text(text) => text.clone(),
                Piece::Web(text, _) | Piece::License(text) => (*text).to_owned(),
            };
            pieces(name).iter().map(text).collect()
        };
        assert_eq!(fact("Author"), "Alex Isayenko");
        assert_eq!(fact("License"), "MIT. Copyright (c) 2026 Alex Isayenko.");
        assert!(pieces("License").contains(&Piece::License("MIT")));
        assert_eq!(
            fact("AI"),
            "Claude Code (Claude Sonnet 5.6, Claude Opus 5.6)"
        );
        assert_eq!(fact("Built with"), "Rust and egui");
        assert_eq!(fact("Themes"), "One Dark (dark), Nord Snow Storm (light)");
        for link in [
            Piece::Web("One Dark", Link::OneDark),
            Piece::Web("Nord Snow Storm", Link::Nord),
        ] {
            assert!(pieces("Themes").contains(&link));
        }
        assert!(READ_ONLY.starts_with("Read-only: it never creates"));
        assert!(DISCLAIMER.contains("\"as is\", without warranty of any kind."));
        assert!(DISCLAIMER.contains("no liability for any damage or data loss."));
        assert!(DISCLAIMER.ends_with("written by AI and may contain errors."));
    }

    #[test]
    fn the_license_is_shown_in_full() {
        let text = license_text();
        assert!(text.starts_with("MIT License\n\n"));
        assert!(text.contains("\n\nCopyright (c) 2026 Alex Isayenko\n\n"));
        assert!(text.contains("THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND"));
        assert!(text.split_whitespace().eq(LICENSE.split_whitespace()));
    }

    #[test]
    fn esc_leaves_the_license_before_it_closes_the_window() {
        let ctx = egui::Context::default();
        let image = egui::ColorImage::filled([1, 1], egui::Color32::WHITE);
        let icon = ctx.load_texture("icon", image, egui::TextureOptions::LINEAR);
        let frame = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut close = false;
            let output = ctx.run_ui(input, |ui| close = show(ui.ctx(), &icon));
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
        ctx.data_mut(|data| data.insert_temp(reading(), true));
        assert!(!frame(Vec::new()));
        assert!(!frame(escape()));
        assert_eq!(ctx.data(|data| data.get_temp::<bool>(reading())), None);
        assert!(!frame(Vec::new()));
        assert!(frame(escape()));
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
            let output = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let response = copy_button(ui, false, "Copy link");
                    rect = response.rect;
                    clicked = response.clicked();
                });
            });
            output.drop_without_applying_deltas();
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
            let output = ctx.run_ui(input.clone(), |ui| {
                let ctx = ui.ctx();
                let icon = icon.get_or_insert_with(|| {
                    let image = egui::ColorImage::filled([1, 1], egui::Color32::WHITE);
                    ctx.load_texture("icon", image, egui::TextureOptions::LINEAR)
                });
                assert!(!show(ctx, icon));
            });
            output.drop_without_applying_deltas();
        }
        ctx.memory(|memory| memory.area_rect(egui::Id::unique("about")))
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
