# Architecture

One desktop process, built from a Cargo workspace of two crates.

## Parts

| Path | Role |
| --- | --- |
| `scanner/src/lib.rs` | walks a folder tree, returns a tree of nodes |
| `app/src/main.rs` | window, toolbar, size tree, drive list |
| `app/src/browser.rs` | in-app folder picker |
| `app/src/explorer.rs` | reveal in Explorer or Finder |
| `scanner/tests/readonly_guard.rs` | guards the read-only rule |

## Scan data flow

1. The UI starts a thread that calls `scanner::scan(root, progress)`.
2. The scan builds a new rayon pool with 16 MiB worker stacks, because the
   recursion follows folder depth.
3. `Progress` holds atomic counters (files, folders, bytes, denied, errors,
   links skipped) and the cancel flag. The UI repaints every 100 ms while a
   scan runs.
4. The result comes back over a channel: the whole tree, or "cancelled" or an
   error. A cancelled scan returns no partial tree.

The tree is held in memory only. Children are sorted by size, then name.

## Platform differences

| Part | Windows | macOS |
| --- | --- | --- |
| Drive list | drive letters that exist | `/`, then `/Volumes` folders |
| File size | logical length | allocated blocks |
| Boundaries | none beyond links | other devices, firmlinks |
| Link | reparse point | symlink |
| Reveal | `explorer.exe /select` | `/usr/bin/open -R` |

The drive list and reveal have Windows and macOS implementations only. The
drive list is read once, at start.

Decisions behind this: [`decisions/`](decisions/README.md).
