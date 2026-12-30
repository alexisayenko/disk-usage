use super::*;
use crate::tests::Screen;

use egui::{pos2, PointerButton};

/// The picker alone on a screen, and what it answered last.
struct Picker {
    browser: Browser,
    screen: Screen,
    outcome: Outcome,
}

impl Picker {
    fn new(dir: PathBuf) -> Self {
        let mut picker = Self {
            browser: Browser::new(dir),
            screen: Screen::new(),
            outcome: Outcome::Open,
        };
        for _ in 0..3 {
            let browser = &mut picker.browser;
            picker.screen.frame(Vec::new(), &mut |ui| {
                browser.show(ui.ctx(), egui::Pos2::ZERO);
            });
        }
        picker
    }

    fn click_at(&mut self, pos: egui::Pos2) {
        let (browser, outcome) = (&mut self.browser, &mut self.outcome);
        *outcome = Outcome::Open;
        self.screen
            .click(pos, PointerButton::Primary, &mut |ui| match browser
                .show(ui.ctx(), egui::Pos2::ZERO)
            {
                Outcome::Open => {}
                other => *outcome = other,
            });
    }

    fn click(&mut self, text: &str) {
        self.click_at(self.screen.at(text).center());
    }
}

#[test]
fn lists_only_folders_in_order_and_walks_them() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().to_path_buf();
    fs::create_dir(top.join("b")).unwrap();
    fs::create_dir(top.join("a")).unwrap();
    fs::create_dir(top.join("a").join("deep")).unwrap();
    fs::write(top.join("file"), "x").unwrap();

    let mut picker = Picker::new(top.clone());
    assert!(picker.screen.shows(&top.display().to_string()));
    assert!(picker.screen.at("a").top() < picker.screen.at("b").top());
    assert!(!picker.screen.shows("file"));

    picker.click("a");
    assert!(picker.screen.shows("deep") && !picker.screen.shows("b"));
    assert!(matches!(picker.outcome, Outcome::Open));
    picker.click("Choose this folder");
    assert!(matches!(&picker.outcome, Outcome::Picked(dir) if *dir == top.join("a")));

    picker.click("Up");
    assert!(picker.screen.shows("b") && !picker.screen.shows("deep"));
    assert_eq!(picker.browser.dir, top);
}

#[test]
fn a_folder_that_cannot_be_read_says_why_and_can_be_left() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("there")).unwrap();
    let missing = tmp.path().join("missing");
    let mut picker = Picker::new(missing.clone());
    let error = picker.browser.error.clone().unwrap();
    assert!(picker.screen.shows(&error.text));
    assert!(picker.screen.shows("Details"));
    let folder = format!("Folder: {}", missing.display());
    assert!(error.report.contains(&folder), "{}", error.report);

    picker.click("Up");
    assert!(picker.screen.shows("there"));
    assert!(!picker.screen.shows("Details"));
}

#[test]
fn a_root_has_no_way_up() {
    let root = std::env::temp_dir().ancestors().last().unwrap().to_owned();
    let mut picker = Picker::new(root.clone());
    picker.click("Up");
    assert_eq!(picker.browser.dir, root);
}

#[test]
fn the_cross_closes_without_a_choice() {
    let tmp = tempfile::tempdir().unwrap();
    let mut picker = Picker::new(tmp.path().to_path_buf());
    let id = egui::Id::unique("Choose folder");
    let window = picker.screen.ctx.memory(|memory| memory.area_rect(id));
    let title = picker.screen.at("Choose folder").center().y;
    picker.click_at(pos2(window.unwrap().right() - 16.0, title));
    assert!(matches!(picker.outcome, Outcome::Closed));
}
