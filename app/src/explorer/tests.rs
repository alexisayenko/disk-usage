use super::*;

#[test]
fn argument_only_selects() {
    let argument = select_argument(Path::new(r"C:\a b,c\run.exe")).unwrap();
    assert_eq!(argument.to_str().unwrap(), r#"/select,"C:\a b,c\run.exe""#);
}

#[test]
fn rejects_quotes_and_relative_paths() {
    assert!(select_argument(Path::new("C:\\a\" /x")).is_none());
    assert!(select_argument(Path::new("run.exe")).is_none());
}
