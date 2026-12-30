# Folder picker

A floating "Choose folder" window inside the main window.

## Layout

- The current folder path.
- "Up" (disabled at the top) and "Choose this folder".
- A read error with "Details", if the folder cannot be listed.
- The subfolders, sorted by path; links are not listed.

## Navigation

- In: "Choose folder…" in the [main window](main-window.md); it starts at
  the current target. "+" in the usual suspects panel opens it too.
- Out: "Choose this folder" sets the target, or adds the folder to the usual
  suspects; the close button leaves it
  unchanged; "Scan" and "Scan all" also close the picker.

## Features

[Choose a target](../../product/features/target-choose.md),
[usual suspects](../../product/features/suspects-scan.md).

On macOS this screen has not been checked by hand.
