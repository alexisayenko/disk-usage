# Style guide

The in-project visual and interaction reference, plus the
platform style guides we hold ourselves to. Sets the standards
the product looks and behaves under.

For identity-level direction (palette, typography family, voice
tone, mark), see [`../brand/README.md`](../brand/README.md).
This guide *operationalizes* brand at the UI layer — the
brand-derived rules below (color use, type scale, motion, voice
& copy) should trace back to decisions there.

## External references

Platform-level guides we conform to. Defer to these unless we
have a documented reason to diverge — record divergences in
[In-project conventions](#in-project-conventions) below with
their rationale.

- iOS — [Apple Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines)
- Android — [Material Design 3](https://m3.material.io/)
- Web a11y — [WCAG 2.2](https://www.w3.org/WAI/standards-guidelines/wcag/)

## In-project conventions

Project-specific rules that go beyond — or deliberately override
— the platform defaults. Add as patterns crystallize; cite the
rationale per rule so future-us can revisit.

### Color

- Destructive color: n/a, the app has no destructive actions.
- Dark theme: One Dark. Light theme: Nord Snow Storm with Polar Night text
  ([ADR-0009](../tech/decisions/adr-0009-two-code-defined-themes.md)). All
  colours are in `app/src/palette.rs`; views take them from there.
- Text is at least 4.5:1 against its background, and row stripes are barely
  visible; a test in `palette.rs` checks both.
- Green marks free space only.
- The title bar has the theme of the window.
- One filled primary button per window ("Scan"; "Choose this folder" in the
  folder picker). A second important one ("Scan
  all") has a light tint and an outline in the accent colour. Disabled, it looks
  as any other disabled button.
- Missing and unreadable items are muted, their folder icon too.

### Typography

- Type scale: heading 16, body and buttons 14, secondary text 12.
- Typeface: egui default fonts.

### Long names and paths

- A name is cut at its end, a path in its middle: `C:\…\web-shop\src`. The
  drive and the last folders stay; the tooltip gives the full path.
- The tooltip of a listed path stands beside the list, not over its entries.
- Where paths are listed, the name comes first and the holding folder follows,
  small and muted.
- Table columns are as wide as their content; the name column gets the spare
  width.

### Motion

- Durations: 1/12 s, set in `app/src/style.rs`; scroll areas have no fade at the edges.
- Easing: n/a.

### Interaction

- The "Choose folder", About and Details windows are modal, share one frame and
  heading style, and close with "Close", Esc or a click outside.
- The toolbar menu closes after a choice, Esc or a click outside.
- An error notice has a "Details" button that shows the exact error.
- Tabs: n/a.
- Gestures: right-click anywhere on a row for "Open in Explorer" ("Reveal in Finder" on
  macOS).

### Menus

All menus take their look from `app/src/menu.rs`.

- Rows are 30 high and fill the menu, with a rounded highlight under the pointer
  and a ring on keyboard focus.
- The current choice has a check mark in a column of its own; all texts of the
  menu start at the same place.
- Small muted headings, a thin inset separator, 8 px corners, a soft shadow.
- The toolbar menu is 190 wide and hangs 6 below its button, aligned to the
  button's right edge.

### Voice & copy

- Tone: plain and neutral, English.
- Say only what is known, e.g. "couldn't be scanned", not "no access".
- Sentence case. Contractions are fine: "couldn't".
- Leave out counts that are zero, and use the singular for one.
- A share below 0.1% reads "<0.1%"; only zero reads "0.0%".
- "…", not three dots.
- Error messages state what failed, e.g. "Cannot scan: ...".

## Open questions

- None recorded.
