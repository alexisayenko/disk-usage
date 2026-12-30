# Main window

The only application window (title "Disk Usage", 1000 × 700 at start): choose
a target, scan it and browse the result.

## Layout

- **Toolbar:** "Drive" list, path field filling the free width, "Choose
  folder...", "Scan" (the primary button), "Cancel" (only while scanning) and
  the menu button (three lines, tooltip "Menu") with "Theme" ("Light", "Dark",
  "System") and "About".
- **Under the toolbar:** a spinner with progress while scanning. After a scan,
  the disk's used, total and free space in whole GB with percentages (the free
  part in green), the used space not seen by a whole-drive scan, and a usage
  bar. After a scan of the usual suspects, a count of the listed paths instead.
- **Usual suspects panel (left):** a "?" beside the heading, "Scan suspects", "Copy list", an error if the
  list cannot be read or written, and the saved paths as name over parent path.
- **Size tree:** fixed column titles "Name", "Size", "% of parent", "Files";
  size and files are right-aligned, and the columns follow the window width.
  Rows are striped and highlight under the pointer. A click selects a row,
  Shift-click and Cmd or Ctrl-click select several; the arrow keys move the
  selection and open or close folders.
- **Before a tree exists:** a centred hint, "Scan cancelled" or an error.
- **Status bar (bottom, with a tree):** muted scan size, file count, time and
  the counts of denied folders, links not followed and other errors; then the
  selection hint, or the total of several selected rows.

## Behaviour

- While scanning, the target controls and "Scan" are disabled and "Cancel" is
  shown.
- Right-clicking a name offers the reveal action, "Copy full path to
  clipboard" and "Add to usual suspects"; right-clicking a path in the panel
  offers "Remove".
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
