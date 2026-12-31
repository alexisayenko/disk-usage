# CI/CD

Everything runs on GitHub Actions. The repository is public, so the standard
runners are free.

| File | Runs on | Does |
| --- | --- | --- |
| `.github/workflows/ci.yml` | Push and pull request to `main` | Checks and builds the code, measures test coverage |
| `.github/workflows/release.yml` | Push of a `v*` tag | Builds the archives and publishes the GitHub release |
| `.github/dependabot.yml` | Every week | Opens pull requests with updates of Cargo crates and GitHub Actions |

Both workflows pin the Rust version in `RUSTUP_TOOLCHAIN` and pin actions by
commit SHA.

## CI

- The `test` job runs on Windows and macOS: format check, clippy with warnings
  as errors, tests and a release build.
- The `coverage` job runs on Windows. It measures coverage with `cargo
  llvm-cov` and sends it, with a clippy report, to
  [SonarQube Cloud](https://sonarcloud.io/summary/new_code?id=alexisayenko_disk-usage&branch=main).
  The scan is configured in `sonar-project.properties`.
- The scan needs the repository secret `SONAR_TOKEN`. Without it, the scan is
  skipped. This is so for forks and for Dependabot.
- GitHub sometimes has no free macOS runner. The macOS job is then cancelled and
  the whole run shows as failed, although nothing is wrong with the code.

To run the same checks locally:

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

## Make a release

Releases are made in a [project-meta](../README.md#project-meta) session.

1. Set the new version in `app/Cargo.toml` and `scanner/Cargo.toml`, and build
   once so that `Cargo.lock` follows.
2. Run the [manual test plan](../test-plans/README.md).
3. Update the download table in the root [README](../../README.md#download-and-run)
   and the [list of releases](../release/README.md#releases).
4. Commit, then push a tag such as `v1.2.3`. It must match the version in
   `app/Cargo.toml`, or the workflow stops.

The workflow then builds `disk-usage-<version>-windows-x64.zip` and
`disk-usage-<version>-macos-arm64.tar.gz`. Each holds the program, `LICENSE` and
`THIRD-PARTY-LICENSES.txt`. The workflow attaches them to the GitHub release for
the tag, and creates that release if there is none. The builds are not signed.

The workflow has made the releases since v0.4.0. The earlier ones were made by
hand.

## Dependabot

Minor and patch updates of crates come in one pull request, and so do all
updates of actions. A major update of a crate gets its own. A person merges
them.
