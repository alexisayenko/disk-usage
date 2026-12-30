# Scan the usual suspects

The user can keep a list of places to check and scan only those.

- Right-click a name in the tree, then "Add to usual suspects". On a row that
  is part of a multiple selection, all selected rows are added.
- The "Usual suspects" panel on the left lists the saved paths, each as its
  name with the holding folder below; the tooltip gives the full path.
  Right-click one, then "Remove".
- The "?" beside the panel's heading says what the list is for, on hover and
  on click.
- "Copy list" copies all full paths to the clipboard as plain text, one per
  line, without quotes. It is disabled when the list is empty.
- "Scan suspects" scans only the listed folders and files. It is disabled when
  the list is empty or a scan is running; progress and "Cancel" work as for any
  [scan](target-scan.md).
- The tree has a root row "Usual suspects" and one row per path, labelled with
  its full path. Sizes, percentages, selection, keys and reveal work as usual.
- A path inside another listed path is shown only within it and counted once.
- A path that is gone shows "(not found)"; one that cannot be read shows
  "(access denied)" or "(cannot be read)". The rest are still scanned.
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
