//! The look of every menu: the toolbar's popup and the right-click menus.

use eframe::egui::{self, vec2, Align2, Rect, Sense, TextStyle};

use crate::palette;

/// The outer width of the toolbar's menu.
const WIDTH: f32 = 190.0;
/// The space between the button and the menu.
const GAP: f32 = 6.0;
const ROW_HEIGHT: f32 = 30.0;
const HEADING_HEIGHT: f32 = 24.0;
const PADDING: f32 = 10.0;
/// Where the text starts in a menu with a column for the check mark.
const CHECKED_TEXT: f32 = 32.0;

/// Shows `contents` below `button`, right-aligned to it, while the popup `id` is open. A click on
/// the button opens and closes it; a click outside, Esc or `true` from `contents` closes it.
pub fn popup(button: &egui::Response, id: egui::Id, contents: impl FnOnce(&mut egui::Ui) -> bool) {
    let ctx = &button.ctx;
    if button.clicked() {
        ctx.memory_mut(|memory| memory.toggle_popup(id));
    }
    if !ctx.memory(|memory| memory.is_popup_open(id)) {
        return;
    }
    let frame = egui::Frame::menu(&ctx.style());
    let width = WIDTH - frame.total_margin().sum().x;
    let area = egui::Area::new(id)
        .kind(egui::UiKind::Menu)
        .order(egui::Order::Foreground)
        .pivot(Align2::RIGHT_TOP)
        .fixed_pos(button.rect.right_bottom() + vec2(0.0, GAP))
        .default_width(WIDTH)
        // A clickable area would be an invisible stop for Tab.
        .sense(Sense::hover())
        .show(ctx, |ui| {
            frame
                .show(ui, |ui| {
                    begin(ui, width);
                    contents(ui)
                })
                .inner
        });
    let outside = button.clicked_elsewhere() && area.response.clicked_elsewhere();
    if area.inner || outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        ctx.memory_mut(|memory| memory.close_popup());
    }
}

/// Sets the width of a menu's rows, and stacks them without gaps.
pub fn begin(ui: &mut egui::Ui, width: f32) {
    ui.set_width(width);
    ui.spacing_mut().item_spacing.y = 0.0;
}

/// A small muted title over the choices below it.
pub fn heading(ui: &mut egui::Ui, text: &str) {
    let size = vec2(ui.available_width(), HEADING_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let color = palette::of(ui.visuals()).muted;
    let font = TextStyle::Small.resolve(ui.style());
    let at = rect.left_center() + vec2(CHECKED_TEXT, 0.0);
    ui.painter()
        .text(at, Align2::LEFT_CENTER, text, font, color);
}

/// A thin line that stops short of the edges.
pub fn separator(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    let stroke = egui::Stroke::new(1.0_f32, palette::of(ui.visuals()).border);
    ui.painter()
        .hline(rect.x_range().shrink(PADDING), rect.center().y, stroke);
}

/// A row of a menu without a check mark column.
pub fn item(ui: &mut egui::Ui, text: &str) -> egui::Response {
    row(ui, text, PADDING, None)
}

/// A row whose text lines up with that of `choice`.
pub fn indented_item(ui: &mut egui::Ui, text: &str) -> egui::Response {
    row(ui, text, CHECKED_TEXT, None)
}

/// A row for one of several choices, with a check mark on the current one.
pub fn choice(ui: &mut egui::Ui, text: &str, current: bool) -> egui::Response {
    row(ui, text, CHECKED_TEXT, Some(current))
}

fn row(ui: &mut egui::Ui, text: &str, indent: f32, current: Option<bool>) -> egui::Response {
    let size = vec2(ui.available_width(), ROW_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| match current {
        Some(current) => {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, current, text)
        }
        None => egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text),
    });
    let colors = palette::of(ui.visuals());
    let painter = ui.painter();
    if response.hovered() || response.has_focus() {
        painter.rect_filled(rect, 5.0, colors.menu_hover);
    }
    if response.has_focus() {
        let ring = egui::Stroke::new(1.0_f32, colors.accent);
        painter.rect_stroke(rect, 5.0, ring, egui::StrokeKind::Inside);
    }
    if current == Some(true) {
        let center = rect.left_center() + vec2((CHECKED_TEXT + 2.0) / 2.0, 0.0);
        check_mark(painter, center, egui::Stroke::new(1.5_f32, colors.strong));
    }
    let font = TextStyle::Button.resolve(ui.style());
    let at = rect.left_center() + vec2(indent, 0.0);
    painter.text(at, Align2::LEFT_CENTER, text, font, colors.strong);
    response
}

/// Painted, as the default fonts may lack the glyph.
pub fn check_mark(painter: &egui::Painter, center: egui::Pos2, stroke: egui::Stroke) {
    let mark = Rect::from_center_size(center, vec2(11.0, 8.0));
    let points = vec![
        mark.left_center(),
        mark.left_bottom() + vec2(4.0, 0.0),
        mark.right_top(),
    ];
    painter.line(points, stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "menu";

    #[derive(Default)]
    struct Drawn {
        button: Option<Rect>,
        rows: Vec<Rect>,
        chosen: Option<usize>,
    }

    fn frame(ctx: &egui::Context, events: Vec<egui::Event>) -> Drawn {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(880.0, 420.0))),
            events,
            ..Default::default()
        };
        let mut drawn = Drawn::default();
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let layout = egui::Layout::right_to_left(egui::Align::Min);
                let button = ui.with_layout(layout, |ui| ui.button("Menu")).inner;
                drawn.button = Some(button.rect);
                popup(&button, egui::Id::new(ID), |ui| {
                    heading(ui, "Theme");
                    let rows = [
                        choice(ui, "Light", true),
                        choice(ui, "Dark", false),
                        indented_item(ui, "About"),
                    ];
                    drawn.rows = rows.iter().map(|row| row.rect).collect();
                    drawn.chosen = rows.iter().position(|row| row.clicked());
                    drawn.chosen.is_some()
                });
            });
        });
        drawn
    }

    fn click(ctx: &egui::Context, pos: egui::Pos2) -> Drawn {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(ctx, vec![egui::Event::PointerMoved(pos), button(true)]);
        frame(ctx, vec![button(false)])
    }

    fn key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }
    }

    fn is_open(ctx: &egui::Context) -> bool {
        ctx.memory(|memory| memory.is_popup_open(egui::Id::new(ID)))
    }

    /// A context with the menu open, and what its last frame drew.
    fn opened() -> (egui::Context, Drawn) {
        let ctx = egui::Context::default();
        crate::style::apply(&ctx);
        palette::apply(&ctx);
        let button = frame(&ctx, Vec::new()).button.unwrap();
        click(&ctx, button.center());
        assert!(is_open(&ctx));
        frame(&ctx, Vec::new());
        let drawn = frame(&ctx, Vec::new());
        (ctx, drawn)
    }

    #[test]
    fn hangs_below_the_button_inside_the_window() {
        let (ctx, drawn) = opened();
        let button = drawn.button.unwrap();
        let menu = ctx
            .memory(|memory| memory.area_rect(egui::Id::new(ID)))
            .unwrap();
        assert!((menu.width() - WIDTH).abs() <= 1.0, "{menu:?}");
        assert!((menu.right() - button.right()).abs() <= 1.0, "{menu:?}");
        assert!((menu.top() - button.bottom() - GAP).abs() <= 1.0);
        assert!(menu.right() <= 880.0 - 8.0);
        for row in &drawn.rows {
            assert_eq!(row.height(), ROW_HEIGHT);
            assert_eq!(row.x_range(), drawn.rows[0].x_range());
            assert!(menu.shrink(6.0).contains_rect(*row));
        }
    }

    #[test]
    fn closes_after_a_choice_esc_a_click_outside_or_on_the_button() {
        let (ctx, drawn) = opened();
        assert_eq!(click(&ctx, drawn.rows[1].center()).chosen, Some(1));
        assert!(!is_open(&ctx));

        let (ctx, _) = opened();
        frame(&ctx, vec![key(egui::Key::Escape)]);
        assert!(!is_open(&ctx));

        let (ctx, _) = opened();
        assert_eq!(click(&ctx, egui::pos2(100.0, 300.0)).chosen, None);
        assert!(!is_open(&ctx));

        let (ctx, drawn) = opened();
        click(&ctx, drawn.button.unwrap().center());
        assert!(!is_open(&ctx));
    }

    #[test]
    fn the_keyboard_reaches_and_picks_a_row() {
        let (ctx, _) = opened();
        // The button, then "Light", then "Dark".
        for _ in 0..3 {
            frame(&ctx, vec![key(egui::Key::Tab)]);
            frame(&ctx, Vec::new());
        }
        assert_eq!(frame(&ctx, vec![key(egui::Key::Enter)]).chosen, Some(1));
        assert!(!is_open(&ctx));
    }
}
