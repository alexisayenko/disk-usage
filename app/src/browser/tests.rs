use super::*;
use crate::tests::Screen;

use egui::{pos2, PointerButton};
use std::time::Instant;

/// The picker alone on a screen, and what it answered last.
struct Picker {
    browser: Browser,
    screen: Screen,
    outcome: Outcome,
}

impl Picker {
    fn new(dir: PathBuf) -> Self {
        let screen = Screen::new();
        let mut picker = Self {
            browser: Browser::new(&screen.ctx, dir),
            screen,
            outcome: Outcome::Open,
        };
        picker.settle();
        picker
    }

    /// Draws frames until the folder has been read.
    fn settle(&mut self) {
        let start = Instant::now();
        while self.browser.is_reading() {
            assert!(start.elapsed() < Duration::from_secs(30), "no answer");
            std::thread::sleep(Duration::from_millis(1));
            self.frames();
        }
        self.frames();
    }

    /// Makes the reading of the current folder last until the returned sender answers.
    fn hold(&mut self) -> mpsc::Sender<Result<Vec<PathBuf>, String>> {
        let (sender, result) = mpsc::channel();
        let since = self.screen.ctx.input(|i| i.time);
        self.browser.folders.clear();
        self.browser.reading = Some(Reading { result, since });
        sender
    }

    fn frames(&mut self) {
        let browser = &mut self.browser;
        for _ in 0..3 {
            self.screen.frame(Vec::new(), &mut |ui| {
                browser.show(ui.ctx());
                details::show(ui.ctx());
            });
        }
    }

    fn click_at(&mut self, pos: egui::Pos2) {
        let (browser, outcome) = (&mut self.browser, &mut self.outcome);
        *outcome = Outcome::Open;
        self.screen.click(pos, PointerButton::Primary, &mut |ui| {
            match browser.show(ui.ctx()) {
                Outcome::Open => {}
                other => *outcome = other,
            }
            details::show(ui.ctx());
        });
    }

    fn escape(&mut self) {
        let event = egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        let (browser, outcome) = (&mut self.browser, &mut self.outcome);
        self.screen.frame(vec![event], &mut |ui| {
            *outcome = browser.show(ui.ctx());
            details::show(ui.ctx());
        });
    }

    fn area(&self) -> egui::Rect {
        let id = egui::Id::unique("Choose folder");
        let area = self.screen.ctx.memory(|memory| memory.area_rect(id));
        area.unwrap()
    }

    fn click(&mut self, text: &str) {
        self.click_at(self.screen.at(text).center());
        self.settle();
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
fn a_slow_folder_can_be_left_and_its_late_answer_is_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    let slow = tmp.path().join("slow");
    fs::create_dir(&slow).unwrap();
    let mut picker = Picker::new(slow.clone());
    let late = picker.hold();
    picker.frames();
    assert!(picker.screen.shows(READING) && !picker.screen.shows(EMPTY));
    assert!(picker.screen.shows(&slow.display().to_string()));

    picker.click("Up");
    assert_eq!(picker.browser.dir, tmp.path());
    assert!(picker.screen.shows("slow") && !picker.screen.shows(READING));
    assert!(late.send(Ok(vec![slow.join("late")])).is_err());
    picker.frames();
    assert!(picker.screen.shows("slow") && !picker.screen.shows("late"));

    // An answer in time is shown.
    let answer = picker.hold();
    answer.send(Ok(vec![slow.join("in time")])).unwrap();
    picker.settle();
    assert!(picker.screen.shows("in time"));
}

#[test]
fn a_folder_being_read_can_be_closed_and_a_fast_one_does_not_say_so() {
    let tmp = tempfile::tempdir().unwrap();
    let mut picker = Picker::new(tmp.path().to_path_buf());
    let _never = picker.hold();
    let browser = &mut picker.browser;
    picker.screen.frame(Vec::new(), &mut |ui| {
        browser.show(ui.ctx());
    });
    assert!(!picker.screen.shows(READING) && !picker.screen.shows(EMPTY));

    picker.click_at(picker.screen.at("Close").center());
    assert!(matches!(picker.outcome, Outcome::Closed));
    picker.outcome = Outcome::Open;
    picker.escape();
    assert!(matches!(picker.outcome, Outcome::Closed));
    assert!(picker.browser.is_reading());
}

#[test]
fn a_root_has_no_way_up() {
    let root = std::env::temp_dir().ancestors().last().unwrap().to_owned();
    let mut picker = Picker::new(root.clone());
    picker.click("Up");
    assert_eq!(picker.browser.dir, root);
}

#[test]
fn close_esc_and_a_click_outside_leave_without_a_choice() {
    let tmp = tempfile::tempdir().unwrap();
    let mut picker = Picker::new(tmp.path().to_path_buf());
    picker.click("Choose folder");
    assert!(matches!(picker.outcome, Outcome::Open));
    picker.click("Close");
    assert!(matches!(picker.outcome, Outcome::Closed));
    picker.click_at(pos2(5.0, 5.0));
    assert!(matches!(picker.outcome, Outcome::Closed));
    picker.outcome = Outcome::Open;
    picker.escape();
    assert!(matches!(picker.outcome, Outcome::Closed));
}

#[test]
fn esc_closes_the_details_before_the_picker() {
    let tmp = tempfile::tempdir().unwrap();
    let mut picker = Picker::new(tmp.path().join("missing"));
    picker.click("Details");
    assert!(details::is_open(&picker.screen.ctx));
    picker.escape();
    assert!(!details::is_open(&picker.screen.ctx));
    assert!(matches!(picker.outcome, Outcome::Open));
}

#[test]
fn an_empty_folder_says_so_but_an_unreadable_one_does_not() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("file"), "x").unwrap();
    let picker = Picker::new(tmp.path().to_path_buf());
    assert!(picker.screen.shows(EMPTY));
    let picker = Picker::new(tmp.path().join("missing"));
    assert!(!picker.screen.shows(EMPTY));
    fs::create_dir(tmp.path().join("inner")).unwrap();
    let picker = Picker::new(tmp.path().to_path_buf());
    assert!(!picker.screen.shows(EMPTY));
}

#[test]
fn it_keeps_its_size_and_fits_the_smallest_window() {
    let tmp = tempfile::tempdir().unwrap();
    let many = tmp.path().join("many");
    for i in 0..40 {
        fs::create_dir_all(many.join(format!("folder {i:02}"))).unwrap();
    }
    let mut picker = Picker::new(tmp.path().to_path_buf());
    let size = picker.area().size();
    picker.click("many");
    assert_eq!(picker.area().size(), size);
    picker.click("folder 00");
    assert!(picker.screen.shows(EMPTY));
    assert_eq!(picker.area().size(), size);

    picker.screen.size = egui::vec2(880.0, 420.0);
    picker.frames();
    picker.click("Up");
    picker.click("folder 01");
    let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), picker.screen.size);
    assert!(screen.contains_rect(picker.area()), "{:?}", picker.area());
    assert!(screen.contains_rect(picker.screen.at("Choose this folder")));
}
