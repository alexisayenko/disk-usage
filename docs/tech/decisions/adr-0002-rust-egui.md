# ADR-0002: Rust with egui, in two crates

Status: Accepted · 2026-12-23 · Task: none (predates the task files)

## Decision

- Rust, as a Cargo workspace of two crates: `scanner` (library, parallel with
  rayon) and `app` (desktop UI, package `disk-usage`).
- UI: eframe/egui 0.38, with default features off and only `clipboard`,
  `default_fonts`, `glow` and egui's `monochrome_emoji_fonts` (the arrows of the
  tree) on, so eframe persistence and link opening are not compiled in.
- Windows builds use the MSVC toolchain.

## Consequences

- One UI codebase for Windows and macOS; the platform parts are the drive
  list, size accounting, scan boundaries and reveal. See
  [`../architecture.md`](../architecture.md).
- The guard test covers both crates (ADR-0001).

## Rationale and alternatives

Not recorded.
