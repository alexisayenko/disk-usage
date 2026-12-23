//! Fails when non-test sources gain an API that could modify the file system or start a program.

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN: &[&str] = &[
    "remove_file",
    "remove_dir",
    "create_dir",
    "rename",
    "set_permissions",
    "set_len",
    "set_times",
    "set_modified",
    "hard_link",
    "soft_link",
    "symlink_file",
    "symlink_dir",
    "File::",
    "OpenOptions",
    "DirBuilder",
    "ShellExecute",
    "unsafe ",
    "rfd::",
];

const ALLOWED_FS: &[&str] = &["read_dir(", "ReadDir", "MetadataExt", "{self, Metadata}"];

const EXPLORER: &str = "app/src/explorer.rs";

/// The module that keeps the usual suspects list, the one file the application writes (ADR-0008).
const STORE: &str = "app/src/suspects.rs";

/// The file system calls that `STORE` alone may make beyond the allowlist, once each.
const STORE_CALLS: &[&str] = &["fs::create_dir(", "fs::write(", "fs::read_to_string("];

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path
                .file_name()
                .is_some_and(|n| n != "target" && n != "tests")
            {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn sources() -> Vec<(String, String)> {
    let root = workspace();
    let mut files = Vec::new();
    rust_files(&root.join("scanner"), &mut files);
    rust_files(&root.join("app"), &mut files);
    files
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n != "tests.rs"))
        .map(|p| {
            let name = p
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (name, fs::read_to_string(&p).unwrap())
        })
        .collect()
}

#[test]
fn no_mutating_apis() {
    for (name, mut text) in sources() {
        if name == STORE {
            for call in STORE_CALLS {
                assert_eq!(text.matches(call).count(), 1, "{name}: `{call}`");
                text = text.replace(call, "");
            }
        }
        for token in FORBIDDEN {
            assert!(!text.contains(token), "{name} contains `{token}`");
        }
        for (at, _) in text.match_indices("fs::") {
            let rest = &text[at + 4..];
            assert!(
                ALLOWED_FS.iter().any(|a| rest.starts_with(a)),
                "{name} uses a file system API that is not on the read-only allowlist: fs::{}",
                rest.lines().next().unwrap_or_default()
            );
        }
    }
}

#[test]
fn only_explorer_starts_a_process() {
    let mut calls = 0;
    for (name, text) in sources() {
        if name == EXPLORER {
            calls += text.matches("Command::new").count();
        } else {
            assert!(!text.contains("Command"), "{name} refers to `Command`");
            // `STORE` allows the disallowed methods on its one writing function.
            let allowed = usize::from(name == STORE);
            assert!(
                text.matches("allow(clippy::disallowed").count()
                    == text
                        .matches("cfg_attr(test, allow(clippy::disallowed")
                        .count()
                        + allowed
                    && text.matches("#[allow(clippy::disallowed_methods)]").count() >= allowed,
                "{name} disables the read-only lints"
            );
        }
    }
    assert_eq!(calls, 1);
}

#[test]
fn test_modules_are_test_only() {
    for (name, text) in sources() {
        let text = text.replace("\r\n", "\n");
        assert_eq!(
            text.matches("mod tests;").count(),
            text.matches("#[cfg(test)]\nmod tests;").count(),
            "{name} includes tests.rs outside of test builds"
        );
    }
}

#[test]
fn crate_roots_keep_the_guards() {
    let sources = sources();
    for root in ["scanner/src/lib.rs", "app/src/main.rs"] {
        let (_, text) = sources.iter().find(|(name, _)| name == root).unwrap();
        assert!(text.contains("#![forbid(unsafe_code)]"), "{root}");
        assert!(
            text.contains("deny(clippy::disallowed_methods, clippy::disallowed_types)"),
            "{root}"
        );
    }
}

#[test]
fn no_persistence_or_elevation() {
    let manifest = fs::read_to_string(workspace().join("app/Cargo.toml")).unwrap();
    assert!(!manifest.contains("persistence"));
    assert!(!manifest.contains("rfd"));
    for (name, text) in sources() {
        assert!(!text.contains("requireAdministrator"), "{name}");
    }
}
