# ADR 0005: Lighthouse CI holds the site at 100

- Status: Accepted, 2026-12-02 (decision D24 of the implementation plan)

## Context

petitcarnets.com is the project's front door, and the maintainer set
its bar: 10/10 in every category, measured four ways (Lighthouse CI,
PageSpeed Insights, WAVE and Ahrefs). PageSpeed, WAVE and Ahrefs read
the live site, after a deploy. Nothing stopped a pull request from
lowering a score before then: `make site` checks links, the author link,
SRI hashes and ssg's accessibility report, but not performance, best
practices or SEO.

## Decision

`scripts/lighthouse.sh` (`make lighthouse`) runs Lighthouse CI on every
page of the built site, served as GitHub Pages serves it (gzip, a
ten-minute cache, `.github/ci-tools/lighthouse/serve.js`), with the
mobile preset and then the desktop one, three runs a page, and fails
unless the median run of every page scores 100 for performance,
accessibility, best practices and SEO. One run measures the machine as
well as the page: on CI's first run the first page loaded paid for a
cold start and scored 87 for performance, where it scores 100 on every
run locally. The Pages workflow runs it on every pull request, after
`make site`, and keeps the reports when it fails.

`@lhci/cli` 0.14.0, the maintainer's approved choice (2026-12-02), as in
sebastienrousseau.github.io, is installed with `npm ci` from
`.github/ci-tools/lighthouse/package-lock.json`, so every package is
hash-checked, into `target/ci-tools/lighthouse`, outside the source
tree. The runner's own Node and Chrome are used; no Action is
added.

## Consequences

- A CI-only tool: the lockfile holds 297 npm packages (Lighthouse,
  Puppeteer and what they bring). None reaches the crate, its users or
  the site: `cargo tree` still prints one crate (ADR 0001).
- `ws`, `js-yaml` and `semver`, which Lighthouse, Puppeteer and `@lhci/cli`
  use, had advisories in the versions the lockfile named. The manifest's
  `overrides` constrain them to `ws` 7.5.16 and 8.23.4, `js-yaml` 3.15.3
  and `semver` 5.7.3 and 6.3.2 or later, so no affected version resolves;
  on 2026-12-31 `npm audit` found nothing.
- `@lhci/cli` asks for `chrome-launcher` ^0.13.4, which brings rimraf 3
  and glob 7 (GHSA-c6wh-w8c3-cv3g, fixed only in glob 14.0.6, which
  rimraf 3 cannot load). An `overrides` entry moves it to the
  `chrome-launcher` 1.x Lighthouse itself uses, which removes rimraf and
  glob from the tree; `make lighthouse` was run on it.
- Dependabot watches the lockfile, so an advisory there opens a pull
  request, like any other.
- The gate was seen to fail: a page given an image without alt text
  dropped below 100 on accessibility and SEO.
- Lighthouse is one of four measurements. PageSpeed Insights, WAVE and
  Ahrefs are read on the live site after each deploy and recorded in
  the implementation plan.
