# Releases, licenses and privacy

How to make a release: [CI/CD](../tech/ci-cd.md#make-a-release).

## Releases

All builds are on [GitHub Releases](https://github.com/alexisayenko/disk-usage/releases)
and are not signed. Newest first:

| Version | Date | Builds | What is new |
| --- | --- | --- | --- |
| [v0.4.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.4.0) | 2026-12-31 | macOS arm64, Windows x64 | New window with themes, menu and About, sizes in the usual suspects list, no freeze on slow drives ([task-0027](../tasks/task-0027.md)) |
| [v0.3.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.3.0) | 2026-12-30 | Windows x64 | Copy a full path, free space in the summary ([task-0014](../tasks/task-0014.md)) |
| [v0.2.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.2.0) | 2026-12-23 | macOS arm64, Windows x64 | First macOS build, usual suspects, row selection ([task-0012](../tasks/task-0012.md), [task-0013](../tasks/task-0013.md)) |
| [v0.1.0](https://github.com/alexisayenko/disk-usage/releases/tag/v0.1.0) | 2026-12-23 | Windows x64 | First release |

The releases up to v0.3.0 were made before the change to the MIT license.

## Licenses

- The project is under the [MIT license](../../LICENSE) since 2026-12-30
  ([ADR-0010](../tech/decisions/adr-0010-mit-license.md)). Before that, all
  rights were reserved.
- Dependencies keep their own licenses. The egui fonts built into the app
  include parts under OFL-1.1 and Ubuntu-font-1.0.
- The release workflow collects the license texts with cargo-about into
  `THIRD-PARTY-LICENSES.txt`. `about.toml` lists the accepted licenses, and any
  other license stops the build.
- The v0.2.0 and v0.3.0 archives have this file. Some packages have no license
  file of their own, so the standard Apache-2.0 and Boost texts were added by
  hand. The v0.1.0 program has no third-party notices.

## Privacy

- The app stores only the list of usual suspects, on the user's device. The user
  can copy or delete this text file.
- The code of `app` and `scanner` has no network calls and sends no data to
  anyone. A click on a link in About starts the browser, which uses the network.
- The dependencies were not checked for this.

There is no published privacy policy, terms or support page. A store release
would need them.
