# AGENTS.md

Mirror of CLAUDE.md — keep identical.

Fast-path context for Claude Code. Full human-oriented docs:
[docs/](docs/). `AGENTS.md` mirrors this file; both are kept in step.

## Key principle

> Look, never touch: the app shows disk usage and changes nothing it shows.

Every feature is weighed against the read-only rule below. Anything that would
write to the file system beyond its one exception, or needs elevation, is cut.

## Read-only rule

This application must always be strictly read-only. It is a hard requirement from the user.

- No code path may create, write, rename, move or delete files or folders, or change attributes or
  permissions. This includes settings, log and cache files.
- One exception, chosen by the owner: the usual suspects list
  ([ADR-0008](docs/tech/decisions/adr-0008-usual-suspects-list.md)). `app/src/suspects.rs` may
  create the `disk-usage` folder in the user's config folder and write `suspects.txt` in it, only
  when the user adds or removes an entry. Do not widen this or add a second exception.
- Do not add delete, clean-up, move or similar features.
- Open files and directories for metadata only. Never request elevation.
- Keep eframe persistence off. Do not use native file dialogs.
- The only process launch is `app/src/explorer.rs`, with no shell: reveal (`explorer.exe /select` on
  Windows, `/usr/bin/open -R` on macOS) and the three fixed web addresses from About
  ([ADR-0013](docs/tech/decisions/adr-0013-three-fixed-web-addresses.md)).
- Do not weaken `clippy.toml`, the lint attributes, `forbid(unsafe_code)` or
  `scanner/tests/readonly_guard.rs`. If a change needs that, stop and ask the user.
- Tests may write only inside temporary directories.

Before finishing a change, run `cargo test` and `cargo clippy --all-targets`.

## Product

Disk Usage is a small TreeSize-like viewer for Windows 11 and macOS. The user picks a
drive or folder, scans it, browses the size tree and can select an item in
Explorer or Finder. Audience beyond that and monetization: not decided.

## Tech stack

Rust (MSVC toolchain on Windows) with eframe/egui and rayon, as a Cargo
workspace: `scanner` (parallel directory scanner library) and `app` (desktop UI,
package `disk-usage`). Deploy target: a local `target\release\disk-usage.exe` on
Windows or `target/release/disk-usage` on macOS; a `v*` tag builds and publishes
release archives ([docs/tech/ci-cd.md](docs/tech/ci-cd.md)). Published
builds: [docs/release/README.md](docs/release/README.md#releases).

## Project-meta

General infrastructure work, releases and store uploads go through a
[project-meta](https://github.com/alexisayenko/project-meta) session,
not this project's session. Details:
[docs/README.md](docs/README.md#project-meta).

## Working in a shared checkout

Several sessions may work in this one checkout at once:

- Run `git status` first; files already modified or untracked belong
  to other work — never edit, stage or commit them.
- Stage explicit paths only (`git add <file>`), never `git add -A`
  or `git add .`.
- Never `git stash pop` / `apply` blindly — an old, unrelated stash
  may sit in the list.

## Docs change with code

A change that makes a doc wrong fixes that doc in the same commit.
Task-file updates ship with the work they describe
([docs/tasks/README.md](docs/tasks/README.md)).

## Repo

Public GitHub repo
[alexisayenko/disk-usage](https://github.com/alexisayenko/disk-usage), branch
`main`.

## Where to look for more

- [README.md](README.md) — what the app is, download, build, read-only promise
- [docs/README.md](docs/README.md) — docs map and rules
- [docs/tech/decisions/README.md](docs/tech/decisions/README.md) — ADRs
- [docs/tech/ci-cd.md](docs/tech/ci-cd.md) — CI, making a release
- [docs/product/README.md](docs/product/README.md) — features and
  constraints
