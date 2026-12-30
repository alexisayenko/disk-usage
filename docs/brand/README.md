# Brand

The name and the mark are decided; the typeface and wordmark are not.

Folder-specific applications (favicon, web splash, social cards,
app icons, store screenshots) are derived from the mark and
live alongside the code that consumes them — under the relevant
code folder, not here.

For how brand applies to shipped UI (type scale, motion timings,
color-use rules, popup patterns, copy conventions), see
[`../ui-ux/style-guide.md`](../ui-ux/style-guide.md). This file
owns identity / spirit; the style guide operationalizes it.

## Section-local glossary

- **Mark** — the graphic-only identity element. Lives in this
  folder as the source of truth (e.g. `mark.svg` / `mark.png`)
  once chosen.
- **Wordmark** — text-only logo (the product's name set in a
  chosen typeface).
- **Logo** — full lockup of mark + wordmark.
- **Application** — the mark used inside another artifact (a
  favicon, an app icon, a splash screen). Lives with the
  platform that consumes it.
- **Variant** — alternate treatment of the same application
  (e.g. light/dark favicon).

## Current state

- **Name**: "Disk Usage", decided 2026-12-30 (window title and package
  `disk-usage`). See [Names considered](#names-considered).
- **Visual direction**: Not decided.
  - **Palette**: One Dark and Nord Snow Storm in the app
    ([ADR-0009](../tech/decisions/adr-0009-two-code-defined-themes.md)).
  - **Texture**: Not decided.
  - **Typography**: egui default fonts; no brand typeface decided.
  - **Mark**: [`mark.svg`](mark.svg), a blue folder on a navy tile with a
    capsule in it: white for used space, green for free space.
- **Domain**: n/a, no domain.
- **Wordmark / logo**: Not decided.

## Where applications live

Cross-folder assets (mark sources, font licenses) live here.
Per-folder applications live with their code.

| Where it appears | Location |
| --- | --- |
| Window, taskbar and About icon | Drawn by `app/src/icon.rs` |
| `.exe` file icon | `app/icon.ico` (16 to 256 pixels), embedded by `app/build.rs` |
| macOS file icon | None: the release is a bare binary, not an app bundle |

After a change to the mark, update `app/src/icon.rs`, run
`cargo test -p disk-usage export -- --ignored --nocapture` and copy the file it
names over `app/icon.ico`. Tests fail while the three differ.

## Names considered

| Name | Verdict |
| --- | --- |
| Disk Usage | Kept (2026-12-30) |
| FolderWeight | Considered as an alternative, not adopted |

Why not FolderWeight: a free Mac disk analyzer of that name,
[FolderWeight: Disk Analyzer](https://apps.apple.com/us/app/folderweight-disk-analyzer/id6829554579),
was released on the Mac App Store on 2026-12-19, and several small GitHub
projects use similar names. As of 2026-12-30 the crates.io and Homebrew names
and folderweight.com, .app and .dev looked unregistered. Trademarks were not
checked.

Distribution is GitHub releases only for now, with no Mac App Store release.

## Open questions

- Typeface and wordmark are not decided.
