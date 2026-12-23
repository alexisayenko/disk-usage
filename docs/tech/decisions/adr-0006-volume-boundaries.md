# ADR-0006: macOS volume and firmlink boundaries

Status: Accepted · 2026-12-23 · Task:
[task-0001](../../tasks/task-0001.md)

## Context

On macOS, other volumes are mounted inside the folder tree, and firmlinked
folders are reachable by two paths (`/Users` and
`/System/Volumes/Data/Users` are one folder). Following both would add other
disks to a total or count a folder twice.

## Decision

A scan does not enter:

- a folder whose device id differs from that of the scan root;
- a folder under `/System/Volumes/Data` when its short path is inside the scan
  root and is the same folder (same device and inode). The short path is the
  one scanned.

## Consequences

- Mounted disks and disk images are not added to a total; scan one by picking
  it in the drive list.
- A scan of `/System/Volumes/Data` still enters its `Users`.
- The startup system and data volumes are scanned together: they reported the
  same device id on the development Mac. Other macOS versions: not verified.
- Windows has no such rule in code; mounted folders there are reparse points,
  which are never entered (ADR-0007).
