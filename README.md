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

## Licence

Apache License 2.0. See [`LICENSE`](LICENSE) for the terms, [`NOTICE`](NOTICE)
and [`docs/third-party-licences.md`](docs/third-party-licences.md).

## Crate map

| Path | What it is |
| --- | --- |
| `crates/composition-core` | `no_std` data model, plane planner and presentation state machine; the backend contract. No `unsafe`. |
| `crates/composition-fake` | Host-only fake display backend (shadow registers, test-controlled vsync) for deterministic tests of the core. |
| `crates/composition-drm` | Linux DRM/KMS atomic backend; reports the capabilities of whatever descriptor it is given. |
| `crates/composition-ffi` | C ABI of the engine, with backends implemented in C; header at `crates/composition-ffi/include/composition_engine.h`. The one crate that needs `unsafe`. |
| `crates/composition-ffi-staticlib` | The same C ABI built as the static library `libcomposition_engine.a` for C programs. |
| `backends/twoplane` | Backend for a display driver with two planes on one output, written in C (`ce_twoplane.c`); the crate holds only its host tests. |
| `tools/drm-harness` | Producer harness that drives `composition-drm` on a real DRM output; see its [`README`](tools/drm-harness/README.md). |
| `tools/vm-init` | PID 1 of the throwaway VM for the vkms tests. |

## Build and test (host)

```sh
cargo build
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

`cargo test --workspace` also compiles and runs the C tests with the system
`cc`. The vkms tests are ignored by default.

### Bare-metal (thumbv7em) builds

CI also runs these two (needs `rustup target add thumbv7em-none-eabihf`):

```sh
cargo build -p composition-core --target thumbv7em-none-eabihf
cargo build -p composition-ffi-staticlib --no-default-features --features panic-handler --target thumbv7em-none-eabihf --release
```

CI is described in [`docs/ci.md`](docs/ci.md). A green run says nothing about
hardware. `scripts/check-all.sh` runs the CI steps locally.

## Scripts

- `scripts/cross-aarch64.sh`: cross-builds the DRM backend, its `probe` example and the harness for aarch64 Linux.
- `scripts/build-dlm-aarch64.sh`: build recipe for AGL drm-lease-manager for aarch64 (no binary produced yet, see [`docs/dlm-aarch64.md`](docs/dlm-aarch64.md)).
- `scripts/vkms-vm-test.sh`, `scripts/vkms-harness-test.sh`: boot a kernel in QEMU and run the vkms tests, and the harness on vkms.
- `scripts/camera-check.py`: host checker for camera pictures of the two-plane test patterns ([`scripts/camera-check-README.md`](scripts/camera-check-README.md)).
- `scripts/probe-table.py`: table from probe output ([`scripts/probe-table-README.md`](scripts/probe-table-README.md)).
- `scripts/imx95-session.sh`: host-side helper for short sessions on the Verdin iMX95 ([`scripts/imx95-session-README.md`](scripts/imx95-session-README.md)).
- `scripts/imx95-m7-rproc.sh`: load, stop and restore for the i.MX95 M7 through remoteproc (host test `scripts/imx95-m7-rproc.test.sh`).
- `scripts/prepare-zephyr.sh`: pinned Zephyr workspace and SDK preparation ([`docs/zephyr-workspace.md`](docs/zephyr-workspace.md)).
- Checks: `scripts/check-all.sh`, `scripts/check-doc-links.sh` (`--anchors` also checks fragments), `scripts/check-ffi-header.sh`, `scripts/check-zephyr-apps.sh`, `scripts/check-no-board-secrets.sh`, `scripts/check-no-farm-ids.sh`, `scripts/check-m1-report.sh`. Several have a `.test.sh` beside them.

## Zephyr apps

Board-test applications for SoW milestone M2, kept in the repository:

- [`tests/board/imx95_m7`](tests/board/imx95_m7/README.md): i.MX95 Cortex-M7 hello and read-only DPU probe (upstream Zephyr).
- [`tests/board/imx95_m7_engine`](tests/board/imx95_m7_engine/README.md): the engine's C ABI on the M7, presenting fixed scenes to a backend that describes the stock Zephyr DPU driver.
- [`tests/board/imx95_m7_scanout`](tests/board/imx95_m7_scanout/README.md): framebuffer scanout from the i.MX95 Cortex-M7 through Zephyr's display API, with per-frame timing hooks. Host builds only; its README records that nothing has been run on hardware and no timing is measured.

QEMU apps, not hardware results (they count towards no milestone):

- [`tests/zephyr/qemu_engine`](tests/zephyr/qemu_engine/README.md): the engine's C ABI under Zephyr in QEMU.
- [`tests/zephyr/display_dummy`](tests/zephyr/display_dummy/README.md): the engine over Zephyr's dummy display under QEMU.

Writing and running one: [`docs/board-tests.md`](docs/board-tests.md).

## Documentation

- [`SoW.md`](SoW.md): statement of work: objectives, architecture, work packages, milestones.
- [`CONTRIBUTING.md`](CONTRIBUTING.md), [`SECURITY.md`](SECURITY.md), [`CHANGELOG.md`](CHANGELOG.md), [`NOTICE`](NOTICE), [`docs/third-party-licences.md`](docs/third-party-licences.md), [`LICENSE`](LICENSE).
- [`.github/pull_request_template.md`](.github/pull_request_template.md) and the [board-result issue template](.github/ISSUE_TEMPLATE/board-result.md).

### Overview and traceability

- [`docs/glossary.md`](docs/glossary.md): terms of the engine, DRM, Zephyr and the i.MX95.
- [`docs/sow-traceability.md`](docs/sow-traceability.md): SoW deliverables and milestone criteria mapped to repository evidence.
- [`docs/sow-1-audit.md`](docs/sow-1-audit.md): SoW §1 background and objectives, audited one requirement at a time with the observed / read-from-source / inferred evidence split.
- [`docs/sow-3-audit.md`](docs/sow-3-audit.md): SoW §3 diagram, §3.1 Core and §3.2 Platform boundary, audited one requirement at a time.
- [`docs/sow-3-3-audit.md`](docs/sow-3-3-audit.md): SoW §3.3 backend contract, each item of the "final API must additionally define" list mapped to its type or function.
- [`docs/sow-12-audit.md`](docs/sow-12-audit.md): SoW §12 repository structure (proposal) compared with the actual tree.
- [`docs/architecture.md`](docs/architecture.md): engine architecture overview.
- [`docs/testing.md`](docs/testing.md): test map from SoW §10 to the tests in this repository.
- [`docs/msrv.md`](docs/msrv.md): minimum Rust version of the workspace.
- [`docs/trace-format.md`](docs/trace-format.md): trace line format for engine events (proposal, X-03).
- [`docs/open-issues.md`](docs/open-issues.md): open issues for M2, M3, WP5 and cross-cutting.
- [`docs/platform-capabilities.md`](docs/platform-capabilities.md): what is known about each target and how (vkms / source / inferred), plus the planned tools.

### i.MX95 Zephyr (M2) studies

- [`docs/imx95-zephyr-feasibility.md`](docs/imx95-zephyr-feasibility.md): who owns the display, from source reading.
- [`docs/imx95-zephyr/README.md`](docs/imx95-zephyr/README.md): evidence directory; holds a dated read-only board snapshot, [`observed-2026-11-27.txt`](docs/imx95-zephyr/observed-2026-11-27.txt).
- [`docs/imx95-sm-display-lm.md`](docs/imx95-sm-display-lm.md): a System Manager configuration giving the display to the M7 (inferred).
- [`docs/imx95-m7-verdin-bsp.md`](docs/imx95-m7-verdin-bsp.md): Verdin iMX95 M7 BSP facts (source study).
- [`docs/imx95-m7-scmi.md`](docs/imx95-m7-scmi.md): SCMI reach for display clocks and power domains under Zephyr.
- [`docs/imx95-m7-lvds-route.md`](docs/imx95-m7-lvds-route.md): DPU to LVDS panel route (source study).
- [`docs/imx95-m7-fb-memory.md`](docs/imx95-m7-fb-memory.md): scanout buffer memory, cache and MPU rules on the M7.
- [`docs/imx95-m7-rpmsg-log.md`](docs/imx95-m7-rpmsg-log.md): taking the Zephyr log over rpmsg / trace buffer (design).
- [`docs/imx95-m7-overlay-design.md`](docs/imx95-m7-overlay-design.md): two-plane DPU overlay under Zephyr (design).
- [`docs/imx95-m7-backend-contract.md`](docs/imx95-m7-backend-contract.md): mapping the engine backend contract onto Zephyr.
- [`docs/imx95-twoplane-port.md`](docs/imx95-twoplane-port.md): filling the two-plane backend's tables for the i.MX95 DPU (design).
- [`docs/imx95-m7-dpu-driver.md`](docs/imx95-m7-dpu-driver.md): upstream Zephyr DPU driver, scanout and VSYNC/latch path.
- [`docs/imx95-m7-dpu-irq.md`](docs/imx95-m7-dpu-irq.md): DPU interrupts and the M7 NVIC.
- [`docs/imx95-m7-rproc-load.md`](docs/imx95-m7-rproc-load.md): how Linux `imx_rproc` loads an M7 ELF.
- [`docs/imx95-m7-console.md`](docs/imx95-m7-console.md): the M7 console UART and how to read its log.
- [`docs/imx95-m7-latch-measure.md`](docs/imx95-m7-latch-measure.md): measuring latch and VSYNC timing on the M7 (design).
- [`docs/imx95-m7-reduced-scope.md`](docs/imx95-m7-reduced-scope.md): reduced-scope bring-up if the M7 cannot own the DPU.
- [`docs/imx95-display-clocks.md`](docs/imx95-display-clocks.md), [`docs/imx95-display-power.md`](docs/imx95-display-power.md): display clocks, power domains and resets under the System Manager.
- [`docs/imx95-display-handover.md`](docs/imx95-display-handover.md): ways to hand the display from Linux to the M7, against the board rules.
- [`docs/imx95-verdin-bsp-src.md`](docs/imx95-verdin-bsp-src.md), [`docs/imx95-verdin-zephyr-board.md`](docs/imx95-verdin-zephyr-board.md): Verdin BSP sources and what a Zephyr board would need.
- [`docs/imx95-mcux-display.md`](docs/imx95-mcux-display.md): NXP MCUXpresso display examples (source study).
- [`docs/imx95-linux-zephyr-compare.md`](docs/imx95-linux-zephyr-compare.md): design of the Linux vs Zephyr comparison.
- [`docs/m2-comparison-plan.md`](docs/m2-comparison-plan.md): Linux vs Zephyr comparison of the same scene.
- [`docs/am62p-imx95-matrix.md`](docs/am62p-imx95-matrix.md): AM62P vs i.MX95 difference matrix (WP4, from recorded docs).
- [`docs/zephyr-workspace.md`](docs/zephyr-workspace.md): Zephyr workspace and SDK for board applications.

### WP5 design notes

- [`docs/wp5-gap-analysis.md`](docs/wp5-gap-analysis.md): leased vs Weston-owned output and libliftoff (SoW §4.2).
- [`docs/weston-imx-lease.md`](docs/weston-imx-lease.md): Weston on the i.MX95 image and DRM leases.
- [`docs/advisory-planner-design.md`](docs/advisory-planner-design.md): planner-only / advisory entry point.
- [`docs/libliftoff-crosscheck.md`](docs/libliftoff-crosscheck.md): cross-checking the planner against libliftoff.
- [`docs/sync-fences.md`](docs/sync-fences.md): readiness, fences and release.
- [`docs/fences/`](docs/fences/): fence notes (kernel source reads, recorded-probe property presence, the i.MX95 board-check design, test matrix).
- [`docs/twoplane-backend.md`](docs/twoplane-backend.md): the C two-plane backend and what a board test still needs.

### WP5 deliverable docs

Drafts below are unsent. None of these docs claims upstream acceptance, and a hardware result counts only where the linked doc records it with a date and an observed tag.

- [`docs/wp5-proposal.md`](docs/wp5-proposal.md): upstreaming proposal (libliftoff, Weston, AGL meta-agl-drm-lease); a draft for the owner.
- [`docs/wp5-demo.md`](docs/wp5-demo.md): reproducible M1 demo on the Verdin iMX95, from a clean checkout.
- [`docs/wp5-evidence-index.md`](docs/wp5-evidence-index.md): index of WP5 deliverables and their evidence.
- [`docs/wp5-lease-route-sequence.md`](docs/wp5-lease-route-sequence.md): step-by-step sequence of the lease route.
- [`docs/wp5-api-stability.md`](docs/wp5-api-stability.md): API/ABI stability statement for `advise` and `ce_advise` (draft).
- [`docs/wp5-weston-discussion-draft.md`](docs/wp5-weston-discussion-draft.md): draft of a Weston issue on an advisory plane-assignment hook (unsent).
- [`docs/wp5-compositor-trial-plan.md`](docs/wp5-compositor-trial-plan.md): plan for a compositor trial on hardware (plan only).
- [`docs/platform-capabilities.md` (BCM2711 section)](docs/platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal): reTerminal CM4 coexistence record (compositor and lease on separate connectors).

### CI and scripts

- [`docs/wp5-evidence-plan.md`](docs/wp5-evidence-plan.md): plan for the reproducible demo and benchmark evidence (not yet produced).
- [`docs/ci.md`](docs/ci.md): what CI runs and what a green run does and does not show.
- [`docs/ci-vkms.md`](docs/ci-vkms.md): the `vkms` CI job (vkms tests in a QEMU VM, pinned Ubuntu kernel; a virtual device, never a hardware result).
- [`docs/host-metrics.md`](docs/host-metrics.md): plane-assignment cost of the core on a development host (no board involved).
- [`docs/board-metrics.md`](docs/board-metrics.md): method for the first board-side SoW §10 figures on non-NXP Linux DRM boards (outside the milestones; method only, figures go on `docs/platform-capabilities.md` pages).
- [`docs/dlm-aarch64.md`](docs/dlm-aarch64.md): pinned sources and build script for drm-lease-manager on aarch64.
- [`docs/vc4-hvs-session-summary-2026-12-08.md`](docs/vc4-hvs-session-summary-2026-12-08.md): vc4 HVS session summary (2026-12-08): HVS6 Q1, Q5, Q6, Q10 and HVS5 Q1, Q6, collected from the merged session docs; no new measurement.

### Board docs

- [`docs/imx95-board.md`](docs/imx95-board.md): cross-building for and running on the Toradex Verdin iMX95 (Reference Multimedia Image, kernel 6.6), with placeholders instead of addresses.
- [`docs/imx95-dpu-source-6.6.md`](docs/imx95-dpu-source-6.6.md): desk reading of the i.MX95 display driver in the board's 6.6.157-7.8.0 kernel.
- [`docs/imx95-probe-2026-11-28.txt`](docs/imx95-probe-2026-11-28.txt): recorded probe output.
- [`docs/m1-imx95-test-plan.md`](docs/m1-imx95-test-plan.md): WP0 test plan mapping each M1 acceptance condition to scenarios and evidence.
- [`docs/board-scenarios.md`](docs/board-scenarios.md): SoW §10 board scenarios, design only.
- Per-SoC topology notes in [`docs/platform-capabilities.md`](docs/platform-capabilities.md):
  - [BCM2711 section](docs/platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal), [BCM2711 section](docs/platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal): BCM2711 (CM4 / reTerminal).
  - [BCM2712 section](docs/platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), [BCM2712 section](docs/platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5): BCM2712 (Raspberry Pi 5).
  - [BCM2712/BCM2711 HVS section](docs/platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5): VC4 / HVS read from Raspberry Pi kernel source.
  - [RK3588 section](docs/platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6), [RK3588 section](docs/platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6): RK3588 VOP2.
  - [STM32MP257 section](docs/platform-capabilities.md#stm32mp257-ltdc), [STM32MP257 section](docs/platform-capabilities.md#stm32mp257-ltdc), [STM32MP257 section](docs/platform-capabilities.md#stm32mp257-ltdc): STM32MP257F-DK.

### Index by topic

Every remaining file and directory under `docs/`, grouped by topic. Descriptions are the documents' own titles; the evidence tags inside each document apply.

#### i.MX95 M2 (additional)

- [`docs/imx95-m7-runbook.md`](docs/imx95-m7-runbook.md): M7 board runbook (observe and remoteproc start/stop).
- [`docs/imx95-m7-memory-map.md`](docs/imx95-m7-memory-map.md): Cortex-M7 memory map and where a Zephyr scanout buffer can live (source study).
- [`docs/imx95-m7-ldb-driver.md`](docs/imx95-m7-ldb-driver.md): LDB / LVDS driver for Zephyr on the M7 (design note, M2-10).
- [`docs/imx95-dpu-scmi-ids.md`](docs/imx95-dpu-scmi-ids.md): SCMI clock, power-domain and reset IDs of the display pipeline.
- [`docs/imx95-verdin-sm-config.md`](docs/imx95-verdin-sm-config.md): the Verdin System Manager configuration, pinned.
- [`docs/imx95-sm-linux-interfaces.md`](docs/imx95-sm-linux-interfaces.md): what NXP's 6.6 kernel shows userspace about the System Manager.
- [`docs/imx95-verdin-lvds-panel.md`](docs/imx95-verdin-lvds-panel.md): 10.1" LVDS panel overlay, timings and LDB setup (source study).
- [`docs/m2-linux-scene.md`](docs/m2-linux-scene.md): the M2 scene on Linux, the `m2scene` example.
- [`docs/m2-linux-zephyr-comparison.md`](docs/m2-linux-zephyr-comparison.md): how the Linux vs Zephyr comparison will be run.
- [`docs/wp4-difference-matrix.md`](docs/wp4-difference-matrix.md): WP4 draft AM62P vs i.MX95 difference matrix.
- [`docs/m1-imx95/`](docs/m1-imx95/): M1 run material for the i.MX95 (logs, pictures, checks).
- [`docs/m2-status.md`](docs/m2-status.md): M2 status, one row per proposed item.
- [`docs/imx95-m2-blocker-report.md`](docs/imx95-m2-blocker-report.md): blocker report for Zephyr display ownership on the M7 (draft).
- [`docs/imx95-m7-dpu-formats.md`](docs/imx95-m7-dpu-formats.md): Zephyr DPU driver formats and layer limits against the engine planner model.
- [`docs/imx95-dpu-fetch-formats.md`](docs/imx95-dpu-fetch-formats.md): which DPU fetch units feed display layers, the formats and limits of each, and the engine's formats against them (source reading only).
- [`docs/imx95-m7-fb-cache.md`](docs/imx95-m7-fb-cache.md): cache maintenance and memory attributes for a DPU framebuffer on the M7.
- [`docs/imx95-m7-trace-mapping.md`](docs/imx95-m7-trace-mapping.md): mapping M7 DPU events onto the trace format (M2-07).
- [`docs/imx95-m7-bringup-dpu.md`](docs/imx95-m7-bringup-dpu.md): ordered DPU enable sequence for an M7 driver (source study).
- [`docs/imx95-m7-bringup-ldb.md`](docs/imx95-m7-bringup-ldb.md): ordered power, clock, display-CSR and LDB enable sequence before the DPU (source study).
- [`docs/imx95-dpu-stream-split.md`](docs/imx95-dpu-stream-split.md): whether the DPU's two display streams can be split between Linux and the M7.
- [`docs/imx95-m2-risks.md`](docs/imx95-m2-risks.md): M2 risk register for the i.MX95 M7 display work.
- [`docs/imx95-m2-test-cases.md`](docs/imx95-m2-test-cases.md): M2 board test-case table for the i.MX95 M7.
- [`docs/imx95-m7-dsi-route.md`](docs/imx95-m7-dsi-route.md): MIPI DSI as an alternative M7 display route (source study).
- [`docs/imx95-linux-display-loss.md`](docs/imx95-linux-display-loss.md): what Linux imx-drm and Weston do if the display is taken away (source study).

#### AM62P

- [`docs/am62p-dss-source.md`](docs/am62p-dss-source.md): display subsystem (DSS), Linux tidss, source reading.
- [`docs/am62p-dt-source.md`](docs/am62p-dt-source.md): Verdin AM62P device tree: DSS, panels and R5F carve-outs, read from source.
- [`docs/am62p-r5f-remoteproc-source.md`](docs/am62p-r5f-remoteproc-source.md): MCU R5F under Linux remoteproc, from source.
- [`docs/am62p-torizon-boot-source.md`](docs/am62p-torizon-boot-source.md): Torizon OS boot chain and R5F firmware loading (source study).
- [`docs/board-test-am62p-r5f.md`](docs/board-test-am62p-r5f.md): board test: the engine on the MCU R5F.
- [`docs/m3-am62p-test-plan.md`](docs/m3-am62p-test-plan.md): M3 test plan, AM62P portability regression.
- [`docs/m3-03-board-test-design.md`](docs/m3-03-board-test-design.md): M3-03 design of the safety-flip and producer-failure board tests.
- [`docs/am62p-dss-gobit-source.md`](docs/am62p-dss-gobit-source.md): DSS GO bit, shadow registers and the latch at VSYNC (source study).
- [`docs/am62p-dss-sharing-source.md`](docs/am62p-dss-sharing-source.md): sharing the DSS between Linux and a remote core (source study).
- [`docs/am62p-zephyr-upstream-source.md`](docs/am62p-zephyr-upstream-source.md): upstream Zephyr support for the MCU R5F (source study).
- [`docs/m3-03-test-plan.md`](docs/m3-03-test-plan.md): M3-03 test plan, safety flip and producer failure.
- [`docs/m3-05-firmware-link-plan.md`](docs/m3-05-firmware-link-plan.md): M3-05 plan, the engine linked into a real firmware build.
- [`docs/m3-06-third-target-options.md`](docs/m3-06-third-target-options.md): M3-06 optional third target, decision inputs.
- [`docs/m3-am62p-report.md`](docs/m3-am62p-report.md): M3 AM62P report, first board run of the R5F board test (2026-11-30).
- [`docs/m3-am62p-report-template.md`](docs/m3-am62p-report-template.md): M3 AM62P report template.
- [`docs/m3-am62p-risks.md`](docs/m3-am62p-risks.md): M3 AM62P board session risk and fallback register.
- [`docs/am62p-dss-irq-source.md`](docs/am62p-dss-irq-source.md): where SYNC_LOST and underflow are reported (source study).
- [`docs/am62p-dss-limits-source.md`](docs/am62p-dss-limits-source.md): planes, formats, scaling and blending limits (source study).
- [`docs/platform-capabilities.md`, TI AM62P section](docs/platform-capabilities.md#ti-am62p-dss-toradex-verdin-am62p): TI AM62P section of platform-capabilities (merged from the former staging draft).
- [`docs/m3-03-r5f-fault-source.md`](docs/m3-03-r5f-fault-source.md): how an R5F producer fails and what Linux sees (source study for M3-03).
- [`docs/m3-05-evidence-checklist.md`](docs/m3-05-evidence-checklist.md): M3-05 evidence checklist, what a real firmware link must show.
- [`docs/m3-05-zephyr-module-design.md`](docs/m3-05-zephyr-module-design.md): M3-05 design, the engine as a Zephyr module.
- [`docs/m3-roadmap.md`](docs/m3-roadmap.md): M3 roadmap after the first AM62P board session.
- [`docs/mcu-candidates-contract-map.md`](docs/mcu-candidates-contract-map.md): MCU candidates against the composition-core model and the twoplane contract (SoW §5.4, M3-06).
- [`docs/mcu-memory-trust.md`](docs/mcu-memory-trust.md): MCU memory protection, cache, DMA visibility and producer trust (desk note).

#### RK3588

- [`docs/rk3588-backend-design.md`](docs/rk3588-backend-design.md): RK3588 (VOP2) backend design.
- [`docs/design/`](docs/design/): per-SoC backend design notes (`hvs-backend.md`, `rk3588-backend.md`, `stm32mp257-backend.md`).
- [`docs/rk3588-dt-source.md`](docs/rk3588-dt-source.md): per-port plane reach, from the mainline driver.
- [`docs/rk3588-mainline-source.md`](docs/rk3588-mainline-source.md): VOP2 in mainline Linux 6.18, from source.
- [`docs/rk3588-vendor-vop2-source.md`](docs/rk3588-vendor-vop2-source.md): Rockchip vendor kernel 6.1 compared with mainline 6.18.
- [`docs/rk3588-vop2-formats-source.md`](docs/rk3588-vop2-formats-source.md): per-window-class formats, modifiers and transforms.
- [`docs/rk3588-vop2-limits-source.md`](docs/rk3588-vop2-limits-source.md): input, line-buffer and scaling limits.
- [`docs/rk3572-display-source.md`](docs/rk3572-display-source.md): RK3572 (Forlinx OK3572-C) display path, kernel and fence config, read from source.
- [`docs/rk3588-vop2-scale-source.md`](docs/rk3588-vop2-scale-source.md): scaling per window class.
- [`docs/rk3588-vc4-profiles.md`](docs/rk3588-vc4-profiles.md): `DriverProfile` variants for RK3588 and Raspberry Pi.
- [`docs/rk3588-vc4-board-procedure.md`](docs/rk3588-vc4-board-procedure.md): board session procedure for NanoPC-T6, Raspberry Pi 5 and reTerminal.
- [`docs/rk3588-kernel-compare.md`](docs/rk3588-kernel-compare.md): VOP2 source rows against the NanoPC-T6 running kernel.
- [`docs/rk3588-vop2-flip-source.md`](docs/rk3588-vop2-flip-source.md): VOP2 flip, vblank event and pending-commit semantics (mainline 6.18).
- [`docs/rk3588-vop2-scale-transform-source.md`](docs/rk3588-vop2-scale-transform-source.md): VOP2 scale limits and rotation/reflection per window class.
- [`docs/rk3588-vop2-session-2026-11-28.md`](docs/rk3588-vop2-session-2026-11-28.md): RK3588 VOP2 topology session, NanoPC-T6, 2026-11-28.
- [`docs/rk-hvs-session-checklist.md`](docs/rk-hvs-session-checklist.md): board-session checklist for RK3588 VOP2 and Raspberry Pi HVS.
- [`docs/rk-hvs-caps-finding.md`](docs/rk-hvs-caps-finding.md): RK3588 VOP2 and vc4 HVS against MAX_PLANES and MAX_FORMATS, decision brief.
- [`docs/rk-hvs-evidence-index.md`](docs/rk-hvs-evidence-index.md): evidence index for the RK3588 and HVS open questions.
- [`docs/rk-hvs-profile-deltas.md`](docs/rk-hvs-profile-deltas.md): proposed claim changes for the Rk3588, HVS5 and HVS6 profiles.
- [`docs/rk3588-vop2-layer-wait-source.md`](docs/rk3588-vop2-layer-wait-source.md): VOP2 layer-config wait, what it blocks on and its effect on flip timing.
- [`docs/rk3588-vop2-window-assign-source.md`](docs/rk3588-vop2-window-assign-source.md): window-to-video-port assignment and eight simultaneous windows (mainline v6.18 source).
- [`docs/rk3588-vop2-window-limits-source.md`](docs/rk3588-vop2-window-limits-source.md): limits that could refuse many simultaneous windows (mainline v6.18).
- [`docs/rk3588-vop2-zpos-session-2026-11-28.md`](docs/rk3588-vop2-zpos-session-2026-11-28.md): VOP2 zpos session, NanoPC-T6, 2026-11-28.
- [`docs/rk3588-window-class-source.md`](docs/rk3588-window-class-source.md): Cluster vs Esmart through KMS, and win1 / multi-area (Q3, Q8).

#### BCM27xx / HVS

- [`docs/hvs-backend-design.md`](docs/hvs-backend-design.md): engine backend for the Raspberry Pi HVS (BCM2711, BCM2712).
- [`docs/bcm2712-dt-source.md`](docs/bcm2712-dt-source.md): BCM2712 and BCM2711 CRTC and plane arithmetic from the device tree and vc4 source.
- [`docs/vc4-mainline-source.md`](docs/vc4-mainline-source.md): HVS5/HVS6 plane code, mainline v6.18 against rpi-6.18.y.
- [`docs/vc4-hvs-dlist-source.md`](docs/vc4-hvs-dlist-source.md): dlist memory and per-plane dlist size.
- [`docs/vc4-hvs-format-source.md`](docs/vc4-hvs-format-source.md): format and modifier acceptance.
- [`docs/vc4-hvs-lbm-upm-source.md`](docs/vc4-hvs-lbm-upm-source.md): LBM and UPM pools, per-plane cost and plane counts.
- [`docs/vc4-hvs-load-source.md`](docs/vc4-hvs-load-source.md): load and core-clock computation.
- [`docs/vc4-hvs-props-source.md`](docs/vc4-hvs-props-source.md): plane properties (zpos, alpha, blend, rotation, colour).
- [`docs/vc4-hvs-scaling-source.md`](docs/vc4-hvs-scaling-source.md): scaling ratios, LBM/UPM sizing, modifier checks and dlist words.
- [`docs/bcm2712-plane-count-source.md`](docs/bcm2712-plane-count-source.md): BCM2712 CRTC and plane arithmetic from the vc4 source.
- [`docs/vc4-formats-source.md`](docs/vc4-formats-source.md): formats x modifiers per plane against the observed blobs and `profile.rs`.
- [`docs/vc4-hvs-session-cm4-scale-2026-11-28.md`](docs/vc4-hvs-session-cm4-scale-2026-11-28.md): reTerminal (CM4, BCM2711) scale limits, session A.
- [`docs/vc4-hvs-session-rpi5-scale-2026-11-28.md`](docs/vc4-hvs-session-rpi5-scale-2026-11-28.md): Raspberry Pi 5 session A, scale limits and CRTC/plane arithmetic.
- [`docs/vc4-plane-reach.md`](docs/vc4-plane-reach.md): vc4 plane reach before and after X-08 / X-09.
- [`docs/vc4-replace-pending-source.md`](docs/vc4-replace-pending-source.md): a second commit while the first is pending, from source.
- [`docs/vc4-scale-limits-source.md`](docs/vc4-scale-limits-source.md): scaler limits from source and what board sweeps should try.
- [`docs/vc4-transform-source.md`](docs/vc4-transform-source.md): rotation and reflection, read from source.
- [`docs/bcm2712-hdmi-limits-source.md`](docs/bcm2712-hdmi-limits-source.md): BCM2712 HDMI clock limits and the mode refusal path from the vc4 source (HVS Q10).
- [`docs/kms-async-update-source.md`](docs/kms-async-update-source.md): atomic async (cursor) update in vc4 HVS5/HVS6 and VOP2, from source.
- [`docs/vc4-hvs-session-cm4-pending-basic-2026-11-28.md`](docs/vc4-hvs-session-cm4-pending-basic-2026-11-28.md): reTerminal (CM4, BCM2711, HVS5) replace_pending and flip/latch counts, basic session.
- [`docs/vc4-hvs-session-rpi5-modes-2026-11-28.md`](docs/vc4-hvs-session-rpi5-modes-2026-11-28.md): Raspberry Pi 5 (BCM2712, HVS6) TEST_ONLY modeset of each listed HDMI mode.
- [`docs/vc4-rk-kernel-compare.md`](docs/vc4-rk-kernel-compare.md): vc4 source rows against the Raspberry Pi boards' running kernels (HVS Q7).

#### STM32MP257

- [`docs/stm32mp257-ltdc-board.md`](docs/stm32mp257-ltdc-board.md): LTDC z-order and alpha through the KVM, and scaling bounds.
- [`docs/stm32mp257-board-scenarios.md`](docs/stm32mp257-board-scenarios.md): board scenarios A1-A5.
- [`docs/stm32mp257-ltdc-session-2026-11-28.md`](docs/stm32mp257-ltdc-session-2026-11-28.md): board sessions A and B, 2026-11-28.
- [`docs/stm32mp257-ltdc-session-c-2026-11-28.md`](docs/stm32mp257-ltdc-session-c-2026-11-28.md): board session C, 2026-11-28.
- [`docs/stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](docs/stm32mp257-ltdc-session-c-outputs-2026-11-28.md): session C, other outputs and scaler layers per variant.
- [`docs/stm32mp257-session-c-runbook.md`](docs/stm32mp257-session-c-runbook.md): session C runbook for the picture sessions.
- [`docs/stm32mp257-ltdc-source-full.md`](docs/stm32mp257-ltdc-source-full.md): full LTDC source read.
- [`docs/stm32mp257-ltdc-source-diff-6.6.md`](docs/stm32mp257-ltdc-source-diff-6.6.md): ST v6.18 source rows against ST's 6.6 kernel.
- [`docs/stm32mp257-ltdc-sync-source.md`](docs/stm32mp257-ltdc-sync-source.md): sync semantics, from source.
- [`docs/stm32mp257-ltdc-transform-source.md`](docs/stm32mp257-ltdc-transform-source.md): reflect and rotation programming, with predicted pictures.
- [`docs/stm32mp257-ltdc-yuv-source.md`](docs/stm32mp257-ltdc-yuv-source.md): YCbCr-to-RGB conversion, from source.
- [`docs/stm32-ltdc-h7-mp257-compare.md`](docs/stm32-ltdc-h7-mp257-compare.md): STM32H7 LTDC against STM32MP257 LTDC, read from the existing docs.
- [`docs/stm32mp257-a6-recovery-analysis.md`](docs/stm32mp257-a6-recovery-analysis.md): A6 display recovery FAIL, host-only analysis (2026-11-28).
- [`docs/stm32mp257-board-scenarios-2026-11-28-trace.md`](docs/stm32mp257-board-scenarios-2026-11-28-trace.md): board scenarios A1-A6 with `--trace`, second run, 2026-11-28.
- [`docs/stm32mp257-ltdc-blend-source.md`](docs/stm32mp257-ltdc-blend-source.md): zpos, plane alpha and blending, read from source.
- [`docs/stm32mp257-ltdc-crc-source.md`](docs/stm32mp257-ltdc-crc-source.md): the CRC readout as a pixel check that needs no picture, read from source.
- [`docs/stm32mp257-ltdc-modifier-source.md`](docs/stm32mp257-ltdc-modifier-source.md): framebuffer modifiers, IN_FORMATS and dma-buf import, read from source.
- [`docs/stm32mp257-ltdc-recovery-source.md`](docs/stm32mp257-ltdc-recovery-source.md): underrun, transfer-error and recovery paths, read from source.
- [`docs/stm32mp257-ltdc-vblank-source.md`](docs/stm32mp257-ltdc-vblank-source.md): vblank, page-flip event and shadow-register reload, read from source.
- [`docs/stm32mp257-profile-evidence.md`](docs/stm32mp257-profile-evidence.md): evidence ledger for the `DriverProfile::Stm32Ltdc` claims.
- [`docs/stm32mp257-two-output-source.md`](docs/stm32mp257-two-output-source.md): can DSI and LVDS run at once? Read from source for WP5-07.

#### i.MX8MP

- [`docs/imx8mp-lcdif-source.md`](docs/imx8mp-lcdif-source.md): LCDIFv3 display path, read from source (SoW §5.3).
- [`docs/imx8mp-route3-precomposition.md`](docs/imx8mp-route3-precomposition.md): Route 3 pre-composition and buffer ownership (design note).
- [`docs/imx8mp-x2-board.md`](docs/imx8mp-x2-board.md): Armadillo-X2, DRM/KMS as the kernel exposes it.
- [`docs/ra8p1-glcdc-source.md`](docs/ra8p1-glcdc-source.md): Renesas RA8P1 / RA8D1 GLCDC display path, read from source.
- [`docs/rt1170-lcdifv2-source.md`](docs/rt1170-lcdifv2-source.md): i.MX RT1170 display path (eLCDIF, LCDIFv2, PXP), read from source.
- [`docs/stm32h7-ltdc-source.md`](docs/stm32h7-ltdc-source.md): STM32H7 LTDC and DMA2D desk evaluation from source.

#### Cross-cutting

- [`docs/drm-lease-source.md`](docs/drm-lease-source.md): what a DRM lessee can see and `TEST_ONLY` (mainline 6.18).
- [`docs/drm-pending-commit-source.md`](docs/drm-pending-commit-source.md): pending-commit replacement and flip events in DRM core, vc4 and VOP2.
- [`docs/linux-board-scenarios.md`](docs/linux-board-scenarios.md): Linux board scenarios A1-A5 on boards other than the i.MX95.
- [`docs/linux-board-scenarios-2026-11-28.md`](docs/linux-board-scenarios-2026-11-28.md): Linux board scenarios A1-A6 on three DRM boards, 2026-11-28.
- [`docs/advise-host-metrics.md`](docs/advise-host-metrics.md): host timing of `composition_core::advise`.
- [`docs/camera-check-boards.md`](docs/camera-check-boards.md): camera-check across boards (X-05).
- [`docs/composition-drm-latch-path.md`](docs/composition-drm-latch-path.md): composition-drm from commit to Latched, and a second commit while one is pending.
- [`docs/dlm-client-api-source.md`](docs/dlm-client-api-source.md): drm-lease-manager client interface, read from source.
- [`docs/driver-profile-table.md`](docs/driver-profile-table.md): `DriverProfile` data table.
- [`docs/drm-nonblock-commit-source.md`](docs/drm-nonblock-commit-source.md): DRM atomic helper, a second nonblocking commit while one is pending, from source.
- [`docs/engine-advise-stateful-design.md`](docs/engine-advise-stateful-design.md): design note, stateful `Engine::advise` (roadmap after WP5-03).
- [`docs/format-modifier-set-option.md`](docs/format-modifier-set-option.md): MAX_FORMATS: keep, raise, or a format-set x modifier-set representation.
- [`docs/sow-6-7-coverage.md`](docs/sow-6-7-coverage.md): SoW §6/§7 coverage audit: planning, validation, buffer, synchronization and failure semantics.
- [`docs/fences/`](docs/fences/): fence design notes and source studies (syncobj vs sync file, IGT KMS fence tests, test matrix, per-SoC sources).

#### WP5

- [`docs/wp5-evidence.md`](docs/wp5-evidence.md): evidence checklist, what the SoW asks for and what exists.
- [`docs/wp5-coexistence-survey.md`](docs/wp5-coexistence-survey.md): coexistence survey of three Linux DRM boards.
- [`docs/weston-release-read.md`](docs/weston-release-read.md): released Weston DRM backend plane assignment, from source.
- [`docs/liftoff-crosscheck-report.md`](docs/liftoff-crosscheck-report.md): cross-check of the planner against libliftoff (WP5-04).
- [`docs/host-demo.md`](docs/host-demo.md): host demo.
- [`docs/wp5-demo.md`](docs/wp5-demo.md): WP5 reproducible demo, clean checkout to the M1 demo on the Verdin iMX95.
- [`docs/agl-contribution-policy-read.md`](docs/agl-contribution-policy-read.md): AGL contribution policy, what was read (WP5 lease route).
- [`docs/agl-weston-version-source.md`](docs/agl-weston-version-source.md): AGL: which Weston ships, and how its DRM lease support is configured.
- [`docs/libliftoff-api-mapping.md`](docs/libliftoff-api-mapping.md): mapping the advisory planner onto libliftoff's API.
- [`docs/libliftoff-licence-source.md`](docs/libliftoff-licence-source.md): libliftoff licence, version and use in AGL / Weston (source read).
- [`docs/toradex-weston-recipe-source.md`](docs/toradex-weston-recipe-source.md): Toradex BSP layers, what the sources say about Weston on the Verdin iMX95.
- [`docs/upstream-contribution-policy-read.md`](docs/upstream-contribution-policy-read.md): upstream contribution policy: Weston, libliftoff, AGL (WP5-05, W5-07).
- [`docs/weston-drm-lease-source-read.md`](docs/weston-drm-lease-source-read.md): Weston built-in DRM lease support (`wp_drm_lease_device_v1`), source-read status and board check.
- [`docs/weston-imx-nxp-read.md`](docs/weston-imx-nxp-read.md): NXP weston-imx 12.0.5 against upstream 12.0.5, read from source.
- [`docs/wp5-03-decisions.md`](docs/wp5-03-decisions.md): WP5-03 owner decision brief for the advisory planner.
- [`docs/wp5-04-crosscheck-plan.md`](docs/wp5-04-crosscheck-plan.md): WP5-04 / WP5-06 plan, cross-check `advise` against libliftoff on i.MX95 board data.
- [`docs/wp5-09-profile-options.md`](docs/wp5-09-profile-options.md): WP5-09 keep `DriverProfile::Imx95Dpu` in this project, or offer it.
- [`docs/wp5-compositor-trial-plan.md`](docs/wp5-compositor-trial-plan.md): WP5 compositor trial on hardware, plan.
- [`docs/wp5-licence-options.md`](docs/wp5-licence-options.md): WP5 Apache-2.0 or MIT for offering code upstream.
- [`docs/wp5-proposal.md`](docs/wp5-proposal.md): WP5 upstreaming proposal: libliftoff, Weston and AGL meta-agl-drm-lease.
- [`docs/imx95-m7-console-uart.md`](docs/imx95-m7-console-uart.md): which LPUART the M7 console can own on the Verdin iMX95.
- [`docs/imx95-mallow-display-route.md`](docs/imx95-mallow-display-route.md): Mallow carrier display connectors and the LVDS panel route.
- [`docs/imx95-dpu-layerblend.md`](docs/imx95-dpu-layerblend.md): DPU layerblend and alpha modes vs the engine's blend semantics.
- [`docs/imx95-dpu-color-pipeline.md`](docs/imx95-dpu-color-pipeline.md): DPU CSC, gamma and dither stages for a Linux vs M7 pixel comparison.
- [`docs/imx95-dpu-prefetch.md`](docs/imx95-dpu-prefetch.md): DPU prefetch and tiling engines an M7 scanout must handle.

## More documents and tools

Entries added so that every `docs/` file, design note, script README and board app is linked (`scripts/check-readme-docs.sh`). Titles are the files own first headings; each file carries its own evidence tags and dates.

### i.MX95 M2 (blocker report and design notes)

- [`docs/imx95-m2-blocker-report.md`](docs/imx95-m2-blocker-report.md): evidence-based blocker report for Zephyr display ownership on the M7 (draft). It records M2 as blocked on the shipped System Manager configuration, as read from source; no hardware result.
- [`docs/imx95-zephyr/summary-2026-11-27.md`](docs/imx95-zephyr/summary-2026-11-27.md), [`docs/imx95-zephyr/summary-2026-11-28.md`](docs/imx95-zephyr/summary-2026-11-28.md): ownership summaries of the two read-only Linux-side snapshots.
- [`docs/design/hvs-backend.md`](docs/design/hvs-backend.md): Design note: HVS backend (Raspberry Pi 5 BCM2712 and CM4 BCM2711).
- [`docs/design/imx95-m7-backend.md`](docs/design/imx95-m7-backend.md): i.MX95 M7 DPU backend: design note.
- [`docs/design/rk3588-backend.md`](docs/design/rk3588-backend.md): RK3588 VOP2 backend: design note.
- [`docs/design/stm32mp257-backend.md`](docs/design/stm32mp257-backend.md): Design note: STM32MP257 LTDC backend (composition-drm).

### Documents not yet listed above

- [`docs/a6-recovery-compare.md`](docs/a6-recovery-compare.md): A6 display recovery across the farm's boards (X-03, written 2026-11-29).
- [`docs/advice-to-plan-design.md`](docs/advice-to-plan-design.md): Design note: converting `Advice` into a binding `Plan` (WP5-03 open item).
- [`docs/advise-footprint.md`](docs/advise-footprint.md): Build size of the offered code (`composition_core::advise` / `ce_advise`).
- [`docs/advise-scene-record.md`](docs/advise-scene-record.md): `advise` on the example scene: host record.
- [`docs/agl-drm-lease-patches-source.md`](docs/agl-drm-lease-patches-source.md): AGL `meta-agl-drm-lease`: Weston patches, read in full.
- [`docs/agl-integration.md`](docs/agl-integration.md): Running the engine under AGL: a DRM lease next to Weston.
- [`docs/agl-layer-licence-source.md`](docs/agl-layer-licence-source.md): Licence of the meta-agl-drm-lease layer.
- [`docs/am62p-console-trace-fit-min.md`](docs/am62p-console-trace-fit-min.md): AM62P board-test console lines against the existing trace tools (desk study, bounded).
- [`docs/am62p-dss-irq-scene-plan.md`](docs/am62p-dss-irq-scene-plan.md): AM62P board test: DSS interrupt status per scene (desk plan).
- [`docs/am62p-dss-vp-timing-source.md`](docs/am62p-dss-vp-timing-source.md): AM62P DSS video-port timing: expected vsyncs per scene (source study).
- [`docs/am62p-gobit-observation-method.md`](docs/am62p-gobit-observation-method.md): AM62P: how the M3 session establishes latched count against commits (method note).
- [`docs/am62p-r5f-c-call-order.md`](docs/am62p-r5f-c-call-order.md): AM62P R5F board test: C API call order and return codes.
- [`docs/am62p-r5f-memory-fit.md`](docs/am62p-r5f-memory-fit.md): Does the engine plus the board test fit the MCU R5F memory? (M3-05 input).
- [`docs/am62p-r5f-trace-buffer-source.md`](docs/am62p-r5f-trace-buffer-source.md): AM62P R5F board test: size and wrap behaviour of the remoteproc trace buffer, from source.
- [`docs/am62p-r5f-uart-console-min.md`](docs/am62p-r5f-uart-console-min.md): AM62P MCU R5F: the MCU UART as an optional second console (desk note).
- [`docs/am62p-scenario-expect-fit-min.md`](docs/am62p-scenario-expect-fit-min.md): Does scenario-expect.py fit the eight AM62P scenes? (desk study).
- [`docs/am62p-torizon-recovery.md`](docs/am62p-torizon-recovery.md): Verdin AM62P: returning to the Torizon boot chain after an R5F run (desk study).
- [`docs/am62p-version-panel-min.md`](docs/am62p-version-panel-min.md): AM62P session: board, BSP, kernel and panel identifiers (Torizon, read-only).
- [`docs/am62p-version-panel-source.md`](docs/am62p-version-panel-source.md): Verdin AM62P under Torizon: where a session reads board, BSP, kernel and panel identifiers.
- [`docs/bcm2711-dlist-limits-source.md`](docs/bcm2711-dlist-limits-source.md): BCM2711 HVS5: dlist memory, words per plane, planes per frame.
- [`docs/bcm2711-plane-count-source.md`](docs/bcm2711-plane-count-source.md): BCM2711 HVS5 plane arithmetic from the vc4 source (partial, HVS5 counterpart of Q5).
- [`docs/bcm2712-dlist-limits-source.md`](docs/bcm2712-dlist-limits-source.md): BCM2712 HVS6 dlist size, per-CRTC plane cap and dlist-exhaustion errno (source read, partly open).
- [`docs/bcm2712-session-b-predictions.md`](docs/bcm2712-session-b-predictions.md): BCM2712 HVS6 session B: predictions for plane types and per-CRTC plane arithmetic (HVS Q5 rest)
- [`docs/bcm2712-yuv-planes-source.md`](docs/bcm2712-yuv-planes-source.md): BCM2712 vc4 planes and NV12: what the driver source says.
- [`docs/board-display-outputs-source.md`](docs/board-display-outputs-source.md): Display outputs and default modes of the four metrics boards, read from source.
- [`docs/board-metrics-runbook.md`](docs/board-metrics-runbook.md): Board metrics: session runbook
- [`docs/board-metrics-statistics.md`](docs/board-metrics-statistics.md): Board metrics: what median and spread over three runs can say.
- [`docs/board-power-bandwidth-options.md`](docs/board-power-bandwidth-options.md): Board power and bandwidth: what a future figure would need.
- [`docs/board-raw-log-hygiene.md`](docs/board-raw-log-hygiene.md): Raw board logs: what carries addresses, host names or serials.
- [`docs/board-regression-rpi5-2026-11-29.md`](docs/board-regression-rpi5-2026-11-29.md): Board regression run: Raspberry Pi 5 (BCM2712, vc4), 2026-11-29.
- [`docs/board-regression.md`](docs/board-regression.md): Board regression run: method (X-05).
- [`docs/buffer-lifecycle.md`](docs/buffer-lifecycle.md): Buffer and frame lifecycle: states and events as the code implements them.
- [`docs/buffer-validation.md`](docs/buffer-validation.md): Buffer validation: format, premultiplication, pitch and memory layout.
- [`docs/c-advise-example-run.md`](docs/c-advise-example-run.md): C example run record: `examples/c/build-and-run.sh`.
- [`docs/ce-advise-guide.md`](docs/ce-advise-guide.md): `ce_advise` usage guide for C consumers.
- [`docs/ce-engine-advise-sketch.md`](docs/ce-engine-advise-sketch.md): Sketch: a stateful C form of `advise` (`ce_engine_advise`).
- [`docs/chromium-ozone-overlay-source.md`](docs/chromium-ozone-overlay-source.md): Chromium Ozone/DRM overlay candidate selection, read at a pinned revision (WP5).
- [`docs/compositor-plane-policies-source.md`](docs/compositor-plane-policies-source.md): KWin and Mutter plane policies: source read
- [`docs/dlm-service-config-source.md`](docs/dlm-service-config-source.md): drm-lease-manager: daemon and service configuration, read from source.
- [`docs/driver-profile-data-format.md`](docs/driver-profile-data-format.md): DriverProfile: a data format for offering the capability data.
- [`docs/drm-driver-commit-hooks-source.md`](docs/drm-driver-commit-hooks-source.md): vc4 and rockchip VOP2: commit hooks against the generic atomic helper, from source.
- [`docs/drm-flip-event-timestamp-source.md`](docs/drm-flip-event-timestamp-source.md): What the DRM page-flip event timestamp is, read from Linux v6.6 and m2scene
- [`docs/drm-hwcomposer-planner-source.md`](docs/drm-hwcomposer-planner-source.md): Android drm_hwcomposer: plane planner read from source.
- [`docs/drm-lease-v1-clients-source.md`](docs/drm-lease-v1-clients-source.md): The Wayland lease protocol (`wp_drm_lease_device_v1`): who serves it, who uses it.
- [`docs/drm-nonblock-commit-path-source.md`](docs/drm-nonblock-commit-path-source.md): What commit-to-latched contains: the DRM nonblocking commit path, from source.
- [`docs/drm-refresh-period-source.md`](docs/drm-refresh-period-source.md): How the refresh period of a DRM mode is derived, read from Linux v6.18.
- [`docs/hvs-q-evidence-index.md`](docs/hvs-q-evidence-index.md): Evidence index: HVS section 7 questions Q1, Q5, Q6, Q7 and Q10.
- [`docs/imx8mp-x2-alpha-check.md`](docs/imx8mp-x2-alpha-check.md): Judging the AR24/AB24 alpha picture on the Armadillo-X2 KVM.
- [`docs/imx8mp-x2-board-scenarios.md`](docs/imx8mp-x2-board-scenarios.md): Armadillo-X2: SoW §10 scenarios A1-A6 (record skeleton).
- [`docs/imx8mp-x2-scenarios-runbook.md`](docs/imx8mp-x2-scenarios-runbook.md): Armadillo-X2 runbook: SoW §10 scenarios A1-A6 on one-primary-per-CRTC hardware.
- [`docs/imx8mp-x2-board-scenarios.md`](docs/imx8mp-x2-board-scenarios.md): Armadillo-X2: SoW §10 scenarios A1-A6 (record skeleton).
- [`docs/imx95-display-clock-rates.md`](docs/imx95-display-clock-rates.md): i.MX95 display clocks for an M7 display owner: sources, rates, who may set them
- [`docs/imx95-display-genpd.md`](docs/imx95-display-genpd.md): i.MX95 display CSR and block nodes: SCMI power domains and their genpd state.
- [`docs/imx95-display-qos.md`](docs/imx95-display-qos.md): i.MX95 display path: QoS controls, who programs them, and what that means for an M7 scanout.
- [`docs/imx95-display-resets.md`](docs/imx95-display-resets.md): i.MX95 display resets: DPU, LDB and DISPLAY block control.
- [`docs/imx95-display-scmi-ids.md`](docs/imx95-display-scmi-ids.md): i.MX95 display path: SCMI clock and power-domain IDs across Zephyr, linux-imx and imx-sm.
- [`docs/imx95-dpu-blit.md`](docs/imx95-dpu-blit.md): i.MX95 DPU blit engine: can it precompose layers for the M7?.
- [`docs/imx95-dpu-color-pipeline.md`](docs/imx95-dpu-color-pipeline.md): i.MX95 DPU colour pipeline: Linux vs Zephyr, stage by stage.
- [`docs/imx95-dpu-errata.md`](docs/imx95-dpu-errata.md): i.MX95 DPU, LDB and display-CSR workarounds an M7 driver must repeat.
- [`docs/imx95-dpu-layerblend.md`](docs/imx95-dpu-layerblend.md): i.MX95 DPU layerblend and constframe vs the engine's blend semantics.
- [`docs/imx95-dpu-planes-source.md`](docs/imx95-dpu-planes-source.md): i.MX95 display driver planes in NXP linux-imx: source read.
- [`docs/imx95-dpu-prefetch.md`](docs/imx95-dpu-prefetch.md): i.MX95 DPU: prefetch, resolve and tiling engines in front of the fetch units?
- [`docs/imx95-dpu-scaler.md`](docs/imx95-dpu-scaler.md): i.MX95 DPU scaling resources vs the engine's layer scaling.
- [`docs/imx95-dpu-signature.md`](docs/imx95-dpu-signature.md): i.MX95 DPU signature (CRC) unit and safety-stream features for an M7 overlay.
- [`docs/imx95-dpu-stream-split.md`](docs/imx95-dpu-stream-split.md): i.MX95: can the DPU's two display streams be split between Linux (A55) and Zephyr (M7)?.
- [`docs/imx95-linux-display-loss.md`](docs/imx95-linux-display-loss.md): i.MX95: what Linux imx-drm and Weston do if the display is taken away.
- [`docs/imx95-linux-display-unbind.md`](docs/imx95-linux-display-unbind.md): i.MX95: can Linux release the display at runtime by sysfs driver unbind? (source read).
- [`docs/imx95-m2-report-template.md`](docs/imx95-m2-report-template.md): M2 i.MX95 board report: template.
- [`docs/imx95-m2-risks.md`](docs/imx95-m2-risks.md): i.MX95 M2 risk register (M7 Zephyr display work).
- [`docs/imx95-m2-test-cases.md`](docs/imx95-m2-test-cases.md): i.MX95 M7: M2 board test cases.
- [`docs/imx95-m7-apps-config.md`](docs/imx95-m7-apps-config.md): i.MX95 M7 Zephyr apps: Kconfig and devicetree settings.
- [`docs/imx95-m7-bringup-dpu.md`](docs/imx95-m7-bringup-dpu.md): i.MX95 M7: ordered DPU enable sequence for one full-panel scanout layer.
- [`docs/imx95-m7-bringup-ldb.md`](docs/imx95-m7-bringup-ldb.md): i.MX95 M7: ordered bring-up before the DPU (power, clocks, display CSR, LDB, panel).
- [`docs/imx95-m7-ci-proposal.md`](docs/imx95-m7-ci-proposal.md): Proposal: building the i.MX95 M7 Zephyr apps in CI.
- [`docs/imx95-m7-console-uart.md`](docs/imx95-m7-console-uart.md): Which LPUART the M7 console can own on the Verdin iMX95 (Mallow).
- [`docs/imx95-m7-display-teardown.md`](docs/imx95-m7-display-teardown.md): i.MX95 M7 display teardown: ordered disable sequence before remoteproc stops the core.
- [`docs/imx95-m7-dsi-route.md`](docs/imx95-m7-dsi-route.md): i.MX95 M7: MIPI DSI as an alternative display route (source study).
- [`docs/imx95-m7-engine-app-size.md`](docs/imx95-m7-engine-app-size.md): Host-built size of the `imx95_m7_engine` Zephyr app vs the i.MX95 M7 memory map
- [`docs/imx95-m7-engine-size.md`](docs/imx95-m7-engine-size.md): Engine size on the Cortex-M7: host build measurement.
- [`docs/imx95-m7-fb-bandwidth.md`](docs/imx95-m7-fb-bandwidth.md): i.MX95 M7 scanout: DPU fetch bandwidth per framebuffer placement (not measured).
- [`docs/imx95-m7-frame-budget.md`](docs/imx95-m7-frame-budget.md): Per-frame budget of the engine on the i.MX95 M7 (not measured).
- [`docs/imx95-m7-linux-dt-release.md`](docs/imx95-m7-linux-dt-release.md): i.MX95: Linux devicetree changes that would release the display to the M7 (design only).
- [`docs/imx95-m7-mu.md`](docs/imx95-m7-mu.md): i.MX95 Messaging Units on the M7 path: SCMI, rpmsg and Linux's own SCMI channel.
- [`docs/imx95-m7-soc-init.md`](docs/imx95-m7-soc-init.md): what the mimx95 M7 startup of Zephyr v4.5.0 does to shared clocks, power and pins (read from source).
- [`docs/imx95-m7-panel-control.md`](docs/imx95-m7-panel-control.md): Verdin iMX95 LVDS panel control signals: backlight PWM, enables and pads, who owns them (source study).
- [`docs/imx95-m7-panel-timing.md`](docs/imx95-m7-panel-timing.md): i.MX95 M7: the 10.1" LVDS panel timings against the Zephyr DPU / LDB path
- [`docs/imx95-m7-recovery.md`](docs/imx95-m7-recovery.md): i.MX95 M7: what happens to the display when the M7 stops, faults or restarts.
- [`docs/imx95-m7-soc-init.md`](docs/imx95-m7-soc-init.md): i.MX95 M7: what Zephyr v4.5.0 does at boot to resources Linux holds
- [`docs/imx95-m7-suspend.md`](docs/imx95-m7-suspend.md): i.MX95: what A55 Linux suspend does to an M7-owned display.
- [`docs/imx95-m7-trdc-memory.md`](docs/imx95-m7-trdc-memory.md): i.MX95 M7: TRDC memory-region rules for a DPU framebuffer (M2-09, part 2).
- [`docs/imx95-m7-trdc.md`](docs/imx95-m7-trdc.md): i.MX95: TRDC domain IDs and peripheral access rules for the DPU and LDB (M2-09, part 1).
- [`docs/imx95-mallow-display-route.md`](docs/imx95-mallow-display-route.md): Mallow carrier display route: the Toradex 10.1" LVDS panel on a Verdin iMX95 (source study).
- [`docs/imx95-rpmsg-tty-kernel.md`](docs/imx95-rpmsg-tty-kernel.md): i.MX95 BSP kernel: does it build `CONFIG_RPMSG_TTY`?.
- [`docs/imx95-scmi-protocol-compat.md`](docs/imx95-scmi-protocol-compat.md): i.MX95 SCMI protocol compatibility: Zephyr's client at our pin against the NXP System Manager.
- [`docs/imx95-source-pins.md`](docs/imx95-source-pins.md): i.MX95 and M2 source pins: index.
- [`docs/imx95-uboot-display.md`](docs/imx95-uboot-display.md): i.MX95: does the U-Boot of the Verdin iMX95 drive the DPU/LVDS, and does it touch the M7?.
- [`docs/imx95-verdin-sm-owners.md`](docs/imx95-verdin-sm-owners.md): i.MX95 SM ownership tables: Verdin iMX95 vs mx95evk
- [`docs/imx95-weston-plane-use.md`](docs/imx95-weston-plane-use.md): i.MX95: which DPU planes Weston and imx-drm use (Linux side of the M2 comparison).
- [`docs/imx95-yuv-planes-source.md`](docs/imx95-yuv-planes-source.md): i.MX95 DPU: which planes take NV12, and with what limits (read from source).
- [`docs/imx95-zephyr-a55-option.md`](docs/imx95-zephyr-a55-option.md): i.MX95: Zephyr on an A55 logical machine as the display owner.
- [`docs/imx95-zephyr-module-pins.md`](docs/imx95-zephyr-module-pins.md): Zephyr v4.5.0 module pins for the i.MX95 M7 apps.
- [`docs/imx95-zephyr-upstream-delta.md`](docs/imx95-zephyr-upstream-delta.md): Upstream Zephyr changes since our pin that matter for i.MX95 M7 display.
- [`docs/imx95-zephyr-upstreaming.md`](docs/imx95-zephyr-upstreaming.md): i.MX95 M7 under Zephyr: what could go upstream, and how.
- [`docs/kernel-drm-lease-uapi-source.md`](docs/kernel-drm-lease-uapi-source.md): Kernel DRM lease UAPI and lessee semantics, read from source.
- [`docs/kvm-capture-compare.md`](docs/kvm-capture-compare.md): KVM capture outcomes across the farm's boards (X-05).
- [`docs/kvm-picture-check.md`](docs/kvm-picture-check.md): Judging one KVM picture of the m2scene scene with camera-check
- [`docs/libdrm-licence-source.md`](docs/libdrm-licence-source.md): libdrm licence for the aarch64 libdrm + libliftoff board binary (source read)
- [`docs/libliftoff-issues-read.md`](docs/libliftoff-issues-read.md): libliftoff issues and commits read (2026-11-29)
- [`docs/libliftoff-tests-source.md`](docs/libliftoff-tests-source.md): libliftoff's test suite, read for a WP5-04 cross-check.
- [`docs/liftoff-board-expect-bcm2712-source.md`](docs/liftoff-board-expect-bcm2712-source.md): Expected TEST_ONLY verdicts on vc4/HVS6 (BCM2712), from source
- [`docs/liftoff-board-expect-imx95-source.md`](docs/liftoff-board-expect-imx95-source.md): Expected TEST_ONLY verdicts on the i.MX95 DPU: source note, zpos writability.
- [`docs/liftoff-board-model-rule-map.md`](docs/liftoff-board-model-rule-map.md): Fake-kernel model rules against a real TEST_ONLY answer: rule map.
- [`docs/liftoff-board-pending-rows.md`](docs/liftoff-board-pending-rows.md): Board cross-check: draft rows for files other plans are changing
- [`docs/liftoff-board-rpi5-2026-11-29.md`](docs/liftoff-board-rpi5-2026-11-29.md): libliftoff cross-check on a real kernel: Raspberry Pi 5 (BCM2712 / HVS6), 2026-11-29.
- [`docs/liftoff-crosscheck-rerun-2026-11-29.md`](docs/liftoff-crosscheck-rerun-2026-11-29.md): Rerun of the libliftoff cross-check on the integration tip: 2026-11-29.
- [`docs/m2scene-metric-gaps.md`](docs/m2scene-metric-gaps.md): m2scene: what it lacks for each board metric
- [`docs/m2scene-options.md`](docs/m2scene-options.md): m2scene: command-line options, exit codes and output lines
- [`docs/m2scene-plane-alpha-variant.md`](docs/m2scene-plane-alpha-variant.md): m2scene `--plane-alpha`: what the variant changes.
- [`docs/m3-03-cache-coherency-source.md`](docs/m3-03-cache-coherency-source.md): Cache and memory ordering between the MCU R5F, the DSS and Linux (source study for M3-03, scene 12)
- [`docs/m3-03-detection-design.md`](docs/m3-03-detection-design.md): M3-03 detection design: how the engine side detects a stalled or failed R5F producer.
- [`docs/m3-03-host-coverage.md`](docs/m3-03-host-coverage.md): M3-03: which board scenes the host simulations already cover.
- [`docs/m3-03-session-procedure.md`](docs/m3-03-session-procedure.md): M3-03 board session procedure (Verdin AM62P).
- [`docs/m3-04-constraint-split.md`](docs/m3-04-constraint-split.md): M3-04: which composition constraints are generic and which are SoC-specific.
- [`docs/m3-06-decision-input.md`](docs/m3-06-decision-input.md): M3-06: what the M1 result says for the third-target decision.
- [`docs/m3-am62p-runbook.md`](docs/m3-am62p-runbook.md): M3 AM62P board runbook (R5F run, photographs, restore to Torizon).
- [`docs/m3-evidence-map.md`](docs/m3-evidence-map.md): M3 evidence map: report sections and checks per issue and traceability row
- [`docs/m3-remaining-roadmap.md`](docs/m3-remaining-roadmap.md): M3: what remains after the first AM62P R5F board session.
- [`docs/max-planes-option.md`](docs/max-planes-option.md): MAX_PLANES: costed options for the owner.
- [`docs/mcu-next-candidate.md`](docs/mcu-next-candidate.md): Next MCU candidate for SoW WP4 / §5.4 (M3-06): input for the owner.
- [`docs/porting-checklist-non-nxp.md`](docs/porting-checklist-non-nxp.md): Porting checklist: bringing the DRM backend up on a new non-NXP SoC.
- [`docs/priority-vs-ownership.md`](docs/priority-vs-ownership.md): Requested priority versus enforced ownership (SoW §7, safety paragraph).
- [`docs/proc-cpu-rss-resolution-source.md`](docs/proc-cpu-rss-resolution-source.md): /proc CPU time and RSS: resolution and meaning (source note).
- [`docs/producer-crash-source.md`](docs/producer-crash-source.md): What happens to a plane's buffer when its producer is SIGKILLed.
- [`docs/rk-hvs-board-baseline.md`](docs/rk-hvs-board-baseline.md): RK3588 / HVS boards: how each was found and restored in the merged sessions.
- [`docs/rk-hvs-kernel-log-signatures.md`](docs/rk-hvs-kernel-log-signatures.md): Kernel log signatures for refused commits, flip timeouts and underruns (RK3588 VOP2, vc4 HVS).
- [`docs/rk-hvs-owner-decisions.md`](docs/rk-hvs-owner-decisions.md): RK3588 and HVS: findings that wait on an owner decision.
- [`docs/rk-hvs-profile-tighten-proposal.md`](docs/rk-hvs-profile-tighten-proposal.md): Proposed claim changes for the Rk3588, HVS5 and HVS6 profiles, mapped to the merged evidence.
- [`docs/rk-hvs-sow-trace-draft.md`](docs/rk-hvs-sow-trace-draft.md): Draft SoW §5.4 step 3 traceability rows: RK3588 VOP2 and Raspberry Pi HVS topology evidence.
- [`docs/rk3588-armbian-vop2-patches.md`](docs/rk3588-armbian-vop2-patches.md): Armbian rockchip64 6.18 patches on the VOP2 path (RK Q2 remainder).
- [`docs/rk3588-commit-session-predictions.md`](docs/rk3588-commit-session-predictions.md): NanoPC-T6 overlay commit session: predictions written before it runs.
- [`docs/rk3588-format-cap-finding.md`](docs/rk3588-format-cap-finding.md): RK3588 Q1 finding: what MAX_FORMATS=32 cuts from the recorded IN_FORMATS.
- [`docs/rk3588-q-evidence-index.md`](docs/rk3588-q-evidence-index.md): Evidence index: RK3588 section 7 questions Q1-Q4, Q6, Q8, Q9.
- [`docs/rk3588-session-steps.md`](docs/rk3588-session-steps.md): NanoPC-T6 (RK3588 VOP2): exact steps for the two remaining sessions.
- [`docs/rk3588-vop2-multiarea-source.md`](docs/rk3588-vop2-multiarea-source.md): RK3588 VOP2: Cluster win1 and Esmart multi-area as DRM planes (RK Q8).
- [`docs/rk3588-vop2-session-2026-11-28b.md`](docs/rk3588-vop2-session-2026-11-28b.md): RK3588 VOP2 on the NanoPC-T6: second session attempt, not run.
- [`docs/rk3588-vop2-session-rotation-2026-11-28.md`](docs/rk3588-vop2-session-rotation-2026-11-28.md): RK3588 VOP2 rotation session, NanoPC-T6 (2026-11-28).
- [`docs/rk3588-vop2-session-summary-2026-11-29.md`](docs/rk3588-vop2-session-summary-2026-11-29.md): RK3588 VOP2 board questions: session summary (2026-11-29).
- [`docs/rk3588-vop2-session-sweep-2026-11-28.md`](docs/rk3588-vop2-session-sweep-2026-11-28.md): RK3588 VOP2: TEST_ONLY window sweep, 1 to 8 windows (Q4).
- [`docs/rk3588-vop2-zpos-source.md`](docs/rk3588-vop2-zpos-source.md): RK3588 VOP2 zpos: per-CRTC or global, and equal values (source read).
- [`docs/sl1680-display-source-limits.md`](docs/sl1680-display-source-limits.md): SL1680 (Synaptics Astra) VPP plane, CPCB and scaler limits, read from source.
- [`docs/sl1680-display-source.md`](docs/sl1680-display-source.md): SL1680 (Synaptics Astra) display stack: desk source evaluation
- [`docs/sl1680-sow54-readiness.md`](docs/sl1680-sow54-readiness.md): SL1680 (Synaptics Astra): readiness against SoW §5.4 and the porting checklist.
- [`docs/sow-12-audit.md`](docs/sow-12-audit.md): SoW §12 audit: repository structure (proposal).
- [`docs/sow-3-3-audit.md`](docs/sow-3-3-audit.md): SoW §3.3 backend-contract audit.
- [`docs/sow-3-audit.md`](docs/sow-3-audit.md): SoW §3 audit, part 1: diagram, §3.1 Core, §3.2 Platform boundary.
- [`docs/sow-6-7-hardware-cases.md`](docs/sow-6-7-hardware-cases.md): SoW §6/§7 cases that a host test cannot settle (desk note for the M1 to M3 board plans).
- [`docs/sow-6-7-rows-draft.md`](docs/sow-6-7-rows-draft.md): Draft rows for SoW §6 and §7 (for `docs/sow-traceability.md` and `docs/open-issues.md`).
- [`docs/sow-architecture-audit.md`](docs/sow-architecture-audit.md): SoW §2, §3 and §12 coverage audit.
- [`docs/sow-linux-quality-audit.md`](docs/sow-linux-quality-audit.md)
- [`docs/sow-risks.md`](docs/sow-risks.md): SoW §11 risks and §13 dependencies: audit.
- [`docs/sow7-failure-policy.md`](docs/sow7-failure-policy.md): SoW §7 failure policy: one contract, as the code implements it.
- [`docs/stm32mp257-README.md`](docs/stm32mp257-README.md): STM32MP257F-DK portability docs: index by evidence type.
- [`docs/stm32mp257-a6-fail-analysis.md`](docs/stm32mp257-a6-fail-analysis.md): STM32MP257F-DK A6 "still Scanning" FAIL: candidate paths (2026-11-29)
- [`docs/stm32mp257-adv7535-bridge-source.md`](docs/stm32mp257-adv7535-bridge-source.md): ADV7535 bridge (adv7511 driver): modeset, hotplug detect and connector naming, read from one pinned source.
- [`docs/stm32mp257-adv7535-edid-source.md`](docs/stm32mp257-adv7535-edid-source.md): ADV7535 bridge: EDID read, mode list and mode filtering, read from source.
- [`docs/stm32mp257-board-scenarios-2026-11-29-a6.md`](docs/stm32mp257-board-scenarios-2026-11-29-a6.md): STM32MP257F-DK board scenarios A1-A6 with `--trace`, re-run on current main.
- [`docs/stm32mp257-board-scenarios-2026-12-08.md`](docs/stm32mp257-board-scenarios-2026-12-08.md): STM32MP257F-DK board scenarios A1-A6 with `--trace`, third run, 2026-12-08.
- [`docs/stm32mp257-display-clock-source.md`](docs/stm32mp257-display-clock-source.md): STM32MP257 display clock tree: LTDC pixel clock, DSI and LVDS PHY clocks, read from source.
- [`docs/stm32mp257-dk-dt-display-source.md`](docs/stm32mp257-dk-dt-display-source.md): STM32MP257F-DK device tree: LTDC, DSI, ADV7535 and LVDS, read from source
- [`docs/stm32mp257-dsi-host-source.md`](docs/stm32mp257-dsi-host-source.md): STM32MP257 DSI host (dw-mipi-dsi-stm): enable path, lane and mode handling, hand-off to the ADV7535.
- [`docs/stm32mp257-dsi-modeset-source.md`](docs/stm32mp257-dsi-modeset-source.md): STM32MP257 DSI host glue: modeset path, read from one pinned source.
- [`docs/stm32mp257-errata-source.md`](docs/stm32mp257-errata-source.md): STM32MP25 public errata: entries touching LTDC, DSI, LVDS or the display path (read from source).
- [`docs/stm32mp257-gpu-export-source.md`](docs/stm32mp257-gpu-export-source.md): STM32MP257 GPU (GCNano, galcore): dma-buf export formats and modifiers, read from one pinned source.
- [`docs/stm32mp257-kernel-config-source.md`](docs/stm32mp257-kernel-config-source.md): STM32MP257 OpenSTLinux: display-related kernel config, read from source.
- [`docs/stm32mp257-kvm-404-analysis.md`](docs/stm32mp257-kvm-404-analysis.md): STM32MP257F-DK: why the KVM capture fails (HTTP 404), and what is left.
- [`docs/stm32mp257-ltdc-async-source.md`](docs/stm32mp257-ltdc-async-source.md): STM32MP257 LTDC: async plane updates, page flip and nonblocking commit, read from source.
- [`docs/stm32mp257-ltdc-bandwidth-source.md`](docs/stm32mp257-ltdc-bandwidth-source.md): STM32MP257 LTDC: pixel clock, memory bandwidth and layer-count limits, read from source.
- [`docs/stm32mp257-ltdc-colorkey-source.md`](docs/stm32mp257-ltdc-colorkey-source.md): STM32MP257 LTDC: colour keying and whether KMS exposes it, read from source.
- [`docs/stm32mp257-ltdc-crc-runbook.md`](docs/stm32mp257-ltdc-crc-runbook.md): STM32MP257F-DK: CRC-based pixel check for sessions without a picture (runbook).
- [`docs/stm32mp257-ltdc-crc-session-2026-11-30.md`](docs/stm32mp257-ltdc-crc-session-2026-11-30.md): STM32MP257F-DK (LTDC): CRC session, 2026-11-30 (not run: write not approved).
- [`docs/stm32mp257-ltdc-crtc-props-source.md`](docs/stm32mp257-ltdc-crtc-props-source.md): STM32MP257 LTDC: CRTC properties (gamma, CTM, background colour), read from source.
- [`docs/stm32mp257-ltdc-cursor-source.md`](docs/stm32mp257-ltdc-cursor-source.md): STM32MP257 LTDC: plane types and the cursor plane, read from source.
- [`docs/stm32mp257-ltdc-debugfs-source.md`](docs/stm32mp257-ltdc-debugfs-source.md): STM32MP257 LTDC: debugfs entries the driver provides, read from one pinned source
- [`docs/stm32mp257-ltdc-fence-source.md`](docs/stm32mp257-ltdc-fence-source.md): STM32MP257 LTDC: explicit sync, implicit fences and the nonblocking commit path, read from source.
- [`docs/stm32mp257-ltdc-flip-event-timing-source.md`](docs/stm32mp257-ltdc-flip-event-timing-source.md): STM32MP257 LTDC: when the page-flip event is sent, read from source.
- [`docs/stm32mp257-ltdc-formats-source.md`](docs/stm32mp257-ltdc-formats-source.md): STM32MP257 LTDC: pixel formats per layer, read from source.
- [`docs/stm32mp257-ltdc-mainline-diff-short.md`](docs/stm32mp257-ltdc-mainline-diff-short.md): STM32MP257 LTDC: mainline versus ST tree, ltdc.c and ltdc.h (not fetched)
- [`docs/stm32mp257-ltdc-memory-source.md`](docs/stm32mp257-ltdc-memory-source.md): STM32MP257 LTDC: framebuffer memory constraints (CMA, IOMMU, pitch, alignment), read from source.
- [`docs/stm32mp257-ltdc-mode-valid-source.md`](docs/stm32mp257-ltdc-mode-valid-source.md): STM32MP257 LTDC: mode_valid, pixel clock limits and the mode list, read from source (A5 baseline).
- [`docs/stm32mp257-ltdc-modifier-short.md`](docs/stm32mp257-ltdc-modifier-short.md): STM32MP257 LTDC: framebuffer modifiers and IN_FORMATS, one pinned file (short).
- [`docs/stm32mp257-ltdc-output-format-source.md`](docs/stm32mp257-ltdc-output-format-source.md): STM32MP257 LTDC: output bus format, dithering, polarity and background colour, read from source.
- [`docs/stm32mp257-ltdc-output-routes-source.md`](docs/stm32mp257-ltdc-output-routes-source.md): STM32MP257 LTDC: output routes (DSI, LVDS, parallel) and two outputs at once, read from source (WP5-07).
- [`docs/stm32mp257-ltdc-plane-clip-source.md`](docs/stm32mp257-ltdc-plane-clip-source.md): STM32MP257 LTDC: plane clipping and off-screen planes, read from source.
- [`docs/stm32mp257-ltdc-plane-limits-source.md`](docs/stm32mp257-ltdc-plane-limits-source.md): STM32MP257 LTDC: plane size, position and pitch limits, read from source.
- [`docs/stm32mp257-ltdc-plane-properties-source.md`](docs/stm32mp257-ltdc-plane-properties-source.md): STM32MP257 LTDC: plane alpha, zpos and formats, read from kernel source.
- [`docs/stm32mp257-ltdc-pm-source.md`](docs/stm32mp257-ltdc-pm-source.md): STM32MP257 LTDC: runtime PM, suspend/resume and plane state across them, read from source.
- [`docs/stm32mp257-ltdc-q4-manual-short.md`](docs/stm32mp257-ltdc-q4-manual-short.md): STM32MP257 LTDC Q4: scaler layers, cross-check against ST's public wiki, 2026-11-29.
- [`docs/stm32mp257-ltdc-rif-source.md`](docs/stm32mp257-ltdc-rif-source.md): STM32MP257 LTDC: RIF and secure-layer ownership, read from source
- [`docs/stm32mp257-ltdc-scale-check-source.md`](docs/stm32mp257-ltdc-scale-check-source.md): STM32MP257 LTDC: scale-factor bounds in plane atomic_check, 2026-11-29
- [`docs/stm32mp257-ltdc-session-d-2026-11-30.md`](docs/stm32mp257-ltdc-session-d-2026-11-30.md): STM32MP257F-DK (LTDC): board session D, 2026-11-30.
- [`docs/stm32mp257-ltdc-underrun-source.md`](docs/stm32mp257-ltdc-underrun-source.md): STM32MP257 LTDC: FIFO underrun, transfer error and recovery path, read from one pinned source.
- [`docs/stm32mp257-ltdc-writeback-source.md`](docs/stm32mp257-ltdc-writeback-source.md): STM32MP257 LTDC: is there a writeback connector or another in-kernel frame readback? Read from source
- [`docs/stm32mp257-ltdc-yuv-csc-short.md`](docs/stm32mp257-ltdc-yuv-csc-short.md): STM32MP257 LTDC: YCbCr-to-RGB coefficients, mainline v6.18, one file (short).
- [`docs/stm32mp257-lvds-source.md`](docs/stm32mp257-lvds-source.md): STM32MP257 LVDS bridge (stm32 lvds driver): enable path, modes, panel binding, read from source.
- [`docs/stm32mp257-m33-display-short.md`](docs/stm32mp257-m33-display-short.md): STM32MP257: can the Cortex-M33 drive an LTDC layer? (public sources, short).
- [`docs/stm32mp257-nv12-colour-props-gap.md`](docs/stm32mp257-nv12-colour-props-gap.md): STM32MP257 LTDC: does the engine set COLOR_ENCODING and COLOR_RANGE for NV12?.
- [`docs/stm32mp257-nv12-producers-source.md`](docs/stm32mp257-nv12-producers-source.md): STM32MP257: which blocks produce NV12 for LTDC plane 42, read from source.
- [`docs/stm32mp257-offscreen-transform-defect.md`](docs/stm32mp257-offscreen-transform-defect.md): Planner accepts off-screen layers with an unsupported transform (defect note).
- [`docs/stm32mp257-open-questions.md`](docs/stm32mp257-open-questions.md): STM32MP257F-DK portability: open questions, 2026-11-29
- [`docs/stm32mp257-plane34-rotation-defect.md`](docs/stm32mp257-plane34-rotation-defect.md): Stm32Ltdc plane 34: 90/270 rotation is not stripped (defect note).
- [`docs/stm32mp257-profile-compare.md`](docs/stm32mp257-profile-compare.md): Stm32Ltdc profile claims against the other composition-drm profiles.
- [`docs/stm32mp257-rm0457-ltdc-scaling.md`](docs/stm32mp257-rm0457-ltdc-scaling.md): STM32MP25 RM0457: LTDC per-layer scaling (SCA), not-read record, 2026-11-29.
- [`docs/stm32mp257-sow10-evidence.md`](docs/stm32mp257-sow10-evidence.md): STM32MP257F-DK: SoW §10 scenarios and X-03 trace events mapped to evidence, 2026-11-29.
- [`docs/stm32mp257-sow54-evidence.md`](docs/stm32mp257-sow54-evidence.md): STM32MP257F-DK: SoW §5.4 requirements mapped to the merged evidence.
- [`docs/stm32mp257-weston-plane-use-source.md`](docs/stm32mp257-weston-plane-use-source.md): STM32MP257F-DK: which LTDC planes ST's Weston would use, read from public sources.
- [`docs/stm32mp257-wp5-07-precheck.md`](docs/stm32mp257-wp5-07-precheck.md): STM32MP257F-DK: WP5-07 precheck, does session C Q8 show a second output route?.
- [`docs/validation.md`](docs/validation.md): Validation: how to check each SoW §10 bullet today.
- [`docs/vc4-downscale-session-predictions.md`](docs/vc4-downscale-session-predictions.md): vc4 HVS5 / HVS6 downscale ladder: predictions written before the sessions (HVS Q1)
- [`docs/vc4-flip-event-timing-source.md`](docs/vc4-flip-event-timing-source.md): vc4: when the page-flip event is sent (BCM2711, BCM2712).
- [`docs/vc4-hvs-session-2026-11-28.md`](docs/vc4-hvs-session-2026-11-28.md): VC4 HVS sessions on the Pi 5 and the reTerminal CM4: downscale floor, overlay `replace_pending`, kernel-tag source check.
- [`docs/vc4-hvs-session-cm4-pending-2026-11-29.md`](docs/vc4-hvs-session-cm4-pending-2026-11-29.md): reTerminal (CM4, BCM2711, HVS5): replace_pending, session 2026-11-29.
- [`docs/vc4-hvs-session-rpi5-downscale-2026-11-30.md`](docs/vc4-hvs-session-rpi5-downscale-2026-11-30.md): Raspberry Pi 5 (BCM2712, HVS6) session B: downscale ladder and plane types.
- [`docs/vc4-hvs-session-rpi5-pending-basic-2026-11-29.md`](docs/vc4-hvs-session-rpi5-pending-basic-2026-11-29.md): Raspberry Pi 5 (BCM2712, HVS6): flip/latch counts and a commit sent before the flip event (HVS Q6).
- [`docs/vc4-hvs-session-steps.md`](docs/vc4-hvs-session-steps.md): vc4 HVS board sessions still to run: exact steps.
- [`docs/vc4-hvs-session-summary-2026-11-29.md`](docs/vc4-hvs-session-summary-2026-11-29.md): vc4 HVS session summary (draft, 2026-11-29): answers to the HVS section 7 questions.
- [`docs/vc4-plane-properties-source.md`](docs/vc4-plane-properties-source.md): vc4 plane alpha, zpos and formats on BCM2711 and BCM2712, read from source.
- [`docs/weston-advise-hook-sketch.md`](docs/weston-advise-hook-sketch.md): Sketch: where Weston's DRM backend could consult `advise` (bounded).
- [`docs/weston-imx-12.0.4-source.md`](docs/weston-imx-12.0.4-source.md): NXP weston-imx 12.0.4 read from source: lease, plane and master code (WP5-01, WP5-02).
- [`docs/weston-kms-modes-release-read.md`](docs/weston-kms-modes-release-read.md): Weston 12.0.5: `kms.c` and `modes.c` read for plane and lease relevance.
- [`docs/weston-lease-conflict-source.md`](docs/weston-lease-conflict-source.md): Weston lease conflict: R1 against the lease source read (WP5).
- [`docs/weston-lease-history-source.md`](docs/weston-lease-history-source.md): Weston lease-support history (`wp_drm_lease_device_v1`): never in Weston main's history.
- [`docs/weston-lease-version-matrix.md`](docs/weston-lease-version-matrix.md): Weston version and lease support across the images involved (matrix).
- [`docs/weston-licence-headers-source.md`](docs/weston-licence-headers-source.md): Weston 16.0.2: licence headers of the DRM backend files.
- [`docs/weston-plane-debug-source.md`](docs/weston-plane-debug-source.md): Weston 12.0.5: how the DRM backend reports its plane assignment (source note)
- [`docs/wlroots-liftoff-source.md`](docs/wlroots-liftoff-source.md): wlroots and libliftoff: how a compositor library uses libliftoff (source read, WP5).
- [`docs/wp0-later-scenarios.md`](docs/wp0-later-scenarios.md): WP0 "Later" test scenarios: video + UI, priority hold, producer crash.
- [`docs/wp5-06-benchmark-method.md`](docs/wp5-06-benchmark-method.md): WP5-06 board benchmark method.
- [`docs/wp5-06-board-bench-plan.md`](docs/wp5-06-board-bench-plan.md): WP5-06 plan: benchmarks of `advise` on board data.
- [`docs/wp5-agl-discussion-draft.md`](docs/wp5-agl-discussion-draft.md): WP5: draft of an AGL discussion post on meta-agl-drm-lease
- [`docs/wp5-agl-lease-test-plan.md`](docs/wp5-agl-lease-test-plan.md): Test plan: the lease route on an AGL image with meta-agl-drm-lease (WP5).
- [`docs/wp5-ai-disclosure-draft.md`](docs/wp5-ai-disclosure-draft.md): WP5 draft: AI-assistance disclosure for upstream submissions (UNSENT).
- [`docs/wp5-bench-package-run.md`](docs/wp5-bench-package-run.md): WP5 host benchmark package: one run.
- [`docs/wp5-cargo-package-dryrun.md`](docs/wp5-cargo-package-dryrun.md): WP5: cargo package dry run of the offered crates.
- [`docs/wp5-coexistence-implications.md`](docs/wp5-coexistence-implications.md): WP5-07: what the CM4 coexistence record shows, and what it does not show for the lease route.
- [`docs/wp5-dco-workflow.md`](docs/wp5-dco-workflow.md): WP5: DCO and human sign-off workflow for AI-assisted upstream commits.
- [`docs/wp5-demo-troubleshooting.md`](docs/wp5-demo-troubleshooting.md): WP5 demo: troubleshooting.
- [`docs/wp5-dlm-offer.md`](docs/wp5-dlm-offer.md): WP5: what, if anything, could be offered to drm-lease-manager.
- [`docs/wp5-lease-security-notes.md`](docs/wp5-lease-security-notes.md): Security notes on the lease route (WP5).
- [`docs/wp5-liftoff-discussion-draft.md`](docs/wp5-liftoff-discussion-draft.md): Draft: a discussion post to libliftoff (WP5).
- [`docs/wp5-liftoff-port-sketch.md`](docs/wp5-liftoff-port-sketch.md): WP5: what a libliftoff-side form of `advise` could look like (design sketch).
- [`docs/wp5-maintenance-model.md`](docs/wp5-maintenance-model.md): WP5: maintenance model options for the offered code and DriverProfile data.
- [`docs/wp5-msrv-offered.md`](docs/wp5-msrv-offered.md): WP5 MSRV of the offered crates.
- [`docs/wp5-not-measured.md`](docs/wp5-not-measured.md): WP5: advantages that are not measured, and what would settle each.
- [`docs/wp5-offer-packaging.md`](docs/wp5-offer-packaging.md): WP5: how the offered code could be packaged for upstream consumers
- [`docs/wp5-owner-checklist.md`](docs/wp5-owner-checklist.md): WP5: checklist of open owner decisions
- [`docs/wp5-release-notes-draft.md`](docs/wp5-release-notes-draft.md): Release notes DRAFT: composition-core, composition-ffi, composition-ffi-staticlib 0.1.0.
- [`docs/wp5-relicensing-steps.md`](docs/wp5-relicensing-steps.md): WP5: repository changes if the owner offers code under MIT or a dual licence.
- [`docs/wp5-repro-host.md`](docs/wp5-repro-host.md): WP5-08: host-only reproducibility of the Rust aarch64 cross-build.
- [`docs/wp5-reviewer-faq.md`](docs/wp5-reviewer-faq.md): FAQ for upstream reviewers of the WP5 proposal.
- [`docs/wp5-risk-register.md`](docs/wp5-risk-register.md): WP5 upstreaming: risk register.
- [`docs/wp5-trial-advise.md`](docs/wp5-trial-advise.md): `trial_advise`: advice for a recorded capability set and a scene.
- [`docs/wp5-trial-scenes-source.md`](docs/wp5-trial-scenes-source.md): WP5 compositor trial: candidate Weston client scenes (source note)
- [`docs/wp5-upstream-activity.md`](docs/wp5-upstream-activity.md): WP5 upstream activity: libliftoff, drm-lease-manager, meta-agl-drm-lease.
- [`docs/wp5-upstream-sequence.md`](docs/wp5-upstream-sequence.md): WP5: proposed sequence of upstream steps.
- [`docs/wp5-why-not-liftoff.md`](docs/wp5-why-not-liftoff.md): Why not reuse libliftoff: evidence table (SoW §4.1).
- [`docs/wp5-yocto-recipe-sketch.md`](docs/wp5-yocto-recipe-sketch.md): WP5: sketch of a Yocto/AGL recipe for the engine (not tested).
- [`docs/imx95-zephyr-module-pins.md`](docs/imx95-zephyr-module-pins.md): Zephyr v4.5.0 module pins for the i.MX95 M7 apps.
- [`docs/liftoff-board-rpi5-2026-11-29.md`](docs/liftoff-board-rpi5-2026-11-29.md): libliftoff cross-check on a real kernel, Raspberry Pi 5 (BCM2712 / HVS6), 2026-11-29; raw material in [`docs/liftoff-board-rpi5-2026-11-29/`](docs/liftoff-board-rpi5-2026-11-29/).
- [`docs/sl1680-sow54-readiness.md`](docs/sl1680-sow54-readiness.md): SL1680 (Synaptics Astra) readiness against SoW §5.4 and the porting checklist (host only, no hardware claim).

### Board apps and driver module

- [`tests/board/imx95_m7_latch/README.md`](tests/board/imx95_m7_latch/README.md): imx95_m7_latch.
- [`tests/board/imx95_m7_overlay/README.md`](tests/board/imx95_m7_overlay/README.md): imx95_m7_overlay.
- [`tests/board/imx95_m7_scene/README.md`](tests/board/imx95_m7_scene/README.md): imx95_m7_scene: the WP3 comparison scene on the i.MX95 M7 (Zephyr).
- [`tests/board/imx95_m7_dpu_probe/README.md`](tests/board/imx95_m7_dpu_probe/README.md): i.MX95 Cortex-M7: read-only DPU identification / status register probe (Zephyr).
- [`tests/board/imx95_m7_scmi_probe/README.md`](tests/board/imx95_m7_scmi_probe/README.md): i.MX95 Cortex-M7: read-only SCMI ownership probe of the display resources (Zephyr).
- [`tests/board/imx95_m7_rpmsg_echo/README.md`](tests/board/imx95_m7_rpmsg_echo/README.md): i.MX95 Cortex-M7 rpmsg echo (Zephyr).
- [`tests/board/am62p_r5f/README.md`](tests/board/am62p_r5f/README.md): AM62P MCU R5F board test (Zephyr).
- [`tests/board/am62p_r5f_m3_03/README.md`](tests/board/am62p_r5f_m3_03/README.md): AM62P MCU R5F board test: M3-03 scenes 9 to 12 (Zephyr, draft).
- [`tests/board/boards/README.md`](tests/board/boards/README.md): Out-of-tree Zephyr boards.
- [`zephyr-drivers/imx95_ldb/README.md`](zephyr-drivers/imx95_ldb/README.md): host-built skeleton of an i.MX95 LDB/LVDS driver for the M7 (M2-10); not hardware evidence.

### Script READMEs

- [`scripts/alpha-mode-expect-README.md`](scripts/alpha-mode-expect-README.md)
- [`scripts/am62p-board-info-README.md`](scripts/am62p-board-info-README.md)
- [`scripts/am62p-camera-batch-README.md`](scripts/am62p-camera-batch-README.md)
- [`scripts/am62p-console-compare-README.md`](scripts/am62p-console-compare-README.md)
- [`scripts/am62p-dss-regdump-README.md`](scripts/am62p-dss-regdump-README.md)
- [`scripts/am62p-dss-regs-README.md`](scripts/am62p-dss-regs-README.md)
- [`scripts/am62p-dss-regs-diff-README.md`](scripts/am62p-dss-regs-diff-README.md)
- [`scripts/am62p-host-reference-README.md`](scripts/am62p-host-reference-README.md)
- [`scripts/am62p-matrix-facts-README.md`](scripts/am62p-matrix-facts-README.md)
- [`scripts/am62p-matrix-fill-README.md`](scripts/am62p-matrix-fill-README.md)
- [`scripts/am62p-observed-fill-README.md`](scripts/am62p-observed-fill-README.md)
- [`scripts/am62p-photo-manifest-README.md`](scripts/am62p-photo-manifest-README.md)
- [`scripts/am62p-r5f-run-README.md`](scripts/am62p-r5f-run-README.md)
- [`scripts/am62p-scenes-README.md`](scripts/am62p-scenes-README.md)
- [`scripts/am62p-state-snapshot-README.md`](scripts/am62p-state-snapshot-README.md)
- [`scripts/am62p-torizon-check-README.md`](scripts/am62p-torizon-check-README.md)
- [`scripts/am62p-trace-extract-README.md`](scripts/am62p-trace-extract-README.md)
- [`scripts/board-compare-table-README.md`](scripts/board-compare-table-README.md)
- [`scripts/board-metrics-run-README.md`](scripts/board-metrics-run-README.md)
- [`scripts/board-regression-README.md`](scripts/board-regression-README.md)
- [`scripts/board-run-bundle-README.md`](scripts/board-run-bundle-README.md)
- [`scripts/board-scenarios-README.md`](scripts/board-scenarios-README.md)
- [`scripts/build-zephyr-apps-README.md`](scripts/build-zephyr-apps-README.md)
- [`scripts/check-all-README.md`](scripts/check-all-README.md)
- [`scripts/check-arm-link-README.md`](scripts/check-arm-link-README.md)
- [`scripts/check-armv7r-build-README.md`](scripts/check-armv7r-build-README.md)
- [`scripts/check-board-regression-page-README.md`](scripts/check-board-regression-page-README.md)
- [`scripts/check-board-results-README.md`](scripts/check-board-results-README.md)
- [`scripts/check-c-header-README.md`](scripts/check-c-header-README.md)
- [`scripts/check-cetrace-log-README.md`](scripts/check-cetrace-log-README.md)
- [`scripts/check-commit-subjects-README.md`](scripts/check-commit-subjects-README.md)
- [`scripts/check-demo-paths-README.md`](scripts/check-demo-paths-README.md)
- [`scripts/check-doc-links-README.md`](scripts/check-doc-links-README.md)
- [`scripts/check-doc-tags-README.md`](scripts/check-doc-tags-README.md)
- [`scripts/check-doc-tags-rows-README.md`](scripts/check-doc-tags-rows-README.md)
- [`scripts/check-evidence-tags-README.md`](scripts/check-evidence-tags-README.md)
- [`scripts/check-feasibility-doc-README.md`](scripts/check-feasibility-doc-README.md)
- [`scripts/check-ffi-header-README.md`](scripts/check-ffi-header-README.md)
- [`scripts/check-ffi-r5f-link-README.md`](scripts/check-ffi-r5f-link-README.md)
- [`scripts/check-fixture-provenance-README.md`](scripts/check-fixture-provenance-README.md)
- [`scripts/check-header-sync-README.md`](scripts/check-header-sync-README.md)
- [`scripts/check-liftoff-crosscheck-README.md`](scripts/check-liftoff-crosscheck-README.md)
- [`scripts/check-linux-board-results-README.md`](scripts/check-linux-board-results-README.md)
- [`scripts/check-m1-report-README.md`](scripts/check-m1-report-README.md)
- [`scripts/check-m2-acceptance-README.md`](scripts/check-m2-acceptance-README.md)
- [`scripts/check-m2-status-README.md`](scripts/check-m2-status-README.md)
- [`scripts/check-md-links-README.md`](scripts/check-md-links-README.md)
- [`scripts/check-metrics-page-README.md`](scripts/check-metrics-page-README.md)
- [`scripts/check-no-board-secrets-README.md`](scripts/check-no-board-secrets-README.md)
- [`scripts/check-no-farm-ids-README.md`](scripts/check-no-farm-ids-README.md)
- [`scripts/check-non-milestone-README.md`](scripts/check-non-milestone-README.md)
- [`scripts/check-notice-coverage-README.md`](scripts/check-notice-coverage-README.md)
- [`scripts/check-observed-metrics-layout-README.md`](scripts/check-observed-metrics-layout-README.md)
- [`scripts/check-photo-metadata-README.md`](scripts/check-photo-metadata-README.md)
- [`scripts/check-profile-tags-README.md`](scripts/check-profile-tags-README.md)
- [`scripts/check-readme-docs-README.md`](scripts/check-readme-docs-README.md)
- [`scripts/check-scenario-rows-README.md`](scripts/check-scenario-rows-README.md)
- [`scripts/check-sow-linux-quality-audit-README.md`](scripts/check-sow-linux-quality-audit-README.md)
- [`scripts/check-sow-risks-README.md`](scripts/check-sow-risks-README.md)
- [`scripts/check-sow-trace-README.md`](scripts/check-sow-trace-README.md)
- [`scripts/check-spdx-README.md`](scripts/check-spdx-README.md)
- [`scripts/check-test-data-README.md`](scripts/check-test-data-README.md)
- [`scripts/check-trace-log-README.md`](scripts/check-trace-log-README.md)
- [`scripts/check-vkms-workflow-README.md`](scripts/check-vkms-workflow-README.md)
- [`scripts/check-wp0-later-pages-README.md`](scripts/check-wp0-later-pages-README.md)
- [`scripts/check-wp5-claims-README.md`](scripts/check-wp5-claims-README.md)
- [`scripts/check-wp5-dates-README.md`](scripts/check-wp5-dates-README.md)
- [`scripts/check-wp5-docs-README.md`](scripts/check-wp5-docs-README.md)
- [`scripts/check-wp5-drafts-README.md`](scripts/check-wp5-drafts-README.md)
- [`scripts/check-zephyr-apps-README.md`](scripts/check-zephyr-apps-README.md)
- [`scripts/ci-vkms-kernel-README.md`](scripts/ci-vkms-kernel-README.md)
- [`scripts/cpu-clock-context-README.md`](scripts/cpu-clock-context-README.md)
- [`scripts/cross-aarch64-README.md`](scripts/cross-aarch64-README.md)
- [`scripts/decode-modifiers-README.md`](scripts/decode-modifiers-README.md)
- [`scripts/display-guard-README.md`](scripts/display-guard-README.md)
- [`scripts/display-state-README.md`](scripts/display-state-README.md)
- [`scripts/drm-card-select-README.md`](scripts/drm-card-select-README.md)
- [`scripts/drm-crc-parse-README.md`](scripts/drm-crc-parse-README.md)
- [`scripts/drm-holders-README.md`](scripts/drm-holders-README.md)
- [`scripts/drm-info-README.md`](scripts/drm-info-README.md)
- [`scripts/format-cut-report-README.md`](scripts/format-cut-report-README.md)
- [`scripts/frame-interval-metrics-README.md`](scripts/frame-interval-metrics-README.md)
- [`scripts/harness-summary-README.md`](scripts/harness-summary-README.md)
- [`scripts/host-demo-README.md`](scripts/host-demo-README.md)
- [`scripts/hvs-load-expect-README.md`](scripts/hvs-load-expect-README.md)
- [`scripts/imx95-m7-elf-check-README.md`](scripts/imx95-m7-elf-check-README.md)
- [`scripts/imx95-m7-log-README.md`](scripts/imx95-m7-log-README.md)
- [`scripts/imx95-m7-rproc-README.md`](scripts/imx95-m7-rproc-README.md)
- [`scripts/imx95-observe-README.md`](scripts/imx95-observe-README.md)
- [`scripts/imx95-observe-diff-README.md`](scripts/imx95-observe-diff-README.md)
- [`scripts/imx95-observe-summary-README.md`](scripts/imx95-observe-summary-README.md)
- [`scripts/in-formats-expect-README.md`](scripts/in-formats-expect-README.md)
- [`scripts/irq-snapshot-README.md`](scripts/irq-snapshot-README.md)
- [`scripts/kms-dump-diff-README.md`](scripts/kms-dump-diff-README.md)
- [`scripts/kms-sweep-expect-README.md`](scripts/kms-sweep-expect-README.md)
- [`scripts/liftoff-board-run-README.md`](scripts/liftoff-board-run-README.md)
- [`scripts/liftoff-report-lint-README.md`](scripts/liftoff-report-lint-README.md)
- [`scripts/linux-board-preflight-README.md`](scripts/linux-board-preflight-README.md)
- [`scripts/linux-board-rerun-README.md`](scripts/linux-board-rerun-README.md)
- [`scripts/ltdc-nv12-colour-expect-README.md`](scripts/ltdc-nv12-colour-expect-README.md)
- [`scripts/ltdc-picture-expect-README.md`](scripts/ltdc-picture-expect-README.md)
- [`scripts/ltdc-scale-expect-README.md`](scripts/ltdc-scale-expect-README.md)
- [`scripts/m2-compare-report-README.md`](scripts/m2-compare-report-README.md)
- [`scripts/m2-compare-traces-README.md`](scripts/m2-compare-traces-README.md)
- [`scripts/m2scene-expect-README.md`](scripts/m2scene-expect-README.md)
- [`scripts/m3-report-fill-README.md`](scripts/m3-report-fill-README.md)
- [`scripts/measure-ffi-stack-armv7r-README.md`](scripts/measure-ffi-stack-armv7r-README.md)
- [`scripts/metrics-page-skeleton-README.md`](scripts/metrics-page-skeleton-README.md)
- [`scripts/metrics-summary-README.md`](scripts/metrics-summary-README.md)
- [`scripts/metrics-table-README.md`](scripts/metrics-table-README.md)
- [`scripts/mode-test-expect-README.md`](scripts/mode-test-expect-README.md)
- [`scripts/modetest-planes-parse-README.md`](scripts/modetest-planes-parse-README.md)
- [`scripts/pending-probe-expect-README.md`](scripts/pending-probe-expect-README.md)
- [`scripts/picture-hook-README.md`](scripts/picture-hook-README.md)
- [`scripts/plane-count-expect-README.md`](scripts/plane-count-expect-README.md)
- [`scripts/plane-props-expect-README.md`](scripts/plane-props-expect-README.md)
- [`scripts/prepare-zephyr-README.md`](scripts/prepare-zephyr-README.md)
- [`scripts/proc-sample-README.md`](scripts/proc-sample-README.md)
- [`scripts/profile-check-expect-README.md`](scripts/profile-check-expect-README.md)
- [`scripts/redact-session-logs-README.md`](scripts/redact-session-logs-README.md)
- [`scripts/rk3588-session-run-README.md`](scripts/rk3588-session-run-README.md)
- [`scripts/rotation-probe-expect-README.md`](scripts/rotation-probe-expect-README.md)
- [`scripts/run-script-tests-README.md`](scripts/run-script-tests-README.md)
- [`scripts/scale-probe-expect-README.md`](scripts/scale-probe-expect-README.md)
- [`scripts/scenario-expect-README.md`](scripts/scenario-expect-README.md)
- [`scripts/scenario-report-README.md`](scripts/scenario-report-README.md)
- [`scripts/scmi-probe-expect-README.md`](scripts/scmi-probe-expect-README.md)
- [`scripts/scrub-kms-dump-README.md`](scripts/scrub-kms-dump-README.md)
- [`scripts/session-q-coverage-README.md`](scripts/session-q-coverage-README.md)
- [`scripts/sm-cfg-owners-README.md`](scripts/sm-cfg-owners-README.md)
- [`scripts/stm32mp257-session-run-README.md`](scripts/stm32mp257-session-run-README.md)
- [`scripts/stm32mp257-state-snapshot-README.md`](scripts/stm32mp257-state-snapshot-README.md)
- [`scripts/strip-photo-meta-README.md`](scripts/strip-photo-meta-README.md)
- [`scripts/sweep-summary-README.md`](scripts/sweep-summary-README.md)
- [`scripts/sweep-to-fixture-README.md`](scripts/sweep-to-fixture-README.md)
- [`scripts/trace-events-README.md`](scripts/trace-events-README.md)
- [`scripts/trace-extra-metrics-README.md`](scripts/trace-extra-metrics-README.md)
- [`scripts/trace-to-metrics-README.md`](scripts/trace-to-metrics-README.md)
- [`scripts/twoplane-expect-README.md`](scripts/twoplane-expect-README.md)
- [`scripts/vc4-hvs-session-run-README.md`](scripts/vc4-hvs-session-run-README.md)
- [`scripts/vkms-harness-test-README.md`](scripts/vkms-harness-test-README.md)
- [`scripts/vkms-vm-test-README.md`](scripts/vkms-vm-test-README.md)
- [`scripts/wp0-later-run-README.md`](scripts/wp0-later-run-README.md)
- [`scripts/wp0-later-summary-README.md`](scripts/wp0-later-summary-README.md)
- [`scripts/wp0-later-synthetic-README.md`](scripts/wp0-later-synthetic-README.md)
- [`scripts/wp5-bench-package-README.md`](scripts/wp5-bench-package-README.md)
- [`scripts/x2-board-cleanup-README.md`](scripts/x2-board-cleanup-README.md)
- [`scripts/x2-console-filter-README.md`](scripts/x2-console-filter-README.md)
- [`scripts/x2-display-state-README.md`](scripts/x2-display-state-README.md)
- [`scripts/x2-scenarios-expect-README.md`](scripts/x2-scenarios-expect-README.md)
- [`scripts/zpos-probe-expect-README.md`](scripts/zpos-probe-expect-README.md)


#### Further docs and evidence directories

- [`docs/sow-6-7-final-report.md`](docs/sow-6-7-final-report.md): final report of the SoW §6/§7 coverage audit.
- [`docs/wp5-demo-board-checklist.md`](docs/wp5-demo-board-checklist.md): operator checklist for the WP5 demo on the Verdin iMX95 (plan only).
- [`docs/wp5-doc-map.md`](docs/wp5-doc-map.md): WP5 document map, a reading order with each document's own evidence kind (index only).
- [`docs/agl-compositor-lease-source.md`](docs/agl-compositor-lease-source.md): agl-compositor DRM lease support at a pinned tag (read from source).
- [`docs/am62p-r5f-reload-source.md`](docs/am62p-r5f-reload-source.md): why a second image on the AM62P MCU R5F needs a reboot (source study).
- [`docs/board-regression-imx95-2026-12-03.md`](docs/board-regression-imx95-2026-12-03.md): Verdin iMX95 Linux DRM path regression run, observed 2026-12-03.
- [`docs/imx8mp-x2-measure-runbook.md`](docs/imx8mp-x2-measure-runbook.md): Armadillo-X2 pitch, format and alpha session runbook (procedure, no result claimed).
- [`docs/imx95-board-records.md`](docs/imx95-board-records.md): i.MX95 staging records moved from `docs/observed`.
- [`docs/observed/`](docs/observed/): dated board observation records (X2 scenarios run of 2026-12-08).
- [`docs/liftoff-board-comparison-2026-12-03.md`](docs/liftoff-board-comparison-2026-12-03.md): libliftoff cross-check, two boards against the host rerun.
- [`docs/liftoff-board-imx95-2026-12-03.md`](docs/liftoff-board-imx95-2026-12-03.md): libliftoff cross-check on the Verdin iMX95 (evidence in `docs/liftoff-board-imx95-2026-12-03/`).
- [`docs/liftoff-board-rpi5-rerun-2026-12-03.md`](docs/liftoff-board-rpi5-rerun-2026-12-03.md): libliftoff cross-check rerun on the Raspberry Pi 5 (evidence in `docs/liftoff-board-rpi5-rerun-2026-12-03/`).
- [`docs/linux-board-scenarios-rpi4-2026-12-03.md`](docs/linux-board-scenarios-rpi4-2026-12-03.md): board scenarios A1-A6 on a Raspberry Pi 4 (evidence in `docs/linux-board-scenarios-rpi4-2026-12-03/`).
- [`docs/rk3588-vop2-session-commit-2026-11-30.md`](docs/rk3588-vop2-session-commit-2026-11-30.md): RK3588 VOP2 overlay commit session on the NanoPC-T6.
- [`docs/rk3588-vop2-session-downscale-2026-12-07.md`](docs/rk3588-vop2-session-downscale-2026-12-07.md): RK3588 VOP2 downscale ladder, NanoPC-T6.
- [`docs/rk3588-vop2-session-summary-2026-12-08.md`](docs/rk3588-vop2-session-summary-2026-12-08.md): RK3588 VOP2 board questions, session summary (repeats merged docs only).
- [`docs/sl1680-sow54-readiness-r2.md`](docs/sl1680-sow54-readiness-r2.md): SL1680 readiness against SoW §5.4, revision 2 (host only).
- [`docs/vc4-hvs-session-cm4-downscale-2026-11-30.md`](docs/vc4-hvs-session-cm4-downscale-2026-11-30.md): reTerminal (CM4, HVS5) downscale ladder, session B.
## Status

Taken from the documents above; nothing is claimed beyond them. Tags: observed
means measured on a board on the stated date, source means read from source,
inferred means concluded from either.

- **M1 (i.MX95 Linux DRM / AGL):** the report `docs/m1-imx95-report.md` (written 2026-11-28; hardware runs observed 2026-11-27 and 2026-11-28 on a Toradex Verdin iMX95 on a Mallow carrier) gives the overall verdict *passed*: real multi-plane composition through `composition-drm` on the board, a kernel lease and AGL drm-lease-manager `68c48758c46d` run from `/tmp`. Conditions 4 and 7 are passed with stated gaps, and the report notes that whether this board counts as "equivalent" to the SoW's EVK is the requester's call. Weston was stopped during every run; no Weston lease was demonstrated (`docs/wp5-gap-analysis.md`). The test plan is `docs/m1-imx95-test-plan.md`; the report lists what was not measured.
- **M2 (i.MX95 Zephyr):** in progress and blocked, as `docs/imx95-m2-blocker-report.md` and `docs/imx95-zephyr-feasibility.md` record. Both are drafts from source reading; the Toradex System Manager config was read from source, and its verdict (`docs/imx95-verdin-sm-config.md` §9.5) is that on the shipped SM Linux cannot start the M7 by remoteproc and the M7 cannot own the display. The M7 run was skipped on 2026-11-28, not failed. The repository holds source studies, designs, dated read-only Linux-side snapshots (observed 2026-11-27, `docs/imx95-zephyr/`) and host-built Zephyr apps (`tests/board/`, `zephyr-drivers/imx95_ldb/`) that have not run on hardware. No scanout, VSYNC or latch result from Zephyr exists, and nothing is measured on hardware (`docs/m2-status.md`, `docs/open-issues.md`).
- **M3 (AM62P regression):** not met. The C two-plane backend, taken from the AM62P demo firmware, passes host tests against a fake driver; that its latch counter follows real hardware and the timing of latches are not tested (`docs/twoplane-backend.md`). No AM62P run is recorded here.
- **WP1 (`no_std` core):** the core builds for `thumbv7em-none-eabihf` and has host tests in CI; host costs are in `docs/host-metrics.md`. These are host results only.
- **WP2 / WP3 / WP4:** see M1, M2 and M3 above. Other SoCs have dated observations of their display topology (STM32MP257F-DK, RK3588, BCM2712, BCM2711 on 2026-11-28; the STM32MP257F-DK two-plane run on 2026-11-27, re-run 2026-11-28, in `docs/platform-capabilities.md`). These are not milestone results. The AM62P vs i.MX95 matrix is built from recorded docs only (`docs/am62p-imx95-matrix.md`).
- **WP5:** gap analysis, design notes, licence record, contribution and security documents exist; they are desk research and documentation. Demo and benchmark evidence are not produced (`docs/sow-traceability.md`).
