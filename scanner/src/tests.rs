use std::path::PathBuf;
use std::time::SystemTime;

use super::*;

fn write(path: &Path, len: usize) {
    fs::write(path, vec![0u8; len]).unwrap();
}

#[test]
fn totals_and_file_counts() {
    let tmp = tempfile::tempdir().unwrap();
    // Whole clusters, so that logical and allocated sizes agree.
    write(&tmp.path().join("a"), 4096);
    fs::create_dir_all(tmp.path().join("sub/deeper")).unwrap();
    write(&tmp.path().join("sub/b"), 8192);
    write(&tmp.path().join("sub/deeper/c"), 12288);

    let progress = Progress::default();
    let root = scan(tmp.path(), &progress).unwrap();

    assert_eq!((root.size, root.files), (24576, 3));
    assert_eq!(progress.bytes.load(Relaxed), 24576);
    assert_eq!(progress.files.load(Relaxed), 3);
    assert_eq!(progress.dirs.load(Relaxed), 3);
}

#[test]
fn children_sorted_by_size_descending() {
    let tmp = tempfile::tempdir().unwrap();
    write(&tmp.path().join("small"), 1);
    write(&tmp.path().join("big"), 100_000);
    fs::create_dir(tmp.path().join("middle")).unwrap();
    write(&tmp.path().join("middle/f"), 50_000);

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
    let listed = [tmp.path().join("sub"), tmp.path().join("gone")];
    scan_list("list", &listed, &Progress::default()).unwrap();
    let mut after = Vec::new();
    snapshot(tmp.path(), &mut after);

    assert_eq!(before, after);
}

fn names(node: &Node) -> Vec<PathBuf> {
    node.children
        .iter()
        .map(|c| c.name.clone().into())
        .collect()
}

#[test]
fn listed_folders_and_files_keep_their_full_paths() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("dir")).unwrap();
    write(&tmp.path().join("dir/a"), 8192);
    write(&tmp.path().join("file"), 4096);
    write(&tmp.path().join("unlisted"), 4096);
    let paths = [tmp.path().join("file"), tmp.path().join("dir")];

    let progress = Progress::default();
    let root = scan_list("list", &paths, &progress).unwrap();

    assert_eq!(root.name, "list");
    assert_eq!((root.size, root.files), (12288, 2));
    assert_eq!(progress.bytes.load(Relaxed), 12288);
    assert_eq!(names(&root), [paths[1].clone(), paths[0].clone()]);
    assert!(root.children[0].is_dir && !root.children[1].is_dir);
    assert_eq!(root.children[0].children[0].name, "a");
}

#[test]
fn listed_path_inside_another_is_counted_once() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("a/deeper")).unwrap();
    fs::create_dir(tmp.path().join("a-b")).unwrap();
    write(&tmp.path().join("a/deeper/f"), 4096);
    write(&tmp.path().join("a-b/g"), 8192);
    let paths = [
        tmp.path().join("a/deeper/f"),
        tmp.path().join("a/deeper"),
        tmp.path().join("a-b"),
        tmp.path().join("a"),
        tmp.path().join("a"),
    ];

    let root = scan_list("list", &paths, &Progress::default()).unwrap();

    assert_eq!((root.size, root.files), (12288, 2));
    assert_eq!(names(&root), [paths[2].clone(), paths[3].clone()]);
}

#[test]
fn missing_listed_path_is_shown() {
    let tmp = tempfile::tempdir().unwrap();
    write(&tmp.path().join("here"), 4096);
    let paths = [tmp.path().join("gone"), tmp.path().join("here")];

    let progress = Progress::default();
    let root = scan_list("list", &paths, &progress).unwrap();

    assert_eq!((root.size, root.files), (4096, 1));
    assert_eq!(root.children[1].problem, Some(io::ErrorKind::NotFound));
    // Told by its node, so it is not an error as well.
    assert_eq!(progress.errors.load(Relaxed), 0);
}

#[test]
fn cancelled_list_scan_returns_error() {
    let tmp = tempfile::tempdir().unwrap();
    let progress = Progress::default();
    progress.cancel();

    assert!(matches!(
        scan_list("list", &[tmp.path().to_path_buf()], &progress),
        Err(ScanError::Cancelled)
    ));
}

#[cfg(unix)]
#[test]
fn unreadable_listed_folder_is_shown() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let locked = tmp.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();

    let progress = Progress::default();
    let root = scan_list("list", std::slice::from_ref(&locked), &progress);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();

    let root = root.unwrap();
    assert!(root.children[0].denied && root.children[0].is_dir);
    assert_eq!(progress.denied.load(Relaxed), 1);
}

#[cfg(unix)]
#[test]
fn listed_links_open_folders_and_are_counted_once() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("target")).unwrap();
    write(&tmp.path().join("target/f"), 4096);
    let folder_link = tmp.path().join("folder-link");
    let file_link = tmp.path().join("target/file-link");
    std::os::unix::fs::symlink(tmp.path().join("target"), &folder_link).unwrap();
    std::os::unix::fs::symlink(tmp.path().join("target/f"), &file_link).unwrap();

    let alone = scan_list(
        "list",
        std::slice::from_ref(&folder_link),
        &Progress::default(),
    )
    .unwrap();
    assert_eq!(alone.size, 4096);

    let paths = [folder_link, file_link, tmp.path().join("target")];
    let root = scan_list("list", &paths, &Progress::default()).unwrap();
    assert_eq!((root.size, root.children.len()), (4096, 1));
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

#[cfg(unix)]
#[test]
fn symlinks_are_not_followed() {
    let tmp = tempfile::tempdir().unwrap();
    let target = tmp.path().join("target");
    fs::create_dir(&target).unwrap();
    write(&target.join("f"), 4096);
    std::os::unix::fs::symlink(&target, tmp.path().join("dir-link")).unwrap();
    std::os::unix::fs::symlink(target.join("f"), tmp.path().join("file-link")).unwrap();

    let progress = Progress::default();
    let root = scan(tmp.path(), &progress).unwrap();

    assert_eq!(root.size, 4096);
    assert_eq!(progress.skipped_links.load(Relaxed), 2);
}

#[cfg(unix)]
#[test]
fn sparse_files_count_allocated_size() {
    let tmp = tempfile::tempdir().unwrap();
    let file = fs::File::create(tmp.path().join("sparse")).unwrap();
    file.set_len(64 * 1024 * 1024).unwrap();

    let root = scan(tmp.path(), &Progress::default()).unwrap();

    assert!(root.size < 1024 * 1024, "{}", root.size);
}

#[cfg(target_os = "macos")]
#[test]
fn firmlinked_directory_is_entered_once() {
    let path = Path::new("/System/Volumes/Data/Users");
    let meta = path.symlink_metadata().unwrap();
    let excluded = |root: &str| {
        Boundary::new(Path::new(root))
            .unwrap()
            .excludes(path, &meta)
    };

    assert!(excluded("/"));
    assert!(!excluded("/System/Volumes/Data"));
    assert!(!excluded("/System/Volumes"));
}
