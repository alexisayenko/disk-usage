# Product

A small TreeSize-like viewer for Windows 11 and macOS: pick a drive or folder,
scan it, browse folders and files sorted by size, and reveal an item in
Explorer or Finder. It is useful for finding what takes up
space, and it deliberately cannot change anything it shows.

Purpose: see where disk space goes without any risk to the files.

For the wider docs/ map and what-lives-where, see
[`../README.md`](../README.md).

## Folder map

The product subtree (full docs tree in
[`../README.md#subtree-map`](../README.md#subtree-map)):

```text
product/
├── README.md      # this file — core idea + product-section glossary
├── concepts/      # one file per domain noun — entry: concepts/README.md
└── features/      # one file per product capability — entry: features/README.md
```

## Glossary

Vocabulary for the product section. Domain words ("painting",
"garment", "palette") are *concept names* — they belong in
[`concepts/`](concepts/), not here.

The product taxonomy is a four-level chain — each level composes
the next. See [`../README.md#glossary`](../README.md#glossary)
for the cross-tree index.

- **Concept** — a *noun* in the product vocabulary — a stable
  thing the product reasons about, independent of any UI. One file
  per concept in [`concepts/`](concepts/). Covers data model,
  invariants, edge cases.
- **Feature** — a *verb* — the smallest unit that delivers value
  to the user. One file per feature in [`features/`](features/).
  A feature acts on one or more concepts.
- **Screen** — a *place* — a UI page where features get exposed.
  One file per screen in
  [`../ui-ux/screens/`](../ui-ux/screens/). A single feature can
  appear on multiple screens; a single screen hosts multiple
  features.
- **Journey** — a *sequence* — a path the user takes across
  multiple screens (onboarding, first-add → save, recovery flow).
  Journeys live in
  [`../ui-ux/journeys.md`](../ui-ux/journeys.md) (one section per
  journey, extracts to `journeys/` when they grow). A journey threads
  screens; defined and detailed in
  [`../ui-ux/README.md`](../ui-ux/README.md).
- **Constraint** — a self-imposed product limit ("we won't do X,
  even though we technically could"). Distinct from *compliance*
  (externally imposed; lives in
  [`../business/compliance.md`](../business/compliance.md)).

The chain in one line: **concept = noun, feature = verb,
screen = place, journey = sequence**. If you can phrase the spec
as "the user can [verb]", it's a feature. If it's "the thing
called [noun]", it's a concept. If it's "the page where the user
is when they do it", it's a screen. If it's "the path from one
page to the next", it's a journey.

For **Concerns** — the cross-cutting work-area axis used in task
frontmatter (orthogonal to product sections) — see
[`../concerns.md`](../concerns.md).

## Constraints

Self-imposed product limits — things we won't do even though we
technically could. Externally-imposed obligations (licensing,
compliance, attribution) live in
[`../business/compliance.md`](../business/compliance.md), not here.

- **Strictly read-only (see [`../../CLAUDE.md`](../../CLAUDE.md#read-only-rule)).**
- **No stored settings, logs or caches, and no elevation.** The one stored
  file is the user's list of usual suspects
  ([ADR-0008](../tech/decisions/adr-0008-usual-suspects-list.md)).
