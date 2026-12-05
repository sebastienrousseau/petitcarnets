#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Lighthouse CI on every page of the built site (target/site/public, from
# `make site`), served as GitHub Pages serves it (gzip, ten-minute cache),
# once with the mobile preset and once with the desktop one. It fails
# unless every page scores 100 for performance, accessibility, best
# practices and SEO (ADR 0005). Each page runs three times and the median
# run is judged, as Lighthouse advises: one run also measures the
# machine (CI's first page paid for a cold start and scored 87). Needs Node and Chrome; @lhci/cli is
# installed hash-pinned from .github/ci-tools/lighthouse/package-lock.json
# into target/ci-tools/lighthouse.
set -euo pipefail
cd "$(dirname "$0")/.."

# Installed under target/ from the committed manifest and lockfile, so no
# node_modules sits in the source tree.
pinned=.github/ci-tools/lighthouse
tools=target/ci-tools/lighthouse
mkdir -p "$tools"
if ! cmp -s "$pinned/package-lock.json" "$tools/package-lock.json" || [[ ! -d "$tools/node_modules/@lhci/cli" ]]; then
  cp "$pinned/package.json" "$pinned/package-lock.json" "$tools/"
  npm ci --prefix "$tools" --ignore-scripts --no-audit --no-fund
fi
[[ -f target/site/public/index.html ]] || { echo "lighthouse: run make site first" >&2; exit 1; }

port="${LH_PORT:-8790}"
# lab/ holds deliberately stripped copies of the home page for PageSpeed
# (scripts/site.py lab), noindex and unlinked; they are not pages to score.
urls=$(cd target/site/public && find . -name index.html -not -path './api/*' -not -path './lab/*' | sort |
  sed -e 's#^\./##' -e 's#index\.html$##' -e "s#^#\"http://127.0.0.1:${port}/#" -e 's#$#"#' | paste -sd, -)

for preset in mobile desktop; do
  settings='{}'
  [[ "$preset" == desktop ]] && settings='{"preset": "desktop"}'
  config="target/lighthouserc.$preset.json"
  cat >"$config" <<JSON
{
  "ci": {
    "collect": {
      "startServerCommand": "node $pinned/serve.js target/site/public $port",
      "startServerReadyPattern": "lighthouse-fixture listening",
      "url": [$urls],
      "numberOfRuns": ${LH_RUNS:-3},
      "settings": $settings
    },
    "assert": {
      "assertions": {
        "categories:performance": ["error", {"minScore": 1, "aggregationMethod": "median-run"}],
        "categories:accessibility": ["error", {"minScore": 1, "aggregationMethod": "median-run"}],
        "categories:best-practices": ["error", {"minScore": 1, "aggregationMethod": "median-run"}],
        "categories:seo": ["error", {"minScore": 1, "aggregationMethod": "median-run"}]
      }
    },
    "upload": {"target": "filesystem", "outputDir": "target/lighthouse/$preset"}
  }
}
JSON
  echo "lighthouse: $preset"
  "$tools/node_modules/.bin/lhci" autorun --config="$config"
done
echo "lighthouse: every page 100 on all four categories, mobile and desktop"
