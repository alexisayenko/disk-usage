# ADR-0004: One process launch, reveal only

Status: Accepted · 2026-12-23 · Task: none; macOS part
[task-0001](../../tasks/task-0001.md)

[ADR-0011](adr-0011-open-repository-link.md) and
[ADR-0013](adr-0013-three-fixed-web-addresses.md) add three fixed web addresses,
opened from the About window.

## Context

The user needs to get from the size tree to the item itself, while the app
changes nothing (ADR-0001) and runs nothing it shows.

## Decision

`app/src/explorer.rs` holds the only process launch in the app code. No shell
is involved, and only absolute paths are accepted.

| OS | Label | Command |
| --- | --- | --- |
| Windows | Open in Explorer | `%SystemRoot%\explorer.exe /select,"<path>"` |
| macOS | Reveal in Finder | `/usr/bin/open -R <path>` |

- Windows: the path is quoted with `raw_arg`, because Explorer needs the
  quotes around the path only; a path containing a quote is rejected.
- macOS: the app waits for the short-lived `open` process so it is reaped.
  Its exit status is not checked.

## Consequences

- The item is selected, never opened or run.
- A failure to start the program is shown below the status bar. On macOS, `open`
  starting and then failing is not reported.
- The guard test allows exactly one `Command::new`.
