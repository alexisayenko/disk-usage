# Main window

![Main window, light theme, with demo folders](../../images/main-light.png)

The only system window of the app, with the title "Disk Usage". It opens at
1000 × 700 and cannot be made smaller than 880 × 420. Its size and position are
not saved.

What each part does is described in the
[features](../../product/README.md#features).

## Toolbar

- The "Drives" list, the path field, "Choose folder…", "Scan" and the menu
  button (three lines, tooltip "Menu").
- "Cancel" shows only while a scan runs. The other controls, except the menu,
  are then disabled.
- The menu has "Theme" ("Light", "Dark", "System") and "About".

The line under the toolbar shows the progress of a scan. After a scan it shows
the disk's used, total and free space in whole GB, with a usage bar. After a scan
of the usual suspects it shows the number of listed paths instead.

## Usual suspects panel (left)

- The heading with "?", which explains the list, a copy button ("Copy list")
  and "+" ("Add a folder").
- "Scan all", over the full width.
- An error with "Details", if the list cannot be read or saved.
- The entries: name and size, with the holding folder below. "×" ("Remove from
  list") shows under the pointer and on keyboard focus.
- An empty list says "Press + to add a folder."
- Short hints show at the bottom of the panel for 5 seconds.

The panel is 220 to 360 wide. Tab reaches each entry and then its "×", and Enter
presses it.

## Size tree

- The column titles "Name", "Size", "% of parent" and "Files" stay in place
  while the rows scroll.
- Rows are striped and highlight under the pointer.
- Right-click a row for "Open in Explorer" ("Reveal in Finder" on macOS), "Copy
  full path" and "Add to usual suspects". The root row "Usual suspects" has no
  menu, as it is not a real folder.
- Before there is a tree, this area shows a hint, "Scan cancelled" or an error
  with "Details".

## Status bar (bottom)

It shows only with a tree. On the left are the scan's size, file count, time and
problems. On the right is the total of the selected rows, or a hint about how to
select several.
