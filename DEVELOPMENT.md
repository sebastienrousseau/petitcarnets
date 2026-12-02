<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

## Setup

You need Rust (stable, and 1.85 to check the floor), Python 3, Node.js
(for markdownlint), and these tools, with mise or cargo:

```bash
mise use rust node python actionlint lychee
cargo install --locked rust-code-analysis-cli@0.0.25 cargo-semver-checks@0.51.0
pipx install codespell==2.4.3 && pipx install reuse==6.3.0
make help
```

Optional: `cargo-llvm-cov` (`make coverage`), `cargo-mutants`
(`make mutants`), nightly Rust with `miri` and `rust-src` (`make miri`,
`make tsan`), Go (to regenerate fixtures), VHS (`make demo`, which
records the showcase example for the README and the site), ImageMagick,
cwebp and Chrome as well for `make gallery` (the site's component
pictures, its poster frame and its social card), and the latest `ssg`
(`cargo install ssg --locked`) for `make site`, which builds
petitcarnets.com into `target/site/public` and checks it. With Node and
Chrome, `make lighthouse` then fails unless every page scores 100 on
Lighthouse's four categories, mobile and desktop
([ADR 0005](docs/adr/0005-lighthouse-ci-for-the-site.md)); CI runs it on
every pull request.

## The gate

`make check` runs every check CI runs on stable:

| Target | What it checks |
| :--- | :--- |
| `make fmt-check` | rustfmt |
| `make clippy` | Clippy pedantic, warnings as errors, with and without the components |
| `make test` | unit, integration, example and doc tests (README included), with and without the components |
| `make doc` | rustdoc with warnings as errors |
| `make fuzz` | ten million generated inputs through the input decoder |
| `make complexity` | the complexity ceilings, against an empty baseline |
| `make semver` | no undeclared breaking change since the last release |
| `make deps` | `cargo tree` prints the crate alone |
| `make bytes` | the renderer writes the committed bytes per frame |
| `make docs-lint` | codespell, REUSE, markdownlint, actionlint, no em dash |
| `make readme` | README.md follows README-TEMPLATE.md; the install snippet names the version |
| `make sbom` | the CycloneDX SBOM is written and valid |

Coverage-guided fuzzing needs a nightly toolchain and cargo-fuzz
(ADR 0004): `cargo +nightly fuzz run -O input` from the repository
root. CI runs it with ClusterFuzzLite on every pull request. An input
that crashes it goes into `fuzz/regressions/input/` with the fix, and
`make test` replays it.

CI also runs what one machine usually cannot: musl, FreeBSD 15, Rust
1.85 on Linux and macOS, coverage at 90 percent (`make coverage`), Miri
(`make miri`), ThreadSanitizer (`make tsan`), the real-terminal suite
(`make pty`) and `make linkcheck`. Mutation testing (`make mutants`)
runs weekly in eight shards, and fails below a score of 85%.

## Tests

- `src/**/tests.rs`: unit tests next to the code.
- `tests/`: the runtime, lifecycle (real processes), the harness, golden
  screens for every example, the components, and the width method (a
  binary of its own, as it changes process state).
- `tests/fixtures/*.tsv`: generated from Go (`scripts/*-fixture/`) and
  compared line by line: input decoding, width, colour, Bubbles.
- `tests/fixtures/unicode/`: Unicode's own test files.
- `scripts/pty-smoke.sh`, `scripts/bsd-smoke.sh`: the examples in a real
  pseudo-terminal, checking the terminal comes back byte for byte.

Set `PETITCARNETS_UPDATE_GOLDEN=1` to rewrite golden files, and commit
them with the reason the bytes changed.

## Releasing

Work for the next version happens on `feat/v<next-version>`. When it is
ready, its CHANGELOG section is dated, the maintainer merges the pull
request and pushes a signed tag; see [CONTRIBUTING.md](CONTRIBUTING.md).
The release workflow then publishes to crates.io, checks the published
`.crate` matches a fresh package byte for byte, writes the SBOM, attests
both, and uploads them with their `SHA256SUMS` as the `release-assets`
artifact for the GitHub release.
