# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The dev container: the official Rust image, pinned by digest (Dependabot
# moves it), plus the tools `make check` runs, each pinned by version and,
# where downloaded, by SHA-256. Approved by the maintainer on 2026-12-02
# (implementation plan, decision D20). `make linkcheck`, Miri, the
# sanitizers and coverage stay CI's, as on a laptop.
FROM rust:1.100.1-bookworm@sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85

ARG TARGETARCH
ARG NODE_VERSION=24.23.0
ARG NODE_SHA256_X64=2fc22187ff0f84142061112bb34fa8e1f5161172f0735b8aa98ba45917fa2369
ARG NODE_SHA256_ARM64=2887a787e600588c0bac69748f8544b5627aff1e6957634225e6f59940297d7b
ARG ACTIONLINT_VERSION=1.7.12
ARG ACTIONLINT_SHA256_AMD64=8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8
ARG ACTIONLINT_SHA256_ARM64=325e971b6ba9bfa504672e29be93c24981eeb1c07576d730e9f7c8805afff0c6
ARG SEMVER_CHECKS_VERSION=0.51.0
ARG SEMVER_CHECKS_SHA256_AMD64=cacadafaa5cd27ae6d05a74a103266917ebab4c5e43c898360e177d4fbf06a65
ARG SEMVER_CHECKS_SHA256_ARM64=58531fa492d237c71b97d113a6d2a36209d96105956569cd0406aa66226ac928

# Python for the repository's scripts; pipx for codespell and REUSE.
RUN apt-get update \
 && apt-get install -y --no-install-recommends python3 pipx xz-utils \
 && rm -rf /var/lib/apt/lists/*

# Node (markdownlint-cli2 needs 22 or later; Debian has 18).
RUN set -eu; \
    case "$TARGETARCH" in \
      amd64) arch=x64; sum="$NODE_SHA256_X64" ;; \
      arm64) arch=arm64; sum="$NODE_SHA256_ARM64" ;; \
      *) echo "unsupported architecture $TARGETARCH"; exit 1 ;; \
    esac; \
    f="node-v${NODE_VERSION}-linux-${arch}.tar.xz"; \
    curl -fsSLO "https://nodejs.org/dist/v${NODE_VERSION}/${f}"; \
    echo "${sum}  ${f}" | sha256sum -c -; \
    tar -xJf "$f" -C /usr/local --strip-components=1; \
    rm "$f"

# actionlint, from its release, checked.
RUN set -eu; \
    case "$TARGETARCH" in \
      amd64) sum="$ACTIONLINT_SHA256_AMD64" ;; \
      arm64) sum="$ACTIONLINT_SHA256_ARM64" ;; \
    esac; \
    f="actionlint_${ACTIONLINT_VERSION}_linux_${TARGETARCH}.tar.gz"; \
    curl -fsSLO "https://github.com/rhysd/actionlint/releases/download/v${ACTIONLINT_VERSION}/${f}"; \
    echo "${sum}  ${f}" | sha256sum -c -; \
    tar -xzf "$f" -C /usr/local/bin actionlint; \
    rm "$f"

# cargo-semver-checks from its release, checked: building it from source
# needs more memory than Docker's default VM gives.
RUN set -eu; \
    case "$TARGETARCH" in \
      amd64) triple=x86_64-unknown-linux-gnu; sum="$SEMVER_CHECKS_SHA256_AMD64" ;; \
      arm64) triple=aarch64-unknown-linux-gnu; sum="$SEMVER_CHECKS_SHA256_ARM64" ;; \
    esac; \
    f="cargo-semver-checks-${triple}.tar.gz"; \
    curl -fsSLO "https://github.com/obi1kenobi/cargo-semver-checks/releases/download/v${SEMVER_CHECKS_VERSION}/${f}"; \
    echo "${sum}  ${f}" | sha256sum -c -; \
    tar -xzf "$f" -C /usr/local/cargo/bin cargo-semver-checks; \
    rm "$f"

# The versions DEVELOPMENT.md and CI use.
ENV PIPX_HOME=/opt/pipx PIPX_BIN_DIR=/usr/local/bin
RUN pipx install codespell==2.4.3 && pipx install reuse==6.3.0
RUN rustup component add clippy rustfmt \
 && CARGO_BUILD_JOBS=2 cargo install --locked rust-code-analysis-cli@0.0.25 \
 && rm -rf "$CARGO_HOME/registry"
