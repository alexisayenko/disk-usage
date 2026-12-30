# Journeys

Multi-screen paths — onboarding, first-add → save, recovery
flows. One section per journey while the list is short.

Starts as this flat file. Extracts to `journeys/<journey>.md` when
journeys accrue their own branch tables, screen-by-screen notes,
or open questions — see
[`../README.md#section-file-folder`](../README.md#section-file-folder).

For the journey concept and how it relates to screens, see
[`README.md`](README.md).

## Scan and inspect

From app start to seeing what takes up space.

- **Entry:** Launch the app.
- **Screens (in order):** [Main window](screens/main-window.md);
  [folder picker](screens/folder-picker.md) when used.
- **Branches:** Type a path or pick a drive instead of using the picker; "Cancel" stops a running scan.
- **Exit / success:** Size tree shown; an item can be selected with "Open in
  Explorer" ("Reveal in Finder" on macOS).

## Check the usual suspects

From a list saved earlier to its current sizes.

- **Entry:** Launch the app.
- **Screens (in order):** [Main window](screens/main-window.md).
- **Branches:** With an empty list, first add folders with "+", or run "Scan and inspect" and add rows.
- **Exit / success:** Size tree shown under "Usual suspects", and sizes in the panel; a click there
  leads to the row in the tree.
