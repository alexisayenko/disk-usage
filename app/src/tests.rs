use super::*;
use std::fs;

use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use summary::{disk_line, unseen_line};

#[test]
fn a_scan_is_summed_up_in_a_headline_and_counts() {
    const GB: u64 = 1 << 30;
    let mut tree = node("root", vec![]);
    (tree.size, tree.files) = (144 * GB, 1_617_643);
    let mut scanned = Scanned {
        tree,
        kind: Kind::Target {
            disk: Some((200 * GB, 50 * GB)),
            whole: false,
        },
        seconds: 12.7,
        denied: 653,
        links: 120_546,
        errors: 0,
    };
    let headline = |scanned: &Scanned| {
        let (before, free) = scanned.headline();
        before + &free
    };
    assert_eq!(
        headline(&scanned),
        "Disk Usage: 150 GB (75%) out of 200 GB total. 50 GB free (25%)"
    );
    assert_eq!(
        scanned.counts(),
        "Scanned: 144.0 GB in 1,617,643 files, 12.7 s · \
         653 items couldn't be opened · 120,546 links skipped"
    );

    (scanned.denied, scanned.links, scanned.errors) = (1, 1, 1);
    assert!(scanned
        .counts()
        .ends_with(" s · 1 item couldn't be opened · 1 link skipped · 1 other error"));
    (scanned.denied, scanned.links, scanned.errors) = (0, 0, 2);
    assert!(scanned.counts().ends_with(" s · 2 other errors"));
    scanned.errors = 0;
    assert!(scanned.counts().ends_with("files, 12.7 s"));

    for disk in [None, Some((0, 0))] {
        scanned.kind = Kind::Target { disk, whole: false };
        assert_eq!(headline(&scanned), "Disk: size unknown");
    }

    scanned.kind = Kind::Suspects(Listed {
        listed: 4,
        shown: 3,
        missing: 1,
    });
    assert_eq!(
        headline(&scanned),
        "Usual suspects: 4 listed · 1 inside another, counted once · 1 not found"
    );
    assert!(scanned.counts().starts_with("Scanned: "));
}

#[test]
fn disk_line_has_no_decimals_and_adds_up() {
    const TENTH: u64 = (1 << 30) / 10;
    let (before, free) = disk_line(4756 * TENTH, 521 * TENTH);
    assert_eq!(before, "Disk Usage: 423 GB (89%) out of 475 GB total. ");
    assert_eq!(free, "52 GB free (11%)");

    const GB: u64 = 1 << 30;
    let (before, _) = disk_line(2000 * GB, 2000 * GB - 1);
    assert!(before.starts_with("Disk Usage: 0 GB (<0.1%) out of "));
    assert_eq!(disk_line(2000 * GB, 1).1, "1 GB free (<0.1%)");
    assert_eq!(disk_line(2000 * GB, 0).1, "0 GB free (0%)");
}

#[test]
fn unseen_space_is_shown_only_when_clear() {
    const GB: u64 = 1 << 30;
    let line = unseen_line(500 * GB, 100 * GB, 238 * GB);
    assert_eq!(line.as_deref(), Some("162 GB couldn't be scanned"));
    assert_eq!(unseen_line(500 * GB, 100 * GB, 397 * GB), None);
    assert_eq!(unseen_line(500 * GB, 100 * GB, 401 * GB), None);
    assert_eq!(unseen_line(10 * GB, 9 * GB, GB / 2), None);
}

#[test]
fn one_file_is_singular() {
    assert_eq!(format_number(1, "file"), "1 file");
    assert_eq!(format_number(0, "file"), "0 files");
    assert_eq!(format_number(1200, "file"), "1,200 files");
}

#[test]
fn right_click_adds_the_selection_only_from_inside_it() {
    let root = std::env::temp_dir();
    let full = |name: &str| root.join(name).to_string_lossy().into_owned();
    let tree = node(
        SUSPECTS,
        vec![node(&full("a"), vec![]), node(&full("b"), vec![])],
    );
    let mut selection = Selection::default();
    selection.picked.extend([vec![], vec![0]]);

    // The root is not a path, and its entries are full paths.
    assert_eq!(selection.paths(&tree, &[0]), [root.join("a")]);
    assert_eq!(selection.paths(&tree, &[1]), [root.join("b")]);
    selection.picked.insert(vec![1]);
    assert_eq!(
        selection.paths(&tree, &[1]),
        [root.join("a"), root.join("b")]
    );
}

fn node(name: &str, children: Vec<Node>) -> Node {
    Node {
        name: name.into(),
        size: 1,
        files: 1,
        is_dir: !children.is_empty(),
        denied: false,
        problem: None,
        children,
    }
}

/// A finished scan of a folder on a disk of unknown size.
pub fn scanned(tree: Node) -> Scanned {
    Scanned {
        tree,
        kind: Kind::Target {
            disk: None,
            whole: false,
        },
        seconds: 0.0,
        denied: 0,
        links: 0,
        errors: 0,
    }
}

/// A finished scan of the usual suspects.
fn scanned_suspects(tree: Node) -> Scanned {
    Scanned {
        kind: Kind::Suspects(Listed::new(tree.children.len(), &tree)),
        ..scanned(tree)
    }
}

/// The app with a list in a temporary config folder, and a way to draw it.
fn app(tmp: &Path) -> (App, egui::Context) {
    let ctx = egui::Context::default();
    style::apply(&ctx);
    palette::apply(&ctx);
    (App::new(Some(Store::in_config(tmp))), ctx)
}

/// The texts of one frame of `draw`.
fn texts(ctx: &egui::Context, draw: impl FnMut(&mut egui::Ui)) -> Vec<String> {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(620.0, 420.0))),
        ..Default::default()
    };
    let mut draw = draw;
    let mut output = ctx.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| draw(ui));
    });
    output.textures_delta.clear();
    let shapes = output.shapes.iter().map(|clipped| &clipped.shape);
    shapes
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn listed_paths_show_the_name_first_and_missing_ones_no_share() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, ctx) = app(tmp.path());
    let holder = std::env::temp_dir().join("a-long-folder-name".repeat(6));
    let full = |name: &str| holder.join(name).to_string_lossy().into_owned();
    let mut gone = node(&full("gone"), vec![]);
    (gone.size, gone.files, gone.problem) = (0, 0, Some(io::ErrorKind::NotFound));
    let tree = node(SUSPECTS, vec![node(&full("projects"), vec![]), gone]);
    app.state = State::Done(scanned_suspects(tree));
    app.expanded = HashSet::from([Vec::new()]);
    app.rebuild_rows();

    let shown = texts(&ctx, |ui| app.tree_view(ui));
    let count = |text: &str| shown.iter().filter(|shown| *shown == text).count();
    assert_eq!(count("projects"), 1);
    assert_eq!(count("gone"), 1);
    assert_eq!(count(table::NOT_FOUND), 1);
    // The root and "projects".
    assert_eq!(count("100.0%"), 2);
    assert_eq!(count("0.0%") + count("0 B"), 0);
    let parents = shown.iter().filter(|text| text.contains('…')).count();
    assert_eq!(parents, 2);
}

#[test]
fn a_scan_of_the_usual_suspects_empties_the_path_field() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut app, ctx) = app(tmp.path());
    let target = tmp.path().to_path_buf();
    let finish = |app: &mut App| {
        while app.scan.is_some() {
            app.poll_scan();
        }
    };
    app.target.clone_from(&target);
    app.suspects = vec![tmp.path().join("gone")];
    for _ in 0..2 {
        app.start_suspects_scan(&ctx);
        finish(&mut app);
    }
    assert!(app.target.as_os_str().is_empty());
    assert_eq!(app.browse_from(), target);
    let field = |app: &mut App| texts(&ctx, |ui| app.target_field(ui));
    assert!(field(&mut app).contains(&SUSPECTS_SHOWN.to_owned()));
    let counts = app.state.done().unwrap().counts();
    assert!(counts.ends_with(" s"), "{counts}");

    // A typed path is scanned as ever.
    app.target.clone_from(&target);
    app.start_scan(&ctx);
    finish(&mut app);
    assert_eq!(app.target, target);
    assert!(!app.shows_suspects());

    // Without a tree the target comes back.
    app.start_suspects_scan(&ctx);
    app.scan.as_ref().unwrap().progress.cancel();
    app.target = PathBuf::new();
    app.restore_target();
    assert_eq!(app.target, target);
}

#[test]
fn arrows_move_open_and_close() {
    let tree = node("root", vec![node("dir", vec![node("file", vec![])])]);
    let mut expanded = HashSet::from([Vec::new()]);
    let mut selected = None;
    let mut press = |key, expanded: &mut HashSet<Vec<usize>>| {
        let mut rows = Vec::new();
        push_rows(&tree, &mut Vec::new(), 1.0, expanded, &mut rows);
        selected = navigate(&tree, &rows, selected.as_deref(), expanded, key);
        selected.clone().unwrap()
    };
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};

    assert_eq!(press(ArrowDown, &mut expanded), Vec::<usize>::new());
    assert_eq!(press(ArrowDown, &mut expanded), vec![0]);
    assert_eq!(press(ArrowDown, &mut expanded), vec![0]);
    assert_eq!(press(ArrowRight, &mut expanded), vec![0]);
    assert_eq!(press(ArrowRight, &mut expanded), vec![0, 0]);
    assert_eq!(press(ArrowLeft, &mut expanded), vec![0]);
    assert_eq!(press(ArrowLeft, &mut expanded), vec![0]);
    assert_eq!(press(ArrowLeft, &mut expanded), Vec::<usize>::new());
    assert_eq!(press(ArrowUp, &mut expanded), Vec::<usize>::new());
}

#[test]
fn shift_selects_a_range_and_toggle_adds_or_removes() {
    let leaf = |name| node(name, vec![]);
    let tree = node("root", vec![node("dir", vec![leaf("file")]), leaf("other")]);
    let expanded = HashSet::from([Vec::new(), vec![0]]);
    let mut rows = Vec::new();
    push_rows(&tree, &mut Vec::new(), 1.0, &expanded, &mut rows);
    let mut selection = Selection::default();
    let picked = |selection: &Selection| selection.picked.iter().cloned().collect::<Vec<_>>();

    selection.click(&rows, vec![0], false, false);
    selection.click(&rows, vec![1], true, false);
    assert_eq!(picked(&selection), [vec![0], vec![0, 0], vec![1]]);
    // The file inside the selected folder is part of the folder's size.
    assert_eq!(selection.size(&tree), 2);

    selection.click(&rows, vec![0], false, true);
    assert_eq!(picked(&selection), [vec![0, 0], vec![1]]);

    selection.click(&rows, vec![1], false, false);
    assert_eq!(picked(&selection), [vec![1]]);

    selection.click(&rows, vec![0, 0], false, true);
    selection.keep_visible(&rows[..2]);
    assert!(picked(&selection).is_empty());
}

#[cfg(windows)]
#[test]
fn copied_paths_are_plain() {
    let copied = |path: &str| clipboard_path(Path::new(path));
    assert_eq!(copied(r"C:\"), r"C:\");
    assert_eq!(copied("C:/a b/"), r"C:\a b");
    assert_eq!(copied(r"C:\dir\file.txt"), r"C:\dir\file.txt");
    assert_eq!(copied(r"\\?\C:\dir"), r"C:\dir");
    assert_eq!(copied(r"\\?\UNC\server\share\"), r"\\server\share");
}

#[cfg(target_os = "macos")]
#[test]
fn copied_paths_are_plain() {
    let copied = |path: &str| clipboard_path(Path::new(path));
    assert_eq!(copied("/"), "/");
    assert_eq!(copied("/a b/dir/"), "/a b/dir");
}

#[test]
fn only_folders_have_a_file_count() {
    let folder = node("dir", vec![node("file", vec![])]);
    assert_eq!(files_cell(&folder).as_deref(), Some("1"));
    assert_eq!(files_cell(&folder.children[0]), None);
}

#[test]
fn the_summary_of_one_file_is_singular() {
    let mut tree = node("root", vec![]);
    (tree.size, tree.files) = (5, 1);
    assert_eq!(scanned(tree).counts(), "Scanned: 5 B in 1 file, 0.0 s");
}

#[test]
fn the_theme_follows_the_system_until_chosen() {
    let ctx = egui::Context::default();
    palette::apply(&ctx);
    let chosen = |ctx: &egui::Context| ctx.options(|options| options.theme_preference);
    assert_eq!(chosen(&ctx), egui::ThemePreference::System);

    for (theme, _) in THEMES {
        ctx.set_theme(theme);
        assert_eq!(chosen(&ctx), theme);
        let background = ctx.global_style().visuals.panel_fill;
        match theme {
            egui::ThemePreference::Light => assert_eq!(background, palette::LIGHT.background),
            egui::ThemePreference::Dark => assert_eq!(background, palette::DARK.background),
            egui::ThemePreference::System => {}
        }
    }
}

#[test]
fn the_title_bar_gets_the_theme_of_the_window() {
    use egui::SystemTheme::{Dark, Light, SystemDefault};
    let mut window = Window::new();
    let choose = |window: &mut Window, theme| {
        window.screen.ctx.set_theme(theme);
        window.frame(Vec::new());
        std::mem::take(&mut window.screen.title_bar)
    };
    window.screen.system_theme = Some(egui::Theme::Light);
    window.frames();
    assert_eq!(choose(&mut window, egui::ThemePreference::Dark), [Dark]);
    assert_eq!(choose(&mut window, egui::ThemePreference::Dark), []);
    assert_eq!(choose(&mut window, egui::ThemePreference::Light), [Light]);

    // Now the system decides, for the window as for its title bar.
    assert_eq!(
        choose(&mut window, egui::ThemePreference::System),
        [SystemDefault]
    );
    for (system, background) in [
        (egui::Theme::Dark, palette::DARK.background),
        (egui::Theme::Light, palette::LIGHT.background),
    ] {
        window.screen.system_theme = Some(system);
        window.frame(Vec::new());
        assert_eq!(window.screen.title_bar, [], "still left to the system");
        let shown = window.screen.ctx.global_style().visuals.panel_fill;
        assert_eq!(shown, background);
    }
}

#[test]
fn counts_have_thousands_separators() {
    assert_eq!(format_count(0), "0");
    assert_eq!(format_count(999), "999");
    assert_eq!(format_count(1000), "1,000");
    assert_eq!(format_count(1_617_397), "1,617,397");
}

/// A window of a fixed size without a system window: it draws frames from made-up input and keeps
/// what they showed. Copied text is only collected, so the clipboard is left alone.
pub struct Screen {
    pub ctx: egui::Context,
    pub size: egui::Vec2,
    pub copied: Vec<String>,
    pub system_theme: Option<egui::Theme>,
    /// The themes that the last frame asked for the title bar.
    title_bar: Vec<egui::SystemTheme>,
    modifiers: Modifiers,
    time: f64,
    texts: Vec<(String, Rect)>,
}

impl Screen {
    pub fn new() -> Self {
        let ctx = egui::Context::default();
        style::apply(&ctx);
        palette::apply(&ctx);
        Self {
            ctx,
            size: vec2(1000.0, 700.0),
            copied: Vec::new(),
            system_theme: None,
            title_bar: Vec::new(),
            modifiers: Modifiers::NONE,
            time: 0.0,
            texts: Vec::new(),
        }
    }

    pub fn frame(&mut self, events: Vec<Event>, draw: &mut dyn FnMut(&mut egui::Ui)) {
        self.time += 0.1;
        let mut all = vec![Event::ModifiersChanged(self.modifiers)];
        all.extend(events);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            system_theme: self.system_theme,
            events: all,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| draw(ui));
        output.textures_delta.clear();
        let commands = output.viewport_output.values().flat_map(|v| &v.commands);
        self.title_bar = commands
            .filter_map(|command| match command {
                egui::ViewportCommand::SetTheme(theme) => Some(*theme),
                _ => None,
            })
            .collect();
        for command in output.platform_output.commands {
            match command {
                egui::OutputCommand::CopyText(text) => self.copied.push(text),
                // Only Linux acts on it.
                egui::OutputCommand::TextSelectionSettled(_) => {}
                other => panic!("unexpected {other:?}"),
            }
        }
        let shapes = output.shapes.iter().map(|clipped| &clipped.shape);
        self.texts = shapes
            .filter_map(|shape| match shape {
                egui::Shape::Text(text) if !text.galley.text().is_empty() => {
                    Some((text.galley.text().to_owned(), text.visual_bounding_rect()))
                }
                _ => None,
            })
            .collect();
    }

    /// Rests the pointer at `pos` until a tooltip shows.
    pub fn hover(&mut self, pos: Pos2, draw: &mut dyn FnMut(&mut egui::Ui)) {
        self.frame(vec![Event::PointerMoved(pos)], draw);
        for _ in 0..10 {
            self.frame(Vec::new(), draw);
        }
    }

    pub fn click(&mut self, pos: Pos2, button: PointerButton, draw: &mut dyn FnMut(&mut egui::Ui)) {
        let modifiers = self.modifiers;
        let event = |pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers,
        };
        self.frame(vec![Event::PointerMoved(pos)], draw);
        self.frame(vec![event(true)], draw);
        self.frame(vec![event(false)], draw);
        // What the click opened is measured first and drawn next.
        self.frame(Vec::new(), draw);
        self.frame(Vec::new(), draw);
    }

    pub fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(shown, _)| shown == text)
    }

    /// Whether some text on screen contains `part`.
    pub fn mentions(&self, part: &str) -> bool {
        self.texts.iter().any(|(shown, _)| shown.contains(part))
    }

    /// The places of a text, in the order they were painted.
    pub fn places(&self, text: &str) -> Vec<Rect> {
        let found = self.texts.iter().filter(|(shown, _)| shown == text);
        found.map(|(_, rect)| *rect).collect()
    }

    pub fn at(&self, text: &str) -> Rect {
        let first = self.places(text).first().copied();
        first.unwrap_or_else(|| panic!("no {text:?} in {:?}", self.texts))
    }
}

/// The whole application, with its list in a temporary config folder.
struct Window {
    app: App,
    screen: Screen,
    tmp: tempfile::TempDir,
}

impl Window {
    /// The target is an existing, empty folder inside the temporary one.
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("data");
        fs::create_dir(&target).unwrap();
        let mut app = App::new(Some(Store::in_config(tmp.path())));
        app.drives = vec![target.clone()];
        app.drive_reader = drives::Reader::with(|_| Vec::new());
        app.last_target.clone_from(&target);
        app.target = target;
        let mut window = Self {
            app,
            screen: Screen::new(),
            tmp,
        };
        window.frames();
        window
    }

    /// A window that shows `tree` as if it had been scanned.
    fn showing(tree: Node) -> Self {
        Self::with(scanned(tree))
    }

    fn with(scanned: Scanned) -> Self {
        let mut window = Self::new();
        window.app.state = State::Done(scanned);
        window.app.expanded = HashSet::from([Vec::new()]);
        window.app.rebuild_rows();
        window.frames();
        window
    }

    fn scanned(&mut self) -> &mut Scanned {
        match &mut self.app.state {
            State::Done(scanned) => scanned,
            _ => panic!("no finished scan"),
        }
    }

    fn set_disk(&mut self, total: u64, free: u64) {
        self.scanned().kind = Kind::Target {
            disk: Some((total, free)),
            whole: false,
        };
    }

    /// The report behind the "Details" button of a failed scan.
    fn report(&self) -> String {
        match &self.app.state {
            State::Failed(problem) => problem.report.clone(),
            _ => panic!("no failed scan"),
        }
    }

    fn target(&self) -> PathBuf {
        self.tmp.path().join("data")
    }

    fn frame(&mut self, events: Vec<Event>) {
        let app = &mut self.app;
        self.screen.frame(events, &mut |ui| app.show(ui));
    }

    fn frames(&mut self) {
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    fn click_at(&mut self, pos: Pos2, button: PointerButton) {
        let app = &mut self.app;
        self.screen.click(pos, button, &mut |ui| app.show(ui));
        self.settle();
    }

    /// Draws frames until the drives and the folder in the picker have been read.
    fn settle(&mut self) {
        let start = Instant::now();
        let reading = |app: &App| {
            let picker = app.browser.as_ref();
            app.drive_reader.is_reading() || picker.is_some_and(|(browser, _)| browser.is_reading())
        };
        while reading(&self.app) {
            assert!(start.elapsed() < Duration::from_secs(30), "no answer");
            std::thread::sleep(Duration::from_millis(1));
            self.frames();
        }
    }

    fn click(&mut self, text: &str) {
        self.click_at(self.screen.at(text).center(), PointerButton::Primary);
    }

    /// Opens the right-click menu of a text.
    fn right_click(&mut self, text: &str) {
        self.click_at(self.screen.at(text).center(), PointerButton::Secondary);
    }

    fn click_with(&mut self, modifiers: Modifiers, text: &str) {
        self.screen.modifiers = modifiers;
        self.click(text);
        self.screen.modifiers = Modifiers::NONE;
    }

    fn open_menu(&mut self) {
        self.click_at(pos2(1000.0 - 12.0 - 16.0, 22.0), PointerButton::Primary);
        assert!(self.screen.shows("Theme"));
    }

    fn press(&mut self, key: Key) {
        let event = Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: self.screen.modifiers,
        };
        self.frame(vec![event]);
        self.frames();
    }

    fn picked(&self) -> Vec<Vec<usize>> {
        self.app.selection.picked.iter().cloned().collect()
    }

    /// Draws frames until the scan has ended.
    fn finish(&mut self) {
        let start = Instant::now();
        while self.app.scan.is_some() {
            assert!(start.elapsed() < Duration::from_secs(30), "no end of scan");
            std::thread::sleep(Duration::from_millis(1));
            self.frame(Vec::new());
        }
        self.frames();
    }

    /// Starts a scan that has counted a little and then waits to be cancelled.
    fn start_endless(&mut self, listed: Option<usize>) {
        let ctx = self.screen.ctx.clone();
        let (counted, ready) = mpsc::channel();
        self.app
            .start(&ctx, "endless".into(), listed, move |progress| {
                progress.dirs.store(2, Relaxed);
                progress.files.store(1, Relaxed);
                progress.bytes.store(2048, Relaxed);
                progress.denied.store(1, Relaxed);
                let _ = counted.send(());
                while !progress.is_cancelled() {
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(ScanError::Cancelled)
            });
        ready.recv_timeout(Duration::from_secs(30)).unwrap();
        self.frames();
    }
}

fn sized(name: &str, size: u64, children: Vec<Node>) -> Node {
    let mut node = node(name, children);
    node.size = size;
    node
}

/// A folder with "docs" (holding "a.txt" and "b.txt") and "c.txt", at a full path.
fn sample() -> Node {
    let root = std::env::temp_dir().join("sample");
    let docs = vec![sized("a.txt", 2048, vec![]), sized("b.txt", 1024, vec![])];
    let children = vec![sized("docs", 3072, docs), sized("c.txt", 1024, vec![])];
    let mut tree = sized(&root.to_string_lossy(), 4096, children);
    tree.files = 3;
    tree
}

#[test]
fn scan_fills_the_tree_and_says_what_it_found() {
    let mut window = Window::new();
    let target = window.target();
    fs::create_dir(target.join("docs")).unwrap();
    fs::write(target.join("docs").join("big.bin"), vec![1; 50_000]).unwrap();
    fs::write(target.join("small.bin"), vec![1; 10]).unwrap();
    assert!(window
        .screen
        .shows("Pick a drive or folder, then press Scan."));

    window.click("Scan");
    window.finish();
    let screen = &window.screen;
    assert!(!screen.shows("Pick a drive or folder, then press Scan."));
    assert!(!screen.mentions("Scanning:"));
    assert!(screen.at("docs").top() < screen.at("small.bin").top());
    assert!(!screen.shows("big.bin"));
    assert!(screen.mentions("Disk Usage: "), "the disk line");
    let done = window.app.state.done().unwrap();
    let scanned = format!("Scanned: {} in 2 files, ", format_size(done.tree.size));
    assert!(screen.mentions(&scanned));
    // The target counts as a whole drive here, so most of the disk is unseen.
    let (total, free) = done.disk().unwrap();
    assert_eq!(done.unseen(), unseen_line(total, free, done.tree.size));

    // A folder that is not a drive makes no claim about the rest of the disk.
    window.app.drives.clear();
    window.click("Scan");
    window.finish();
    assert!(window.scanned().disk().is_some());
    assert_eq!(window.scanned().unseen(), None);
}

#[test]
fn a_running_scan_shows_its_counts_and_can_be_cancelled() {
    let mut window = Window::new();
    window.start_endless(None);
    let counts = "Scanning: 2 folders, 1 file, 2.0 KB, 1 item couldn't be opened";
    assert!(window.screen.shows(counts));
    // Neither a second scan nor another target can be chosen meanwhile.
    let running = window.app.scan.as_ref().unwrap().progress.clone();
    window.click("Scan");
    window.click("Choose folder…");
    window.click("Drives");
    assert!(Arc::ptr_eq(
        &running,
        &window.app.scan.as_ref().unwrap().progress
    ));
    assert!(window.app.browser.is_none());
    assert!(!running.is_cancelled());

    window.click("Cancel");
    assert!(running.is_cancelled());
    assert!(window.app.scan.is_none());
    assert!(window.screen.shows("Scan cancelled"));
    assert!(!window.screen.shows("Cancel"));
    assert!(!window.screen.shows("Details"));
}

#[test]
fn cancelling_a_suspects_scan_brings_the_target_back() {
    let mut window = Window::new();
    let target = window.target();
    window.start_endless(Some(1));
    window.app.target = PathBuf::new();
    window.frames();
    assert!(window.screen.shows(SUSPECTS_SHOWN));
    window.click("Cancel");
    assert_eq!(window.app.target, target);

    // The same when the scan itself reports the end.
    window.start_endless(Some(1));
    window.app.target = PathBuf::new();
    window.app.scan.as_ref().unwrap().progress.cancel();
    window.finish();
    assert_eq!(window.app.target, target);
    assert!(window.screen.shows("Scan cancelled"));
}

#[test]
fn a_failed_scan_says_why_and_the_next_one_clears_it() {
    let mut window = Window::new();
    let missing = window.tmp.path().join("missing");
    window.app.target.clone_from(&missing);
    window.click("Scan");
    window.finish();
    assert!(window.app.state.tree().is_none());
    assert!(window.screen.mentions("Cannot scan: "));

    window.click("Details");
    let report = window.report();
    assert!(report.contains(&format!("Scanned: {}", missing.display())));
    assert!(window.screen.shows(&report));
    window.click("Close");
    assert!(!window.screen.shows(&report));

    window.app.target = window.target();
    window.click("Scan");
    window.finish();
    assert!(window.app.state.tree().is_some());
    assert!(!window.screen.mentions("Cannot scan: "));
}

#[test]
fn a_scan_that_breaks_off_is_reported() {
    let text = "The scan stopped because of an error. Try again.";
    let mut window = Window::new();
    let (sender, result) = mpsc::channel();
    let scan = |result| Scan {
        progress: Arc::default(),
        result,
        started: Instant::now(),
        target: "broken".into(),
        listed: None,
    };
    sender.send(Err(Stopped::Panic("forced".into()))).unwrap();
    window.app.scan = Some(scan(result));
    window.finish();
    assert!(window.screen.shows(text));
    let report = window.report();
    assert!(report.contains("forced"), "{report}");
    window.app.state = State::Idle;

    // The thread went away without an answer.
    window.app.scan = Some(scan(mpsc::channel().1));
    window.finish();
    assert!(window.screen.shows(text));
    assert!(window.report().contains("ended without a result"));
}

#[test]
fn scan_needs_a_full_path_in_the_field() {
    let mut window = Window::new();
    window.app.target = PathBuf::new();
    window.frames();
    window.click(TYPE_PATH);
    window.frame(vec![Event::Text("relative".into())]);
    window.frames();
    assert_eq!(window.app.target, Path::new("relative"));
    window.click("Scan");
    assert!(window.app.scan.is_none() && window.app.state.tree().is_none());

    window.app.target = PathBuf::new();
    window.frames();
    window.click(TYPE_PATH);
    let target = window.target();
    window.frame(vec![Event::Text(target.display().to_string())]);
    window.frames();
    assert_eq!(window.app.target, target);
    window.click("Scan");
    window.finish();
    assert_eq!(window.scanned().tree.name, target.as_os_str());
}

#[test]
fn a_drive_is_picked_from_the_list() {
    let mut window = Window::new();
    let drive = window.tmp.path().join("drive");
    window.app.drives.push(drive.clone());
    window.click("Drives");
    window.click(&drive.display().to_string());
    assert_eq!(window.app.target, drive);
    assert!(window.app.scan.is_none());
}

#[test]
fn opening_the_list_finds_a_new_drive_and_keeps_a_typed_path() {
    let mut window = Window::new();
    let new = window.tmp.path().join("a new drive");
    let found = new.clone();
    window.app.drive_reader = drives::Reader::with(move |_| {
        let found = found.clone();
        vec![Box::new(move || vec![(found, true)])]
    });
    window.app.target = PathBuf::new();
    window.frames();
    window.click(TYPE_PATH);
    window.frame(vec![Event::Text("typed".into())]);

    window.click("Drives");
    assert!(window.screen.shows(&new.display().to_string()));
    assert_eq!(window.app.drives, [new.clone(), window.target()]);
    assert_eq!(window.app.target, Path::new("typed"));
    window.click(&new.display().to_string());
    assert_eq!(window.app.target, new);
}

#[test]
fn the_picker_chooses_a_target_or_a_suspect() {
    let mut window = Window::new();
    let inner = window.target().join("inner");
    fs::create_dir(&inner).unwrap();
    window.click("Choose folder…");
    window.click("inner");
    window.click("Choose this folder");
    assert_eq!(window.app.target, inner);
    assert!(window.app.browser.is_none());
    assert!(window.app.suspects.is_empty());

    window.app.browser = Some((
        Browser::new(&window.screen.ctx, inner.clone()),
        Picking::Suspect,
    ));
    window.app.target = window.target();
    window.frames();
    window.click("Choose this folder");
    assert_eq!(window.app.suspects, [inner]);
    assert_eq!(window.app.target, window.target());
    assert!(window.app.browser.is_none());
}

#[test]
fn the_menu_switches_the_theme() {
    let mut window = Window::new();
    let background = |window: &Window| window.screen.ctx.global_style().visuals.panel_fill;
    for (name, theme, expected) in [
        (
            "Dark",
            egui::ThemePreference::Dark,
            palette::DARK.background,
        ),
        (
            "Light",
            egui::ThemePreference::Light,
            palette::LIGHT.background,
        ),
    ] {
        window.open_menu();
        window.click(name);
        let chosen = window.screen.ctx.options(|o| o.theme_preference);
        assert_eq!(chosen, theme);
        assert_eq!(background(&window), expected);
        assert!(!window.screen.shows("Theme"), "the menu closes");
    }
    window.open_menu();
    window.press(Key::Escape);
    assert!(!window.screen.shows("Theme"));
}

#[test]
fn about_opens_from_the_menu_with_the_license_behind_a_link() {
    let version = concat!("Version ", env!("CARGO_PKG_VERSION"));
    let mut window = Window::new();
    window.open_menu();
    window.click("About");
    window.frames();
    assert!(window.screen.shows(version));

    window.click("MIT");
    assert!(window.screen.mentions("Permission is hereby granted"));
    assert!(!window.screen.shows(version));
    window.click("Back");
    assert!(window.screen.shows(version));
    window.click("Close");
    assert!(!window.app.about);
    assert!(!window.screen.shows(version));
}

#[test]
fn the_arrow_opens_and_closes_a_folder() {
    let mut window = Window::showing(sample());
    assert!(window.screen.shows("docs") && !window.screen.shows("a.txt"));
    // Only the closed folder has this arrow; the root is open.
    window.click("⏵");
    let screen = &window.screen;
    assert!(screen.at("docs").top() < screen.at("a.txt").top());
    assert!(screen.at("a.txt").top() < screen.at("b.txt").top());
    assert!(screen.at("b.txt").top() < screen.at("c.txt").top());
    assert!(screen.at("a.txt").left() > screen.at("docs").left());
    // Of the parent: 2 of 3 KB, 1 of 3 KB; "docs" is 3 of 4 KB.
    assert!(["66.7%", "33.3%", "75.0%", "25.0%"]
        .iter()
        .all(|share| screen.shows(share)));

    let arrow = window.screen.places("⏷")[1];
    window.click_at(arrow.center(), PointerButton::Primary);
    assert!(!window.screen.shows("a.txt"));
}

#[test]
fn clicks_select_one_a_range_or_single_rows() {
    let mut window = Window::showing(sample());
    window.set_disk(40_960, 0);
    window.frames();
    window.click("⏵");
    window.click("docs");
    assert_eq!(window.picked(), [vec![0]]);
    assert!(window.screen.mentions("to select several rows."));

    window.click_with(Modifiers::SHIFT, "b.txt");
    assert_eq!(window.picked(), [vec![0], vec![0, 0], vec![0, 1]]);
    // The files are inside the folder and count once.
    let summary = "3 selected: 3.0 KB · 75.0% of scan · 7.5% of disk";
    assert!(window.screen.shows(summary));

    let toggle = Modifiers::CTRL | Modifiers::COMMAND;
    window.click_with(toggle, "docs");
    window.click_with(toggle, "c.txt");
    assert_eq!(window.picked(), [vec![0, 0], vec![0, 1], vec![1]]);

    // A click beside the name counts too.
    let row = window.screen.at("a.txt").center();
    let beside = pos2(window.screen.size.x - 60.0, row.y);
    window.click_at(beside, PointerButton::Primary);
    assert_eq!(window.picked(), [vec![0, 0]]);
}

#[test]
fn a_tiny_share_of_the_selection_is_not_shown_as_zero() {
    let mut tree = sample();
    tree.size = 100_000_000;
    let mut window = Window::showing(tree);
    window.set_disk(1 << 40, 0);
    window.frames();
    window.click("docs");
    window.click_with(Modifiers::SHIFT, "c.txt");
    let summary = "2 selected: 4.0 KB · <0.1% of scan · <0.1% of disk";
    assert!(
        window.screen.shows(summary),
        "{}",
        window.app.selection_summary()
    );

    let tree = &mut window.scanned().tree;
    (tree.children[0].size, tree.children[1].size) = (0, 0);
    window.frames();
    let summary = "2 selected: 0 B · 0.0% of scan · 0.0% of disk";
    assert!(window.screen.shows(summary));
}

#[test]
fn a_click_counts_the_keys_held_during_it() {
    let mut window = Window::showing(sample());
    // Key down, press, release and key up, all in one frame.
    let fast = |window: &mut Window, modifiers, text: &str| {
        let pos = window.screen.at(text).center();
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        };
        window.frame(vec![Event::PointerMoved(pos)]);
        window.frame(vec![
            Event::ModifiersChanged(modifiers),
            button(true),
            button(false),
            Event::ModifiersChanged(Modifiers::NONE),
        ]);
        window.frames();
    };
    window.click("docs");
    fast(&mut window, Modifiers::SHIFT, "c.txt");
    assert_eq!(window.picked(), [vec![0], vec![1]]);
    let toggle = Modifiers::CTRL | Modifiers::COMMAND;
    fast(&mut window, toggle, "docs");
    assert_eq!(window.picked(), [vec![1]]);
    fast(&mut window, Modifiers::NONE, "docs");
    assert_eq!(window.picked(), [vec![0]]);
}

#[test]
fn a_right_click_anywhere_on_a_row_opens_its_menu() {
    let mut window = Window::showing(sample());
    let y = window.screen.at("docs").center().y;
    let spots = [
        window.screen.at("⏵").center().x,
        window.screen.at("docs").left() - 12.0,
        window.screen.at("Size").left() - 100.0,
        window.screen.at("75.0%").left() - 30.0,
        window.screen.at("Files").center().x,
    ];
    for x in spots {
        window.click("c.txt");
        window.click_at(pos2(x, y), PointerButton::Secondary);
        assert_eq!(window.picked(), [vec![0]], "{x}");
        assert!(window.screen.shows("Copy full path"), "{x}");
        assert!(!window.screen.shows("a.txt"), "the folder stays closed");
        window.press(Key::Escape);
        assert!(!window.screen.shows("Copy full path"));
    }

    window.click_with(Modifiers::SHIFT, "c.txt");
    window.click_at(pos2(spots[4], y), PointerButton::Secondary);
    assert_eq!(window.picked(), [vec![0], vec![1]]);
    assert!(window.screen.shows("Copy full path"));
}

#[test]
fn the_title_row_of_the_usual_suspects_has_no_menu() {
    let mut tree = sample();
    tree.name = SUSPECTS.into();
    let mut window = Window::with(scanned_suspects(tree));
    // After the heading of the panel.
    let title = window.screen.places(SUSPECTS)[1];
    for x in [title.center().x, window.screen.at("Files").center().x] {
        window.click_at(pos2(x, title.center().y), PointerButton::Secondary);
        assert_eq!(window.picked(), [Vec::<usize>::new()]);
        assert!(!window.screen.shows("Copy full path"));
    }
}

#[test]
fn a_long_root_path_keeps_its_last_folder() {
    let mut tree = sample();
    let root = std::env::temp_dir()
        .join("a-long-folder-name".repeat(8))
        .join("last");
    let full = root.display().to_string();
    tree.name = root.into();
    tree.denied = true;
    let mut window = Window::showing(tree);
    assert!(!window.screen.mentions(&full));
    let end = format!("…{}last (access denied)", std::path::MAIN_SEPARATOR);
    let shown = window.screen.texts.iter();
    let (_, at) = shown
        .clone()
        .find(|(text, _)| text.ends_with(&end))
        .unwrap();
    let at = *at;
    assert!(at.right() < window.screen.at("100.0%").left());

    let app = &mut window.app;
    window.screen.hover(at.center(), &mut |ui| app.show(ui));
    assert!(window.screen.shows(&full), "the tooltip");
}

#[test]
fn the_path_of_an_entry_shows_beside_the_panel() {
    let mut window = Window::new();
    let paths = ["one", "two"].map(|name| window.tmp.path().join(name));
    let ctx = window.screen.ctx.clone();
    window.app.add_suspects(&ctx, &paths);
    window.frames();
    let entry = window.screen.at("one");
    let app = &mut window.app;
    window.screen.hover(entry.center(), &mut |ui| app.show(ui));
    let tooltip = window.screen.at(&paths[0].display().to_string());
    // The panel is 230 wide at first.
    assert!(tooltip.left() > 230.0, "{tooltip:?}");
    assert!((tooltip.top() - entry.top()).abs() < ROW_HEIGHT);
}

#[test]
fn the_keyboard_walks_the_tree() {
    let mut window = Window::showing(sample());
    for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowRight] {
        window.press(key);
    }
    assert_eq!(window.picked(), [vec![0]]);
    assert!(window.screen.shows("a.txt"));
    window.screen.modifiers = Modifiers::SHIFT;
    window.press(Key::ArrowDown);
    window.screen.modifiers = Modifiers::NONE;
    assert_eq!(window.picked(), [vec![0], vec![0, 0]]);
    window.press(Key::ArrowLeft);
    assert_eq!(window.picked(), [vec![0]]);
    window.press(Key::ArrowLeft);
    assert!(!window.screen.shows("a.txt"));
    window.press(Key::ArrowUp);
    assert_eq!(window.picked(), [Vec::<usize>::new()]);
}

#[test]
fn arrow_keys_are_left_to_what_is_in_front() {
    let mut window = Window::showing(sample());
    window.click("docs");
    let still = [vec![0]];

    window.open_menu();
    window.press(Key::ArrowDown);
    assert_eq!(window.picked(), still);
    window.press(Key::Escape);

    window.app.about = true;
    window.press(Key::ArrowDown);
    assert_eq!(window.picked(), still);
    window.app.about = false;

    let field = window.app.target.display().to_string();
    window.click(&field);
    window.press(Key::ArrowDown);
    assert_eq!(window.picked(), still);
}

#[test]
fn the_keys_scroll_the_row_into_view() {
    let children = (0..100).map(|i| node(&format!("item {i}"), vec![]));
    let mut window = Window::showing(node("root", children.collect()));
    assert!(window.screen.shows("item 0") && !window.screen.shows("item 80"));
    window.app.selection.cursor = Some(vec![79]);
    window.press(Key::ArrowDown);
    let bottom = window.screen.at("item 80").bottom();
    assert!(!window.screen.shows("item 0"));
    assert!(bottom < window.screen.size.y - 20.0, "{bottom}");

    window.app.selection.cursor = Some(vec![4]);
    window.press(Key::ArrowUp);
    assert!(window.screen.shows("item 3"));
    assert!(!window.screen.shows("item 80"));
}

#[test]
fn a_new_scan_starts_at_the_top() {
    let mut window = Window::new();
    for i in 0..100 {
        fs::write(window.target().join(format!("item {i:02}")), "").unwrap();
    }
    window.click("Scan");
    window.finish();
    window.app.selection.cursor = Some(vec![79]);
    window.press(Key::ArrowDown);
    assert!(!window.screen.shows("item 00"));

    window.click("Scan");
    window.finish();
    assert!(window.screen.shows("item 00"));
    assert!(!window.screen.shows("item 80"));
}

#[test]
fn the_right_click_menu_copies_and_lists_a_path() {
    let tree = sample();
    let docs = Path::new(&tree.name).join("docs");
    let mut window = Window::showing(tree);
    window.right_click("docs");
    assert_eq!(window.picked(), [vec![0]]);
    assert!(window.screen.shows(explorer::LABEL));
    window.click("Copy full path");
    assert_eq!(window.screen.copied, [docs.display().to_string()]);
    assert!(!window.screen.shows("Copy full path"), "the menu closes");

    // With several rows selected, a right click on one of them keeps and adds them all.
    window.click_with(Modifiers::SHIFT, "c.txt");
    window.right_click("c.txt");
    assert_eq!(window.picked(), [vec![0], vec![1]]);
    window.click("Add to usual suspects");
    assert_eq!(
        window.app.suspects,
        [docs.clone(), docs.with_file_name("c.txt")]
    );
    let saved = window.app.store.as_ref().unwrap().load().unwrap();
    assert_eq!(saved, window.app.suspects);
}

#[test]
fn the_menu_asks_to_reveal_the_path_of_its_row() {
    let path = std::env::temp_dir().join("item");
    let row = Row {
        index: vec![0],
        fraction: 1.0,
    };
    let mut screen = Screen::new();
    let mut actions = RowActions::default();
    // Drawn on its own, so that nothing carries the request out.
    let mut draw = |ui: &mut egui::Ui| {
        egui::CentralPanel::default().show(ui, |ui| row_menu(ui, &path, &row, &mut actions));
    };
    screen.frame(Vec::new(), &mut draw);
    let label = screen.at(explorer::LABEL).center();
    screen.click(label, PointerButton::Primary, &mut draw);
    assert_eq!(actions.reveal, Some(path));
    assert!(actions.copy.is_none() && actions.add.is_none());
}

#[test]
fn a_failed_reveal_leaves_the_tree_and_shows_a_notice() {
    let mut window = Window::showing(sample());
    let actions = RowActions {
        // Refused before any program is started, as it is not a full path.
        reveal: Some("relative".into()),
        ..Default::default()
    };
    let app = &mut window.app;
    let mut actions = Some(actions);
    window.screen.frame(Vec::new(), &mut |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            app.apply(ui, actions.take().unwrap_or_default());
        });
    });
    window.frames();
    assert!(window
        .screen
        .mentions(&format!("{} failed: ", explorer::LABEL)));
    assert!(window.screen.shows("docs"));
    window.click("Details");
    assert!(window.screen.mentions("Path: relative"));
}

#[test]
fn unreadable_items_say_so() {
    let mut tree = sample();
    tree.children[0].denied = true;
    tree.children[1].problem = Some(io::ErrorKind::Other);
    let window = Window::showing(tree);
    assert!(window.screen.shows("docs (access denied)"));
    assert!(window.screen.shows("c.txt (cannot be read)"));
}

#[test]
fn the_columns_line_up_and_spare_width_goes_to_the_name() {
    let mut window = Window::showing(sample());
    let gap = |window: &Window| {
        let screen = &window.screen;
        let right = |text: &str| screen.at(text).right();
        assert!((right("Size") - right("3.0 KB")).abs() < 2.0);
        assert!((right("Files") - right("3")).abs() < 2.0);
        assert!(screen.at("% of parent").right() < screen.at("Files").left());
        screen.at("Size").left() - screen.at("Name").right()
    };
    let narrow = gap(&window);
    window.screen.size.x = 1400.0;
    window.frames();
    let wide = gap(&window);
    assert!((wide - narrow - 400.0).abs() < 60.0, "{narrow} {wide}");
}

#[test]
fn the_disk_line_shows_free_and_unseen_space() {
    const GB: u64 = 1 << 30;
    let mut tree = sample();
    tree.size = 100 * GB;
    let window = Window::with(Scanned {
        kind: Kind::Target {
            disk: Some((200 * GB, 50 * GB)),
            whole: true,
        },
        links: 1,
        ..scanned(tree)
    });
    let screen = &window.screen;
    let line = "Disk Usage: 150 GB (75%) out of 200 GB total. 50 GB free (25%)";
    assert!(screen.shows(line));
    assert!(screen.shows("· 50 GB couldn't be scanned"));
    assert!(screen.shows("Scanned: 100.0 GB in 3 files, 0.0 s · 1 link skipped"));
}

#[test]
fn scan_all_shows_the_listed_paths_and_their_sizes() {
    let mut window = Window::new();
    let there = window.tmp.path().join("there");
    fs::create_dir(&there).unwrap();
    fs::write(there.join("file"), vec![1; 5000]).unwrap();
    let gone = window.tmp.path().join("gone");
    let ctx = window.screen.ctx.clone();
    window
        .app
        .add_suspects(&ctx, &[gone.clone(), there.clone()]);
    window.frames();
    window.click("Scan all");
    window.finish();
    assert!(window
        .screen
        .shows("Usual suspects: 2 listed · 1 not found"));
    assert_eq!(window.app.found[&gone], Found::Missing);
    let size = window.scanned().tree.size;
    assert_eq!(window.app.found[&there], Found::Size(size));
    // In the panel and in the tree.
    assert_eq!(window.screen.places("there").len(), 2);

    window.right_click("gone");
    window.click("Remove");
    assert_eq!(window.app.suspects, [there]);
}

#[test]
fn a_folder_named_like_the_usual_suspects_is_a_plain_target() {
    let mut window = Window::new();
    let folder = window.target().join(SUSPECTS);
    fs::create_dir_all(folder.join("inner")).unwrap();
    window.app.target.clone_from(&folder);
    window.click("Scan");
    window.finish();
    assert!(!window.app.shows_suspects());
    assert_eq!(window.app.target, folder);
    assert!(window.screen.mentions("Disk Usage: "));
    assert!(!window.screen.mentions("Usual suspects: "));

    // Even a root with only that name, as the name decides nothing.
    window.scanned().tree.name = SUSPECTS.into();
    window.frames();
    assert!(!window.app.shows_suspects());
    assert!(window.screen.mentions("Disk Usage: "));
}

#[test]
fn the_help_of_the_panel_stays_after_a_click() {
    let mut window = Window::new();
    let help = "Folders and files you check first";
    let away = pos2(600.0, 500.0);
    window.click("?");
    window.frame(vec![Event::PointerMoved(away)]);
    window.frames();
    assert!(window.screen.mentions(help));
    window.click_at(away, PointerButton::Primary);
    assert!(!window.screen.mentions(help));
}

#[test]
fn without_a_config_folder_the_list_says_so() {
    let mut window = Window::new();
    window.app = App::new(None);
    window.frames();
    let text = "There is no config folder for the list.";
    assert!(window.screen.shows(text));
    window.click("Details");
    assert!(window.screen.mentions("Action: read"));
}

#[test]
fn a_list_that_cannot_be_read_is_reported_and_kept() {
    let mut window = Window::new();
    let file = window.app.store.as_ref().unwrap().file();
    fs::create_dir(file.parent().unwrap()).unwrap();
    fs::write(&file, "not a full path\n").unwrap();
    let ctx = window.screen.ctx.clone();
    let target = window.target();
    window.app.add_suspects(&ctx, &[target]);
    window.frames();
    let text = "Couldn't save the usual suspects list.";
    assert!(window.screen.shows(text));
    assert!(window.app.suspects.is_empty());
    assert_eq!(fs::read_to_string(&file).unwrap(), "not a full path\n");
}

#[test]
fn a_very_deep_tree_is_freed() {
    let deep = (0..16_000).fold(node("a", vec![]), |inner, _| node("a", vec![inner]));
    drop_in_background(deep).unwrap().join().unwrap();
}
