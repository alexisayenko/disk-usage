# Architecture

One desktop process, built with Rust, eframe/egui and rayon. The Cargo workspace
has two crates: `scanner`, a library that scans folders in parallel, and `app`,
the desktop UI (package `disk-usage`). The reasons are in the
[decisions](decisions/README.md).

## Source files

| Path | Role |
| --- | --- |
| `scanner/src/lib.rs` | Walks folders and returns a tree of nodes |
| `scanner/tests/readonly_guard.rs` | Fails when code breaks the read-only rule |
| `app/src/main.rs` | Main window: toolbar, size tree, status bar |
| `app/src/summary.rs` | Result of a finished scan and the texts that sum it up |
| `app/src/format.rs` | Counts and sizes as text |
| `app/src/table.rs` | Columns, bars and icons of the tree; cutting of long paths |
| `app/src/sidebar.rs` | Usual suspects panel, its sizes and the jump to the tree |
| `app/src/suspects.rs` | Reads and writes the usual suspects list, the only written file |
| `app/src/drives.rs` | Reads the drive list in the background |
| `app/src/browser.rs` | Folder picker; reads folders in the background |
| `app/src/about.rs` | About window and license text |
| `app/src/details.rs` | Error messages and the Details window |
| `app/src/capture.rs` | Runs a scan and catches its panic or error |
| `app/src/explorer.rs` | Starts Explorer, Finder or the browser; the only process launch |
| `app/src/menu.rs` | Look of all menus |
| `app/src/palette.rs` | Colors of both themes |
| `app/src/style.rs` | Text sizes, spacing, the primary button |
| `app/src/icon.rs` | Draws the app icon |
| `app/build.rs` | Puts `app/icon.ico` into the Windows program |
| `app/src/tests.rs` | Drives the whole window with simulated input, without opening it |

## Scan

1. The UI starts a thread that calls `scanner::scan`.
2. The scan makes its own rayon thread pool. Its threads have 16 MiB stacks,
   because the recursion goes as deep as the folders do.
3. `Progress` holds counters and the cancel flag, which both sides can use at
   the same time. The UI redraws every 100 ms while a scan runs.
4. For a drive or folder, the same thread then reads the total and free space
   of its disk.
5. The result comes back over a channel: the whole tree with the disk space,
   "cancelled" or an error. A panic becomes an error
   ([ADR-0014](decisions/adr-0014-scan-errors-in-memory.md)).

"Scan all" calls `scanner::scan_list` instead. It scans each listed path as its
own target and leaves out a path that an earlier tree already holds, so nothing
is counted twice.

After any scan, the panel looks up each listed path in the new tree. If a path
should be there but is not, the app checks its metadata on disk, to tell a
missing item from a skipped link.

The `fs4` crate reads the disk's total and free space, as the Rust standard
library cannot.

A new scan frees the old tree on its own thread, as a large one takes a while.
When the app closes, the tree is left to the system.

## Drives and folders

A slow or disconnected drive must not freeze the window, so these are read on
threads that answer over a channel
([ADR-0015](decisions/adr-0015-drives-read-in-background.md)):

- The drive list is read at start and each time "Drives" is opened. On Windows
  each drive letter has its own thread, so a stuck drive does not hold up the
  others. Until a drive answers, the list keeps what it knew about it, and that
  drive is not asked again.
- Each folder in the folder picker has its own thread. An answer for a folder
  the user has left is dropped.

At start the app knows only the system drive, which is also the first target.

## Platform differences

| Part | Windows | macOS |
| --- | --- | --- |
| Drive list | Drive letters that exist | `/`, then the folders in `/Volumes` |
| File size | Logical length | Allocated blocks |
| Not entered | Links | Links, other devices, second paths to one folder (firmlinks) |
| Link | Reparse point | Symlink |
| Reveal | `explorer.exe /select` | `/usr/bin/open -R` |
| Web links | `explorer.exe <address>` | `/usr/bin/open <address>` |

The app does not build for other systems.

## Known gaps

- The current UI has not been checked by hand on macOS.
- After a scan, the window still waits for the metadata of a listed path that the
  scan should have reached but did not. On a slow drive this can take a while.
- On macOS, the app does not notice when `open` starts but then fails
  ([ADR-0004](decisions/adr-0004-reveal-only-process-launch.md)).
- On a Windows drive letter made with `subst`, the disk line says "Disk: size
  unknown" ([test results](../test-plans/results-2026-12-30.md#findings)).
- With "Light" or "Dark" chosen, the title bar may go back to the system's
  colors when a system setting changes
  ([task-0024](../tasks/task-0024.md)).
