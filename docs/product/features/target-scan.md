# Scan a target

The user can scan the chosen drive or folder, watch progress and cancel.

- "Scan" is available when the path is absolute and no scan is running.
- Progress shows folders, files, size and, if any, the items that
  couldn't be opened so far.
- "Cancel" stops the scan; no partial result is shown. The window is ready
  again at once, while the scan threads wind down in the background.
- When done, the line under the toolbar gives the disk's used and free space,
  with a bar. The status bar at the bottom gives the total size, file count,
  time and, unless zero, the items that couldn't be opened, links skipped and
  other errors.
- After a scan of a whole drive, the used space that couldn't be scanned (used
  minus scanned) is shown, if it is at least 1 GB and 1% of the used space. The
  tooltip lists possible causes; the app does not know which apply.
- A target that cannot be read gives "Cannot scan: ...". An unexpected failure
  gives "The scan stopped because of an error. Try again."
- "Details" beside either shows the exact error with the version, system and
  scanned path, to select or copy. A new scan clears it
  ([ADR-0014](../../tech/decisions/adr-0014-scan-errors-in-memory.md)).

Concepts: [scan target](../concepts/scan-target.md),
[size tree](../concepts/size-tree.md). Screen:
[main window](../../ui-ux/screens/main-window.md).

## Related tasks

- [task-0001](../../tasks/task-0001.md) — sizes and boundaries on macOS.
- [task-0015](../../tasks/task-0015.md) — usage bar and unseen space.
- [task-0019](../../tasks/task-0019.md) — error details.
