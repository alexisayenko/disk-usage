# ADR-0013: The About window opens three fixed addresses

Status: Accepted · 2026-12-30 · Task: [task-0019](../../tasks/task-0019.md)

Amends [ADR-0011](adr-0011-open-repository-link.md), which allowed one address.

## Context

The owner asked for the two theme names in About to link to the sites of the
themes.

## Decision

- The addresses are the closed enum `Link` in `app/src/explorer.rs`:

  | Link | Address |
  | --- | --- |
  | `Repository` | `https://github.com/alexisayenko/disk-usage` |
  | `OneDark` | `https://github.com/atom/one-dark-syntax` |
  | `Nord` | `https://www.nordtheme.com/docs/colors-and-palettes` |

- `open` takes a `Link`, never a string, so no path or user input can reach it.
- The programs, the single `Command::new` and its lint allowance stay as in
  ADR-0011. `clippy.toml` and `readonly_guard.rs` are unchanged.
- A test checks the exact set of addresses.
- "MIT" in About opens no address: it shows the repository's `LICENSE`, built
  into the program with `include_str!`.

## Consequences

- The tooltip of each link gives the full address before a click.
- A site can move or change; the program would need a new version.
- Another address needs a new decision.

## Alternatives

A web page for the license: rejected, as the text is short, works offline and
is the exact one that applies.
