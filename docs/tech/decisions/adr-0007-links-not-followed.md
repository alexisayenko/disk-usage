# ADR-0007: Links are not followed

Status: Accepted · 2026-12-23 · Task: none; macOS part
[task-0001](../../tasks/task-0001.md)

## Decision

A scan never enters a link below the scan root. A link is a symlink on macOS,
and anything with the reparse-point attribute on Windows (junctions, symlinks,
and other reparse points such as some cloud-synced items).

## Consequences

- A link cannot cause a loop or add its target's size.
- The status line reports every such entry as "Links not followed".
- A linked folder is left out of the tree on Windows. On macOS a symlink to a
  folder is listed as a file, with the size of the link itself.
- A file that is a link or reparse point stays listed and counted: with the
  size of the link on macOS, and with the length Windows reports for it.
- On Windows, a reparse-point folder such as a OneDrive folder may be left out
  entirely.
- The scan root itself is opened even if it is a link.

## Rationale and alternatives

Not recorded.
