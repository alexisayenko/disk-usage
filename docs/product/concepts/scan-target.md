# Scan target

The drive or folder that the user chooses to scan.

- It is set from the drive list, by typing a path, or in the folder picker.
- It must be an absolute path before a scan can start.
- At start it is the drive with the system (`/` on macOS), usually `C:\`.
- It is not saved between runs.
- The drive list has the existing drive letters on Windows. On macOS it has `/`
  and the folders in `/Volumes`. It is read again each time it is opened.
