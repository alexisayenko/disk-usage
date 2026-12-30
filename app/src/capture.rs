//! Runs a scan and keeps the exact reason if it stops, for the Details window (ADR-0014). It is held
//! in memory only; no log is written.

use std::any::Any;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Mutex;

use scanner::{Node, ScanError};

use crate::details::Problem;

/// The message and the place of the last panic on any thread, as a caught panic has no place.
static LAST_PANIC: Mutex<Option<(String, String)>> = Mutex::new(None);

/// Notes every panic before the usual handling. Called once, at start.
pub fn remember_panics() {
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if let (Some(place), Ok(mut last)) = (info.location(), LAST_PANIC.lock()) {
            *last = Some((message(info.payload()), place.to_string()));
        }
        usual(info);
    }));
}

fn message(payload: &(dyn Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_owned()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "unknown panic".to_owned()
    }
}

#[derive(Debug)]
pub enum Stopped {
    Scan(ScanError),
    /// A panic, with its message and place.
    Panic(String),
}

/// Runs `work` and turns a panic into an error.
pub fn run(work: impl FnOnce() -> Result<Node, ScanError>) -> Result<Node, Stopped> {
    match panic::catch_unwind(AssertUnwindSafe(work)) {
        Ok(result) => result.map_err(Stopped::Scan),
        Err(payload) => {
            let text = message(payload.as_ref());
            let last = LAST_PANIC.lock().ok().and_then(|mut last| last.take());
            // Another thread can have panicked since.
            Err(Stopped::Panic(match last {
                Some((noted, place)) if noted == text => format!("panic at {place}: {text}"),
                _ => format!("panic: {text}"),
            }))
        }
    }
}

impl Stopped {
    /// What to tell the user about a scan of `target`; nothing if they cancelled it.
    pub fn problem(&self, target: &str) -> Option<Problem> {
        let (text, exact) = match self {
            Self::Scan(ScanError::Cancelled) => return None,
            Self::Scan(error @ ScanError::Io(cause)) => (error.to_string(), cause.to_string()),
            Self::Panic(exact) => (
                "The scan stopped because of an error. Try again.".to_owned(),
                exact.clone(),
            ),
        };
        Some(Problem::new(text, "Scanned", target, &exact))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scanner::Progress;

    #[test]
    fn a_panic_reaches_the_details_with_its_place() {
        remember_panics();
        // On another thread, as the scan's workers are.
        let stopped = run(|| {
            let worker = std::thread::spawn(|| -> Result<Node, ScanError> {
                panic!("forced {}", 42);
            });
            match worker.join() {
                Ok(result) => result,
                Err(payload) => panic::resume_unwind(payload),
            }
        })
        .unwrap_err();
        let problem = stopped.problem("C:\\data").unwrap();
        assert_eq!(
            problem.text,
            "The scan stopped because of an error. Try again."
        );
        assert!(problem.report.contains("Scanned: C:\\data"));
        assert!(problem.report.contains("forced 42"), "{}", problem.report);
        assert!(problem.report.contains("capture.rs:"), "{}", problem.report);
    }

    #[test]
    fn an_io_error_reaches_the_details() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        let cause = std::fs::read_dir(&missing).unwrap_err().to_string();
        let stopped = run(|| scanner::scan(&missing, &Progress::default())).unwrap_err();
        let target = missing.display().to_string();
        let problem = stopped.problem(&target).unwrap();
        assert_eq!(problem.text, format!("Cannot scan: {cause}"));
        assert!(problem.report.contains(&target));
        assert!(problem.report.ends_with(&format!("Error: {cause}")));
    }

    #[test]
    fn a_cancelled_scan_is_no_problem() {
        let stopped = run(|| Err(ScanError::Cancelled)).unwrap_err();
        assert!(stopped.problem("C:\\").is_none());
    }
}
