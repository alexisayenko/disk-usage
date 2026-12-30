//! Column layout and painted parts of the size tree and the side list.

use std::path::MAIN_SEPARATOR_STR as SEPARATOR;

use eframe::egui::{self, pos2, vec2, Align2, Color32, Rect, TextStyle};

use crate::palette;

pub const ROW_HEIGHT: f32 = 26.0;
const GAP: f32 = 20.0;
/// Between the bar and the percent, and between a name and the path beside it.
const INNER_GAP: f32 = 10.0;

/// The size of a missing item.
pub const NOT_FOUND: &str = "not found";

/// The widths that the contents of the columns need.
pub struct Widths {
    size: f32,
    percent: f32,
    files: f32,
}

impl Widths {
    /// `files` is the largest file count of the tree, as text.
    pub fn measure(ui: &egui::Ui, files: &str) -> Self {
        let width = |text: &str, small| line(ui, text, Color32::PLACEHOLDER, small).size().x;
        Self {
            size: width("1023.9 MB", false).max(width(NOT_FOUND, false)),
            percent: width("100.0%", false),
            files: width("Files", true).max(width(files, false)),
        }
    }
}

/// The horizontal spans of the columns in one row. The name takes what the others leave.
pub struct Columns {
    pub name: Rect,
    pub size: Rect,
    pub share: Rect,
    pub files: Rect,
}

impl Columns {
    pub fn new(row: Rect, widths: &Widths) -> Self {
        let span = |right: f32, width: f32| {
            Rect::from_min_max(pos2(right - width, row.top()), pos2(right, row.bottom()))
        };
        let bar = (row.width() * 0.16).clamp(72.0, 120.0);
        let files = span(row.right() - 8.0, widths.files);
        let share = span(files.left() - GAP, bar + INNER_GAP + widths.percent);
        let size = span(share.left() - GAP, widths.size);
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
pub fn header(ui: &mut egui::Ui, widths: &Widths) {
    let width = ui.available_width() - ui.spacing().scroll.allocated_width();
    let (row, _) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), egui::Sense::hover());
    let columns = Columns::new(row, widths);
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
pub fn share(ui: &egui::Ui, at: Rect, widths: &Widths, fraction: f32, color: Color32) {
    let track = Rect::from_min_max(
        pos2(at.left(), at.center().y - 4.0),
        pos2(at.right() - widths.percent - INNER_GAP, at.center().y + 4.0),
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
            // A filled shape weighs more than a text of the same colour.
            let colors = palette::of(visuals);
            colors.muted.lerp_to_gamma(colors.background, 0.4)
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

fn line(ui: &egui::Ui, value: &str, color: Color32, small: bool) -> Galley {
    elided(ui, value, f32::INFINITY, color, small)
}

/// A path in small text, cut in the middle at `width`.
pub fn elided_path(ui: &egui::Ui, path: &str, width: f32, color: Color32) -> Galley {
    path_and_note(ui, path, "", width, color, true)
}

/// A path cut in the middle, so that it and the whole `note` after it fit `width`.
pub fn path_and_note(
    ui: &egui::Ui,
    path: &str,
    note: &str,
    width: f32,
    color: Color32,
    small: bool,
) -> Galley {
    let shown = |path: &str| line(ui, &format!("{path}{note}"), color, small);
    shown(&shorten(path, |path| shown(path).size().x <= width))
}

/// Leaves out folders in the middle until `fits`, so that the drive and the last folders stay;
/// then the drive, then the start of the last folder.
fn shorten(path: &str, fits: impl Fn(&str) -> bool) -> String {
    if fits(path) {
        return path.to_owned();
    }
    // A separator at the end is not a folder.
    let path = path.trim_end_matches(SEPARATOR);
    let parts: Vec<&str> = path.split(SEPARATOR).collect();
    let top = if path.starts_with(r"\\") { 4 } else { 1 };
    for skip in [top, 0] {
        for kept in (1..parts.len().saturating_sub(skip)).rev() {
            let mut shown = parts[..skip].to_vec();
            shown.push("…");
            shown.extend(&parts[parts.len() - kept..]);
            let shown = shown.join(SEPARATOR);
            if fits(&shown) {
                return shown;
            }
        }
    }
    let last = parts.last().copied().unwrap_or_default();
    last.char_indices()
        .map(|(start, _)| format!("…{}", &last[start..]))
        .find(|shown| fits(shown))
        .unwrap_or_else(|| "…".into())
}

/// The name of a listed path, then the folder that holds it, both cut to fit `at`. Returns the
/// part that they take.
pub fn name_and_parent(ui: &egui::Ui, at: Rect, name: &str, parent: &str, color: Color32) -> Rect {
    let muted = palette::of(ui.visuals()).muted;
    let left_center =
        |left: f32, galley: &Galley| pos2(left, at.center().y - galley.size().y / 2.0);
    let gap = if parent.is_empty() { 0.0 } else { INNER_GAP };
    let wanted = line(ui, parent, muted, true).size().x;
    let room = wanted.min(at.width() * 0.4);

    let name = elided(ui, name, at.width() - gap - room, color, false);
    let left = at.left() + name.size().x + gap;
    let right = left + room.max(at.right() - left).min(wanted);
    let parent = elided_path(ui, parent, right - left, muted);
    let right = left + parent.size().x;
    ui.painter()
        .galley(left_center(at.left(), &name), name.clone(), color);
    ui.painter()
        .galley(left_center(left, &parent), parent, muted);
    Rect::from_min_max(at.left_top(), pos2(right, at.bottom()))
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
        let widths = Widths {
            size: 70.0,
            percent: 50.0,
            files: 40.0,
        };
        let narrow = Columns::new(row(480.0), &widths);
        let wide = Columns::new(row(1400.0), &widths);
        for c in [&narrow, &wide] {
            assert_eq!(c.size.width(), widths.size);
            assert_eq!(c.files.width(), widths.files);
            assert!(c.name.right() < c.size.left());
            assert!(c.size.right() < c.share.left());
            assert!(c.share.right() < c.files.left());
        }
        assert!(narrow.name.width() > 100.0);
        assert!(wide.share.width() > narrow.share.width());
        // The spare width goes to the name.
        assert!(wide.name.width() - narrow.name.width() > 850.0);
    }

    #[test]
    fn long_paths_lose_their_middle_first() {
        let path = |parts: &[&str]| parts.join(SEPARATOR);
        let full = path(&["C:", "Users", "someone", "Local", "Temp", "demo"]);
        let within = |count: usize| shorten(&full, |text| text.chars().count() <= count);
        assert_eq!(within(99), full);
        assert_eq!(within(20), path(&["C:", "…", "Local", "Temp", "demo"]));
        assert_eq!(within(10), path(&["C:", "…", "demo"]));
        assert_eq!(within(6), path(&["…", "demo"]));
        assert_eq!(within(4), "…emo");
        assert_eq!(within(0), "…");
        assert_eq!(shorten("", |_| false), "…");
        let ended = format!("{full}{SEPARATOR}");
        let shown = shorten(&ended, |text| text.chars().count() <= 10);
        assert_eq!(shown, path(&["C:", "…", "demo"]));
    }

    #[cfg(windows)]
    #[test]
    fn a_share_keeps_its_server() {
        let shown = shorten(r"\\nas\media\a\long\way", |text| text.len() <= 20);
        assert_eq!(shown, r"\\nas\media\…\way");
    }
}
