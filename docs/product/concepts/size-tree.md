# Size tree

The result of one scan: folders and files with their sizes, held in memory.

## Item

| Field | Meaning |
| --- | --- |
| Name | file or folder name; the root carries the full path |
| Size | a file's size, or the sum of the folder's items |
| File count | 1 for a file, the sum for a folder |
| Folder | whether the item is a folder |
| Access denied | the folder could not be read |

After a scan of the [usual suspects](../features/suspects-scan.md) the root is
"Usual suspects" and each of its items carries its full path, shown as name,
then holding folder.

## Invariants

- Items are ordered by size, largest first, then by name.
- A folder that cannot be read stays in the tree with no contents; it is
  marked when the cause is permissions.
- The tree does not update when files change; scan again.
- A new scan discards the old tree.

What counts towards a size is per OS:
[ADR-0005](../../tech/decisions/adr-0005-size-accounting.md). What is left
out: [ADR-0006](../../tech/decisions/adr-0006-volume-boundaries.md),
[ADR-0007](../../tech/decisions/adr-0007-links-not-followed.md).
