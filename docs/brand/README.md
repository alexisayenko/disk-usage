# Brand

Brand identity is not decided.

Folder-specific applications (favicon, web splash, social cards,
app icons, store screenshots) are derived from the mark and
live alongside the code that consumes them — under the relevant
code folder, not here.

For how brand applies to shipped UI (type scale, motion timings,
color-use rules, popup patterns, copy conventions), see
[`../ui-ux/style-guide.md`](../ui-ux/style-guide.md). This file
owns identity / spirit; the style guide operationalizes it.

## Section-local glossary

- **Mark** — the graphic-only identity element. Lives in this
  folder as the source of truth (e.g. `mark.svg` / `mark.png`)
  once chosen.
- **Wordmark** — text-only logo (the product's name set in a
  chosen typeface).
- **Logo** — full lockup of mark + wordmark.
- **Application** — the mark used inside another artifact (a
  favicon, an app icon, a splash screen). Lives with the
  platform that consumes it.
- **Variant** — alternate treatment of the same application
  (e.g. light/dark favicon).

## Current state

- **Name**: Working name "Disk Usage" (window title and package `disk-usage`).
- **Visual direction**: Not decided.
  - **Palette**: One Dark and Nord Snow Storm in the app
    ([ADR-0009](../tech/decisions/adr-0009-two-code-defined-themes.md)).
  - **Texture**: Not decided.
  - **Typography**: egui default fonts; no brand typeface decided.
  - **Mark**: Not decided.
- **Domain**: n/a, no domain.
- **Wordmark / logo**: Not decided.

## Where applications live

Cross-folder assets (mark sources, font licenses) live here.
Per-folder applications live with their code.

| Where it appears | Location |
| --- | --- |
| App icon | Window icon drawn by `app/src/style.rs`: three bars on blue. The `.exe` file has none |
| n/a | n/a |
| n/a | n/a |

## Names considered

Optional. Useful when the name is still in motion.

| Name | Verdict |
| --- | --- |
| None recorded | n/a |

## Open questions

- Mark, typeface and name lock-in are not decided.
