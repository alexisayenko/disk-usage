# ADR-0005: Size accounting per OS

Status: Accepted · 2026-12-23 · Task: none; macOS part
[task-0001](../../tasks/task-0001.md)

## Decision

| OS | File size |
| --- | --- |
| Windows | logical length |
| macOS | allocated blocks × 512 |

A folder's size and file count are the sums over its children. Folder entries
themselves add nothing.

## Consequences

- Windows: compression, sparse files, cluster slack and cloud placeholders are
  not taken into account.
- macOS: a sparse file counts what it occupies. APFS clones are counted in
  full for each copy, and snapshots are not counted.
- Both: a hard-linked file is counted once per link.
- The two platforms can report different totals for the same files.

## Rationale and alternatives

Not recorded.
