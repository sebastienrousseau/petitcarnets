# SPDX-License-Identifier: Apache-2.0 OR MIT
# ClusterFuzzLite's build image for Rust (AGENTS.md 6.1), pinned by
# digest; Dependabot moves it.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:04d8f7402b077287a508306c1c16a2eddef2bcf99f12b6bb0cf7b3e00d904b23
COPY . $SRC/petitcarnets
WORKDIR $SRC/petitcarnets
COPY .clusterfuzzlite/build.sh $SRC/
