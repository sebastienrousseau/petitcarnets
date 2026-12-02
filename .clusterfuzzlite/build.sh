#!/bin/bash -eu
# SPDX-License-Identifier: Apache-2.0 OR MIT
# Builds the cargo-fuzz targets in fuzz/ for ClusterFuzzLite, with the
# input fixture as the seed corpus: one file per line, the line's chunks
# joined, so the fixture stays the corpus's one source.
cd "$SRC/petitcarnets"
cargo fuzz build -O
cp fuzz/target/x86_64-unknown-linux-gnu/release/input "$OUT/"
python3 - "$OUT/input_seed_corpus.zip" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w") as z:
    n = 0
    for line in open("tests/fixtures/input.tsv", encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        data = b"".join(bytes.fromhex(c) for c in line.split("\t")[0].split(" "))
        z.writestr(f"fixture-{n:04}", data)
        n += 1
print(f"seed corpus: {n} inputs")
PY
