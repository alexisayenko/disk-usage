//! Column layout and painted parts of the size tree and the side list.

use eframe::egui::{self, pos2, vec2, Align2, Color32, Rect, TextStyle};

use crate::palette;

pub const ROW_HEIGHT: f32 = 26.0;
const GAP: f32 = 20.0;
const SIZE_WIDTH: f32 = 84.0;
const FILES_WIDTH: f32 = 84.0;
const PERCENT_WIDTH: f32 = 54.0;

/// The horizontal spans of the columns in one row. The name takes what the others leave.
pub struct Columns {
    pub name: Rect,
    pub size: Rect,
    pub share: Rect,
    pub files: Rect,
}

impl Columns {
    pub fn new(row: Rect) -> Self {
        let span = |right: f32, width: f32| {
            Rect::from_min_max(pos2(right - width, row.top()), pos2(right, row.bottom()))
        };
        let share_width = (row.width() * 0.24).clamp(150.0, 300.0);
        let files = span(row.right() - 8.0, FILES_WIDTH);
        let share = span(files.left() - GAP, share_width);
        let size = span(share.left() - GAP, SIZE_WIDTH);
        let name = Rect::from_min_max(
            pos2(row.left() + 6.0, row.top()),
            pos2((size.left() - GAP).max(row.left() + 6.0), row.bottom()),
        );
        Self {
            name,
            size,
            share,
            files,
        }
    }
}

pub fn text(ui: &egui::Ui, at: Rect, align: Align2, value: &str, color: Color32, small: bool) {
    let style = if small {
        TextStyle::Small
    } else {
        TextStyle::Body
    };
    let anchor = align.pos_in_rect(&at);
    let font = style.resolve(ui.style());
    ui.painter().text(anchor, align, value, font, color);
}

/// The column titles, kept above the scrolling rows.
pub fn header(ui: &mut egui::Ui) {
    let width = ui.available_width() - ui.spacing().scroll.allocated_width();
    let (row, _) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), egui::Sense::hover());
    let columns = Columns::new(row);
    let color = palette::of(ui.visuals()).muted;
    for (at, align, title) in [
        (columns.name, Align2::LEFT_CENTER, "Name"),
        (columns.size, Align2::RIGHT_CENTER, "Size"),
        (columns.share, Align2::LEFT_CENTER, "% of parent"),
        (columns.files, Align2::RIGHT_CENTER, "Files"),
    ] {
        text(ui, at, align, title, color, true);
    }
    let line = ui.visuals().widgets.noninteractive.bg_stroke;
    ui.painter()
        .hline(ui.max_rect().x_range(), row.bottom(), line);
}

/// A bar as long as `fraction` of its track, with no minimum length.
pub fn bar(ui: &egui::Ui, track: Rect, fraction: f32) {
    let colors = palette::of(ui.visuals());
    ui.painter().rect_filled(track, 3.0, colors.track);
    let width = track.width() * fraction.clamp(0.0, 1.0);
    if width > 0.0 {
        let fill = Rect::from_min_size(track.min, vec2(width, track.height()));
        ui.painter().rect_filled(fill, 3.0, colors.accent);
    }
}

/// The share column: the bar, then the percent.
pub fn share(ui: &egui::Ui, at: Rect, fraction: f32, color: Color32) {
    let track = Rect::from_min_max(
        pos2(at.left(), at.center().y - 4.0),
        pos2(at.right() - PERCENT_WIDTH, at.center().y + 4.0),
    );
    bar(ui, track, fraction);
    let label = percent(fraction);
    text(ui, at, Align2::RIGHT_CENTER, &label, color, false);
}

pub fn percent(fraction: f32) -> String {
    let percent = fraction * 100.0;
    if percent > 0.0 && percent < 0.1 {
        "<0.1%".into()
    } else {
        format!("{percent:.1}%")
    }
}

/// A folder or file pictogram centred on `at`.
pub fn icon(ui: &egui::Ui, at: Rect, folder: bool, muted: bool) {
    let visuals = ui.visuals();
    let center = at.center();
    let painter = ui.painter();
    if folder {
        let color = if muted {
            palette::of(visuals).muted
        } else {
            palette::of(visuals).accent
        };
        let tab = Rect::from_min_size(center + vec2(-7.0, -6.0), vec2(6.0, 4.0));
        let body = Rect::from_min_size(center + vec2(-7.0, -4.0), vec2(14.0, 10.0));
        painter.rect_filled(tab, 1.0, color);
        painter.rect_filled(body, 2.0, color);
    } else {
        let page = Rect::from_center_size(center, vec2(10.0, 13.0));
        let stroke = egui::Stroke::new(1.0_f32, palette::of(visuals).muted);
        painter.rect_stroke(page, 1.0, stroke, egui::StrokeKind::Inside);
    }
}

/// One line of text cut with an ellipsis at `width`.
pub fn elided(ui: &egui::Ui, value: &str, width: f32, color: Color32, small: bool) -> Galley {
    let style = if small {
        TextStyle::Small
    } else {
        TextStyle::Body
    };
    let font = style.resolve(ui.style());
    let mut job = egui::text::LayoutJob::simple_singleline(value.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

type Galley = std::sync::Arc<egui::Galley>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_shares_are_not_shown_as_zero() {
        assert_eq!(percent(0.0), "0.0%");
        assert_eq!(percent(0.000_01), "<0.1%");
        assert_eq!(percent(0.001_5), "0.2%");
        assert_eq!(percent(1.0), "100.0%");
    }

    #[test]
    fn columns_stay_in_order_and_adapt() {
        let row = |width| Rect::from_min_size(pos2(0.0, 0.0), vec2(width, ROW_HEIGHT));
        let narrow = Columns::new(row(540.0));
        let wide = Columns::new(row(1400.0));
        for c in [&narrow, &wide] {
            assert!(c.name.right() < c.size.left());
            assert!(c.size.right() < c.share.left());
            assert!(c.share.right() < c.files.left());
        }
        assert!(narrow.name.width() > 100.0);
        assert!(wide.share.width() > narrow.share.width());
    }
}
