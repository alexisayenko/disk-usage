# Business

Audience, scope, monetization, and compliance posture —
decisions that apply to the project as a whole, not to a
specific product folder. For the product core idea and the
Concept / Feature / Screen vocabulary, see
[`../product/README.md`](../product/README.md). For cross-cutting
work-area axes (C1, C2, …), see [`../concerns.md`](../concerns.md).

## Audience

People on Windows 11 or macOS who want to see which folders and files take up space. Nothing further decided.

## Scope (v1)

A read-only disk usage viewer: scan a drive or folder, browse the size tree, select an item in Explorer or Finder. Later versions: not decided.

## Monetization

- **Model**: Not decided.
- **Free tier**: n/a.
- **Paid tier**: n/a.
- **Price**: Not decided.

## Non-goals (v1)

Things deliberately out of scope. Each line defends an absence.

- No deleting, clean-up, moving or other changes to the file system.
- No stored settings, logs or caches, and no elevation. The one stored file is the user's list of usual suspects.

## Open questions

- Monetization.
- Distribution beyond GitHub Releases, including any store.

## Resolved

Historical decisions with dates — load-bearing for understanding
why the current shape is what it is. Don't delete; the trail is
the audit.

- 2026-12-23 — the source is in a public GitHub repository, all rights
  reserved; v0.1.0 is on GitHub Releases. The license was replaced on
  2026-12-30.
- 2026-12-30 — MIT license ([`LICENSE`](../../LICENSE),
  [ADR-0010](../tech/decisions/adr-0010-mit-license.md)).

## File layout

Scaffolded files:

- [`compliance.md`](compliance.md) — externally-imposed
  obligations (licensing, regulation, attribution, data
  residency).
- [`budget.md`](budget.md) — running ledger of out-of-pocket
  project costs (one-time + recurring).

Common slots — extract on first real entry. See
[Section, file, folder](../README.md#section-file-folder).

- `legal.md` — terms, privacy, jurisdictional notes.
- `marketing.md` — store listings, campaign copy, launch notes.
  Per-release store metadata and legal-page drafts live in
  [`docs/release/`](../release/README.md).
