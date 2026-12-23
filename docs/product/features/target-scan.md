# Scan a target

The user can scan the chosen drive or folder, watch progress and cancel.

- "Scan" is available when the path is absolute and no scan is running.
- Progress shows folders, files, size and the access-denied count so far.
- "Cancel" stops the scan; no partial result is shown. The window is ready
  again at once, while the scan threads wind down in the background.
- When done, the status line gives the total size, file count, access-denied
  and other error counts, and links not followed.
- A target that cannot be read gives "Cannot scan: ...".

Concepts: [scan target](../concepts/scan-target.md),
[size tree](../concepts/size-tree.md). Screen:
[main window](../../ui-ux/screens/main-window.md).

## Related tasks

- [task-0001](../../tasks/task-0001.md) — sizes and boundaries on macOS.
