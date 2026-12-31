# Details window

A small modal window with the exact text of an error
([ADR-0014](../../tech/decisions/adr-0014-scan-errors-in-memory.md)).

## Layout

- The heading "Details" with a copy button. After a click the button shows a
  check mark.
- The app version, the system, what the action was about (for example the
  scanned path) and the exact error. The text can be selected, and it scrolls
  when it is long.
- "Close".

## Open and close

- Open: "Details" beside an error in the [main window](main-window.md), the
  [folder picker](folder-picker.md) or the [About window](about-window.md).
- Close: "Close", Esc or a click outside. The window below stays open.
