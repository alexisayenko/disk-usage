use super::*;

#[cfg(windows)]
#[test]
fn argument_only_selects() {
    let argument = select_argument(Path::new(r"C:\a b,c\run.exe")).unwrap();
    assert_eq!(argument.to_str().unwrap(), r#"/select,"C:\a b,c\run.exe""#);
}

#[cfg(windows)]
#[test]
fn rejects_quotes_and_relative_paths() {
    assert!(select_argument(Path::new("C:\\a\" /x")).is_none());
    assert!(select_argument(Path::new("run.exe")).is_none());
}

#[cfg(target_os = "macos")]
#[test]
fn arguments_only_reveal() {
    let arguments = reveal_arguments(Path::new("/a b/run.app")).unwrap();
    assert_eq!(arguments, ["-R", "/a b/run.app"]);
}

#[cfg(target_os = "macos")]
#[test]
fn rejects_relative_paths() {
    assert!(reveal_arguments(Path::new("run.app")).is_none());
    assert!(reveal_arguments(Path::new("-a")).is_none());
}

#[test]
fn the_opened_addresses_are_fixed() {
    let links = [Link::Repository, Link::OneDark, Link::Nord];
    let addresses = [
        "https://github.com/alexisayenko/disk-usage",
        "https://github.com/atom/one-dark-syntax",
        "https://www.nordtheme.com/docs/colors-and-palettes",
    ];
    assert_eq!(links.map(Link::address), addresses);
    // A fourth address needs a new decision (ADR-0013).
    let source = include_str!("../explorer.rs");
    assert_eq!(source.matches("://").count(), addresses.len());
}

#[test]
fn a_path_that_is_not_full_is_refused() {
    let error = reveal(Path::new("relative")).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

/// Nothing is started here: the program does not exist.
#[test]
fn a_failed_start_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let error = launch(&dir.path().join("none.exe"), &[OsStr::new("-R")]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}

#[cfg(windows)]
#[test]
fn explorer_is_the_one_in_the_windows_folder() {
    let program = explorer().unwrap();
    assert!(program.is_absolute());
    assert_eq!(program.file_name().unwrap(), "explorer.exe");
}
