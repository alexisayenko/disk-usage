use std::path::PathBuf;
use std::time::SystemTime;

use super::*;

fn write(path: &Path, len: usize) {
    fs::write(path, vec![0u8; len]).unwrap();
}

#[test]
fn totals_and_file_counts() {
    let tmp = tempfile::tempdir().unwrap();
    write(&tmp.path().join("a"), 10);
    fs::create_dir_all(tmp.path().join("sub/deeper")).unwrap();
    write(&tmp.path().join("sub/b"), 20);
    write(&tmp.path().join("sub/deeper/c"), 30);

    let progress = Progress::default();
    let root = scan(tmp.path(), &progress).unwrap();

    assert_eq!((root.size, root.files), (60, 3));
    assert_eq!(progress.bytes.load(Relaxed), 60);
    assert_eq!(progress.files.load(Relaxed), 3);
    assert_eq!(progress.dirs.load(Relaxed), 3);
}

#[test]
fn children_sorted_by_size_descending() {
    let tmp = tempfile::tempdir().unwrap();
    write(&tmp.path().join("small"), 1);
    write(&tmp.path().join("big"), 100);
    fs::create_dir(tmp.path().join("middle")).unwrap();
    write(&tmp.path().join("middle/f"), 50);

    let root = scan(tmp.path(), &Progress::default()).unwrap();
    let names: Vec<_> = root
        .children
        .iter()
        .map(|c| c.name.to_string_lossy().into_owned())
        .collect();

    assert_eq!(names, ["big", "middle", "small"]);
}

#[test]
fn cancelled_scan_returns_error() {
    let tmp = tempfile::tempdir().unwrap();
    let progress = Progress::default();
    progress.cancel();

    assert!(matches!(
        scan(tmp.path(), &progress),
        Err(ScanError::Cancelled)
    ));
}

type Snapshot = Vec<(PathBuf, bool, u64, SystemTime, bool, Vec<u8>)>;

fn snapshot(dir: &Path, out: &mut Snapshot) {
    let meta = fs::symlink_metadata(dir).unwrap();
    let content = if meta.is_file() {
        fs::read(dir).unwrap()
    } else {
        Vec::new()
    };
    out.push((
        dir.to_path_buf(),
        meta.is_dir(),
        meta.len(),
        meta.modified().unwrap(),
        meta.permissions().readonly(),
        content,
    ));
    if meta.is_dir() {
        let mut children: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        children.sort();
        for child in children {
            snapshot(&child, out);
        }
    }
}

#[test]
fn scan_leaves_tree_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("sub/empty")).unwrap();
    write(&tmp.path().join("a"), 10);
    write(&tmp.path().join("sub/b"), 20);

    let mut before = Vec::new();
    snapshot(tmp.path(), &mut before);
    scan(tmp.path(), &Progress::default()).unwrap();
    let mut after = Vec::new();
    snapshot(tmp.path(), &mut after);

    assert_eq!(before, after);
}

#[cfg(windows)]
#[test]
fn junctions_are_not_followed() {
    let tmp = tempfile::tempdir().unwrap();
    let target = tmp.path().join("target");
    fs::create_dir(&target).unwrap();
    write(&target.join("f"), 40);
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(tmp.path().join("junction"))
        .arg(&target)
        .status()
        .unwrap();
    assert!(status.success());

    let progress = Progress::default();
    let root = scan(tmp.path(), &progress).unwrap();

    assert_eq!((root.size, root.files), (40, 1));
    assert_eq!(root.children.len(), 1);
    assert_eq!(progress.skipped_links.load(Relaxed), 1);
}
