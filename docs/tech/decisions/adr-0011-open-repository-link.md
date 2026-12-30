# ADR-0011: The About window opens the repository address

Status: Accepted · 2026-12-30

[ADR-0013](adr-0013-three-fixed-web-addresses.md) amends this: three fixed
addresses, in the enum `Link`, opened by `open`.

## Context

The About window showed the repository address as text to copy, because
[ADR-0004](adr-0004-reveal-only-process-launch.md) allowed a process launch for
reveal only. The owner asked for a clickable link and approved the exception.

## Decision

- The link opens one constant, `REPOSITORY` in `app/src/explorer.rs`.
  `open_repository` takes no argument, so no path or user input can reach it.
- It is started with the same programs as reveal, with no shell:
  `%SystemRoot%\explorer.exe` on Windows, `/usr/bin/open` on macOS.
- `explorer.rs` keeps the only `Command::new`, in one function that alone
  carries the lint allowance. `readonly_guard.rs` is unchanged and still fails
  on any other launch.
- The copy button stays.

## Consequences

- A click starts the default browser, a separate program that uses the network
  and writes its own files. The application itself does neither.
- Another address needs a new decision.

## Alternatives

`egui::Hyperlink` with eframe's `links` feature: it would open any address the
interface passed to it, through a crate outside the reviewed module.
