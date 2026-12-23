#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types))]
#![cfg_attr(test, allow(clippy::disallowed_methods, clippy::disallowed_types))]

use std::ffi::OsString;
use std::fs::{self, Metadata};
use std::io;
use std::path::Path;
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
    // Recursion depth follows directory depth, so workers need more than the default stack.
    let pool = rayon::ThreadPoolBuilder::new()
        .stack_size(16 * 1024 * 1024)
        .build()
        .map_err(|e| ScanError::Io(io::Error::other(e)))?;
    let node =
        pool.install(|| scan_entries(root.as_os_str().to_owned(), entries, &boundary, progress));
    if progress.is_cancelled() {
        Err(ScanError::Cancelled)
    } else {
        Ok(node)
    }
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
        children: Vec::new(),
    }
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
        let size = file_size(&meta);
        progress.files.fetch_add(1, Relaxed);
        progress.bytes.fetch_add(size, Relaxed);
        node.children.push(Node {
            name: entry.file_name(),
            size,
            files: 1,
            is_dir: false,
            denied: false,
            children: Vec::new(),
        });
    }

    let dirs: Vec<Node> = subdirs
        .into_par_iter()
        .map(|(path, name)| scan_dir(&path, name, boundary, progress))
        .collect();
    node.children.extend(dirs);
    node.size = node.children.iter().map(|c| c.size).sum();
    node.files = node.children.iter().map(|c| c.files).sum();
    node.children
        .sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    node
}
