# Clean-checkout build environment for the M1 demo binaries (SoW §8 WP5-08).
# Build context is this directory; the repository itself is mounted at run
# time by build.sh, not copied into the image. See README.md.
#
# Base image: pinned by tag only. The image digest could not be looked up when
# this file was written (docker was not usable on the authoring host), so the
# digest is NOT pinned. To pin it, run
#   docker buildx imagetools inspect debian:trixie-slim
# and pass --build-arg BASE_IMAGE=debian:trixie-slim@sha256:<digest>.
ARG BASE_IMAGE=debian:trixie-slim
FROM ${BASE_IMAGE}

# Rust toolchain: stable 1.99.0 is what docs/wp5-demo.md used for its host
# verification (the floor is rust-version 1.83 in Cargo.toml; there is no
# rust-toolchain file). The version below is explicit.
ARG RUST_VERSION=1.99.0
ARG RUST_TARGET=aarch64-unknown-linux-musl

# Cross tools: aarch64 gcc (the glibc -static route of
# scripts/build-dlm-aarch64.sh) and the host tools that script checks for.
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      ca-certificates curl git file make pkg-config meson ninja-build \
      gcc libc6-dev gcc-aarch64-linux-gnu libc6-dev-arm64-cross binutils-aarch64-linux-gnu \
 && rm -rf /var/lib/apt/lists/*

ENV RUSTUP_HOME=/opt/rustup
ENV CARGO_HOME=/opt/cargo
ENV PATH=/opt/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
RUN curl --proto '=https' --tlsv1.2 -fsSL -o /tmp/rustup-init https://static.rust-lang.org/rustup/dist/$(uname -m)-unknown-linux-gnu/rustup-init \
 && chmod +x /tmp/rustup-init \
 && /tmp/rustup-init -y --no-modify-path --profile minimal --default-toolchain ${RUST_VERSION} \
 && rustup target add --toolchain ${RUST_VERSION} ${RUST_TARGET} \
 && rm -f /tmp/rustup-init \
 && rustc --version

WORKDIR /work
