# Documentation

| Topic | Where |
| --- | --- |
| What the app is for, its features and limits | [`product/`](product/README.md) |
| Windows of the app and its look | [`ui-ux/`](ui-ux/README.md) |
| How the code works, known gaps | [`tech/architecture.md`](tech/architecture.md) |
| Decisions and their reasons (ADRs) | [`tech/decisions/`](tech/decisions/README.md) |
| CI, SonarQube Cloud, Dependabot, making a release | [`tech/ci-cd.md`](tech/ci-cd.md) |
| Published releases, licenses, privacy | [`release/`](release/README.md) |
| Manual test plan and results | [`test-plans/`](test-plans/README.md) |
| Name and icon | [`brand/`](brand/README.md) |
| Task history | [`tasks/`](tasks/README.md) |
| Screenshots for the root README, made with demo folders | `images/` |

## Rules for these docs

- A change that makes a doc wrong fixes that doc in the same commit.
- Each fact has one home. Other docs link to it.
- Use short sentences and plain words.
- Leave out facts that go out of date quickly, such as the number of tests.
- Add a file only when there is something to put in it. File names are
  `kebab-case.md`.

## Project-meta

[project-meta](https://github.com/alexisayenko/project-meta) holds the status
and plans of all the owner's projects. General infrastructure work, releases
and store uploads are done in a project-meta session, not in a session of this
project.
