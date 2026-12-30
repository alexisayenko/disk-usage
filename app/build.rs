//! Embeds the icon and the product name in the Windows executable.

fn main() -> std::io::Result<()> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=icon.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("icon.ico")
        .set("ProductName", "Disk Usage")
        .set("FileDescription", "Disk Usage")
        .compile()?;
    Ok(())
}
