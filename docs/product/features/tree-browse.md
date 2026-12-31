# Browse the size tree

The user can open and close folders to find what takes up space.

## Rows

- The scanned folder is the first row and is already open.
- Each row has the name, the size, the share of the parent folder (bar and
  percent) and, for folders, the file count.
- The bar is exactly as long as the share. A share above zero but below 0.1%
  reads "<0.1%".
- Folders and files have different icons. A folder that could not be read is
  muted and says "(access denied)".
- Sizes use steps of 1024, labelled B, KB, MB, GB and TB.

## Selection

- Click anywhere on a row to select it.
- Shift-click selects a range. Ctrl-click (Cmd-click on macOS) adds or removes
  one row. Shift with Up or Down extends the range.
- With several rows selected, the status bar shows their total size and its
  share of the scan and of the disk. A row inside a selected folder is not
  counted twice.
- Closing a folder deselects the rows that it hides.

## Keys

- Up and Down move the selection.
- Right opens a folder, then steps into it.
- Left closes a folder, then steps to its parent.

See also: [size tree](../concepts/size-tree.md),
[main window](../../ui-ux/screens/main-window.md).
