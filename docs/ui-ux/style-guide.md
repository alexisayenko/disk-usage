# Style guide

Sizes are in points.

## Color

- The dark theme is One Dark. The light theme is Nord Snow Storm with Polar
  Night text ([ADR-0009](../tech/decisions/adr-0009-two-code-defined-themes.md)).
- All colors are in `app/src/palette.rs`.
- Text has a contrast of at least 4.5:1 with its background, and row stripes are
  barely visible. A test in `palette.rs` checks both.
- Green marks free space only.
- Missing and unreadable items are muted, and so is their folder icon.

## Buttons

- A window has at most one filled primary button: "Scan" in the main window and
  "Choose this folder" in the folder picker.
- "Scan all" is the second most important button. It has a light tint and an
  outline in the accent color. When disabled, it looks like any other disabled
  button.

## Text

- Headings are 16, body and buttons 14, secondary text 12.
- The font is the egui default.

## Long names and paths

- A name is cut at its end. A path is cut in its middle, so that the drive and
  the last folders stay: `C:\…\web-shop\src`. The tooltip gives the full path.
- The tooltip of an entry in the usual suspects panel opens beside the panel, so
  that it covers no other entry.
- Listed paths show the name first, then the folder that holds it, small and
  muted.
- Table columns are as wide as their content. The name column gets the rest.

## Motion

Animations take 1/12 s, set in `app/src/style.rs`. Scroll areas do not fade at
the edges.

## Windows inside the main window

The folder picker, About and Details are modal. They share one frame and heading
style, and close with "Close", Esc or a click outside.

An error message has a "Details" button that shows the exact error.

## Menus

All menus take their look from `app/src/menu.rs`.

- Rows are 30 high and fill the menu. The row under the pointer has a rounded
  highlight, and the row with keyboard focus has a ring.
- The current choice has a check mark in its own column.
- Headings are small and muted, separators are thin, corners are 8 px, and the
  shadow is soft.
- The toolbar menu is 190 wide and opens 6 below its button, aligned to the
  button's right edge. It closes after a choice, Esc or a click outside.

## Wording

- Plain, neutral English in sentence case. Contractions are fine: "couldn't".
- Say only what is known, for example "couldn't be scanned", not "no access".
- An error says what failed, for example "Cannot scan: ...".
- Leave out counts that are zero. Use the singular for one.
- A share above zero but below 0.1% reads "<0.1%". Only zero reads "0.0%".
- Use "…", not three dots.
