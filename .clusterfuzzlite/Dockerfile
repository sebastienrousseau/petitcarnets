# SPDX-License-Identifier: Apache-2.0 OR MIT
# ClusterFuzzLite's build image for Rust (AGENTS.md 6.1), pinned by
# digest; Dependabot moves it.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:6dcc9747714999670c3e4d03fdbd598f39161f6a3dc7424d694e1ea8c097d8f2
COPY . $SRC/petitcarnets
WORKDIR $SRC/petitcarnets
COPY .clusterfuzzlite/build.sh $SRC/
