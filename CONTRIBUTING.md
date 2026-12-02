<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Contributing to petitcarnets

Thank you for helping. A bug report with the smallest program that shows
it is as useful as a patch.

## Before you start

- [AGENTS.md](AGENTS.md): this repository's rules (no dependencies,
  `unsafe` only in `src/sys.rs`, Bubble Tea as the reference, bytes
  written as the contract). They apply to people and agents alike.
- [DEVELOPMENT.md](DEVELOPMENT.md): the tools and `make check`.
- A difference from Bubble Tea is a bug unless it is documented; say
  which Bubble Tea version and behaviour you compared with.

## Coding standards

- `cargo fmt` and Clippy pedantic with warnings as errors.
- Every public item has a doc comment with an example that asserts
  something (`missing_docs` is denied for the docs build).
- Every function stays within the complexity ceilings: cyclomatic 10,
  cognitive 15, Halstead difficulty 30, 60 lines, and 500 lines per
  file (`make complexity`).
- Markdown passes markdownlint and codespell; every file is REUSE
  compliant (`make docs-lint`).

## Tests

- **New behaviour comes with tests** in the same pull request: a unit
  test, a `TestProgram` test, or a golden file.
- **A bug fix comes with a regression test** that fails before the fix
  and passes after it.
- **A new example** gets a golden test, or a check in
  `scripts/pty-smoke.sh` if it hands the terminal to another process.

## Commits

- `<type>: <subject>`, at most 50 characters, imperative mood; types
  `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`,
  `ci`, `chore`. The body says what and why, wrapped at 72 characters.
- Signed commits and a `Signed-off-by:` trailer (`git commit -s`).
- An AI assistant's part is recorded with
  `Assisted-by: <agent>:<model> [<analysis tools>]`.

## Pull requests

1. Work on the release branch `feat/v<next-version>`, one `0.0.1` above
   the latest release. From a fork, branch from it.
2. Run `make check` and fix what it reports.
3. Open the pull request against `main`, following the template. There
   is only ever one open pull request into `main`: the release branch's.
   Other work reaches it as commits on that branch.

## Code review

The maintainer reviews every pull request before merging. The review
checks that `make check` and every CI job pass, that the change does what
its description says with tests, that it keeps the rules in
[AGENTS.md](AGENTS.md), and that each commit is signed and signed off.

## Releases

The maintainer merges the release pull request and pushes a signed,
annotated tag `v<version>` whose message is `petitcarnets v<version>`.
The release workflow checks the tag, publishes to crates.io by trusted
publishing after approval, writes the SBOM and attests both files. The
GitHub release is titled `petitcarnets <version>`.
