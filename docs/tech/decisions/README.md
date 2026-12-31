# Decisions

Architecture decision records (ADRs), one file per decision:
`adr-NNNN-<slug>.md`.

- Each record starts with a status line: status, date and task.
- Do not rewrite an accepted decision. Record a later change as a dated
  amendment in the same file, or in a new ADR that both files link to.
- Do not delete or renumber a record.

Records 0001 to 0007 were written on 2026-12-23 from the code, its comments and
the project instructions. Where no reason or alternative was written down, they
say "not recorded".

| ADR | Decision | Status |
| --- | --- | --- |
| [0001](adr-0001-read-only.md) | The app is strictly read-only | Accepted |
| [0002](adr-0002-rust-egui.md) | Rust with egui, two crates | Accepted |
| [0003](adr-0003-in-app-folder-picker.md) | In-app folder picker | Accepted |
| [0004](adr-0004-reveal-only-process-launch.md) | One process launch, reveal only | Accepted |
| [0005](adr-0005-size-accounting.md) | Size accounting per OS | Accepted |
| [0006](adr-0006-volume-boundaries.md) | macOS volume and firmlink boundaries | Accepted |
| [0007](adr-0007-links-not-followed.md) | Links are not followed | Accepted |
| [0008](adr-0008-usual-suspects-list.md) | One written file, the usual suspects list | Accepted |
| [0009](adr-0009-two-code-defined-themes.md) | Two code-defined themes, choice not saved | Accepted |
| [0010](adr-0010-mit-license.md) | MIT license | Accepted |
| [0011](adr-0011-open-repository-link.md) | The About window opens the repository address | Accepted, amended by 0013 |
| [0012](adr-0012-icon-in-code-and-exe.md) | One mark, drawn in code and embedded in the .exe | Accepted |
| [0013](adr-0013-three-fixed-web-addresses.md) | The About window opens three fixed addresses | Accepted |
| [0014](adr-0014-scan-errors-in-memory.md) | Exact errors are kept in memory and shown on request | Accepted |
| [0015](adr-0015-drives-read-in-background.md) | Drives and folders are read in the background | Accepted |
