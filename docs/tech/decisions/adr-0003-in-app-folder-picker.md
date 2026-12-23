# ADR-0003: In-app folder picker

Status: Accepted · 2026-12-23 · Task: none (predates the task files)

## Context

The user has to choose a folder to scan. The native Windows file dialog can
modify files, which would break ADR-0001.

## Decision

The app draws its own "Choose folder" window (`app/src/browser.rs`) that only
lists folders. No native file dialog is used on either platform.

## Consequences

- The picker has "Up", a folder list and "Select this folder"; it cannot
  create or change anything.
- Links to folders are not listed.
- The guard test rejects the `rfd` crate.
