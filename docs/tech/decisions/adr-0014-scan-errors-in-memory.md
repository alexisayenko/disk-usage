# ADR-0014: Exact errors are kept in memory and shown on request

Status: Accepted · 2026-12-30 · Task: [task-0019](../../tasks/task-0019.md)

## Context

A scan that stopped on a panic said only "Scan failed unexpectedly." The
owner asked to see and copy the exact error. The read-only rule
([ADR-0001](adr-0001-read-only.md)) forbids a log file.

## Decision

- `app/src/capture.rs` runs the scan in `catch_unwind`. A panic hook set at
  start notes the message and source position of the last panic in memory, as a
  caught panic has no position. The usual hook still runs after it.
- An I/O error is passed on with its original message.
- Error notices have a "Details" button. The window (`app/src/details.rs`)
  shows the version, the system, what the action was about and the exact error.
- The text leaves the app only when the user copies it. Nothing is written or
  sent. A new scan discards the error of the last one.

## Consequences

- The text can hold a path, which the user sees before copying it.
- If another thread panics at the same moment, the position can be missing; the
  message is still right.
- A stack overflow or an abort ends the process and cannot be shown.

## Alternatives

A log file: rejected, it would need another exception to the read-only rule.
