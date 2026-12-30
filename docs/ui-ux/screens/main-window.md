# Main window

![Main window, light theme, with demo folders](../../images/main-light.png)

The only application window (title "Disk Usage", 1000 × 700 at start): choose
a target, scan it and browse the result.

## Layout

- **Toolbar:** "Drives" list, path field filling the free width, "Choose
  folder…", "Scan" (the primary button), "Cancel" (only while scanning) and
  the menu button (three lines, tooltip "Menu") with "Theme" ("Light", "Dark",
  "System") and "About".
- **Under the toolbar:** a spinner with progress while scanning. After a scan,
  the disk's used, total and free space in whole GB with percentages (the free
  part in green), the used space that couldn't be scanned on a whole drive, and a usage
  bar. After a scan of the usual suspects, a count of the listed paths instead,
  and the empty path field says that the usual suspects are shown.
- **Usual suspects panel (left):** the heading with "?", and at its right edge a
  copy icon ("Copy list", a check mark for 2 seconds after) and "+" ("Add a
  folder"); a full-width, outlined "Scan all"; an error with "Details" if the list cannot
  be read or saved; and the saved paths, largest first, as name and size over
  parent path. An empty list says "Press + to add a folder." A hint shows at the
  bottom of the panel for 5 seconds. The panel is 220 to 360 wide.
  The tooltip of a path opens beside the panel, over the tree.
- **Size tree:** fixed column titles "Name", "Size", "% of parent", "Files";
  size and files are right-aligned. The last three are as wide as their content
  (the bar 72 to 120), and the name takes the rest of the window width.
  The root row has the scanned path, cut in the middle if long.
  Rows are striped and highlight under the pointer. A click selects a row,
  Shift-click and Cmd or Ctrl-click select several; the arrow keys move the
  selection and open or close folders.
- **Before a tree exists:** a centred hint, "Scan cancelled", or an error with
  "Details" ([Details window](details-window.md)).
- **Status bar (bottom, with a tree):** muted scan size, file count, time and
  the items that couldn't be opened, links skipped and other errors, each only
  if not zero; then the
  selection hint, or the total of several selected rows.

## Behaviour

- While scanning, the target controls and "Scan" are disabled and "Cancel" is
  shown.
- Right-clicking anywhere on a row, except the "Usual suspects" root, offers the reveal action, "Copy full
  path" and "Add to usual suspects"; right-clicking a path in the panel
  offers "Remove".
- A click on a path in the panel selects it in the tree. Tab reaches each path
  and then its "×" ("Remove from list"), and Enter presses it.
- The title bar follows the chosen theme.
- The window starts at 1000 × 700 and cannot be made smaller than 880 × 420.
  Window size, position and theme choice are not saved.

## Features

[Choose a target](../../product/features/target-choose.md),
[scan](../../product/features/target-scan.md),
[browse](../../product/features/tree-browse.md),
[reveal](../../product/features/item-reveal.md),
[usual suspects](../../product/features/suspects-scan.md),
[theme](../../product/features/theme-switch.md),
[About](../../product/features/about-view.md).

On macOS this screen has not been checked by hand.
