# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Developer tasks. `make check` is the single gate: every check CI runs on
# one machine with stable Rust. CI also runs the jobs a laptop usually
# cannot (musl, FreeBSD, Rust 1.85, nightly Miri and ThreadSanitizer);
# each has its own target here. The weekly mutation run is `make mutants`.

CARGO   ?= cargo
NPX     ?= npx --yes
MDLINT  := markdownlint-cli2@0.24.1

.PHONY: help check fmt fmt-check clippy test doc fuzz complexity semver deps \
        bytes docs-lint readme linkcheck sbom coverage miri tsan pty mutants demo gallery site lighthouse clean

help: ## List the tasks
	@grep -hE '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-12s %s\n", $$1, $$2}'

check: fmt-check clippy test doc fuzz complexity semver deps bytes docs-lint readme sbom ## Run every gate CI runs on stable
	@echo "make check: all gates passed"

fmt: ## Format the Rust sources
	$(CARGO) fmt --all

fmt-check: ## Formatting is rustfmt's
	$(CARGO) fmt --all -- --check

clippy: ## Clippy pedantic, warnings are errors, with and without the components
	$(CARGO) clippy --all-targets -- -D warnings
	$(CARGO) clippy --all-targets --no-default-features -- -D warnings

test: ## Unit, integration, example and doc tests, with and without the components
	$(CARGO) test --all-targets
	$(CARGO) test --all-targets --no-default-features
	$(CARGO) test --doc

doc: ## API docs with warnings as errors
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --no-deps --all-features

fuzz: ## Ten million inputs through the input decoder
	$(CARGO) test --release --lib -- --ignored fuzz_ten_million

complexity: ## Complexity ceilings against scripts/complexity-baseline.json (needs rust-code-analysis-cli)
	scripts/complexity-gate.py

semver: ## No undeclared breaking change since the last release (needs cargo-semver-checks)
	bash scripts/semver-gate.sh

deps: ## The dependency tree is the crate alone
	@n=$$($(CARGO) tree --edges normal --prefix none | sort -u | grep -cv '^petitcarnets ' || true); \
	if [ "$$n" != "0" ]; then $(CARGO) tree --edges normal; echo "petitcarnets must have no dependencies"; exit 1; fi

bytes: ## The renderer writes the committed bytes per frame
	cd scripts/bench && $(CARGO) run --release --locked --no-default-features -- --check expected.tsv

docs-lint: ## codespell, REUSE, markdownlint, actionlint, and no em dash in the README or CHANGELOG
	codespell
	reuse lint --quiet
	$(NPX) $(MDLINT)
	actionlint
	@! grep -n "—" README.md CHANGELOG.md .github/pull_request_template.md || { echo "em dash found"; exit 1; }

readme: ## README.md follows README-TEMPLATE.md's headings, with no unresolved {{TOKEN}}
	python3 scripts/readme-check.py

linkcheck: ## Every link in the Markdown files (network; config in lychee.toml)
	lychee '*.md' 'docs/**/*.md'

sbom: ## Write and validate the CycloneDX SBOM of the crate
	python3 scripts/sbom.py --check

coverage: ## Line coverage of the library, at least 90% (Linux; needs cargo-llvm-cov)
	eval "$$($(CARGO) llvm-cov show-env --export-prefix)" && \
	$(CARGO) llvm-cov clean --workspace && \
	$(CARGO) test --lib --tests && scripts/pty-smoke.sh && \
	$(CARGO) llvm-cov report --summary-only --ignore-filename-regex 'examples/' --fail-under-lines 90

miri: ## Undefined behaviour checks (nightly, as CI runs them)
	MIRIFLAGS=-Zmiri-disable-isolation $(CARGO) +nightly miri test --lib --test harness --test golden --test runtime -- \
	  --skip every_fixture_line --skip widths_and_tokens_match_go --skip fuzz_a_hundred_thousand_inputs \
	  --skip a_long_sequence_of_instant_commands --skip a_program_that_never_idles_is_reported --skip bubbles:: \
	  --skip unicode::tests::ucd::

tsan: ## Data race checks (nightly, Linux x86-64)
	RUSTFLAGS=-Zsanitizer=thread TSAN_OPTIONS=halt_on_error=1 \
	$(CARGO) +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu --lib --tests

pty: ## The real-terminal suite (Linux: util-linux script; macOS and BSD: the smoke test)
	@if [ "$$(uname)" = Linux ]; then scripts/pty-smoke.sh; else bash scripts/bsd-smoke.sh; fi

mutants: ## Mutation testing of the core modules (.cargo/mutants.toml; hours)
	$(CARGO) mutants --no-shuffle

demo: ## Re-render the demo (README GIF, site WebM and MP4) from .github/demo.tape (needs vhs)
	vhs .github/demo.tape

lighthouse: site ## Lighthouse CI: every page 100 on all four categories, mobile and desktop (needs Node, Chrome)
	scripts/lighthouse.sh

gallery: ## Re-render the site's component gallery, site/assets/gallery/*.webp (needs vhs, ffmpeg)
	scripts/gallery.sh

site: ## Build petitcarnets.com into target/site/public and check it (needs the latest ssg)
	python3 scripts/site.py assemble
	ssg build -f site/ssg.toml -q
	python3 scripts/site.py publish
	python3 scripts/site.py check

clean: ## Remove build output
	$(CARGO) clean
	rm -rf mutants.out mutants.out.old target/sbom
