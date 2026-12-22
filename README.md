# hwlayer-manager

A cross-platform **hardware composition engine**. Applications hand it
completed rendering buffers; the engine decides how to present them on the
display hardware: direct scanout, hardware overlay planes and, where a backend
explicitly supports it, pre-composition. It is not a toolkit or a compositor
(not a replacement for Slint, Qt, YakoGL or Weston); it only arranges content
that others have already rendered. The full scope, architecture and milestones
are in [`SoW.md`](SoW.md) (§1 objectives, §3 architecture).

The design is a `no_std`, allocation-free Rust planning core (scene and
capability model, plane assignment and validation, buffer and presentation
state machine) behind a display-backend interface. Backends are a Linux
DRM/KMS atomic backend that takes a file descriptor (a DRM lease descriptor
from AGL drm-lease-manager works the same as a device node), and
Zephyr/MCU-side backends written against a C ABI.

The project follows a statement of work with three hardware milestones: M1,
NXP i.MX95 on Linux through DRM/KMS and a DRM lease; M2, the i.MX95 Cortex-M7
on Zephyr; M3, the TI AM62P display subsystem from its MCU R5F. Many other
boards (Rockchip RK3588 and RK3572, Raspberry Pi 4 and 5, STM32MP257,
i.MX8M Plus) are used to test the DRM backend against more drivers; their
results are not milestone results.

## Status

Every statement here comes from a page in `docs/`, which gives the date and
says whether a fact was *observed* on a board, *read from source* or
*inferred*. Host tests, CI and the virtual vkms device prove nothing about
hardware.

- **M1, i.MX95 Linux: passed, with stated gaps.**
  [`docs/m1-imx95-report.md`](docs/m1-imx95-report.md) records multi-plane
  composition through `composition-drm` on a Toradex Verdin iMX95, over a
  kernel lease and AGL drm-lease-manager (observed 2026-11-27 and
  2026-11-28). The board is not the NXP EVK the SoW names; whether it counts
  as equivalent is the project owner's decision. No Weston lease was shown.
  The demo from a clean checkout is [`docs/wp5-demo.md`](docs/wp5-demo.md).
- **M2, i.MX95 Zephyr: blocked; nothing has run on hardware.** The System
  Manager configuration the board ships with does not let Linux start the M7
  through remoteproc, nor the M7 own the display (read from source,
  [`docs/imx95-verdin-sm-config.md`](docs/imx95-verdin-sm-config.md),
  [`docs/imx95-zephyr-feasibility.md`](docs/imx95-zephyr-feasibility.md),
  [`docs/imx95-m2-blocker-report.md`](docs/imx95-m2-blocker-report.md)). The
  Zephyr apps and the LDB driver are host-built only
  ([`docs/m2-status.md`](docs/m2-status.md)).
- **M3, AM62P: in progress.** The eight base scenes passed on the MCU R5F of
  a Toradex Verdin AM62P, two hardware planes with latches counted
  ([`docs/m3-am62p-report.md`](docs/m3-am62p-report.md), observed
  2026-11-30). The safety-layer and producer-failure scenes under real
  concurrency (M3-03) have no board result yet
  ([`docs/m3-remaining-roadmap.md`](docs/m3-remaining-roadmap.md)).
- **WP5, upstreaming and demo:** the proposal is
  [`docs/wp5-proposal.md`](docs/wp5-proposal.md); what is still missing is
  in [`docs/sow-traceability.md`](docs/sow-traceability.md) and
  [`docs/open-issues.md`](docs/open-issues.md).

What is known about each display controller, and how it is known, is in
[`docs/platform-capabilities.md`](docs/platform-capabilities.md).

## Repository layout

| Path | What it is |
| --- | --- |
| `crates/composition-core` | `no_std`, allocation-free data model, plane planner and presentation state machine; the backend contract. No dependencies, no `unsafe`. |
| `crates/composition-fake` | Fake display backend for host tests (shadow registers, vsync under test control, injectable failures). |
| `crates/composition-drm` | Linux DRM/KMS atomic backend; reports the capabilities of whatever device or lease descriptor it is given, validates with `TEST_ONLY`. |
| `crates/composition-fd` | Owns the `sync_file` descriptors that DRM out-fences hand back, and the fence sources used in tests. |
| `crates/composition-trace` | `no_std` text format (`CETRACE v=1`) for engine traces: formatter, strict parser and sink. |
| `crates/composition-blend` | `no_std` software blend of one layer into another's buffer, for frames with more layers than planes ([design](docs/precomposition-design.md)). Not hardware composition. |
| `crates/composition-dmabuf` | CPU access to a DMA-BUF by copies, for that blend on Linux; holds the `mmap` and cache maintenance calls. |
| `crates/composition-ffi` | C ABI of the engine, with the backend supplied by C; header `crates/composition-ffi/include/composition_engine.h`. |
| `crates/composition-ffi-staticlib` | The same C ABI as the static library `libcomposition_engine.a`, for C programs and bare-metal firmware. |
| `backends/twoplane` | Backend for a display driver with two planes on one output, written in C (`ce_twoplane.c`), with its host tests. |
| `tools/drm-harness` | Producer harness that drives `composition-drm` on a real output ([README](tools/drm-harness/README.md)). |
| `tools/liftoff-crosscheck` | Cross-check of the planner against libliftoff; outside the workspace and CI ([README](tools/liftoff-crosscheck/README.md)). |
| `tools/vm-init` | PID 1 of the throwaway QEMU VM that runs the vkms tests. |
| `tests/board`, `tests/zephyr` | Zephyr applications for the boards and for QEMU ([README](tests/board/README.md)). |
| `zephyr-drivers` | Zephyr driver modules kept here until they go upstream. |
| `docs` | Designs, source studies and dated board records ([index](docs/README.md)). |
| `scripts` | Checks and board tools ([index](scripts/README.md)). |

Every crate except `composition-ffi`, `composition-dmabuf` and
`composition-fd` forbids `unsafe` code; those need it at the C, mapped-memory
and file-descriptor boundaries and document each use.

## Build and test

```sh
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

`cargo test --workspace` also compiles the C tests with the system `cc`. The
tests against the kernel's virtual display driver run inside a QEMU VM and
change nothing on the host:

```sh
scripts/vkms-vm-test.sh
```

Bare-metal builds (after `rustup target add thumbv7em-none-eabihf`):

```sh
cargo build -p composition-core --target thumbv7em-none-eabihf
cargo build -p composition-ffi-staticlib --no-default-features \
    --features panic-handler --target thumbv7em-none-eabihf --release
```

`scripts/check-all.sh` runs the CI steps locally ([`docs/ci.md`](docs/ci.md)).
Zephyr apps are built as their READMEs describe, in the workspace that
[`docs/zephyr-workspace.md`](docs/zephyr-workspace.md) pins; writing and
running a board test is in [`docs/board-tests.md`](docs/board-tests.md).

## Documentation

- [`SoW.md`](SoW.md): scope, architecture, work packages and milestones.
- [`docs/README.md`](docs/README.md): every document, grouped by subject.
- [`docs/architecture.md`](docs/architecture.md) and
  [`docs/glossary.md`](docs/glossary.md): how the engine is built, and its
  terms.
- [`CHANGELOG.md`](CHANGELOG.md): what changed.

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) and the
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Report security problems as
[`SECURITY.md`](SECURITY.md) describes, not in a public issue.

## Licence

Apache License 2.0 ([`LICENSE`](LICENSE)). Third-party material and the
components used to build and test are listed in [`NOTICE`](NOTICE) and
[`docs/third-party-licences.md`](docs/third-party-licences.md).
