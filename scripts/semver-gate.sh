#!/usr/bin/env bash
# Semver gate: compares the public API with the last release on
# crates.io under patch rules (every 0.0.x bump is major to Cargo, so
# plain cargo-semver-checks would pass anything). A breaking change
# passes only when this version's CHANGELOG section declares one with a
# "- Breaking:" entry, which carries its migration note.
set -euo pipefail
cd "$(dirname "$0")/.."

# This version's section (dated once the release is prepared): from its
# heading to the next one. The baseline is the release under it.
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
section="$(awk -v h="## [$version]" 'index($0, "## [") == 1 {n = index($0, h) == 1 ? 1 : 0} n' CHANGELOG.md)"
[[ -n "$section" ]] || {
  echo "CHANGELOG.md has no section for $version"
  exit 1
}
baseline="$(awk -v h="## [$version]" 'index($0, h) == 1 {f = 1; next} f && /^## \[/ {print; exit}' CHANGELOG.md |
  sed -E 's/^## \[([0-9.]+)\].*/\1/')"
echo "baseline: petitcarnets $baseline from crates.io"

if cargo semver-checks --baseline-version "$baseline" --release-type patch; then
  echo "ok: no breaking change since $baseline"
  exit 0
fi
if grep -q '^- Breaking:' <<< "$section"; then
  echo "ok: breaking changes since $baseline, declared in CHANGELOG.md"
  exit 0
fi
echo "FAIL: breaking changes since $baseline, and CHANGELOG.md's $version"
echo "section has no '- Breaking:' entry saying so and how to migrate"
exit 1
