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

not run 2026-11-29. The task had to try one real build with `timeout 45m` if docker was available. A docker command (`docker --version`) was refused by the execution environment's permission rules, so no image was built and no container was started, and the build was not retried. No artefacts and no sha256 values exist. The Dockerfile and `build.sh` are therefore **not verified by a build**; only `build.test.sh` was run (observed 2026-11-29: all checks passed, no docker). The first run on a machine with docker should add an `observed` or `failed` entry here.
