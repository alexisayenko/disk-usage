# Tech

Stack, infrastructure, and architectural decisions. The "how it
runs" layer — what's used to build and operate the product.
Product / business / UX live in their own sections.

## Common slots

Don't pre-create — extract on first real entry. See
[Section, file, folder](../README.md#section-file-folder).
([`ci-cd.md`](ci-cd.md) is the one scaffolded file here.)

- **`stack.md`** — the v1 stack: framework, hosting, storage,
  payments, language, etc., with rationale per pick.
- **`architecture.md`** — system overview, data flow, key
  components.
- **`ci-cd.md`** (scaffolded) — CI/CD playbook: manual workflows, test layers,
  cost model, deploy and mobile release paths, secrets, setup
  checklist, starter workflow files.
- **`decisions.md`** (or **`decisions/adr-NNNN-<slug>.md`** once a
  decision warrants its own file) — ADRs. Substantive
  architectural decisions with date, alternatives considered,
  rationale. Don't delete superseded decisions — strikethrough
  and add the new one underneath.
  - Open each ADR with a status line: `Status: Proposed | Accepted
    | Superseded by ADR-NNNN · YYYY-MM-DD` and the task it serves.
  - Record a later change as a dated **Amendment** section in the
    same file; don't rewrite the decision in place, so the trail
    stays readable.
  - The tech and UI/UX decision logs
    ([`../ui-ux/README.md`](../ui-ux/README.md)) are numbered
    separately.

## Stack

Rust, eframe/egui 0.31 and rayon; Windows 11 and macOS. See
[`architecture.md`](architecture.md) and [`decisions/`](decisions/README.md).

## Deploy and CI

CI and tag-triggered releases are GitHub Actions workflows
([`ci-cd.md`](ci-cd.md#disk-usage-setup)). Local build: `cargo build --release`
produces `target\release\disk-usage.exe` on Windows and
`target/release/disk-usage` on macOS. The
[v0.3.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.3.0)
release carries a Windows x64 build only; the latest macOS arm64 build is in
[v0.2.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.2.0).

## Known gaps

As of 2026-12-23; none is recorded as accepted.

- On Windows, 102 tests pass (2026-12-30) and clippy is clean. They cover a scan,
  the usual suspects and row selection with simulated input; the downloaded zip
  has not been checked.
- On macOS, `cargo test` passes (31 tests); the UI and "Reveal in Finder" have
  not been checked by hand.
- `cargo clippy --all-targets` on macOS gives 2 warnings: `clippy.toml` lists
  Windows-only symlink functions.
- A failed `open -R` on macOS is not reported
  ([ADR-0004](decisions/adr-0004-reveal-only-process-launch.md)).

## Open questions

- None recorded.
