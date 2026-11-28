# wp5-container: containerised clean-checkout build of the M1 demo (WP5-08)

Builds the four aarch64 binaries of the M1 demo (`probe`, `drm-harness`, `drm-lease-manager`, `dlm-client-test`) from a fresh clone of a commit inside a Docker container. It is a convenience next to `docs/wp5-demo.md`, which stays the documented path; nothing depends on this container build. It makes no hardware claim: it builds, it does not run anything on a board.

```sh
sh scripts/wp5-container/build.sh -o <outdir> [-c <commit>] [-i <image-tag>]
sh scripts/wp5-container/build.test.sh      # host test, needs no docker
```

- `Dockerfile`: Debian `trixie-slim` (tag only, see below), `gcc-aarch64-linux-gnu` and the meson/ninja tools, Rust `1.99.0` (the version `docs/wp5-demo.md` used for its host verification; the floor is `rust-version = "1.83"`) with the `aarch64-unknown-linux-musl` target.
- `build.sh`: builds the image, mounts the repository read-only, clones `-c` (default `HEAD`) into a fresh directory in the container, runs `scripts/cross-aarch64.sh` (probe and drm-harness) and `scripts/build-dlm-aarch64.sh` (drm-lease-manager, dlm-client-test; sources pinned by commit hash there), and copies the four binaries plus `SHA256SUMS` to `<outdir>`. The commit must exist in the local repository; uncommitted changes are not built.
- Needs network access in the container (crates.io, static.rust-lang.org, the three pinned source repositories). Nothing is pushed to a registry.
- `build.test.sh` checks `--help`, bad arguments, `sh -n` (and shellcheck if installed), and that the Dockerfile pins tag and versions without `latest`.

## Pinning

- Base image: **tag only** (`debian:trixie-slim`), not by digest: the digest could not be looked up (read from the Dockerfile; docker was not usable when it was written). Pin it with `--build-arg BASE_IMAGE=debian:trixie-slim@sha256:<digest>` after `docker buildx imagetools inspect`.
- Apt packages are not version-pinned; they come from the Debian trixie index of the build day. Binary bit-for-bit reproducibility is **not measured**.
- The musl `rustup-init` is fetched from static.rust-lang.org without a checksum check by the Dockerfile.

## Run record

observed 2026-11-29. One build, wrapped in `timeout 45m`, finished well inside the limit (exit 0, wall time not recorded). Host facts: Docker 29.10.0 (client), image `hwl-wp5-build:local` 1.43 GB disk usage, x86-64 host, `rustc 1.99.0 (b940084d7 2026-09-28)` with `toolchain: active` and target `aarch64-unknown-linux-musl`, daemon built through the `aarch64-linux-gnu-gcc` route at the pins drm-lease-manager `68c48758c46d`, libdrm `25dec5b91fe4`, tomlc99 `62ce93ceb713`. `file` reports all executables as `ELF 64-bit LSB executable, ARM aarch64`, statically linked (daemon and dlm-client-test stripped). The base image was not pinned by digest. SHA-256 of the artefacts (one build, not compared with a second build, so bit-for-bit reproducibility is **not measured**):

```
a3082fce2155b9ee11faf55f25d033fe4c258183cee855d989a0f8dcfafc337c  probe
98d096d7c5232749144217ff1695364c15f853a68924565809fbf2b2c185dc55  drm-harness
bc3c3746d80a9843dd59fa7a8b2b7dc3e6c7fc69e45ca18cfbdefe52e687278c  drm-lease-manager
8126af45b515b88b5f10942dc4367d0f0a4b2e03039cf43bd8baf74e084bc88d  dlm-client-test
```

The build ran from the committed workspace commit of this item; the artefacts were not run on any board. Earlier in the same day the first attempt was recorded as "not run" because docker was refused by permissions; that was not a build failure.
