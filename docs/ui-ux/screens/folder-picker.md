# Folder picker

A modal "Choose folder" window over the main window. The app does not use the
system's file dialog
([ADR-0003](../../tech/decisions/adr-0003-in-app-folder-picker.md)).

## Layout

- The heading "Choose folder" and the current path.
- "Up", which is disabled at the top.
- A list of the subfolders, sorted by path. Links are not listed. If there is
  nothing to list, it says "No subfolders here." or shows the error with
  "Details". A folder that takes a while to read says "Reading…"; the buttons
  work meanwhile.
- "Choose this folder", the primary button, and "Close".

The window keeps its size from folder to folder. It is lower in a low main
window.

## Open and close

- Open: "Choose folder…" in the [main window](main-window.md) or "+" in the
  usual suspects panel. It starts at the current target.
- "Choose this folder" sets the target, or adds the folder to the usual
  suspects.
- "Close", Esc or a click outside changes nothing.
