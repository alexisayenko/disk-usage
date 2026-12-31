# Size tree

The result of one scan: folders and files with their sizes. It is held in
memory only.

## Item

| Field | Meaning |
| --- | --- |
| Name | File or folder name. The root has the full path. |
| Size | The size of a file, or the sum of everything in a folder |
| File count | 1 for a file, the sum for a folder |
| Folder | Whether the item is a folder |
| Access denied | The folder could not be read because of its permissions |
| Problem | Why a listed usual suspect could not be read |

After a scan of the [usual suspects](../features/suspects-scan.md) the root is
called "Usual suspects", and each item below it has its full path.

## Rules

- Items are sorted by size, largest first, then by name.
- A folder that cannot be read stays in the tree, with no contents.
- The tree does not change when files change. Scan again to update it.
- A new scan removes the old tree.

What counts as size:
[ADR-0005](../../tech/decisions/adr-0005-size-accounting.md). What is left out:
[ADR-0006](../../tech/decisions/adr-0006-volume-boundaries.md) and
[ADR-0007](../../tech/decisions/adr-0007-links-not-followed.md).
