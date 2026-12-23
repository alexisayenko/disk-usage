# ADR-0008: One written file, the usual suspects list

Status: Accepted · 2026-12-23 · Task:
[task-0011](../../tasks/task-0011.md)

## Context

The user wants to keep the places that tend to grow and scan only them next
time. That needs a list that outlives the app, which
[ADR-0001](adr-0001-read-only.md) forbids. The owner chose to allow an
exception: the app may write this one file and nothing else.

## Decision

`app/src/suspects.rs` is the only code that writes. It can create the
`disk-usage` folder and the file `suspects.txt` inside it:

| OS | File |
| --- | --- |
| macOS | `~/Library/Application Support/disk-usage/suspects.txt` |
| Windows | `%APPDATA%\disk-usage\suspects.txt` |

- UTF-8, one absolute path per line.
- Written only when the user adds or removes an entry, and only if that
  changes the list.
- The file is read again before every change. If it cannot be read, or a line
  is not an absolute path, nothing is written and the error is shown.
- The config folder that holds `disk-usage` is never created.
- A `suspects.txt` that is a link is not written through.

## Enforcement

- The module builds the file's location itself; outside tests no caller can
  give it another.
- The lint allowance is on its one writing function.
- `scanner/tests/readonly_guard.rs` permits this module one call each to
  create the folder, write the file and read it, and keeps every other check.

## Consequences

- The file is rewritten in place, not through a temporary file, so that no
  second file is ever created. A crash or a full disk during a write can lose
  the list.
- Two running copies can each change the list; a change is applied to what is
  on disk at that moment.
- A path that is not valid Unicode, or contains a line break, cannot be added.

## Alternatives

eframe persistence stays off: it would store window state and more in files
the app code does not control.
