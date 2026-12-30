//! The usual suspects list, the one file this application writes (ADR-0008). Nothing else here or
//! elsewhere may write: the only things created are the `disk-usage` folder in the user's config
//! folder and `suspects.txt` inside it.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FOLDER: &str = "disk-usage";
const FILE: &str = "suspects.txt";

/// The list on disk: UTF-8, one absolute path per line.
pub struct Store {
    folder: PathBuf,
}

impl Store {
    /// The list in this user's config folder. There is no other way to make a `Store` outside
    /// tests.
    pub fn user() -> Option<Self> {
        #[cfg(windows)]
        let config = PathBuf::from(std::env::var_os("APPDATA")?);
        #[cfg(target_os = "macos")]
        let config = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
        config.is_absolute().then(|| Self {
            folder: config.join(FOLDER),
        })
    }

    /// A list in another config folder.
    #[cfg(test)]
    pub fn in_config(config: &Path) -> Self {
        Self {
            folder: config.join(FOLDER),
        }
    }

    pub fn file(&self) -> PathBuf {
        self.folder.join(FILE)
    }

    /// The saved paths. A list that was never saved is empty.
    pub fn load(&self) -> io::Result<Vec<PathBuf>> {
        let text = match fs::read_to_string(self.file()) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        text.strip_prefix('\u{feff}')
            .unwrap_or(&text)
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                let path = PathBuf::from(line);
                if path.is_absolute() {
                    Ok(path)
                } else {
                    Err(invalid("a line is not an absolute path"))
                }
            })
            .collect()
    }

    /// Adds the paths that are not listed yet. The file is read again first, so a list that cannot
    /// be read is never overwritten.
    pub fn add(&self, paths: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
        let mut list = self.load()?;
        let before = list.len();
        for path in paths {
            let one_line = path.to_str().is_some_and(|p| !p.contains(['\n', '\r']));
            if !(path.is_absolute() && one_line) {
                return Err(invalid("a path cannot be kept as one line of UTF-8 text"));
            }
            if !list.iter().any(|listed| same_path(listed, path)) {
                list.push(path.clone());
            }
        }
        if list.len() != before {
            self.save(&list)?;
        }
        Ok(list)
    }

    pub fn remove(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        let mut list = self.load()?;
        let before = list.len();
        list.retain(|listed| listed != path);
        if list.len() != before {
            self.save(&list)?;
        }
        Ok(list)
    }

    /// The only write in the application.
    #[allow(clippy::disallowed_methods)]
    fn save(&self, list: &[PathBuf]) -> io::Result<()> {
        // Not recursive: the config folder itself is never made here.
        match fs::create_dir(&self.folder) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
            _ => {}
        }
        let file = self.file();
        // A link would send the write to some other file.
        if file.symlink_metadata().is_ok_and(|m| !m.is_file()) {
            return Err(invalid("it is a link or not a file"));
        }
        let text: String = list
            .iter()
            .map(|path| format!("{}\n", path.display()))
            .collect();
        fs::write(file, text)
    }
}

/// Whether two names in one folder mean the same item. Windows ignores case.
pub fn same_name(a: &OsStr, b: &OsStr) -> bool {
    let lower = |name: &OsStr| name.to_str().map(str::to_lowercase);
    a == b || cfg!(windows) && lower(a).is_some_and(|a| lower(b) == Some(a))
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.iter().count() == b.iter().count() && a.iter().zip(b).all(|(a, b)| same_name(a, b))
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

#[cfg(test)]
mod tests;
