# Brand

- **Name:** "Disk Usage", decided on 2026-12-30. The package is `disk-usage`.
- **Mark:** [`mark.svg`](mark.svg), a blue folder with no background. The capsule
  on the folder is white for used space and green for free space.
- **Colors and fonts in the app:** see the
  [style guide](../ui-ux/style-guide.md).
- **Not decided:** a brand typeface and a wordmark.
- **Domain:** none.

## Where the mark is used

| Place | Source |
| --- | --- |
| Window, taskbar and About icon | Drawn by `app/src/icon.rs` |
| Icon of the `.exe` file | `app/icon.ico` (16 to 256 pixels), embedded by `app/build.rs` |
| Icon of the macOS file | None, because the release is a plain program and not an app bundle |

To change the mark:

1. Change `mark.svg` and `app/src/icon.rs`.
2. Run `cargo test -p disk-usage export -- --ignored --nocapture`. It writes a
   new icon to the temporary folder and prints its path.
3. Copy that file over `app/icon.ico`.

Tests fail while the three files differ
([ADR-0012](../tech/decisions/adr-0012-icon-in-code-and-exe.md)).

## Names considered

| Name | Verdict |
| --- | --- |
| Disk Usage | Kept (2026-12-30) |
| FolderWeight | Considered, not adopted |

Why not FolderWeight: a free Mac disk analyzer with that name,
[FolderWeight: Disk Analyzer](https://apps.apple.com/us/app/folderweight-disk-analyzer/id6829554579),
came out on the Mac App Store on 2026-12-19. Several small GitHub projects also
use similar names. On 2026-12-30 the name looked free on crates.io and Homebrew,
and so did folderweight.com, .app and .dev. Trademarks were not checked.

The app is released on GitHub only, with no Mac App Store release for now.
