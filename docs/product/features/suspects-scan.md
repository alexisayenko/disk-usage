# Scan the usual suspects

The user can keep a list of places to check and scan only those. The list is in
the "Usual suspects" panel on the left.

## Add and remove

- "+" opens the [folder picker](../../ui-ux/screens/folder-picker.md) to add a
  folder.
- Right-click a row in the tree, then "Add to usual suspects", to add a folder
  or file. If the row is part of a multiple selection, all selected rows are
  added.
- A path is listed only once. On Windows, upper and lower case do not matter.
- "×" on an entry, or right-click and "Remove", takes it off the list. The item
  on disk is not touched.
- The copy button copies all full paths as plain text, one per line, in the
  order of the file.

## Sizes in the panel

- Each entry shows the size from the latest scan that reached it. That can be a
  scan of the usual suspects, or of a drive or folder that holds the entry.
- Sizes are kept in memory until the app closes and are never saved.
- "–" means that the size is not known or the item cannot be read. "not found"
  means that a scan found the item gone.
- The largest entries come first, then the unknown, then the missing ones. The
  order in the file does not change.
- Click an entry to go to it in the tree. If the current tree does not have it,
  a hint says to use "Scan all".

## Scan all

- "Scan all" scans only the listed folders and files. It is disabled when the
  list is empty or a scan is running.
- The tree has the root row "Usual suspects" and one row per path: its name,
  then the folder that holds it.
- A path inside another listed path is shown only there and counted once.
- A missing path says "not found" and is not counted as an error. A path that
  cannot be read says "(access denied)" or "(cannot be read)". The rest are
  still scanned.
- A listed link to a folder is opened, as a scan target is. Links inside it are
  not followed.
- The line under the toolbar counts the paths instead of showing the disk,
  because the paths can be on several disks.
- The path field is emptied, so that it does not name a path that is not in the
  tree. If the scan is cancelled or fails, the earlier path comes back.

## The saved list

The list is kept between runs in one file, the only file that the app writes
([ADR-0008](../../tech/decisions/adr-0008-usual-suspects-list.md)). If the app
cannot read or save it, the panel says so, and "Details" gives the file and the
error.

Screen: [main window](../../ui-ux/screens/main-window.md).
