# Architecture

One desktop process, built from a Cargo workspace of two crates. The app reads
a disk's total and free space with the `fs4` crate, as the standard library has
no call for it.

## Parts

| Path | Role |
| --- | --- |
| `scanner/src/lib.rs` | walks a folder tree, returns a tree of nodes |
| `app/src/main.rs` | window, toolbar, size tree, drive list |
| `app/src/table.rs` | column layout, bars, icons of the tree and side list |
| `app/src/palette.rs` | the dark and light colours |
| `app/src/style.rs` | text sizes, spacing |
| `app/src/icon.rs` | the application icon |
| `app/build.rs` | embeds `app/icon.ico` in the Windows executable |
| `app/src/about.rs` | the About window and the license text |
| `app/src/menu.rs` | the look of the toolbar menu and the right-click menus |
| `app/src/capture.rs` | catches a panic or error of a scan |
| `app/src/details.rs` | error notices and the Details window |
| `app/src/browser.rs` | in-app folder picker |
| `app/src/explorer.rs` | reveal in Explorer or Finder, open the three fixed web links |
| `app/src/sidebar.rs` | the usual suspects panel, its sizes and the jump to the tree |
| `app/src/suspects.rs` | the usual suspects list, the one written file |
| `app/src/tests.rs` | drives the whole window with made-up clicks and keys, without opening one |
| `scanner/tests/readonly_guard.rs` | guards the read-only rule |

## Scan data flow

1. The UI starts a thread that calls `scanner::scan(root, progress)`.
2. The scan builds a new rayon pool with 16 MiB worker stacks, because the
   recursion follows folder depth.
3. `Progress` holds atomic counters (files, folders, bytes, denied, errors,
   links skipped) and the cancel flag. The UI repaints every 100 ms while a
   scan runs.
4. The result comes back over a channel: the whole tree, or "cancelled" or an
   error. A panic is caught and becomes an error with its message and position
   ([ADR-0014](decisions/adr-0014-scan-errors-in-memory.md)). A cancelled scan
   returns no partial tree.

A scan of the usual suspects calls `scanner::scan_list` instead. It scans each
path as its own target, in order of resolved path, and leaves out one that an
earlier tree already holds, so nothing is counted twice.

After any scan the panel looks up each listed path in the new tree and keeps the
size it finds in memory. A path the tree should hold but does not is checked on
disk, metadata only, to tell a missing item from a skipped link.

The tree is held in memory only. Children are sorted by size, then name.

## Platform differences

| Part | Windows | macOS |
| --- | --- | --- |
| Drive list | drive letters that exist | `/`, then `/Volumes` folders |
| File size | logical length | allocated blocks |
| Boundaries | none beyond links | other devices, firmlinks |
| Link | reparse point | symlink |
| Reveal | `explorer.exe /select` | `/usr/bin/open -R` |
| Web links | `explorer.exe <address>` | `/usr/bin/open <address>` |

The drive list and reveal have Windows and macOS implementations only. The
drive list is read once, at start.

Decisions behind this: [`decisions/`](decisions/README.md).
