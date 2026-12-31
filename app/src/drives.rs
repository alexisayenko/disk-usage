//! The drive list, read on background threads, as a slow or disconnected drive can take long.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui;

/// A path and whether it is a drive now.
type Answer = (PathBuf, bool);

/// What a check found, with its place among the checks.
type Answers = (usize, Vec<Answer>);

/// Asks about one or more drives. Each check runs on its own thread, so that a stuck one does not
/// hold up the others.
type Check = Box<dyn FnOnce() -> Vec<Answer> + Send>;

/// Makes the checks of one refresh from the drives known so far.
type Checks = dyn Fn(&[PathBuf]) -> Vec<Check>;

/// The drive with the system, which is there without a look at the others.
#[cfg(windows)]
pub fn system() -> PathBuf {
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    PathBuf::from(format!("{drive}\\"))
}

#[cfg(target_os = "macos")]
pub fn system() -> PathBuf {
    PathBuf::from("/")
}

#[cfg(windows)]
fn checks(_known: &[PathBuf]) -> Vec<Check> {
    ('A'..='Z')
        .map(|letter| -> Check {
            let path = PathBuf::from(format!("{letter}:\\"));
            Box::new(move || {
                let there = path.exists();
                vec![(path, there)]
            })
        })
        .collect()
}

/// The mounted volumes, and which of the known ones are gone.
#[cfg(target_os = "macos")]
fn checks(known: &[PathBuf]) -> Vec<Check> {
    let mut gone = known.to_vec();
    gone.retain(|path| *path != system());
    vec![Box::new(move || {
        let volumes: Vec<PathBuf> = std::fs::read_dir("/Volumes")
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            // The startup volume appears here as a symlink to `/`.
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .collect();
        gone.retain(|path| !volumes.contains(path));
        let gone = gone.into_iter().map(|path| (path, false));
        let there = volumes.into_iter().map(|path| (path, true));
        gone.chain(there).collect()
    })]
}

pub struct Reader {
    checks: Box<Checks>,
    /// The places of the checks that have not answered yet.
    busy: HashSet<usize>,
    channel: (Sender<Answers>, Receiver<Answers>),
    list_open: bool,
}

impl Reader {
    pub fn new() -> Self {
        Self::with(checks)
    }

    /// `checks` must give each check the same place every time.
    pub fn with(checks: impl Fn(&[PathBuf]) -> Vec<Check> + 'static) -> Self {
        Self {
            checks: Box::new(checks),
            busy: HashSet::new(),
            channel: mpsc::channel(),
            list_open: false,
        }
    }

    /// Starts to read the drives, but for those whose last check still goes on.
    pub fn refresh(&mut self, ctx: &egui::Context, known: &[PathBuf]) {
        for (place, check) in (self.checks)(known).into_iter().enumerate() {
            if self.busy.insert(place) {
                let (sender, ctx) = (self.channel.0.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let _ = sender.send((place, check()));
                    ctx.request_repaint();
                });
            }
        }
    }

    /// Refreshes when the list opens. Called in every frame.
    pub fn list_is(&mut self, open: bool, ctx: &egui::Context, known: &[PathBuf]) {
        if open && !self.list_open {
            self.refresh(ctx, known);
        }
        self.list_open = open;
    }

    /// Brings `drives` up to date with the answers so far. A drive without one stays as it was.
    pub fn poll(&mut self, drives: &mut Vec<PathBuf>) {
        for (place, answers) in self.channel.1.try_iter() {
            self.busy.remove(&place);
            for (path, there) in answers {
                drives.retain(|drive| *drive != path);
                if there {
                    drives.push(path);
                }
            }
            drives.sort();
        }
    }

    #[cfg(test)]
    pub fn is_reading(&self) -> bool {
        !self.busy.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    fn poll_until(
        reader: &mut Reader,
        drives: &mut Vec<PathBuf>,
        done: impl Fn(&Reader, &[PathBuf]) -> bool,
    ) {
        let start = Instant::now();
        while !done(reader, drives) {
            assert!(start.elapsed() < Duration::from_secs(30), "no answer");
            std::thread::sleep(Duration::from_millis(1));
            reader.poll(drives);
        }
    }

    #[test]
    fn a_stuck_drive_holds_up_no_other() {
        let [slow, other, new] = ["b", "c", "d"].map(PathBuf::from);
        let (release, stuck) = mpsc::channel::<()>();
        let stuck = Arc::new(Mutex::new(stuck));
        let slow_runs = Arc::new(AtomicUsize::new(0));
        let plugged = Arc::new(AtomicBool::new(false));
        let mut reader = {
            let (slow, new) = (slow.clone(), new.clone());
            let (slow_runs, plugged) = (slow_runs.clone(), plugged.clone());
            Reader::with(move |_| {
                let (slow, new) = (slow.clone(), new.clone());
                let (stuck, slow_runs) = (stuck.clone(), slow_runs.clone());
                let plugged = plugged.clone();
                vec![
                    Box::new(move || {
                        slow_runs.fetch_add(1, Relaxed);
                        let _ = stuck.lock().unwrap().recv();
                        vec![(slow, false)]
                    }),
                    Box::new(move || vec![(new, plugged.load(Relaxed))]),
                ]
            })
        };
        let ctx = egui::Context::default();
        let mut drives = vec![slow.clone(), other.clone()];
        reader.list_is(true, &ctx, &drives);
        poll_until(&mut reader, &mut drives, |reader, _| reader.busy.len() == 1);
        assert_eq!(drives, [slow.clone(), other.clone()]);

        // Only opening the list reads again, not the open list.
        plugged.store(true, Relaxed);
        reader.list_is(true, &ctx, &drives);
        assert_eq!(reader.busy.len(), 1);
        reader.list_is(false, &ctx, &drives);
        reader.list_is(true, &ctx, &drives);
        let expected = [slow, other.clone(), new.clone()];
        poll_until(&mut reader, &mut drives, |_, drives| *drives == expected);

        drop(release);
        poll_until(&mut reader, &mut drives, |reader, _| !reader.is_reading());
        assert_eq!(drives, [other, new]);
        assert_eq!(slow_runs.load(Relaxed), 1);
    }

    #[test]
    fn the_system_drive_is_among_the_drives() {
        let system = system();
        let found = checks(&[]).remove(system_check())();
        if cfg!(windows) {
            assert_eq!(found, [(system, true)]);
        } else {
            assert!(system.is_dir() && !found.contains(&(system, true)));
        }
    }

    /// The place of the check to run: on Windows that of the system drive's letter.
    fn system_check() -> usize {
        let letter = system().to_string_lossy().as_bytes()[0];
        if cfg!(windows) {
            usize::from(letter.to_ascii_uppercase() - b'A')
        } else {
            0
        }
    }
}
