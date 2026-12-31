# ADR-0001: The app is strictly read-only

Status: Accepted · 2026-12-23 · Task: none (predates the task files)

## Context

The app walks whole drives. Being strictly read-only is a hard requirement
from the owner, stated in [`CLAUDE.md`](../../../CLAUDE.md#read-only-rule).

## Decision

No code path creates, writes, renames, moves or deletes files or folders, or
changes attributes or permissions. That includes settings, logs and caches.
There is no elevation, and no delete, clean-up or move feature.

## Enforcement

- `clippy.toml` lists disallowed methods and types; both crate roots `deny`
  those lints outside tests and `forbid(unsafe_code)`.
- `scanner/tests/readonly_guard.rs` scans the non-test sources for forbidden
  APIs, allows only listed `fs::` items and a single `Command::new`, and gives
  `app/src/suspects.rs` its three extra calls (see the amendment). It also
  checks that the guard attributes stay and that eframe persistence and `rfd`
  are absent from `app/Cargo.toml`.
- `scanner/src/tests.rs` compares a temporary tree before and after a scan.
- eframe runs with `persist_window: false`.

## Limits

- The guard and lints cover the `app` and `scanner` sources, not dependencies.
  The app turns on the clipboard support of `egui-winit` (the `arboard` crate)
  and leaves its link-opening support off. The app code uses no
  `egui::Hyperlink`. Its three web links are covered by
  [ADR-0013](adr-0013-three-fixed-web-addresses.md).
- Some `clippy.toml` entries name Windows-only symlink functions, so clippy on
  macOS warns that they are unreachable. The guard test still rejects
  `fs::symlink` through its `fs::` allowlist.
- The operating system may update access times, the graphics driver may keep
  its own cache, and Explorer and Finder are separate programs with full file
  operations. What the OS itself writes while the app runs was not checked.

## Alternatives

Not recorded.

## Amendment · 2026-12-23

The owner allowed one exception: the app may write one file, its own list of
usual suspects, and nothing else
([ADR-0008](adr-0008-usual-suspects-list.md),
[task-0011](../../tasks/task-0011.md)). The rest of the decision stands.
