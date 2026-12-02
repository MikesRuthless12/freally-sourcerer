# The Linux leg of THE PHASE CLOSEOUT (step 5) — `npm run ci:linux`.
#
# ⛔ `ci:local` on Windows cannot catch a Linux-only link error, a `cfg(unix)`
# slip in the app shell, or the WebKitGTK stack: this is the leg that makes a
# `[skip ci]` push safe. Built once and reused: `scripts/ci-linux.mjs` rebuilds
# it only when this file, the toolchain or a pinned tool version changes (the
# image's tag is their hash).
#
# `ubuntu:22.04` on purpose, as `bench-linux.Dockerfile` beside this one: the
# README's Linux numbers were measured on it, and a release's Linux build is
# made on it.
#
# Nothing here reaches the private repository the shared report crate lives
# in: the container compiles offline from a `cargo vendor` snapshot the host
# makes first.
FROM ubuntu:22.04

ARG RUST_TOOLCHAIN
ARG NODE_MAJOR=22
# One exact pnpm, the one this machine runs: `10` took whatever 10.x was newest
# on the day of a build (Gemini's review, S-42).
ARG PNPM_VERSION=10.34.9
ARG NEXTEST_VERSION
ARG CARGO_DENY_VERSION

# The README's build dependencies for Linux, and what a bare image lacks
# beside them. ⚠ `libdbus-1-dev`: GitHub's runner image carries it, a bare
# ubuntu:22.04 does not, and `libdbus-sys` panics in its build script without
# it (`bench-linux.Dockerfile` found that first).
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl git pkg-config xz-utils \
      libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
      librsvg2-dev libssl-dev patchelf libdbus-1-dev \
 && rm -rf /var/lib/apt/lists/*

# Node and pnpm, for the interface's gates and the site's.
RUN curl -fsSL "https://deb.nodesource.com/setup_${NODE_MAJOR}.x" | bash - \
 && apt-get install -y --no-install-recommends nodejs \
 && rm -rf /var/lib/apt/lists/* \
 && npm install -g "pnpm@${PNPM_VERSION}"

# The exact toolchain `rust-toolchain.toml` pins, baked in, or each run would
# download it first. ⚠ `-c` once per component: `--component clippy rustfmt`
# swallows the second name as a positional and rustup-init exits 1.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --profile minimal --default-toolchain "${RUST_TOOLCHAIN}" \
        -c clippy -c rustfmt
ENV PATH=/root/.cargo/bin:$PATH

# cargo-nextest, as its own project releases it for Linux, at the version this
# machine runs: the same runner on both legs.
RUN curl -fsSL "https://get.nexte.st/${NEXTEST_VERSION}/linux" | tar zxf - -C /root/.cargo/bin \
 && cargo nextest --version

WORKDIR /build
