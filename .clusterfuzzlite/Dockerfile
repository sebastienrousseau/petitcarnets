# SPDX-License-Identifier: Apache-2.0 OR MIT
# ClusterFuzzLite's build image for Rust (AGENTS.md 6.1), pinned by
# digest; Dependabot moves it.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:7fdc970718a07947e79c44590bd26503ed46eb7c691fbef0214f7a9278c1d089
COPY . $SRC/petitcarnets
WORKDIR $SRC/petitcarnets
COPY .clusterfuzzlite/build.sh $SRC/
