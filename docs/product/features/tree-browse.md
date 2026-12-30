# Browse the size tree

The user can open and close folders to find what takes up space.

- The scanned root is shown first, already expanded. Its path is cut in the middle
  if long, so that the scanned folder stays visible; the tooltip gives the full path.
- Each row has the name, size, share of the parent folder (bar and percent) and
  file count, under column titles that stay in place while scrolling.
- The bar is as long as the share, with no minimum; a share below 0.1% reads
  "<0.1%", here and wherever a percentage is shown; only zero reads "0.0%". Files leave the file count empty.
- Clicking anywhere on a row selects it and highlights the whole row.
- Shift-click selects a range of rows; Cmd-click (Ctrl-click on Windows)
  adds or removes one. Shift with Up or Down extends the range.
- With several rows selected, a bar at the bottom shows their total size and
  its share of the scan ("% of scan") and of the disk. A row inside a selected folder is not
  added twice, and rows hidden by closing a folder are deselected.
- Up and Down move the selection. Right opens a folder, then steps into it;
  Left closes it, then steps to its parent.
- Folders and files have different icons. Rows that could not be read are
  muted and say so, e.g. "(access denied)".
- Sizes use steps of 1024, labelled B, KB, MB, GB and TB.

Concept: [size tree](../concepts/size-tree.md). Screen:
[main window](../../ui-ux/screens/main-window.md).

## Related tasks

- [task-0001](../../tasks/task-0001.md) — path separator on macOS.
- [task-0015](../../tasks/task-0015.md) — columns, icons, percent.
- [task-0021](../../tasks/task-0021.md) — column widths.
- [task-0024](../../tasks/task-0024.md) — tiny shares, root path, fast clicks.
