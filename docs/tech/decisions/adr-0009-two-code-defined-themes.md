# ADR-0009: Two code-defined themes, choice not saved

Status: Accepted · 2026-12-30 · Task:
[task-0015](../../tasks/task-0015.md)

## Context

The app used egui's default colours and followed the system theme with no way
to change it. The owner found the dark palette and a first custom one poor, and
named the palettes to use.

## Decision

- Dark is Atom's One Dark. Light is Nord's Snow Storm backgrounds with Polar
  Night text and Frost accent.
- The values live in `app/src/palette.rs` and are applied through egui
  `Visuals`. No theme dependency and no theme file.
- Some shades differ from the published ones for contrast: muted text, and the
  light green and red.
- "Light", "Dark" and "System" are in the toolbar's menu. "System" is the default.
- The choice lasts until the app closes. Saving it would be a second written
  file, which [ADR-0001](adr-0001-read-only.md) and
  [ADR-0008](adr-0008-usual-suspects-list.md) rule out.

## Consequences

- A user whose system theme differs from the wanted one switches at each start.
- Widgets added later get their colours from the palette.

## Alternatives

egui's default visuals: rejected by the owner. One Light as the light theme:
replaced by Snow Storm on the owner's choice.
