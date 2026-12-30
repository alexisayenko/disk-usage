# Disk Usage

## Overview

A small TreeSize-like viewer for Windows 11 and macOS, written in Rust with egui.

<p>
  <img src="docs/images/main-light.png" width="49%" alt="The main window in the light theme: a folder tree with sizes, share bars and file counts, and the usual suspects list on the left">
  <img src="docs/images/main-dark.png" width="49%" alt="The same window in the dark theme">
</p>

Light and dark themes; the folders in the pictures are made up.

- `scanner`: parallel directory scanner library.
- `app`: desktop UI (package `disk-usage`).

[Release v0.3.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.3.0)
has an unsigned Windows build (x64, `disk-usage-0.3.0-windows-x64.zip`). The
latest macOS build (Apple silicon, tar.gz) is in
[v0.2.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.2.0).

## Disclaimer

Provided "as is", without warranty of any kind. The author accepts no liability for any damage or
data loss. This software was written by AI and may contain errors.

## License

[MIT](LICENSE). Copyright (c) 2026 Alex Isayenko.

## Build

On Windows, requires Rust (MSVC toolchain) and the Visual Studio C++ build
tools.

    cargo test
    cargo clippy --all-targets
    cargo build --release

The executable is `target\release\disk-usage.exe`.

On macOS, with Rust installed (`brew install rust`):

    cargo build --release
    ./target/release/disk-usage

## Read-only guarantee

The application writes one file, its own list of "usual suspects", and nothing else. It never
creates, writes, renames, moves or deletes any other file or folder, never changes attributes or
permissions, stores no settings, logs or caches, and does not request elevation. Scanning only lists
directories and reads metadata.

The list holds the paths the user added with "+" or "Add to usual suspects", one per line in UTF-8:

- macOS: `~/Library/Application Support/disk-usage/suspects.txt`
- Windows: `%APPDATA%\disk-usage\suspects.txt`

It and its `disk-usage` folder are written only when the user adds or removes an entry
([ADR-0008](docs/tech/decisions/adr-0008-usual-suspects-list.md)). "Open in Explorer" only selects the
item (`explorer.exe /select`); it never opens or runs it. On macOS, "Reveal in Finder" likewise only
reveals it (`/usr/bin/open -R`). The only other thing started is the
default browser, when you click a link in About: it opens one of three fixed addresses, the
repository and the sites of the two themes
([ADR-0013](docs/tech/decisions/adr-0013-three-fixed-web-addresses.md)). Folders are chosen with an in-app picker, because the native Windows
dialog can modify files.

Enforced by `clippy.toml`, `deny` and `forbid(unsafe_code)` attributes, and the tests in
`scanner/tests/readonly_guard.rs` and `scanner/src/tests.rs`.

Outside the application's control: Windows may update last-access times, the graphics driver may
keep its own cache, and Explorer is a separate program with full file operations.

## Notes

- On Windows, sizes are logical file sizes, not size on disk: compression, sparse files, cluster
  slack and cloud placeholders are not taken into account.
- On macOS, sizes are allocated blocks. APFS clones are counted in full for each copy, and
  snapshots are not counted.
- Hard-linked files are counted once per link.
- On macOS, other mounted volumes inside the scanned folder are not entered (pick one to scan it),
  and firmlinked folders such as `/Users` are counted once.
- Junctions, directory symlinks and other directory reparse points are never entered. This can
  include cloud-synced folders such as OneDrive. Symlinks are not followed on macOS either.
- Items that cannot be opened are counted and reported. The exact text of an error is behind
  "Details"; it is kept in memory only.

## Structure

### Top-level layout

The tree below is the general convention. This project's code folders are
`scanner/` and `app/`, with the Cargo workspace files and `clippy.toml` at
the root.

Folders sort first (alphabetically), then files — VS Code
default.

```text
project-root/
├── archive/                              # obsolete code + docs (single graveyard)
├── docs/                                 # project-level strategy + documentation
├── scripts/                              # cross-cutting build tooling
├── mobile/                               # mobile app (example name)
├── web/                                  # web app or static site (example name)
├── <shared-infra>/                       # e.g. supabase/, prisma/, infra/
├── AGENTS.md                             # mirror of CLAUDE.md for other agents (kept in step)
├── CLAUDE.md                             # agent-specific guidance (kept in step with AGENTS.md)
├── README.md                             # this file — entry point + structure
└── LICENSE                               # license
```

**Don't pre-create empty folders.** Add a folder on the day a
second code folder, archived artifact, or per-folder doc
actually lands — not before. See
[`docs/README.md#section-file-folder`](docs/README.md#section-file-folder)
for the same rule applied inside `docs/`.

### Naming

| Convention | Example | Why |
| --- | --- | --- |
| `kebab-case.md` for documents | `branding.md`, `task-0001.md` | Reads as prose; case-safe across OSes |
| Lowercase folders | `docs/`, `scripts/`, `archive/` | Matches URL paths; case-safe |
| `UPPERCASE.md` only for conventionally recognized files | `README.md`, `CLAUDE.md`, `AGENTS.md`, `LICENSE`, `CHANGELOG.md` | Don't invent new uppercase files |

Code folders use their natural name (`mobile/`, `web/`,
`workers/`); see [Overview](#overview).

### Infra at root

Folders sit unprefixed at the root when they apply across the
project:

- **`docs/`** — strategy, product, business, brand
- **`scripts/`** — cross-cutting build tooling (e.g. release-note
  fan-out from `docs/` to multiple code folders)
- **`<shared-infra>/`** — shared backend / infrastructure used
  by multiple code folders (e.g. `supabase/`, `prisma/`,
  `infra/`)

If a script or config touches one code folder only, it lives
with that folder, not at root.

### Ad-hoc root files

Some root files are created on demand, not scaffolded:

- `HANDOVER.md` — open work deferred between sessions. Create
  when you have items to defer; delete when they're all resolved.
  Not a living doc.

### Archive

Single root `archive/` folder for obsolete code and docs. A
`docs/` subfolder inside holds obsolete documentation.

```text
archive/
├── docs/                       # obsolete project-level docs
│   └── <old-doc>.md
└── <old-folder>/               # obsolete code (e.g. v1 prototype)
```

A folder belongs in `archive/` when it **no longer ships**.
Before archiving code, extract any worthwhile lessons or
decisions into `archive/docs/` — code in archive rots; docs
survive.

`archive/` doesn't exist by default. Create on first retirement.

## Documentation

See [`docs/README.md`](docs/README.md) for:

- Why this folder is called `docs/` and not `specs/`
- Product overview
- Guiding principle: strategy at root vs per-folder
- Top-level glossary + the four-level chain (concept → feature →
  screen → journey)
- Concerns (`C1, C2, …`) — cross-cutting work axes that span
  sections; catalogued in [`docs/concerns.md`](docs/concerns.md)
- Entry-doc convention (`<section>/README.md` pattern)
- The `docs/` subtree map and what lives where
- The `Section, file, folder` rule (start small, extract on growth)
- Docs change with code (same commit)
- Per-folder `<folder>/docs/` policy
- CI/CD playbook in [`docs/tech/ci-cd.md`](docs/tech/ci-cd.md)
- Multi-product split (rare)
