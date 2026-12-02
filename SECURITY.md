<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Security Policy

## Reporting a vulnerability

Report a security problem privately, through GitHub's private
vulnerability reporting:
[report a vulnerability](https://github.com/sebastienrousseau/petitcarnets/security/advisories/new).
Never in a public issue or pull request.

You will get an acknowledgement within 7 days, and an assessment with a
plan or a fix within 30 days. The advisory credits you unless you ask
otherwise.

## Supported versions

Only the latest release on [crates.io](https://crates.io/crates/petitcarnets)
is supported; a fix ships as the next `0.0.x`.

## Scope

petitcarnets reads bytes from a terminal, decodes them into messages, and
writes escape sequences back. In scope:

- input the decoder mishandles: a panic, a hang, unbounded memory or a
  wrong message from any byte sequence a terminal, a paste or a remote
  peer can send;
- anything that leaves the terminal in a mode the program did not set
  after it exits, panics or is signalled;
- undefined behaviour reachable from safe code, which can only come from
  `src/sys.rs` and its submodules;
- escape sequences from untrusted text (a file, a network reply) that
  reach the terminal unfiltered through a component that claims to filter
  them.

## How the code is protected

- **One unsafe boundary.** `unsafe` is denied crate-wide
  (`Cargo.toml` `[lints.rust]`) and allowed only in `src/sys.rs` and its
  submodules: about twenty libc functions, each call with its safety comment. Miri runs
  every test that makes no foreign call, and ThreadSanitizer the rest.
- **Fuzzing.** Ten million generated inputs go through the input decoder
  on every pull request (`Fuzz (10M)` in CI), ClusterFuzzLite fuzzes the
  code each pull request changes, guided by coverage (`Fuzz
  (ClusterFuzzLite)`, [ADR 0004](docs/adr/0004-coverage-guided-fuzzing.md)),
  and the decoder matches Go's on a fixture of 1,701 byte sequences.
- **No dependencies.** `cargo tree` prints the crate alone, held by the
  `No dependencies` CI job ([ADR 0001](docs/adr/0001-zero-dependencies.md)).
- **Terminal restored on every exit path.** A real-terminal suite checks
  quit, panic, SIGINT, SIGTERM, Ctrl-Z and exec on Linux, macOS and
  FreeBSD.

## How the repository is protected

- Commits and release tags are SSH-signed; the keys are in `KEYS.asc`.
- Every GitHub Action is pinned by commit SHA and updated by Dependabot.
- CodeQL, secret scanning with push protection, and the OpenSSF Scorecard
  run on `main`.
- The crate is published by crates.io trusted publishing from a signed tag
  on `main`, after the maintainer approves the deployment. The release
  carries SLSA build provenance and a CycloneDX SBOM; check a download with
  `gh attestation verify petitcarnets-<version>.crate --repo sebastienrousseau/petitcarnets`.
  From 0.0.11 the release also carries the attestation's Sigstore bundle,
  `petitcarnets-<version>.sigstore.json`, to check it offline: add
  `--bundle petitcarnets-<version>.sigstore.json`.
