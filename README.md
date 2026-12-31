# Disk Usage

A small, read-only viewer that shows which folders and files take up disk
space. It runs on Windows 11 and macOS and is written in Rust with egui.

<p>
  <img src="docs/images/main-light.png" width="49%" alt="The main window in the light theme: a folder tree with sizes, share bars and file counts, and the usual suspects list on the left">
  <img src="docs/images/main-dark.png" width="49%" alt="The same window in the dark theme">
</p>

The folders in the pictures are made up.

## Features

- Scan a drive or a folder, and cancel at any time.
- Browse the folder tree, largest items first, with sizes and shares.
- See how full the disk is.
- Show an item in Explorer or Finder, or copy its full path.
- Keep a list of "usual suspects", the places that often fill up, and scan only
  those.
- Light and dark themes.

## Download and run

There is no installer. Unpack the archive and start the program.

The builds are not signed and few people have downloaded them yet, so your system
may warn about them or block them:

- **Windows SmartScreen** ("Windows protected your PC"): if you downloaded the
  file from the release page below, click "More info", then "Run anyway".
- **Antivirus programs** may remove the program because it is rarely seen.
  Symantec calls this `WS.Reputation.1`. It is a rating of how known a file is,
  not a virus found in it.
- **macOS** may refuse to open the program.

If you do not want to run an unsigned file, [build the app yourself](#build).

| System | Latest build |
| --- | --- |
| Windows 11 (x64) | [v0.4.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.4.0), `disk-usage-0.4.0-windows-x64.zip` |
| macOS (Apple silicon) | [v0.4.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.4.0), `disk-usage-0.4.0-macos-arm64.tar.gz` |

The macOS build of v0.4.0 passes the automated tests but has not been tried by
hand.

## Build

You need Rust. On Windows, use the MSVC toolchain and install the Visual Studio
C++ build tools.

```sh
cargo build --release
```

The program is `target\release\disk-usage.exe` on Windows and
`target/release/disk-usage` on macOS.

Before you finish a change, run `cargo test` and `cargo clippy --all-targets`.

## Read-only promise

The app never creates, writes, renames, moves or deletes your files or folders.
It never changes attributes or permissions, and never asks for administrator
rights. It stores no settings, logs or caches. A scan only lists folders and
reads metadata, never the contents of files.

There is one exception: the app writes its own list of usual suspects, and only
when you add or remove an entry. The list is a text file with one path per line:

- Windows: `%APPDATA%\disk-usage\suspects.txt`
- macOS: `~/Library/Application Support/disk-usage/suspects.txt`

The app starts other programs in two cases only:

- "Open in Explorer" or "Reveal in Finder" selects an item. It never opens or
  runs the item.
- A link in the About window opens one of
  [three fixed web addresses](docs/tech/decisions/adr-0013-three-fixed-web-addresses.md)
  in your browser.

Some things are outside the app's control. Windows may update last-access times,
the graphics driver may keep its own cache, and Explorer and Finder can change
files when you use them.

How the code enforces this:
[ADR-0001](docs/tech/decisions/adr-0001-read-only.md) and
[ADR-0008](docs/tech/decisions/adr-0008-usual-suspects-list.md).

## What the sizes mean

- Windows shows the logical file size. macOS shows the space allocated on disk.
  Details: [ADR-0005](docs/tech/decisions/adr-0005-size-accounting.md).
- Links are not followed. On Windows this can leave out cloud folders such as
  OneDrive. Details:
  [ADR-0007](docs/tech/decisions/adr-0007-links-not-followed.md).
- On macOS, a scan does not enter other mounted disks. Details:
  [ADR-0006](docs/tech/decisions/adr-0006-volume-boundaries.md).
- Items that cannot be opened are counted and reported.

## Documentation

See [`docs/`](docs/README.md).

## Disclaimer

Provided "as is", without warranty of any kind. The author accepts no liability for any damage or
data loss. This software was written by AI and may contain errors.

## License

[MIT](LICENSE). Copyright (c) 2026 Alex Isayenko.
