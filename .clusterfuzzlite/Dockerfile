# SPDX-License-Identifier: Apache-2.0 OR MIT
# ClusterFuzzLite's build image for Rust (AGENTS.md 6.1), pinned by
# digest; Dependabot moves it.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:44ed96e71c8e1123618695f19e2ff18801db978a919ef97fbd5fd9d21b880fa9
COPY . $SRC/petitcarnets
WORKDIR $SRC/petitcarnets
COPY .clusterfuzzlite/build.sh $SRC/
