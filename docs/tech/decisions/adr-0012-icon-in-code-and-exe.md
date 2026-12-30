# ADR-0012: One mark, drawn in code and embedded in the .exe

Status: Accepted · 2026-12-30

## Context

The owner chose a new mark, [`mark.svg`](../../brand/mark.svg). The window
needs it at run time, and Windows reads a file icon only from a resource inside
the `.exe`.

## Decision

- `app/src/icon.rs` draws the mark for the window, taskbar and About.
- `app/icon.ico` is committed, and `app/build.rs` embeds it with `winresource`,
  a build-only dependency used on Windows only.
- Tests fail when the SVG, the code and the `.ico` differ.

## Consequences

- The application reads no icon file at run time and requests no elevation.
- The build script writes only into Cargo's build folder. It is not part of the
  application, so the read-only rule is unaffected.
- The macOS release is a bare binary and has no file icon.

## Alternatives

- Rendering the SVG at run time: a larger dependency for one picture.
- A macOS app bundle: not needed while releases are plain archives.
