# Main window

The only application window (title "Disk Usage", 1000 × 700 at start): choose
a target, scan it and browse the result.

## Layout

- **Toolbar:** "Drive" list, path field, "Choose folder...", "Scan", "Cancel".
- **Usual suspects panel (left):** "Scan suspects", an error if the list
  cannot be read or written, and the saved paths.
- **Status line:** hint before the first scan, a spinner with progress while
  scanning, then three lines or an error: the disk's used, total and free space
  in whole GB with percentages (the free part in green), the scanned size, file count and time, and the counts of denied folders,
  links not followed and other errors. After a scan of the usual suspects the
  first line counts the listed paths instead of the disk's use.
- **Size tree:** expander, name, size, share bar (of the parent), percent of total, file count. A click selects and highlights the row, Shift-click and Cmd or Ctrl-click
  select several, and a bottom bar totals them; the arrow keys move the selection and open or close folders. Empty until a scan finishes.

## Behaviour

- While scanning, the target controls and "Scan" are disabled and "Cancel" is
  enabled.
- Right-clicking a name offers the reveal action and "Add to usual suspects";
  right-clicking a path in the panel offers "Remove".
- Window size and position are not saved.

## Features

[Choose a target](../../product/features/target-choose.md),
[scan](../../product/features/target-scan.md),
[browse](../../product/features/tree-browse.md),
[reveal](../../product/features/item-reveal.md),
[usual suspects](../../product/features/suspects-scan.md).

On macOS this screen has not been checked by hand.
