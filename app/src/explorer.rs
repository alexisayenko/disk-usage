use std::io;
use std::path::Path;

use std::ffi::OsStr;
#[cfg(windows)]
use std::ffi::OsString;

#[cfg(windows)]
pub const LABEL: &str = "Open in Explorer";
#[cfg(target_os = "macos")]
pub const LABEL: &str = "Reveal in Finder";

/// Only `/select` is ever passed: Explorer highlights the item and never opens or runs it.
#[cfg(windows)]
fn select_argument(path: &Path) -> Option<OsString> {
    use std::os::windows::ffi::OsStrExt;

    let quoted = path.as_os_str().encode_wide().any(|c| c == u16::from(b'"'));
    if quoted || !path.is_absolute() {
        return None;
    }
    let mut argument = OsString::from("/select,\"");
    argument.push(path);
    argument.push("\"");
    Some(argument)
}

/// Only `-R` is ever passed: Finder reveals the item and never opens or runs it.
#[cfg(target_os = "macos")]
fn reveal_arguments(path: &Path) -> Option<[&OsStr; 2]> {
    path.is_absolute()
        .then(|| [OsStr::new("-R"), path.as_os_str()])
}

/// The only web addresses this application opens (ADR-0011, ADR-0013).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Repository,
    OneDark,
    Nord,
}

impl Link {
    pub const fn address(self) -> &'static str {
        match self {
            Self::Repository => "https://github.com/alexisayenko/disk-usage",
            Self::OneDark => "https://github.com/atom/one-dark-syntax",
            Self::Nord => "https://www.nordtheme.com/docs/colors-and-palettes",
        }
    }
}

/// Shows the item selected in Explorer or Finder.
pub fn reveal(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        let argument = select_argument(path).ok_or(io::ErrorKind::InvalidInput)?;
        launch(&explorer()?, &[&argument])
    }
    #[cfg(target_os = "macos")]
    {
        let arguments = reveal_arguments(path).ok_or(io::ErrorKind::InvalidInput)?;
        launch(Path::new(OPEN), &arguments)
    }
}

/// Opens a link in the default browser. It takes no string, so no other address can be opened.
pub fn open(link: Link) -> io::Result<()> {
    #[cfg(windows)]
    let program = explorer()?;
    #[cfg(target_os = "macos")]
    let program = std::path::PathBuf::from(OPEN);
    launch(&program, &[OsStr::new(link.address())])
}

#[cfg(windows)]
fn explorer() -> io::Result<std::path::PathBuf> {
    let windows = std::env::var_os("SystemRoot").ok_or(io::ErrorKind::NotFound)?;
    Ok(Path::new(&windows).join("explorer.exe"))
}

#[cfg(target_os = "macos")]
const OPEN: &str = "/usr/bin/open";

/// The single reviewed process launch in this application.
#[allow(clippy::disallowed_types, clippy::disallowed_methods)]
fn launch(program: &Path, arguments: &[&OsStr]) -> io::Result<()> {
    let mut command = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Explorer needs the quotes around a path only, hence `raw_arg`. No shell is involved.
        for argument in arguments {
            command.raw_arg(argument);
        }
        command.spawn().map(drop)
    }
    // `status` reaps the short-lived `open` process.
    #[cfg(target_os = "macos")]
    {
        command.args(arguments).status().map(drop)
    }
}

#[cfg(test)]
mod tests;
