<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# AGENTS.md: petitcarnets

petitcarnets is Bubble Tea v2 for Rust: the Elm architecture (model,
update, view) for terminal user interfaces, with Bubble Tea's names and
behaviour, and no dependencies. Its core value is that a Go programmer
reads it on sight, and that it never leaves a terminal broken.

The portfolio rules in [`~/Code/AGENTS.md`](https://github.com/sebastienrousseau/standards/blob/main/AGENTS.md)
apply in full (hygiene first, release branches, signed-off commits,
merge authority, no new dependency). The rules below are this
repository's, and win where they are stricter.

## Rules

1. **No dependencies.** `[dependencies]` stays empty
   ([ADR 0001](docs/adr/0001-zero-dependencies.md)); the `No dependencies`
   CI job enforces it. Dev tools in CI need the maintainer's approval by
   name.
2. **`unsafe` lives only in `src/sys.rs` and its submodules.** Every call
   there carries a `// SAFETY:` argument. Anything new that needs libc is
   declared there, tested under Miri where it can be, and on every OS job.
3. **Bubble Tea is the reference.** Names, key strings and behaviour
   follow Bubble Tea v2.2.0 (`f510168f`) and Bubbles v2.2.2. A deliberate
   difference is written in the CHANGELOG and `docs/go-to-rust.md`; an
   undocumented one is a bug.
4. **The bytes written are the contract.** A change to what reaches the
   terminal is a CHANGELOG entry even when no signature moves. Golden
   files (`tests/golden/`) and `scripts/bench/expected.tsv` are updated
   only with `PETITCARNETS_UPDATE_GOLDEN=1` or `--bless`, in a commit
   that says why the bytes changed.
5. **Breaking changes are declared.** `scripts/semver-gate.sh` fails on
   an API break unless this version's CHANGELOG section has a
   `- Breaking:` entry with a migration note
   ([docs/POLICIES.md](docs/POLICIES.md)).
6. **The terminal is restored on every exit path.** A change to the
   loop, the guard, signals or exec runs the real-terminal suite
   (`make pty`) before it is called done.
7. **Every example runs in a test.** `every_example_runs_in_a_test`
   fails for an example with no golden test and no pty check.

## The gate

```bash
make check
```

It runs every check CI runs on stable ([DEVELOPMENT.md](DEVELOPMENT.md)).
Also run `make miri` and `make tsan` for a change to `src/sys*`,
`src/program*` or `src/reader.rs`, and `make mutants` (hours) before a
release.

## Leave alone

- **Generated files**: `src/unicode/*.in` and `src/color/*.in` (fix
  `scripts/gen-*.py` or the Go generator in `scripts/*-fixture/`),
  `tests/fixtures/*.tsv` (regenerate with `go run .` in the matching
  `scripts/*-fixture/`), `.github/demo.gif` (`make demo`).
- **Vendored files**: `tests/fixtures/unicode/` is Unicode's own test
  data, unchanged.
- **The baselines**: `scripts/complexity-baseline.json` is empty and may
  only stay so; `scripts/bench/expected.tsv` changes only with rule 4.
- **Merging, tagging, publishing**: the maintainer's alone. The release
  workflow publishes to crates.io from a signed tag after the
  maintainer approves the `crates-io` environment.
