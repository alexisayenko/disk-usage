use super::*;
use std::collections::HashSet;
use std::fs;

use egui::{Event, Key, Modifiers, PointerButton, Pos2};

use crate::tests::scanned;
use crate::State;

fn node(name: impl AsRef<OsStr>, size: u64, children: Vec<Node>) -> Node {
    Node {
        name: name.as_ref().to_owned(),
        size,
        files: 1,
        is_dir: true,
        denied: false,
        problem: None,
        children,
    }
}

/// The panel in a window of its own height, with a list in a temporary config folder.
struct Panel {
    app: App,
    ctx: egui::Context,
    time: f64,
    copied: Vec<String>,
    texts: Vec<(String, Rect)>,
    tmp: tempfile::TempDir,
}

impl Panel {
    /// `names` are listed as paths inside the temporary folder, and do not exist.
    fn new(names: &[&str]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::in_config(tmp.path());
        let paths: Vec<_> = names.iter().map(|name| tmp.path().join(name)).collect();
        store.add(&paths).unwrap();
        let ctx = egui::Context::default();
        crate::style::apply(&ctx);
        palette::apply(&ctx);
        let mut panel = Self {
            app: App::new(Some(store)),
            ctx,
            time: 0.0,
            copied: Vec::new(),
            texts: Vec::new(),
            tmp,
        };
        panel.frame(Vec::new());
        panel
    }

    fn path(&self, name: &str) -> PathBuf {
        self.tmp.path().join(name)
    }

    fn saved(&self) -> String {
        fs::read_to_string(self.app.store.as_ref().unwrap().file()).unwrap()
    }

    /// Returns the width the panel took.
    fn frame(&mut self, events: Vec<Event>) -> f32 {
        self.time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(880.0, 420.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut width = 0.0;
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(input, |ui| {
            width = egui::Panel::left("suspects")
                .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 8)))
                .default_size(MIN_WIDTH)
                .size_range(MIN_WIDTH..=360.0)
                .show(ui, |ui| app.suspects_panel(ui))
                .response
                .rect
                .width();
        });
        output.textures_delta.clear();
        for command in output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                self.copied.push(text);
            }
        }
        self.texts = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if !text.galley.text().is_empty() => {
                    let rect = text.galley.rect.translate(text.pos.to_vec2());
                    Some((text.galley.text().to_owned(), rect))
                }
                _ => None,
            })
            .collect();
        width
    }

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(shown, _)| shown == text)
    }

    fn at(&self, text: &str) -> Rect {
        let found = self.texts.iter().find(|(shown, _)| shown == text);
        found.unwrap_or_else(|| panic!("no {text:?}")).1
    }

    fn click(&mut self, pos: Pos2) {
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(Vec::new());
    }

    fn press(&mut self, key: Key) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(Vec::new());
    }
}

/// The centres of the copy and add buttons in a panel of the smallest width.
fn buttons() -> (Pos2, Pos2) {
    let right = MIN_WIDTH - 12.0;
    (pos2(right - 46.0, 22.0), pos2(right - 14.0, 22.0))
}

#[test]
fn largest_first_then_unknown_then_missing_in_list_order() {
    let paths: Vec<PathBuf> = ["gone", "none", "small", "locked", "big", "same", "gone2"]
        .iter()
        .map(PathBuf::from)
        .collect();
    let found = |path: &Path| match path.to_str().unwrap() {
        "gone" | "gone2" => Some(Found::Missing),
        "small" | "same" => Some(Found::Size(0)),
        "big" => Some(Found::Size(9)),
        "locked" => Some(Found::Unreadable),
        _ => None,
    };
    let names: Vec<_> = in_order(&paths, found)
        .into_iter()
        .map(|path| path.to_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["big", "small", "same", "none", "locked", "gone", "gone2"]
    );
    assert_eq!(size_text(None), "–");
    assert_eq!(size_text(Some(Found::Unreadable)), "–");
    assert_eq!(size_text(Some(Found::Missing)), "not found");
    assert_eq!(size_text(Some(Found::Size(0))), "0 B");
}

#[test]
fn sizes_come_from_any_scan_that_holds_the_path() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("skipped")).unwrap();
    let mut locked = node("locked", 0, vec![]);
    locked.denied = true;
    let folder = node(
        root,
        7,
        vec![node("a", 7, vec![node("b", 5, vec![])]), locked],
    );
    let inside = root.join("a").join("b");
    assert_eq!(locate(&folder, root), Some(vec![]));
    assert_eq!(locate(&folder, &inside), Some(vec![0, 0]));
    assert_eq!(look_up(&folder, &inside), Some(Found::Size(5)));
    assert_eq!(
        look_up(&folder, &root.join("locked")),
        Some(Found::Unreadable)
    );
    // Not in the tree: gone only if it is not on the disk either.
    assert_eq!(look_up(&folder, &root.join("gone")), Some(Found::Missing));
    assert_eq!(look_up(&folder, &root.join("skipped")), None);
    assert_eq!(look_up(&folder, root.parent().unwrap()), None);

    let mut gone = node(root.join("gone"), 0, vec![]);
    gone.problem = Some(io::ErrorKind::NotFound);
    let a = node(root.join("a"), 7, vec![node("b", 5, vec![])]);
    let list = node(SUSPECTS, 7, vec![a, gone]);
    assert_eq!(locate(&list, &inside), Some(vec![0, 0]));
    assert_eq!(look_up(&list, &root.join("gone")), Some(Found::Missing));
    assert_eq!(look_up(&list, &root.join("elsewhere")), None);
}

#[cfg(windows)]
#[test]
fn a_drive_root_and_other_case_are_found() {
    let tree = node(r"C:\", 3, vec![node("Data", 3, vec![])]);
    assert_eq!(locate(&tree, Path::new(r"C:\")), Some(vec![]));
    assert_eq!(locate(&tree, Path::new(r"c:\data")), Some(vec![0]));
    assert_eq!(locate(&tree, Path::new(r"D:\Data")), None);
}

#[test]
fn the_order_on_screen_leaves_the_file_alone_and_sizes_outlive_the_tree() {
    let mut panel = Panel::new(&["small", "big"]);
    let saved = panel.saved();
    assert!(panel.at("small").top() < panel.at("big").top());

    let children = vec![node("big", 2048, vec![]), node("small", 1, vec![])];
    panel.app.state = State::Done(scanned(node(panel.tmp.path(), 2049, children)));
    panel.app.update_sizes();
    panel.frame(Vec::new());
    assert!(panel.at("big").top() < panel.at("small").top());
    assert_eq!(panel.at("2.0 KB").right(), panel.at("1 B").right());

    panel.app.state = State::Idle;
    panel.app.update_sizes();
    panel.frame(Vec::new());
    assert!(panel.shows("2.0 KB"));
    assert_eq!(panel.saved(), saved);
}

#[test]
fn a_click_jumps_to_the_row_or_gives_a_hint() {
    let mut panel = Panel::new(&["b"]);
    let at = panel.at("b").center();
    panel.click(at);
    assert!(panel.shows(NOT_IN_TREE));
    // The entries stay in place, and the hint goes away by itself.
    assert_eq!(panel.at("b").center(), at);
    panel.time += HINT_TIME;
    panel.frame(Vec::new());
    assert!(!panel.shows(NOT_IN_TREE));

    let mut tree = node(panel.tmp.path(), 1, vec![node("b", 1, vec![])]);
    let holder = tree.name.clone();
    tree.name = panel.tmp.path().parent().unwrap().into();
    let inner = node(Path::new(&holder).file_name().unwrap(), 1, tree.children);
    tree.children = vec![node("other", 5, vec![]), inner];
    panel.app.state = State::Done(scanned(tree));
    panel.app.expanded = HashSet::from([Vec::new()]);
    panel.app.rebuild_rows();
    assert_eq!(panel.app.rows.len(), 3);

    panel.click(at);
    assert!(panel.app.expanded.contains(&vec![1]));
    assert_eq!(panel.app.rows.len(), 4);
    assert_eq!(panel.app.selection.cursor, Some(vec![1, 0]));
    assert!(panel.app.selection.picked.contains(&vec![1, 0]));
    assert!(panel.app.reveal_selected);
    assert!(panel.app.hint.is_none());
}

#[test]
fn a_duplicate_changes_nothing_and_says_so() {
    let mut panel = Panel::new(&["a"]);
    let saved = panel.saved();
    let ctx = panel.ctx.clone();
    let (a, b) = (panel.path("a"), panel.path("b"));
    panel.app.add_suspects(&ctx, std::slice::from_ref(&a));
    panel.frame(Vec::new());
    assert!(panel.shows(LISTED));
    assert_eq!(panel.saved(), saved);

    panel.app.add_suspects(&ctx, &[a.clone(), b.clone()]);
    panel.frame(Vec::new());
    assert!(!panel.shows(LISTED));
    assert_eq!(panel.app.suspects, [a, b]);
}

#[test]
fn the_cross_removes_only_from_the_list() {
    let mut panel = Panel::new(&["a", "b"]);
    let item = panel.path("a");
    fs::create_dir(&item).unwrap();
    let row = panel.at("a");
    let cross = pos2(MIN_WIDTH - 12.0 - PADDING - 9.0, row.top() + 26.0);
    panel.click(cross);
    assert_eq!(panel.app.suspects, [panel.path("b")]);
    assert_eq!(panel.saved(), format!("{}\n", panel.path("b").display()));
    assert!(item.is_dir());
}

#[test]
fn the_keyboard_reaches_a_row_and_its_cross() {
    let mut panel = Panel::new(&["a"]);
    // Help, add, copy, "Scan all", the row.
    for _ in 0..5 {
        panel.press(Key::Tab);
    }
    panel.press(Key::Enter);
    assert!(panel.shows(NOT_IN_TREE));
    panel.press(Key::Tab);
    panel.press(Key::Enter);
    assert!(panel.app.suspects.is_empty());
}

#[test]
fn the_buttons_copy_and_open_the_picker() {
    let mut panel = Panel::new(&[]);
    let (copy, add) = buttons();
    assert!(panel.shows(EMPTY));
    panel.click(copy);
    assert!(panel.copied.is_empty());

    let mut panel = Panel::new(&["a b", "c"]);
    panel.click(copy);
    assert_eq!(panel.copied, [list_text(&panel.app.suspects)]);
    assert!(panel.app.copied.is_some());
    panel.click(add);
    assert!(matches!(panel.app.browser, Some((_, Picking::Suspect))));
}

#[test]
fn the_smallest_panel_holds_the_heading_and_cuts_long_texts() {
    let mut panel = Panel::new(&[&"long name ".repeat(9)]);
    panel.frame(Vec::new());
    assert_eq!(panel.frame(Vec::new()), MIN_WIDTH);
    let edge = MIN_WIDTH - 12.0;
    for (text, rect) in &panel.texts {
        assert!(rect.right() <= edge, "{text}: {rect:?}");
    }
    assert!(panel.at("?").right() < buttons().0.x - 14.0);
}

#[test]
fn the_copied_list_has_one_plain_path_per_line() {
    let root = std::env::temp_dir();
    let paths = [root.join("a b"), root.join("c")];
    let lines = [clipboard_path(&paths[0]), clipboard_path(&paths[1])];
    assert_eq!(list_text(&paths), lines.join("\n"));
    assert!(!list_text(&paths).contains('"'));
    assert_eq!(list_text(&[]), "");
}

#[test]
fn a_listed_path_splits_into_name_and_parent() {
    let folder = std::env::temp_dir().join("holder");
    let (name, parent) = split_entry(&folder.join("item"));
    assert_eq!(name, "item");
    assert_eq!(parent, folder.display().to_string());

    let root = if cfg!(windows) { r"C:\" } else { "/" };
    assert_eq!(split_entry(Path::new(root)), (root.into(), String::new()));
}
