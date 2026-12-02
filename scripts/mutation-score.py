#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Mutation score of the core modules, from cargo-mutants reports.

Reads every <dir>/caught.txt, missed.txt and timeout.txt (one per shard
of the weekly run) and prints the score: caught over caught, missed and
timed out. A timed-out mutant counts as not killed (AGENTS.md section 2:
it is rerun with a longer timeout, never assumed caught). Unviable
mutants do not count. With --min, exits 1 when the score is below it.

    scripts/mutation-score.py --min 85 mutants.out-*/
"""

import argparse
import pathlib
import sys

KINDS = ("caught", "missed", "timeout", "unviable")


def count(dirs):
    """Mutants of each kind across the report directories."""
    totals = dict.fromkeys(KINDS, 0)
    for directory in dirs:
        for kind in KINDS:
            path = pathlib.Path(directory) / f"{kind}.txt"
            if path.is_file():
                totals[kind] += sum(1 for line in path.read_text(encoding="utf-8").splitlines() if line.strip())
    return totals


def score(totals):
    """Caught over viable mutants, as a percentage; None when none ran."""
    viable = totals["caught"] + totals["missed"] + totals["timeout"]
    return 100.0 * totals["caught"] / viable if viable else None


def main(argv=None):
    """Print the counts and the score; enforce --min."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("dirs", nargs="+", help="cargo-mutants report directories")
    parser.add_argument("--min", type=float, help="fail below this score (percent)")
    args = parser.parse_args(argv)
    totals = count(args.dirs)
    result = score(totals)
    print(" ".join(f"{kind}={totals[kind]}" for kind in KINDS))
    if result is None:
        print("mutation score: no viable mutant in the reports", file=sys.stderr)
        return 1
    print(f"mutation score: {result:.1f}%")
    if args.min is not None and result < args.min:
        print(f"mutation score {result:.1f}% is below the threshold {args.min}%", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
