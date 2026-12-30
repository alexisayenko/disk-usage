# Scan the usual suspects

The user can keep a list of places to check and scan only those.

- "+" in the "Usual suspects" panel on the left opens the
  [folder picker](../../ui-ux/screens/folder-picker.md) to add a folder.
- Right-click a row in the tree, then "Add to usual suspects", to add a folder
  or file. On a row that is part of a multiple selection, all selected rows are
  added.
- A path that is already listed is not added again; the panel says "Already in
  the list." On Windows, upper and lower case do not matter.
- The panel lists each path as its name and size, with the holding folder below.
  A long folder path is cut in the middle, so that its last parts stay visible;
  the tooltip gives the full path, beside the panel so that no entry is covered.
- The size is what the latest scan that reached the path found: a scan of the
  usual suspects, or of a drive or folder that holds it. It is kept in memory
  until the app closes, never saved. "–" means not known, or that it cannot be
  read; "not found" means that a scan found it gone.
- The largest come first, then the unknown, then the missing ones. This does not
  change the order in the file.
- Click an entry to go to it in the tree: the folders above it open, and its row
  is selected and scrolled into view. If the current tree does not have it, a
  hint says to use "Scan all".
- "×" on an entry, or right-click and "Remove", takes it off the list. The item
  itself is not touched. "×" shows under the pointer and on keyboard focus.
- The "?" beside the panel's heading says what the list is for, on hover and
  on click.
- The copy icon copies all full paths to the clipboard as plain text, one per
  line in the order of the file, without quotes. It is disabled when the list is
  empty.
- "Scan all" scans only the listed folders and files. It is disabled when
  the list is empty or a scan is running; progress and "Cancel" work as for any
  [scan](target-scan.md).
- The tree has a root row "Usual suspects" and one row per path: its name, then
  its holding folder, muted and cut in the middle if long. The tooltip gives the
  full path. Sizes, percentages, selection, keys and reveal work as usual.
- The path field is emptied and reads "Showing usual suspects. Type a path to
  scan it instead." until a path is typed or picked. If the scan is cancelled or
  fails, the earlier path comes back.
- A path inside another listed path is shown only within it and counted once.
- A path that is gone is muted, with "not found" as its size and no bar, percent
  or file count. It is not counted as an error in the status bar. One that
  cannot be read shows "(access denied)" or "(cannot be read)". The rest are
  still scanned.
- A listed link to a folder is opened, as a scan target is; links inside are
  not followed.
- The line under the toolbar gives how many paths are listed, inside another and not
  found, in place of the disk's use, because the paths can be on several disks.
- The list is kept between runs in one file
  ([ADR-0008](../../tech/decisions/adr-0008-usual-suspects-list.md)). A
  failure shows "Couldn't read the usual suspects list." or "Couldn't save the
  usual suspects list." in the panel; "Details" gives the file and the error.

Concepts: [scan target](../concepts/scan-target.md),
[size tree](../concepts/size-tree.md). Screen:
[main window](../../ui-ux/screens/main-window.md).

## Related tasks

- [task-0011](../../tasks/task-0011.md) — first version.
- [task-0015](../../tasks/task-0015.md) — panel layout and "Copy list".
- [task-0020](../../tasks/task-0020.md) — sizes, jump to the tree, "+" and "×".
- [task-0021](../../tasks/task-0021.md) — names first, missing paths, path field.
- [task-0024](../../tasks/task-0024.md) — place of the tooltip.
