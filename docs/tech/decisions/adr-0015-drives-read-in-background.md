# ADR-0015: Drives and folders are read in the background

Status: Accepted · 2026-12-31 · Task: [task-0025](../../tasks/task-0025.md)

## Context

The drive list, the folders of the picker and the size of a scanned disk were
read on the thread that draws the window. A read from a disconnected network
drive or a sleeping disk can take many seconds, and the window would not react
for as long. The drive list was read only once, so a drive plugged in later never
appeared.

## Decision

- These reads run on their own threads and answer over a channel. The window
  shows what it knows and takes an answer when it comes.
- On Windows, each drive letter is checked on its own thread. A drive that has
  not answered yet keeps its last state and is not asked again.
- The drive list is read at start and each time it is opened.
- The first target is the system drive, as it is known without a look at the
  others. Before, it was the first drive in the list.
- The picker reads each folder on its own thread. An answer for a folder the user
  has left is dropped. "Reading…" shows after 0.2 seconds, so that it does not
  flash for fast folders.
- The disk size is read on the thread of the scan.

## Consequences

- A stuck drive does not hold up the window or the other drives.
- A read that hangs cannot be stopped. Its thread stays until the system answers
  or the app closes.
- A new drive can appear a moment after the list opens.
- Two reads stay on the drawing thread: the usual suspects list, and after a scan
  the metadata of a listed path that the scan should have reached but did not.

## Alternatives

- A time limit for each read: rejected, the standard library has none for these
  calls, so a thread would be needed anyway.
- A watcher for drive changes: rejected, it needs system calls outside the
  standard library, and reading the list when it opens is enough.