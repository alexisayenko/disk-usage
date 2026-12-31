# Choose a scan target

The user can pick the drive or folder to scan.

- Pick from "Drives", type a path, or use "Choose folder…".
- "Drives" is read again each time it is opened, so a drive plugged in later
  appears.
- A slow or disconnected drive does not block the window or hide the other drives
  ([ADR-0015](../../tech/decisions/adr-0015-drives-read-in-background.md)).
- Picking a folder does not start a scan.
- The choice is locked while a scan runs.

The app has its own [folder picker](../../ui-ux/screens/folder-picker.md)
([ADR-0003](../../tech/decisions/adr-0003-in-app-folder-picker.md)). See also:
[scan target](../concepts/scan-target.md).
