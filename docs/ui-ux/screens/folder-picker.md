# Folder picker

A modal "Choose folder" window over the main window, in the style of the
[About](about-window.md) and [Details](details-window.md) windows.

## Layout

- The heading "Choose folder" and the current path, cut in the middle if long, with the
  full path in its tooltip.
- "Up" (disabled at the top).
- A framed list of the subfolders, sorted by path; links are not listed. In its place
  "No subfolders here.", or a read error with "Details".
- "Choose this folder", the filled primary button, and "Close".

The window keeps its size from folder to folder, and is lower in a low main window.

## Navigation

- In: "Choose folder…" in the [main window](main-window.md); it starts at
  the current target. "+" in the usual suspects panel opens it too.
- Out: "Choose this folder" sets the target, or adds the folder to the usual
  suspects; "Close", Esc or a click outside leaves both unchanged.

## Features

[Choose a target](../../product/features/target-choose.md),
[usual suspects](../../product/features/suspects-scan.md).

On macOS this screen has not been checked by hand.
