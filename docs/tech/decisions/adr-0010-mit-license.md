# ADR-0010: MIT license

Status: Accepted · 2026-12-30 · Task:
[task-0016](../../tasks/task-0016.md)

## Context

The source is in a public GitHub repository and was marked proprietary, all
rights reserved.

## Decision

The project is under the MIT license. [`LICENSE`](../../../LICENSE) holds the
text, both crates declare `license = "MIT"`, and the About window names it.

## Consequences

- Anyone may use, change, redistribute and sell the software, keeping the
  copyright and permission notice.
- Third-party dependencies keep their own licenses
  ([licenses](../../release/README.md#licenses)).

## Alternatives

Proprietary, the previous state. Apache-2.0 and GPLv3: not chosen by the owner.
