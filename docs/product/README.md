# Product

Disk Usage shows where disk space goes, without any risk to the files. It is a
small viewer like TreeSize, for people on Windows 11 and macOS.

## Features

- [Choose a target](features/target-choose.md)
- [Scan a target](features/target-scan.md)
- [Browse the size tree](features/tree-browse.md)
- [Reveal an item](features/item-reveal.md)
- [Scan the usual suspects](features/suspects-scan.md)
- [Switch the theme](features/theme-switch.md)
- [View About](features/about-view.md)

## Terms

- [Scan target](concepts/scan-target.md): the drive or folder to scan.
- [Size tree](concepts/size-tree.md): the result of a scan.
- Usual suspects: the user's own list of places to check first.

## Constraints

- The app is strictly read-only
  ([ADR-0001](../tech/decisions/adr-0001-read-only.md)). It has no delete,
  clean-up or move features, and it never asks for administrator rights.
- It stores no settings, logs or caches. The one stored file is the list of
  usual suspects
  ([ADR-0008](../tech/decisions/adr-0008-usual-suspects-list.md)).

## Not decided

- Whether the app will ever cost money.
- Any audience beyond the one above.

The app is on GitHub Releases only, with no store release for now
([brand](../brand/README.md#names-considered)).
