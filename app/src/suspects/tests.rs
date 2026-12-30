use super::*;

/// A store whose config folder is a temporary directory, never the real one.
fn store(config: &Path) -> Store {
    Store::in_config(config)
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect()
}

#[test]
fn adds_and_removes_and_writes_only_its_own_file() {
    let tmp = tempfile::tempdir().unwrap();
    let store = store(tmp.path());
    let a = tmp.path().join("a b");
    let b = tmp.path().join("ünï ");

    assert!(store.load().unwrap().is_empty());
    assert!(store.remove(&a).unwrap().is_empty());
    assert!(entries(tmp.path()).is_empty());

    let list = store.add(&[a.clone(), b.clone(), a.clone()]).unwrap();
    assert_eq!(list, [a.clone(), b.clone()]);
    assert_eq!(store.load().unwrap(), list);
    assert_eq!(entries(tmp.path()), [tmp.path().join(FOLDER)]);
    assert_eq!(entries(&tmp.path().join(FOLDER)), [store.file()]);
    assert_eq!(
        fs::read_to_string(store.file()).unwrap(),
        format!("{}\n{}\n", a.display(), b.display())
    );

    assert_eq!(store.remove(&a).unwrap(), std::slice::from_ref(&b));
    assert_eq!(store.load().unwrap(), [b]);
}

#[cfg(windows)]
#[test]
fn a_path_in_other_case_is_a_duplicate() {
    let tmp = tempfile::tempdir().unwrap();
    let store = store(tmp.path());
    let path = tmp.path().join("Data");
    store.add(std::slice::from_ref(&path)).unwrap();
    let list = store
        .add(&[tmp.path().join("DATA"), tmp.path().join(r"data\\")])
        .unwrap();
    assert_eq!(list, [path]);
}

#[test]
fn a_list_that_cannot_be_read_is_not_overwritten() {
    let tmp = tempfile::tempdir().unwrap();
    let store = store(tmp.path());
    let path = tmp.path().join("a");
    fs::create_dir(&store.folder).unwrap();

    for damaged in [&b"/ok\n\xff\n"[..], b"not/absolute\n"] {
        fs::write(store.file(), damaged).unwrap();

        assert!(store.load().is_err());
        assert!(store.add(std::slice::from_ref(&path)).is_err());
        assert!(store.remove(&path).is_err());
        assert_eq!(fs::read(store.file()).unwrap(), damaged);
    }
}

#[test]
fn accepts_a_byte_order_mark_and_windows_line_ends() {
    let tmp = tempfile::tempdir().unwrap();
    let store = store(tmp.path());
    let path = tmp.path().join("a");
    fs::create_dir(&store.folder).unwrap();
    let text = format!("\u{feff}{}\r\n\r\n", path.display());
    fs::write(store.file(), text).unwrap();

    assert_eq!(store.load().unwrap(), [path]);
}

#[test]
fn refuses_a_path_that_does_not_fit_one_line() {
    let tmp = tempfile::tempdir().unwrap();
    let store = store(tmp.path());

    assert!(store.add(&[tmp.path().join("a\nb")]).is_err());
    assert!(store.add(&[PathBuf::from("relative")]).is_err());
    assert!(entries(tmp.path()).is_empty());
}

#[test]
fn does_not_make_the_config_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let store = store(&tmp.path().join("absent"));

    assert!(store.add(&[tmp.path().join("a")]).is_err());
    assert!(entries(tmp.path()).is_empty());
}

#[cfg(unix)]
#[test]
fn does_not_write_through_a_link() {
    let tmp = tempfile::tempdir().unwrap();
    let store = store(tmp.path());
    let other = tmp.path().join("other");
    fs::write(&other, "/kept\n").unwrap();
    fs::create_dir(&store.folder).unwrap();
    std::os::unix::fs::symlink(&other, store.file()).unwrap();

    assert!(store.add(&[tmp.path().join("a")]).is_err());
    assert_eq!(fs::read_to_string(&other).unwrap(), "/kept\n");
}
