//! The "Usual suspects" panel: the saved paths with their last known sizes, largest first. The
//! order and the sizes are only for show; the saved list changes when an entry is added or removed.

use std::cmp::Reverse;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

use eframe::egui::{self, pos2, vec2, Align2, Rect, Stroke, TextStyle};
use scanner::Node;

use crate::browser::Browser;
use crate::details::{self, Problem};
use crate::format::format_size;
use crate::suspects::{same_name, Store};
use crate::{about, clipboard_path, menu, palette, table};
use crate::{App, Picking, SUSPECTS};

/// The narrowest panel that holds the heading and its three buttons in one row.
pub const MIN_WIDTH: f32 = 220.0;

const HELP: &str = "Folders and files you check first when space runs out. Add one with + or by \
    right-clicking a row in the tree. \"Scan all\" scans only these. Click one to find it in the \
    tree.";
const EMPTY: &str = "Press + to add a folder.";
const LISTED: &str = "Already in the list.";
const NOT_IN_TREE: &str = "Not in the current tree. Press Scan all to see it.";
const SCANNING: &str = "Wait until the scan ends.";

/// How long a hint and the check mark of the copy button stay, in seconds.
const HINT_TIME: f64 = 5.0;
const COPIED_TIME: f64 = 2.0;

const ENTRY_HEIGHT: f32 = 40.0;
const PADDING: f32 = 6.0;
const CROSS: f32 = 18.0;
/// From the contents of the panel, over its margin, to a tooltip beside it.
const TOOLTIP_GAP: f32 = 16.0;

/// What the latest scan that reached a listed path said about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Size(u64),
    Missing,
    /// It is there but could not be read.
    Unreadable,
}

impl App {
    /// Runs one operation on the stored list and keeps the list it returns.
    pub fn update_suspects(
        &mut self,
        action: &str,
        operation: impl FnOnce(&Store) -> io::Result<Vec<PathBuf>>,
    ) {
        let Some(store) = &self.store else {
            let text = "There is no config folder for the list.";
            self.suspects_error = Some(Problem::new(text.into(), "Action", action, text));
            return;
        };
        match operation(store) {
            Ok(list) => {
                self.suspects = list;
                self.suspects_error = None;
                self.copied = None;
                self.update_sizes();
            }
            Err(e) => {
                let file = store.file().display().to_string();
                let text = format!("Couldn't {action} the usual suspects list.");
                self.suspects_error = Some(Problem::new(text, "File", &file, &e.to_string()));
            }
        }
    }

    /// Adds paths, or says so if the list has them all.
    pub fn add_suspects(&mut self, ctx: &egui::Context, paths: &[PathBuf]) {
        let before = self.suspects.len();
        self.update_suspects("save", |store| store.add(paths));
        let unchanged = self.suspects_error.is_none() && self.suspects.len() == before;
        if unchanged && !paths.is_empty() {
            self.hint(ctx, LISTED);
        } else {
            self.hint = None;
        }
    }

    /// Takes over what the tree says about the listed paths. The others keep what is known.
    pub fn update_sizes(&mut self) {
        let Some(tree) = self.state.tree() else {
            return;
        };
        for path in &self.suspects {
            if let Some(found) = look_up(tree, path) {
                self.found.insert(path.clone(), found);
            }
        }
    }

    fn hint(&mut self, ctx: &egui::Context, text: &'static str) {
        self.hint = Some((text, ctx.input(|i| i.time) + HINT_TIME));
    }

    /// Opens the folders above `path` in the tree, selects it and scrolls to it.
    fn jump(&mut self, ctx: &egui::Context, path: &Path) {
        let Some(index) = self.state.tree().and_then(|tree| locate(tree, path)) else {
            let scanning = self.scan.is_some();
            self.hint(ctx, if scanning { SCANNING } else { NOT_IN_TREE });
            return;
        };
        self.hint = None;
        self.expanded
            .extend((0..index.len()).map(|length| index[..length].to_vec()));
        self.rebuild_rows();
        self.selection.click(&self.rows, index, false, false);
        self.reveal_selected = true;
        ctx.request_repaint();
    }

    pub fn suspects_panel(&mut self, ui: &mut egui::Ui) {
        self.heading(ui);
        let ready = self.scan.is_none() && !self.suspects.is_empty();
        let scan = |ui: &mut egui::Ui| ui.add_enabled_ui(ready, scan_all_button).inner;
        if ui.vertical_centered_justified(scan).inner.clicked() {
            self.browser = None;
            self.hint = None;
            self.start_suspects_scan(ui.ctx());
        }
        if let Some(error) = &self.suspects_error {
            details::notice(ui, error);
        }
        self.show_hint(ui);
        if self.suspects.is_empty() {
            let muted = palette::of(ui.visuals()).muted;
            ui.label(egui::RichText::new(EMPTY).color(muted));
        }
        self.entries(ui);
    }

    /// The title and its help, with the copy and add buttons at the right edge.
    fn heading(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add(egui::Label::new(egui::RichText::new(SUSPECTS).heading()).extend());
            help(ui);
            let layout = egui::Layout::right_to_left(egui::Align::Center);
            ui.with_layout(layout, |ui| {
                if add_button(ui).clicked() {
                    self.hint = None;
                    self.browser =
                        Some((Browser::new(ui.ctx(), self.browse_from()), Picking::Suspect));
                }
                let now = ui.input(|i| i.time);
                let left = self.copied.map_or(0.0, |until| until - now);
                if left > 0.0 {
                    repaint_after(ui, left);
                }
                ui.add_enabled_ui(!self.suspects.is_empty(), |ui| {
                    if about::copy_button(ui, left > 0.0, "Copy list").clicked() {
                        ui.ctx().copy_text(list_text(&self.suspects));
                        self.copied = Some(now + COPIED_TIME);
                        ui.ctx().request_repaint();
                    }
                });
            });
        });
    }

    /// At the bottom, so that the entries stay where they were clicked.
    fn show_hint(&mut self, ui: &mut egui::Ui) {
        let Some((text, until)) = self.hint else {
            return;
        };
        let left = until - ui.input(|i| i.time);
        if left <= 0.0 {
            self.hint = None;
            return;
        }
        repaint_after(ui, left);
        egui::Panel::bottom("suspects hint")
            .frame(egui::Frame::new())
            .show_separator_line(false)
            .show(ui, |ui| ui.label(egui::RichText::new(text).small()));
    }

    fn entries(&mut self, ui: &mut egui::Ui) {
        let mut jump = None;
        let mut removed = None;
        let edge = ui.max_rect().right();
        crate::style::scroll_area()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let found = |path: &Path| self.found.get(path).copied();
                for path in in_order(&self.suspects, found) {
                    let (row, cross) = entry(ui, path, found(path));
                    path_tooltip(&row, edge, path);
                    if row.clicked() {
                        jump = Some(path.clone());
                    }
                    if cross.clicked() {
                        removed = Some(path.clone());
                    }
                    row.context_menu(|ui| {
                        menu::begin(ui, 120.0);
                        if menu::item(ui, "Remove").clicked() {
                            removed = Some(path.clone());
                            ui.close();
                        }
                    });
                }
            });
        if let Some(path) = removed {
            self.hint = None;
            self.update_suspects("save", |store| store.remove(&path));
        } else if let Some(path) = jump {
            self.jump(ui.ctx(), &path);
        }
    }
}

fn repaint_after(ui: &egui::Ui, seconds: f64) {
    let wait = std::time::Duration::from_secs_f64(seconds);
    ui.ctx().request_repaint_after(wait);
}

/// The index of `path` in the tree. The top is the scanned path, or after a scan of the usual
/// suspects a title over the scanned paths.
fn locate(tree: &Node, path: &Path) -> Option<Vec<usize>> {
    tops(tree).find_map(|(mut index, top)| {
        let mut node = top;
        for name in below(Path::new(&top.name), path)? {
            let children = &node.children;
            let child = children
                .iter()
                .position(|child| child.name == name)
                .or_else(|| {
                    children
                        .iter()
                        .position(|child| same_name(&child.name, name))
                })?;
            index.push(child);
            node = &children[child];
        }
        Some(index)
    })
}

/// The nodes that are named by a full path, with their indexes.
fn tops(tree: &Node) -> Box<dyn Iterator<Item = (Vec<usize>, &Node)> + '_> {
    if Path::new(&tree.name).is_absolute() {
        Box::new(std::iter::once((Vec::new(), tree)))
    } else {
        let children = tree.children.iter().enumerate();
        Box::new(children.map(|(i, child)| (vec![i], child)))
    }
}

/// The names that lead from `top` down to `path`, if it is inside `top` or the same.
fn below<'a>(top: &Path, path: &'a Path) -> Option<Vec<&'a OsStr>> {
    let mut names = path.iter();
    for part in top {
        names.next().filter(|name| same_name(part, name))?;
    }
    Some(names.collect())
}

/// What the tree says about `path`; nothing if the scan did not reach it.
fn look_up(tree: &Node, path: &Path) -> Option<Found> {
    if let Some(index) = locate(tree, path) {
        let (node, _) = crate::resolve(tree, &index);
        return Some(match node.problem {
            Some(io::ErrorKind::NotFound) => Found::Missing,
            None if !node.denied => Found::Size(node.size),
            _ => Found::Unreadable,
        });
    }
    // A scan leaves out links and what it cannot read, so absence alone does not mean it is gone.
    let reached = tops(tree).any(|(_, top)| below(Path::new(&top.name), path).is_some());
    let gone = |e: io::Error| e.kind() == io::ErrorKind::NotFound;
    (reached && path.symlink_metadata().is_err_and(gone)).then_some(Found::Missing)
}

/// The paths by size, largest first, then those of unknown size, then the missing ones. Equal ones
/// keep the order of the list.
fn in_order(paths: &[PathBuf], found: impl Fn(&Path) -> Option<Found>) -> Vec<&PathBuf> {
    let mut sorted: Vec<&PathBuf> = paths.iter().collect();
    sorted.sort_by_key(|path| match found(path) {
        Some(Found::Size(size)) => (0, Reverse(size)),
        None | Some(Found::Unreadable) => (1, Reverse(0)),
        Some(Found::Missing) => (2, Reverse(0)),
    });
    sorted
}

fn size_text(found: Option<Found>) -> String {
    match found {
        Some(Found::Size(size)) => format_size(size),
        Some(Found::Missing) => table::NOT_FOUND.into(),
        None | Some(Found::Unreadable) => "–".into(),
    }
}

/// The paths as plain text, one per line.
fn list_text(paths: &[PathBuf]) -> String {
    let lines: Vec<String> = paths.iter().map(|path| clipboard_path(path)).collect();
    lines.join("\n")
}

/// The name of a listed path and the folder that holds it; a drive root is all name.
pub fn split_entry(path: &Path) -> (String, String) {
    match (path.file_name(), path.parent()) {
        (Some(name), Some(parent)) => (
            name.to_string_lossy().into_owned(),
            parent.display().to_string(),
        ),
        _ => (path.display().to_string(), String::new()),
    }
}

/// One listed path: name and size, with the folder that holds it below. Returns the responses of
/// the row and of its remove button, which shows while the row is hovered or has the focus.
fn entry(ui: &mut egui::Ui, path: &Path, found: Option<Found>) -> (egui::Response, egui::Response) {
    let colors = palette::of(ui.visuals());
    let (name, parent) = split_entry(path);
    let size = size_text(found);
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), ENTRY_HEIGHT));
    // Tied to the path, so that the focus follows it when the order changes.
    let id = ui.scope_id().with(path);
    let row = ui.interact(rect, id, egui::Sense::click());
    let info = format!("{name}, {size}");
    row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &info));
    let center = pos2(rect.right() - PADDING - CROSS / 2.0, rect.bottom() - 11.0);
    let at = Rect::from_center_size(center, vec2(CROSS, CROSS));
    let cross = ui.interact(at, id.with("remove"), egui::Sense::click());
    let info = "Remove from list";
    cross.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, info));

    let hovered = ui.rect_contains_pointer(rect);
    let focused = row.has_focus() || cross.has_focus();
    for response in [&row, &cross] {
        if response.gained_focus() {
            ui.scroll_to_rect(rect, None);
        }
    }
    if hovered || focused {
        ui.painter().rect_filled(rect, 4.0, colors.menu_hover);
    }
    let ring = Stroke::new(1.0_f32, colors.accent);
    if row.has_focus() {
        ui.painter()
            .rect_stroke(rect, 4.0, ring, egui::StrokeKind::Inside);
    }
    if hovered || focused {
        if cross.hovered() || cross.has_focus() {
            ui.painter().rect_filled(at, 4.0, colors.selected);
        }
        if cross.has_focus() {
            ui.painter()
                .rect_stroke(at, 4.0, ring, egui::StrokeKind::Inside);
        }
        // Painted, as the other icons are.
        let mark = Rect::from_center_size(center, vec2(8.0, 8.0));
        let stroke = Stroke::new(1.5_f32, colors.strong);
        ui.painter()
            .line_segment([mark.left_top(), mark.right_bottom()], stroke);
        ui.painter()
            .line_segment([mark.right_top(), mark.left_bottom()], stroke);
    }

    let known = matches!(found, Some(Found::Size(_)));
    let tint = if known { colors.strong } else { colors.muted };
    let font = TextStyle::Body.resolve(ui.style());
    let top = rect.min.y + 4.0;
    let inner = rect.shrink2(vec2(PADDING, 0.0));
    let corner = pos2(inner.right(), top);
    let size = ui
        .painter()
        .text(corner, Align2::RIGHT_TOP, size, font, tint);
    let width = size.left() - 8.0 - inner.left();
    let tint = if found == Some(Found::Missing) {
        colors.muted
    } else {
        colors.strong
    };
    let name = table::elided(ui, &name, width, tint, false);
    ui.painter().galley(pos2(inner.left(), top), name, tint);
    let room = if hovered || focused { CROSS + 4.0 } else { 0.0 };
    let parent = table::elided_path(ui, &parent, inner.width() - room, colors.muted);
    let at = pos2(inner.left(), rect.min.y + 22.0);
    ui.painter().galley(at, parent, colors.muted);

    (row, cross.on_hover_text(info))
}

/// The full path of an entry, beside the panel that ends at `edge`, so that no other entry is
/// covered.
fn path_tooltip(row: &egui::Response, edge: f32, path: &Path) {
    let anchor = row.rect.with_max_x(edge);
    let style = row.ctx.global_style();
    let frame = egui::Frame::popup(&style).total_margin().sum().x;
    let room = row.ctx.content_rect().right() - edge - TOOLTIP_GAP - frame;
    let mut tooltip = egui::Tooltip::for_enabled(row)
        .gap(TOOLTIP_GAP)
        .width(room.min(style.spacing.tooltip_width));
    tooltip.popup = tooltip
        .popup
        .anchor(anchor)
        .align(egui::RectAlign::RIGHT_START)
        .align_alternatives(&[]);
    tooltip.show(|ui| ui.label(path.display().to_string()));
}

/// The second most important button: outlined and tinted, where "Scan" is filled. While disabled
/// it looks as any other button does.
fn scan_all_button(ui: &mut egui::Ui) -> egui::Response {
    if !ui.is_enabled() {
        return ui.button("Scan all");
    }
    let colors = palette::of(ui.visuals());
    let widgets = &mut ui.visuals_mut().widgets;
    for (widget, fill, outline) in [
        (&mut widgets.inactive, colors.secondary, 1.0_f32),
        (&mut widgets.hovered, colors.secondary_hover, 1.0),
        (&mut widgets.active, colors.secondary_hover, 2.0),
    ] {
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(outline, colors.accent);
    }
    ui.button("Scan all")
}

/// A button like the copy button, with a plus sign.
fn add_button(ui: &mut egui::Ui) -> egui::Response {
    let button = egui::Button::new("").min_size(vec2(about::COPY_SIZE, about::COPY_SIZE));
    let response = ui.add(button);
    let stroke = Stroke::new(1.5_f32, ui.style().interact(&response).fg_stroke.color);
    let mark = Rect::from_center_size(response.rect.center(), vec2(11.0, 11.0));
    let painter = ui.painter();
    painter.hline(mark.x_range(), mark.center().y, stroke);
    painter.vline(mark.center().x, mark.y_range(), stroke);
    response.on_hover_text("Add a folder")
}

/// The "?" beside the heading: its text shows on hover, and stays after a click.
fn help(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("suspects help");
    let button = egui::Button::new("?")
        .small()
        .corner_radius(9.0)
        .min_size(vec2(18.0, 18.0));
    let response = ui.add(button);
    egui::Popup::from_toggle_button_response(&response)
        .id(id)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(200.0);
            ui.label(HELP);
        });
    if !egui::Popup::is_id_open(ui.ctx(), id) {
        response.on_hover_text(HELP);
    }
}

#[cfg(test)]
mod tests;
