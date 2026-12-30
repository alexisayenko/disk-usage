#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types))]
#![cfg_attr(test, allow(clippy::disallowed_methods, clippy::disallowed_types))]

use std::ffi::OsString;
use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use rayon::prelude::*;

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub struct Node {
    pub name: OsString,
    pub size: u64,
    pub files: u64,
    pub is_dir: bool,
    pub denied: bool,
    /// Why a path given to `scan_list` could not be read.
    pub problem: Option<io::ErrorKind>,
    pub children: Vec<Node>,
}

#[derive(Debug, Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub denied: AtomicU64,
    pub errors: AtomicU64,
    pub skipped_links: AtomicU64,
    cancel: AtomicBool,
}

impl Progress {
    pub fn cancel(&self) {
        self.cancel.store(true, Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Relaxed)
    }

    fn record_error(&self, error: &io::Error) {
        if error.kind() == io::ErrorKind::PermissionDenied {
            self.denied.fetch_add(1, Relaxed);
        } else {
            self.errors.fetch_add(1, Relaxed);
        }
    }
}

#[derive(Debug)]
pub enum ScanError {
    Cancelled,
    Io(io::Error),
}

impl std::fmt::Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScanError::Cancelled => write!(f, "Scan cancelled"),
            ScanError::Io(e) => write!(f, "Cannot scan: {e}"),
        }
    }
}

impl std::error::Error for ScanError {}

pub fn scan(root: &Path, progress: &Progress) -> Result<Node, ScanError> {
    let entries = fs::read_dir(root).map_err(ScanError::Io)?;
    let boundary = Boundary::new(root).map_err(ScanError::Io)?;
    let node =
        pool()?.install(|| scan_entries(root.as_os_str().to_owned(), entries, &boundary, progress));
    if progress.is_cancelled() {
        Err(ScanError::Cancelled)
    } else {
        Ok(node)
    }
}

/// Scans each of `paths` as its own target, under a root called `name`. Each child of the root is
/// named by its full path. A path that another one's scan already covers is left out, and one that
/// cannot be read stays in the tree with its `problem`.
pub fn scan_list(name: &str, paths: &[PathBuf], progress: &Progress) -> Result<Node, ScanError> {
    let mut entries: Vec<(PathBuf, &PathBuf)> = paths.iter().map(|p| (real_path(p), p)).collect();
    // A folder sorts before everything inside it.
    entries.sort();
    let scanned = pool()?.install(|| {
        let mut scanned: Vec<(PathBuf, Node)> = Vec::new();
        for (real, path) in entries {
            if progress.is_cancelled() {
                break;
            }
            let covered = scanned.iter().any(|(outer, node)| {
                real.strip_prefix(outer)
                    .is_ok_and(|rest| contains(node, rest))
            });
            if !covered {
                scanned.push((real, scan_entry(path, progress)));
            }
        }
        scanned
    });
    if progress.is_cancelled() {
        return Err(ScanError::Cancelled);
    }
    let mut root = dir_node(name.into());
    root.children = scanned.into_iter().map(|(_, node)| node).collect();
    total(&mut root);
    Ok(root)
}

fn pool() -> Result<rayon::ThreadPool, ScanError> {
    // Recursion depth follows directory depth, so workers need more than the default stack.
    rayon::ThreadPoolBuilder::new()
        .stack_size(16 * 1024 * 1024)
        .build()
        .map_err(|e| ScanError::Io(io::Error::other(e)))
}

/// The form of a path used to tell whether one listed path lies inside another.
fn real_path(path: &Path) -> PathBuf {
    let linked_file = path.symlink_metadata().is_ok_and(|m| is_link(&m)) && !path.is_dir();
    let real = match (path.parent(), path.file_name()) {
        // A linked file is counted as the link, so only its folder is resolved.
        (Some(parent), Some(name)) if linked_file => parent.canonicalize().map(|p| p.join(name)),
        _ => path.canonicalize(),
    };
    real.unwrap_or_else(|_| path.to_path_buf())
}

/// Whether the scanned tree holds the item at `rest` below its top.
fn contains(node: &Node, rest: &Path) -> bool {
    rest.iter()
        .try_fold(node, |node, part| {
            node.children.iter().find(|child| child.name == part)
        })
        .is_some()
}

fn scan_entry(path: &Path, progress: &Progress) -> Node {
    let name = path.as_os_str().to_owned();
    read_entry(path, name.clone(), progress).unwrap_or_else(|e| {
        // A missing path is told by its `problem` alone.
        if e.kind() != io::ErrorKind::NotFound {
            progress.record_error(&e);
        }
        Node {
            is_dir: path.is_dir(),
            denied: e.kind() == io::ErrorKind::PermissionDenied,
            problem: Some(e.kind()),
            ..dir_node(name)
        }
    })
}

fn read_entry(path: &Path, name: OsString, progress: &Progress) -> io::Result<Node> {
    let meta = path.symlink_metadata()?;
    let link = is_link(&meta);
    // A listed link to a folder is opened, as a scan target is.
    let folder = if link {
        path.is_dir()
    } else {
        is_directory(&meta)
    };
    if folder {
        let entries = fs::read_dir(path)?;
        let boundary = Boundary::new(path)?;
        return Ok(scan_entries(name, entries, &boundary, progress));
    }
    if link {
        progress.skipped_links.fetch_add(1, Relaxed);
    }
    Ok(file_node(name, &meta, progress))
}

#[cfg(windows)]
fn is_link(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_link(meta: &Metadata) -> bool {
    meta.file_type().is_symlink()
}

// `Metadata::is_dir` is false for Windows directory symlinks and junctions.
#[cfg(windows)]
fn is_directory(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
    meta.file_attributes() & FILE_ATTRIBUTE_DIRECTORY != 0
}

#[cfg(not(windows))]
fn is_directory(meta: &Metadata) -> bool {
    meta.is_dir()
}

/// Logical length on Windows.
#[cfg(not(unix))]
fn file_size(meta: &Metadata) -> u64 {
    meta.len()
}

/// Allocated size on disk.
#[cfg(unix)]
fn file_size(meta: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.blocks() * 512
}

/// Directories that a scan of `root` must not enter.
#[cfg(not(target_os = "macos"))]
struct Boundary;

#[cfg(not(target_os = "macos"))]
impl Boundary {
    fn new(_root: &Path) -> io::Result<Self> {
        Ok(Self)
    }

    fn excludes(&self, _path: &Path, _meta: &Metadata) -> bool {
        false
    }
}

/// Directories that a scan of `root` must not enter: other volumes, and the second path to a
/// firmlinked directory.
#[cfg(target_os = "macos")]
struct Boundary {
    root: std::path::PathBuf,
    device: u64,
}

#[cfg(target_os = "macos")]
impl Boundary {
    fn new(root: &Path) -> io::Result<Self> {
        use std::os::unix::fs::MetadataExt;
        Ok(Self {
            root: root.to_path_buf(),
            device: root.metadata()?.dev(),
        })
    }

    fn excludes(&self, path: &Path, meta: &Metadata) -> bool {
        use std::os::unix::fs::MetadataExt;
        if meta.dev() != self.device {
            return true;
        }
        // `/Users` and `/System/Volumes/Data/Users` are one directory. When the scan reaches the
        // short path too, the long one is left out.
        let Ok(rest) = path.strip_prefix("/System/Volumes/Data") else {
            return false;
        };
        let short = Path::new("/").join(rest);
        short.starts_with(&self.root)
            && short
                .symlink_metadata()
                .is_ok_and(|s| (s.dev(), s.ino()) == (meta.dev(), meta.ino()))
    }
}

fn dir_node(name: OsString) -> Node {
    Node {
        name,
        size: 0,
        files: 0,
        is_dir: true,
        denied: false,
        problem: None,
        children: Vec::new(),
    }
}

fn file_node(name: OsString, meta: &Metadata, progress: &Progress) -> Node {
    let size = file_size(meta);
    progress.files.fetch_add(1, Relaxed);
    progress.bytes.fetch_add(size, Relaxed);
    Node {
        size,
        files: 1,
        is_dir: false,
        ..dir_node(name)
    }
}

/// Sums a folder's items and orders them by size.
fn total(node: &mut Node) {
    node.size = node.children.iter().map(|c| c.size).sum();
    node.files = node.children.iter().map(|c| c.files).sum();
    node.children
        .sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
}

fn scan_dir(path: &Path, name: OsString, boundary: &Boundary, progress: &Progress) -> Node {
    if progress.is_cancelled() {
        return dir_node(name);
    }
    match fs::read_dir(path) {
        Ok(entries) => scan_entries(name, entries, boundary, progress),
        Err(e) => {
            progress.record_error(&e);
            let mut node = dir_node(name);
            node.denied = e.kind() == io::ErrorKind::PermissionDenied;
            node
        }
    }
}

fn scan_entries(
    name: OsString,
    entries: fs::ReadDir,
    boundary: &Boundary,
    progress: &Progress,
) -> Node {
    progress.dirs.fetch_add(1, Relaxed);
    let mut node = dir_node(name);
    let mut subdirs = Vec::new();

    for entry in entries {
        if progress.is_cancelled() {
            return node;
        }
        let (entry, meta) = match entry.and_then(|e| e.metadata().map(|m| (e, m))) {
            Ok(pair) => pair,
            Err(e) => {
                progress.record_error(&e);
                continue;
            }
        };
        let link = is_link(&meta);
        if link {
            progress.skipped_links.fetch_add(1, Relaxed);
        }
        if is_directory(&meta) {
            if !link {
                let path = entry.path();
                if !boundary.excludes(&path, &meta) {
                    subdirs.push((path, entry.file_name()));
                }
            }
            continue;
        }
        node.children
            .push(file_node(entry.file_name(), &meta, progress));
    }

    let dirs: Vec<Node> = subdirs
        .into_par_iter()
        .map(|(path, name)| scan_dir(&path, name, boundary, progress))
        .collect();
    node.children.extend(dirs);
    total(&mut node);
    node
}
