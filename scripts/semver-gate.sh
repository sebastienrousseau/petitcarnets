#!/usr/bin/env bash
# Semver gate: compares the public API with the last release on
# crates.io under patch rules (every 0.0.x bump is major to Cargo, so
# plain cargo-semver-checks would pass anything). A breaking change
# passes only when the unreleased CHANGELOG section declares one with a
# "- Breaking:" entry, which carries its migration note.
set -euo pipefail
cd "$(dirname "$0")/.."

# The unreleased section: from the first heading to the next one.
unreleased="$(awk '/^## \[/{n++} n==1' CHANGELOG.md)"
[[ "$(head -1 <<< "$unreleased")" == *"- Unreleased" ]] || {
  echo "CHANGELOG.md has no unreleased section at the top"
  exit 1
}
# The last release: the first dated heading.
baseline="$(grep -m1 -E '^## \[[0-9.]+\] - [0-9]{4}-' CHANGELOG.md | sed -E 's/^## \[([0-9.]+)\].*/\1/')"
echo "baseline: petitcarnets $baseline from crates.io"

if cargo semver-checks --baseline-version "$baseline" --release-type patch; then
  echo "ok: no breaking change since $baseline"
  exit 0
fi
if grep -q '^- Breaking:' <<< "$unreleased"; then
  echo "ok: breaking changes since $baseline, declared in CHANGELOG.md"
  exit 0
fi
echo "FAIL: breaking changes since $baseline, and CHANGELOG.md's unreleased"
echo "section has no '- Breaking:' entry saying so and how to migrate"
exit 1
