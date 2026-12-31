# Scan a target

The user can scan the chosen drive or folder, watch the progress and cancel.

- "Scan" works when the path is absolute and no scan is running.
- While a scan runs, the app shows the number of folders and files, the size
  and, if there are any, the items that couldn't be opened.
- "Cancel" stops the scan at once and shows no partial result. The scan threads
  finish in the background.
- After a scan, the line under the toolbar shows the used and free space of the
  disk, with a bar. The status bar shows the total size, the file count and the
  time. It also shows items that couldn't be opened, skipped links and other
  errors, unless they are zero.
- After a scan of a whole drive, the app shows how much used space it couldn't
  scan (used space minus scanned size). It does so only from 1 GB and 1% of the
  used space. The tooltip lists possible causes, as the app does not know which
  one applies.

## Errors

- A target that cannot be read gives "Cannot scan: ...".
- An unexpected failure gives "The scan stopped because of an error. Try
  again."
- "Details" shows the exact error, which the user can copy
  ([ADR-0014](../../tech/decisions/adr-0014-scan-errors-in-memory.md)). A new
  scan clears it.

Screen: [main window](../../ui-ux/screens/main-window.md).
