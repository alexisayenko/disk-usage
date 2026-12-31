//! The result of a finished scan and the texts that sum it up.

use std::io;

use scanner::Node;

use crate::format::{format_count, format_number, format_size};
use crate::{table, SUSPECTS};

/// Total and free bytes.
pub type Disk = (u64, u64);

pub struct Scanned {
    pub tree: Node,
    pub kind: Kind,
    pub seconds: f32,
    pub denied: u64,
    pub links: u64,
    pub errors: u64,
}

/// What was scanned.
pub enum Kind {
    Target {
        /// The disk that holds the target, if its size is known.
        disk: Option<Disk>,
        /// Whether the target is a whole drive.
        whole: bool,
    },
    /// The usual suspects, which can be on several disks.
    Suspects(Listed),
}

/// How the usual suspects came out: paths listed, shown in the tree and not found.
pub struct Listed {
    pub listed: usize,
    pub shown: usize,
    pub missing: usize,
}

impl Scanned {
    pub fn disk(&self) -> Option<Disk> {
        match self.kind {
            Kind::Target { disk, .. } => disk,
            Kind::Suspects(_) => None,
        }
    }

    /// The line about the disk or the usual suspects. The free space is apart, as it has its own
    /// color; it is empty if there is none to show.
    pub fn headline(&self) -> (String, String) {
        match &self.kind {
            Kind::Suspects(listed) => (listed.line(), String::new()),
            Kind::Target {
                disk: Some((total, free)),
                ..
            } if *total > 0 => disk_line(*total, *free),
            Kind::Target { .. } => ("Disk: size unknown".into(), String::new()),
        }
    }

    /// The used space of a scanned drive that the scan did not see.
    pub fn unseen(&self) -> Option<String> {
        match self.kind {
            Kind::Target {
                disk: Some((total, free)),
                whole: true,
            } => unseen_line(total, free, self.tree.size),
            _ => None,
        }
    }

    /// What the scan counted and what it left out.
    pub fn counts(&self) -> String {
        let scanned = format!(
            "Scanned: {} in {}, {:.1} s",
            format_size(self.tree.size),
            format_number(self.tree.files, "file"),
            self.seconds,
        );
        let links =
            (self.links > 0).then(|| format!("{} skipped", format_number(self.links, "link")));
        let errors = (self.errors > 0).then(|| format_number(self.errors, "other error"));
        let parts: Vec<_> = [Some(scanned), unopened(self.denied), links, errors]
            .into_iter()
            .flatten()
            .collect();
        parts.join(" · ")
    }
}

impl Listed {
    pub fn new(listed: usize, tree: &Node) -> Self {
        let missing = |node: &&Node| node.problem == Some(io::ErrorKind::NotFound);
        Self {
            listed,
            shown: tree.children.len(),
            missing: tree.children.iter().filter(missing).count(),
        }
    }

    fn line(&self) -> String {
        let mut line = format!("{SUSPECTS}: {} listed", format_count(self.listed as u64));
        let inside = self.listed.saturating_sub(self.shown);
        if inside > 0 {
            let inside = format_count(inside as u64);
            line.push_str(&format!(" · {inside} inside another, counted once"));
        }
        if self.missing > 0 {
            let missing = format_count(self.missing as u64);
            line.push_str(&format!(" · {missing} not found"));
        }
        line
    }
}

/// The disk's use in whole GB and percent, and apart from it the free space, which is what keeps
/// both adding up to the total.
pub fn disk_line(total: u64, free: u64) -> (String, String) {
    let used = total.saturating_sub(free);
    let used_gb = used >> 30;
    let total_gb = total >> 30;
    let used_percent = (used as f64 / total as f64 * 100.0).round() as u64;
    let percent =
        |part: u64, rounded: u64| match table::percent((part as f64 / total as f64) as f32) {
            tiny if tiny.starts_with('<') => tiny,
            _ => format!("{rounded}%"),
        };
    let used_text = percent(used, used_percent);
    let free_text = percent(total - used, 100 - used_percent);
    (
        format!("Disk Usage: {used_gb} GB ({used_text}) out of {total_gb} GB total. "),
        format!("{} GB free ({free_text})", total_gb - used_gb),
    )
}

/// Used space that a scan of a whole drive did not see, if it is at least 1 GB and 1% of the used.
pub fn unseen_line(total: u64, free: u64, scanned: u64) -> Option<String> {
    let used = total.saturating_sub(free);
    let unseen = used.saturating_sub(scanned);
    (unseen >= (1 << 30).max(used / 100))
        .then(|| format!("{} GB couldn't be scanned", format_count(unseen >> 30)))
}

/// The denied count, which can include files, unless it is zero.
pub fn unopened(count: u64) -> Option<String> {
    (count > 0).then(|| format!("{} couldn't be opened", format_number(count, "item")))
}
