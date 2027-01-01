# SPDX-License-Identifier: Apache-2.0 OR MIT
# ClusterFuzzLite's build image for Rust (AGENTS.md 6.1), pinned by
# digest; Dependabot moves it.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:b8b9f2da8f7e1a987ab1360e952c0a15caf63e028aa5603a6c335acce298a406
COPY . $SRC/petitcarnets
WORKDIR $SRC/petitcarnets
COPY .clusterfuzzlite/build.sh $SRC/
