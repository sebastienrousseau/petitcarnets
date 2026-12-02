#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Hold README.md to README-TEMPLATE.md.

Checks that README.md has the template's `##` and `###` headings in the
template's order (with {{PROJECT_NAME}} and {{ECOSYSTEM_NAME}} filled
in), no unresolved {{TOKEN}}, and that the install snippet names the
version in Cargo.toml.

The template is the one the standards repository publishes, read from
$README_TEMPLATE, else ~/Code/README-TEMPLATE.md, else fetched at the
pinned commit below, so this script keeps no copy of its headings.
"""

import os
import pathlib
import re
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
STANDARDS_COMMIT = "689e95adb6168117274f02ce02c53ace0f22d08c"  # standards v0.0.16
TEMPLATE_URL = (
    "https://raw.githubusercontent.com/sebastienrousseau/standards/"
    f"{STANDARDS_COMMIT}/README-TEMPLATE.md"
)
FILL = {"PROJECT_NAME": "petitcarnets", "ECOSYSTEM_NAME": "Rust"}


def template():
    """The template's text, from the first place that has it."""
    for candidate in (os.environ.get("README_TEMPLATE"), "~/Code/README-TEMPLATE.md"):
        if candidate and pathlib.Path(candidate).expanduser().is_file():
            return pathlib.Path(candidate).expanduser().read_text(encoding="utf-8")
    with urllib.request.urlopen(TEMPLATE_URL, timeout=30) as response:  # noqa: S310
        return response.read().decode("utf-8")


def headings(text):
    """`##` and `###` headings outside fenced code, in order."""
    found, fenced = [], False
    for line in text.splitlines():
        if line.startswith("```"):
            fenced = not fenced
        elif not fenced and re.match(r"#{2,3} ", line):
            found.append(line.strip())
    return found


def expected_headings(text):
    """The template's headings with the fixed placeholders filled in."""
    filled = [re.sub(r"\{\{(\w+)\}\}", lambda m: FILL.get(m[1], m[0]), h) for h in headings(text)]
    return [h for h in filled if "{{" not in h]


def in_order(wanted, have):
    """The wanted headings missing from `have`, or out of order."""
    problems, position = [], -1
    for heading in wanted:
        if heading not in have:
            problems.append(f"missing heading: {heading}")
        elif have.index(heading) < position:
            problems.append(f"out of order: {heading}")
        else:
            position = have.index(heading)
    return problems


def version_problems(readme):
    """The install snippet names Cargo.toml's version."""
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    version = re.search(r'^version = "([^"]+)"', cargo, re.M)[1]
    if f'petitcarnets = "{version}"' not in readme:
        return [f'install snippet does not say petitcarnets = "{version}"']
    return []


def main():
    """Print each problem; exit 1 if there is one."""
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    problems = in_order(expected_headings(template()), headings(readme))
    problems += [f"unresolved token: {t}" for t in sorted(set(re.findall(r"\{\{\w+\}\}", readme)))]
    problems += version_problems(readme)
    for problem in problems:
        print(f"readme: {problem}", file=sys.stderr)
    print("readme: matches README-TEMPLATE.md" if not problems else f"readme: {len(problems)} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
