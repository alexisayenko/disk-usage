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
- Accent color: not decided (egui default theme).

### Typography

- Type scale: egui defaults.
- Typeface: egui default fonts.

### Motion

- Durations: egui defaults.
- Easing: n/a.

### Interaction

- Popup dismissal: the "Choose folder" window has a close button.
- Tabs: n/a.
- Gestures: right-click a name for "Open in Explorer" ("Reveal in Finder" on
  macOS).

### Voice & copy

- Tone: plain and neutral, English.
- Sentence case.
- Error messages state what failed, e.g. "Cannot scan: ...".

## Open questions

- None recorded.
