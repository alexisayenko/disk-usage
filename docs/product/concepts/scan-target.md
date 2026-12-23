# Scan target

The drive or folder the user chooses to scan; the root of the size tree.

- Set from the drive list, by typing a path, or in the folder picker.
- Must be an absolute path before a scan can start.
- Starts as the first drive in the list (`/` on macOS).
- Is not saved between runs.
- A drive on macOS is `/` or a folder under `/Volumes`; on Windows, an
  existing drive letter.
