use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

/// Only `/select` is ever passed: Explorer highlights the item and never opens or runs it.
fn select_argument(path: &Path) -> Option<OsString> {
    let quoted = path.as_os_str().encode_wide().any(|c| c == u16::from(b'"'));
    if quoted || !path.is_absolute() {
        return None;
    }
    let mut argument = OsString::from("/select,\"");
    argument.push(path);
    argument.push("\"");
    Some(argument)
}

/// The single reviewed process launch in this application.
#[allow(clippy::disallowed_types, clippy::disallowed_methods)]
pub fn reveal(path: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;

    let argument = select_argument(path).ok_or(io::ErrorKind::InvalidInput)?;
    let windows = std::env::var_os("SystemRoot").ok_or(io::ErrorKind::NotFound)?;
    // Explorer needs the quotes around the path only, hence `raw_arg`. No shell is involved.
    std::process::Command::new(Path::new(&windows).join("explorer.exe"))
        .raw_arg(argument)
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests;
