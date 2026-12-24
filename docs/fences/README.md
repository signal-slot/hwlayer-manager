# Fence notes: index

These notes support [`../sync-fences.md`](../sync-fences.md). Nothing in them is a hardware measurement, and none of them claims M1 to M3.

Evidence kinds, taken from each file's own tags: **read from source**, **host**, **vkms**, **recorded probe**, **design/proposal**.

## Sources read (kernel drivers and DRM core)

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [vkms-source.md](vkms-source.md) | What the vkms kernel source says about `IN_FENCE_FD` and which `sync_file` sources a vkms test can use. | read from source |
| [vkms-errored-fence-source.md](vkms-errored-fence-source.md) | An errored `IN_FENCE_FD` through a blocking and a nonblocking vkms commit at v6.6 and v7.3.6: `dma_fence_wait` returns 0, the ioctl returns 0 and the frame is shown; the nonblocking worker does wait; closing a `sw_sync` timeline ends pending fences with `-ENOENT`. Nothing run. | read from source, inferred |
| [vc4-source.md](vc4-source.md) | How vc4 (BCM2711, BCM2712) treats `IN_FENCE_FD`, implicit sync, the flip event and `OUT_FENCE_PTR`. | read from source |
| [imx95-dpu-source.md](imx95-dpu-source.md) | The i.MX95 DPU fence and implicit-sync path, plus two quoted probe lines. | read from source, recorded probe |
| [property-presence.md](property-presence.md) | Which recorded probes list `IN_FENCE_FD` and `OUT_FENCE_PTR`, per kernel and board row. | recorded probe |
| [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md) | The i.MX8MP LCDIF fence path, read from source; companion to `docs/imx8mp-lcdif-source.md`. | read from source, inferred |
| [rk3588-vop2-source.md](rk3588-vop2-source.md) | How the Rockchip VOP2 driver treats plane in-fences, implicit sync, the vblank event and `OUT_FENCE_PTR`. | read from source |
| [stm32mp257-ltdc-source.md](stm32mp257-ltdc-source.md) | How the upstream STM32 LTDC driver treats `IN_FENCE_FD`, `OUT_FENCE_PTR` and implicit dma-buf sync. | read from source |
| [release-fence-board-sources.md](release-fence-board-sources.md) | When vc4 (BCM2711) and STM32 LTDC signal the `OUT_FENCE_PTR` release fence, whether a no-plane-change commit signals, and why no buffer gets two fences. | read from source |
| [v3d-source.md](v3d-source.md) | How the v3d driver (BCM2711, BCM2712 GPU) produces the job-completion fences a display commit could wait on as `IN_FENCE_FD`. | read from source |
| [am62p-tidss-source.md](am62p-tidss-source.md) | How the TI `tidss` driver (AM62P display controller) treats `IN_FENCE_FD`, implicit dma-buf fences, the flip event and `OUT_FENCE_PTR`. | read from source |
| [powervr-source.md](powervr-source.md) | How the mainline `imagination` driver (PowerVR, AM62P GPU family) produces job-completion fences. | read from source |
| [etnaviv-source.md](etnaviv-source.md) | What the etnaviv driver (Vivante GPU, i.MX8MP) offers as fences a display commit could wait on; partial. | read from source |
| [drm-core-source.md](drm-core-source.md) | DRM core handling of `IN_FENCE_FD` and `OUT_FENCE_PTR` at two kernel pins, including errored fences. | read from source |
| [drm-core-atomic-helper.md](drm-core-atomic-helper.md) | Fence waits and out-fence signalling in `drm_atomic_helper.c` (one file, Linux v6.18). | read from source, inferred |
| [drm-gem-atomic-helper.md](drm-gem-atomic-helper.md) | Implicit versus explicit plane fences in `drm_gem_atomic_helper.c` (one file, Linux 6.12.119). | read from source |
| [implicit-sync.md](implicit-sync.md) | What the kernel does with a framebuffer's `dma_resv` with and without `IN_FENCE_FD`. | read from source |
| [fence-deadline-source.md](fence-deadline-source.md) | `dma_fence` deadline hints (Linux v6.6) and the readiness token's timeout policy; partial. | read from source |
| [tracepoints-source.md](tracepoints-source.md) | `dma_fence` and DRM vblank tracepoints a later measurement could use. | read from source |
| [libdrm-modetest-source.md](libdrm-modetest-source.md) | How libdrm 2.4.123 `modetest` sets `IN_FENCE_FD` / `OUT_FENCE_PTR`, compared with `fence.rs`. | read from source |
| [compositor-practice.md](compositor-practice.md) | `IN_FENCE_FD` / `OUT_FENCE_PTR` in Weston, wlroots and libliftoff, read around their fence code. | read from source |
| [rust-crates.md](rust-crates.md) | `sync_file` and fence support in the Rust crates `composition-drm` uses. | read from source |
| [producer-fences.md](producer-fences.md) | How producers export acquire fences (EGL and Vulkan sync-fd); desk note. | read from source |
| [vkms-fence-sources.md](vkms-fence-sources.md) | Producing test fences inside the vkms VM; docs only, nothing run here. The vkms harness `--fences` run of 2026-12-12 had F1 PASS with `sw_sync` opened inside the VM (VM evidence only, not hardware, never M1/M2/M3). | read from source |
| [vkms-vm-test-2026-12-23-errored.md](vkms-vm-test-2026-12-23-errored.md) | VM run of a blocking commit with an errored in-fence on vkms (6.8.0-149): committed and presented; a nonblocking flip committed and its event arrived. VM evidence only, not hardware, never M1/M2/M3. | vkms |
| [errored-fence.md](errored-fence.md) | Cross-reference of errored acquire fences across the driver notes. | read from source, inferred |
| [in-fence-board-sources.md](in-fence-board-sources.md) | Whether the NanoPC-T6 (Armbian 6.18) and Raspberry Pi 4 (6.12) kernels enable `sw_sync`, debugfs permissions, per-board F1 predictions, and whether `sw_sync` can signal an error. | read from source, inferred |
| [panthor-producer-nanopc-t6-2026-12-15.md](panthor-producer-nanopc-t6-2026-12-15.md) | Whether the Mali G610 under `panthor` can give a real producer fence as a `sync_file` on the NanoPC-T6 boards (no `sw_sync`, no `vgem`): source reading, read-only survey of both boards, design sketch for a GPU-backed fence source in drm-harness; verdict feasible with conditions, no GPU job submitted, no code. | observed 2026-12-15, read from source, inferred, design/proposal |
| [panthor-teardown-source.md](panthor-teardown-source.md) | What closing the DRM fd, `GROUP_DESTROY`, `VM_DESTROY` and the 5000 ms job timeout do to a panthor wait job and its `sync_file`, and what a CPU write to the waited address does in the kernel; cleanup order and board-check recommendations for `--fence-source panthor`. | read from source, inferred |
| [panthor-timeout-hold-source.md](panthor-timeout-hold-source.md) | Why `panthor-probe` timeout-hold FAILed (signalled with status 1 after 0.1 ms) in 2 of 5 runs right after destroy-status on nanopc-t6-2. The bound, the timer start and CSG slot use are ruled out. Most likely cause: the probe takes its wait point from a CPU read of a sync word the GPU caches on a non-coherent device. Probe changes proposed, none made. | observed 2026-12-15, read from source, inferred |
| [panthor-uncached-source.md](panthor-uncached-source.md) | What `DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED` changes on RK3588 Mali-G610 (Linux v6.18.65): the GPU is not IO-coherent upstream, the flag drops `IOMMU_CACHE` so the PTE maps to Mali non-cacheable, the CPU mmap stays write-combined, and what H1 (stale CPU read) and H2 (stale GPU copy) predict for cached and uncached probe runs. Portability evidence only. | read from source, inferred, not measured |
| [panthor-probe-rerun-nanopc-t6-2-2026-12-15.md](panthor-probe-rerun-nanopc-t6-2-2026-12-15.md) | `drm-harness panthor-probe --checks all` 5 times cached and 5 times with `--uncached-sync` on nanopc-t6-2: timeout-hold PASSed 10/10 right after destroy-status (holds 5141.632 to 5191.000 ms, -110), supporting H1 (stale CPU read) over H2; a CPU write alone ended the wait in 5/5 uncached vs 1/5 cached runs. Portability evidence only, no M1/M2/M3 claim. | observed 2026-12-15, inferred |
| [fence-source-rpi-2026-12-14.md](fence-source-rpi-2026-12-14.md) | Fence sources on the stock RPi5 and RPi4 kernels: `CONFIG_SW_SYNC`, `CONFIG_DRM_VGEM`, vgem module and v3d per board (observed 2026-12-14), with a verdict per candidate; no source without a config change. | observed, read from source, inferred |
| [v3d-producer-design.md](v3d-producer-design.md) | Design of `drm-harness --fence-source v3d`: a v3d `SUBMIT_CL` job held by a branch chain and released by a CPU store, re-read at the Raspberry Pi 5 and Raspberry Pi 4 kernels (plan #469). | read from source, design/proposal |
| [vc4-infence-board-kernels.md](vc4-infence-board-kernels.md) | How vc4 waits on `IN_FENCE_FD` and implicit fences, re-read at the Raspberry Pi 4 and Raspberry Pi 5 kernels. | read from source |
| [panthor-cpu-release-separation-nanopc-t6-2026-12-19.md](panthor-cpu-release-separation-nanopc-t6-2026-12-19.md) | NanoPC-T6, 60 `panthor-probe` runs that separate the `cpu-release` hypotheses: H2 confirmed (a CPU write after the queue blocked never ends the wait, 25 of 25), H1a supported (stale GPU L2 copy decides the first check), H1b and H4 refuted, H3 a side effect. 40 `no` and 20 `yes` in 60 runs. NanoPC-T6-2 rerun on [its own page](panthor-cpu-release-separation-nanopc-t6-2-2026-12-20.md), same result. | observed 2026-12-19, inferred |
| [v3d-producer-run-rpi5-2026-12-20.md](v3d-producer-run-rpi5-2026-12-20.md) | Raspberry Pi 5 v3d run with the fixed F2 judge (`2048e55a`) and KVM frames: `V3D_RUN_VERDICT PASS`, F2 PASS (`violations=0`, flip 9.05 to 10.15 ms after the signal); the 2026-12-19 pages stay unchanged. Portability evidence only. | observed 2026-12-20, read from source, inferred |
| [v3d-producer-run-reterminal-2026-12-20.md](v3d-producer-run-reterminal-2026-12-20.md) | First v3d producer run on the reTerminal: `V3D_RUN_VERDICT PASS`, F2 PASS (5.0 to 13.9 ms); the extra GPU reset pair of the Pi 4 shows up here too and is F3a of the hold-limit run (inferred). Screen not observed (KVM away). Portability evidence only. | observed 2026-12-20, inferred |
| [panthor-cpu-release-separation-nanopc-t6-2-2026-12-20.md](panthor-cpu-release-separation-nanopc-t6-2-2026-12-20.md) | NanoPC-T6-2 (6.18.65, ssh only) `cpu-release` separation: same 40 `no` / 20 `yes` in 60 runs as the NanoPC-T6 on 6.18.55; H2 confirmed, H1a supported, H1b and H4 refuted. Board and kernel effects not separated. Portability evidence only. | observed 2026-12-20, inferred |
| [rk3588-vop2-infence-v6.18.md](rk3588-vop2-infence-v6.18.md) | How the Rockchip VOP2 waits for `IN_FENCE_FD` and implicit `dma_resv` fences, re-read at v6.18. | read from source |
| [panthor-producer-run-nanopc-t6-2026-12-19.md](panthor-producer-run-nanopc-t6-2026-12-19.md) | First NanoPC-T6 (RK3588 VOP2, HDMI sink, KVM frames) with `--fence-source panthor`: `PANTHOR_RUN_VERDICT PASS`; F1, F2, F3a, F3b, F4, implicit-hold and implicit-override PASS. First run where a display controller honoured a real GPU producer fence. Portability evidence only. | observed 2026-12-19 |
| [panthor-cpu-release-investigation-2026-12-19.md](panthor-cpu-release-investigation-2026-12-19.md) | Why panthor `cpu-release` gives `signalled=no`: 19 of 22 cached full-probe runs after a GPU write; H1 (non-coherent GPU L2 hides the CPU write) most likely at that point; separated on [the later page](panthor-cpu-release-separation-nanopc-t6-2026-12-19.md): H2 confirmed, H1a supported. A CPU write is not a usable release path; the harness releases only through GPU jobs. | observed 2026-12-19, read from source, inferred |
| [gpu-driver-ok3572-c-2026-12-19.md](gpu-driver-ok3572-c-2026-12-19.md) | Read-only survey of the OK3572-C GPU driver (Arm vendor kbase, not panfrost) and whether it can export a job fence: only via the KCPU `FENCE_SIGNAL` queue, not for a GPU job. Nothing implemented. | observed 2026-12-19, read from source |

## Design and policy

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [ffi-abi-design.md](ffi-abi-design.md) | C ABI design note for readiness tokens (sync-fences §3.4); every code block is a proposal. | read from source, design/proposal, inferred |
| [syncobj-vs-syncfile.md](syncobj-vs-syncfile.md) | DRM syncobj and `linux-drm-syncobj-v1` versus `sync_file`, as input to the token-or-per-layer-fence question in §7. | read from source, inferred |
| [device-lost.md](device-lost.md) | Readiness tokens across `DeviceLost`: what the engine does today against the design. | host, read from source, inferred, design/proposal |
| [whole-frame-gating.md](whole-frame-gating.md) | Per-buffer readiness gating versus whole-frame submit, and the safety layer; records options, decides nothing. | read from source, inferred |
| [out-fence-request.md](out-fence-request.md) | How `composition-drm` could request `OUT_FENCE_PTR` without unsafe code; no code change. | read from source, inferred, design/proposal |
| [drop-reason-proposal.md](drop-reason-proposal.md) | Proposal to make readiness drops and timeouts distinguishable in events and traces; nothing implemented. | read from source, inferred, design/proposal |
| [timeout-policy.md](timeout-policy.md) | Readiness timeout and fence error policy. | read from source, host, inferred, design/proposal |
| [event-model.md](event-model.md) | Maps SoW §7 submitted, latched and released onto the engine events. | read from source, inferred |
| [trace-design.md](trace-design.md) | Readiness and fence waits in `composition-trace`. | read from source, inferred, design/proposal |
| [hwc-fence-model.md](hwc-fence-model.md) | Android HWC fence model compared with this engine. | read from source, inferred, design/proposal |
| [kernel-versions.md](kernel-versions.md) | First mainline release of each fence piece, set against the kernels in the recorded probes. | read from source |
| [open-questions.md](open-questions.md) | Current answers to the four open questions of sync-fences §7, from merged work. | host, read from source, inferred |
| [twoplane-open-points.md](twoplane-open-points.md) | The open points of the two-plane note, settled from local sources. | read from source, inferred |
| [zephyr-readiness.md](zephyr-readiness.md) | How the readiness token maps onto Zephyr's display driver API. | read from source, inferred |
| [twoplane-readiness.md](twoplane-readiness.md) | How the readiness token applies to the two-plane MCU backend, from a reading of the listed files. | read from source, inferred |
| [writeback-out-fence.md](writeback-out-fence.md) | Design for a later vkms test that pairs an in-fenced commit with a writeback capture as evidence of a complete scanout. | read from source, design/proposal |

## Tests and checks

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [status.md](status.md) | State of sync-fences sections 3 to 7 on the integration tip, by section. | host |
| [test-matrix.md](test-matrix.md) | Maps each subsection of sync-fences §3 to §7 to the test meant to cover it and to the later board check; a planning matrix, not a result report. | host, vkms |
| [sow-mapping.md](sow-mapping.md) | Maps each SoW clause about readiness or fences to the sync-fences section and the code or test that addresses it. | host |
| [error-catalogue.md](error-catalogue.md) | Every fence-related failure the merged code can produce and how it surfaces to the caller; host reading only. | host |
| [igt-kms-fence-tests.md](igt-kms-fence-tests.md) | IGT KMS fence tests to mirror in the vkms test; research note, no IGT test was run. | read from source |
| [out-fence.md](out-fence.md) | What the merged `OUT_FENCE_PTR` code does: when it is requested, the refusal where it is absent, descriptor ownership, and how it relates to latched and released. | host |
| [core-size-baseline.md](core-size-baseline.md) | `composition-core` code size on thumbv7em before the readiness token landed; host cross-build sizes. | host |
| [ffi-size-baseline.md](ffi-size-baseline.md) | `composition-ffi-staticlib` size on thumbv7em before readiness reached the C ABI; host build. | host |
| [core-footprint.md](core-footprint.md) | Memory footprint of the readiness state in `composition-core`, by `size_of` on the host. | host |
| [host-overhead.md](host-overhead.md) | Per-frame cost of the readiness check on the fake backend, release build on the host. | host |
| [drm-host-overhead.md](drm-host-overhead.md) | CPU cost of assembling fence properties in `composition-drm`; no DRM device opened. | host |
| [caller-guide.md](caller-guide.md) | Adopting readiness tokens as an engine caller: `finish_write` to `finish_write_pending`. | host, read from source |
| [review-checklist.md](review-checklist.md) | Reviewer checklist for PRs that touch fences. | read from source |

## Board check (future, plan #453)

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [in-fence-nanopc-t6-2-2026-12-12.md](in-fence-nanopc-t6-2-2026-12-12.md) | First in-fence board run on the NanoPC-T6-2 (RK3588, VOP2): no `sw_sync`, F1/F2/F3a/F4 BLOCKED `no fence source`, F3b FAIL (`no connected output`); portability evidence only. | observed 2026-12-12 |
| [in-fence-ok3572-c-2026-12-12.md](in-fence-ok3572-c-2026-12-12.md) | First in-fence board run that took a fence: OK3572-C (RK3572, VOP2, vendor 6.12.58) with `sw_sync`; F1, F2 (median 16.2 ms, 0 order violations), F3b and F4 PASS, F3a BLOCKED (`sw_sync` cannot signal an error); software timeline, not a producer; portability evidence only. | observed 2026-12-12 |
| [in-fence-rpi5-2026-12-14.md](in-fence-rpi5-2026-12-14.md) | In-fence and implicit-hold run on the Raspberry Pi 5 (BCM2712, vc4) with `--fence-source vgem`, KVM watched: no vgem module shipped, F1/F2/F3a/F4 and implicit hold BLOCKED `no fence source`, F3b PASS (`EINVAL` x3); screen showed only the tty1 console; portability evidence only. | observed 2026-12-14 |
| [in-fence-rpi4-2026-12-14.md](in-fence-rpi4-2026-12-14.md) | In-fence and implicit-hold run on the Raspberry Pi 4 (BCM2711, vc4) with `--fence-source vgem`, no screen: no vgem module shipped, F1/F2/F3a/F4 and implicit hold BLOCKED `no fence source`, F3b PASS (`EINVAL` x3); portability evidence only. | observed 2026-12-14 |
| [imx95-board-check-design.md](imx95-board-check-design.md) | Design of the in-fence check on the Verdin iMX95 for plan #453 to run later; no board was touched. | design/proposal |
| [release-producer-rpi5-2026-12-13.md](release-producer-rpi5-2026-12-13.md) | External-producer release-fence run on the Raspberry Pi 5 (BCM2712, vc4), with `fence-caps` and `out-fence-timing`: `RELEASE_PRODUCER_VERDICT PASS`, 1198 fences sent and received, all already signalled on receipt; portability evidence only. | observed 2026-12-13 |
| [release-producer-reterminal-2026-12-13.md](release-producer-reterminal-2026-12-13.md) | External-producer release-fence run on the reTerminal CM4 (BCM2711, vc4), with `fence-caps` and `out-fence-timing`: `RELEASE_PRODUCER_VERDICT PASS`, 1198 fences sent and received, all already signalled on receipt; portability evidence only. | observed 2026-12-13 |
| [release-producer-nanopc-t6-2026-12-13.md](release-producer-nanopc-t6-2026-12-13.md) | External-producer release-fence run on the NanoPC-T6 (RK3588, VOP2), with `fence-caps` and `out-fence-timing`: `RELEASE_PRODUCER_VERDICT PASS`, 1198 fences sent and received, all already signalled on receipt; portability evidence only. | observed 2026-12-13 |
| [release-producer-ok3572-c-2026-12-13.md](release-producer-ok3572-c-2026-12-13.md) | External-producer release-fence run on the OK3572-C (RK3572, VOP2), with `fence-caps` and `out-fence-timing`: `RELEASE_PRODUCER_VERDICT PASS`, 1198 fences sent and received, all already signalled on receipt; portability evidence only. | observed 2026-12-13 |
| [release-producer-verdin-am62p-2026-12-13.md](release-producer-verdin-am62p-2026-12-13.md) | External-producer release-fence run on the Verdin AM62P (A53 Linux, `tidss`, Torizon): first fence run on this display driver, with `fence-caps` and `out-fence-timing`: `RELEASE_PRODUCER_VERDICT PASS`, 1198 fences sent and received, all already signalled on receipt; portability evidence only. | observed 2026-12-13 |
| [release-producer-armadillo-x2-2026-12-13.md](release-producer-armadillo-x2-2026-12-13.md) | Attempted external-producer release-fence run on the Armadillo X2 (i.MX8M Plus, imx-drm LCDIF): blocked by no connected sink, no figures. Both connectors read `disconnected`, the harness stopped with `no connected output` and the summary script printed `RELEASE_PRODUCER_VERDICT FAIL` (no `producers` line); `fence-caps` lists `IN_FENCE_FD` on planes 32 and 35 and `OUT_FENCE_PTR` on CRTCs 34 and 37; not a PASS; portability evidence only. | observed 2026-12-13 |
| [release-producer-nanopc-t6-2-2026-12-13.md](release-producer-nanopc-t6-2-2026-12-13.md) | Attempted external-producer release-fence run on the second NanoPC-T6 (NanoPC-T6-2, RK3588, VOP2): blocked, no connected output (both HDMI connectors `disconnected`), no figures. The summary script printed `RELEASE_PRODUCER_VERDICT FAIL`, read as no run; `fence-caps` worked (8/8 planes, 2/2 CRTCs); not a PASS; portability evidence only. | observed 2026-12-13 |
| [in-fence-verdin-am62p-2026-12-13.md](in-fence-verdin-am62p-2026-12-13.md) | In-fence board run on the Verdin AM62P (A53 Linux, `tidss`, Torizon OS 7.6.1, kernel 6.6.138-7.6.1): F1, F2, F3a and F4 BLOCKED `no fence source` (no `sw_sync` in the kernel); F3b bad descriptors PASS (refused `EINVAL`); no fence attached; portability evidence only. | observed 2026-12-13 |
| [implicit-sync-verdin-am62p-2026-12-13.md](implicit-sync-verdin-am62p-2026-12-13.md) | Implicit-sync board run on the Verdin AM62P (`tidss`, Torizon): `implicit-hold` and `implicit-override` both BLOCKED `no fence source` (no `sw_sync`); no commit made; portability evidence only. | observed 2026-12-13 |
| [out-fence-verdin-am62p-2026-12-13.md](out-fence-verdin-am62p-2026-12-13.md) | Out-fence board run on the Verdin AM62P (`tidss`, Torizon): `out-fence-timing` PASS 120 frames (`fence_minus_flip_ns` 0, same wakeup on 119 of 119; kernel fence minus flip min 4, median 503, max 987 ns; 0 release fences missing) and `fence_chain` PASS (8 frames, all latched); portability evidence only. | observed 2026-12-13 |

## Vendor GPU fence sources (plan #481)

`pvr-sw` (Verdin AM62P) and `galcore` (Armadillo-X2, STM32MP257F-DK) give the three boards without `sw_sync` a CPU-signalled fence. Both are software timelines, **not a producer** and not GPU completion; every PASS is a software-timeline result about the display driver's in-fence handling. None counts toward M1, M2 or M3. F3a is BLOCKED on all three.

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [vendor-gpu-fence-sources-design.md](vendor-gpu-fence-sources-design.md) | Host design (plan #478): `--fence-source pvr-sw` and `--fence-source galcore` behind `FenceSource`; all feasible with limits, none a GPU job fence; `galcore` is not crash-safe (orphaned fences after `kill -9`), release by signal id. | read from source, design/proposal |
| [vendor-fence-board-runbook.md](vendor-fence-board-runbook.md) | Board runbook for `pvr-sw` and `galcore` sessions (preflight, orphan release, F1 to F4). | design/proposal |
| [in-fence-verdin-am62p-2026-12-22.md](in-fence-verdin-am62p-2026-12-22.md) | `pvr-sw` preflight on the Verdin AM62P (Torizon): `FENCE-SOURCE pvr-sw reason=opened`, self-test `release_ms` 0.030 to 0.035 (not GPU time); no display commit; `TORIZON UP`. | observed 2026-12-22 |
| [in-fence-verdin-am62p-2026-12-23.md](in-fence-verdin-am62p-2026-12-23.md) | F1 to F4 with `pvr-sw` on the AM62P (tidss, display-guard): F1, F2 (13.9 to 16.6 ms, median 16.4), F3b, F4 PASS, F3a BLOCKED; software-timeline results, not GPU completion; screen not observed; `TORIZON UP`. | observed 2026-12-23 |
| [in-fence-armadillo-x2-2026-12-22.md](in-fence-armadillo-x2-2026-12-22.md) | `galcore` on the Armadillo-X2 (imx-drm): preflight (ABI `nxp-6.4.11`, `release_ms` 0.029 to 0.030), `kill -9` orphan release by id worked; F1, F2, F3b, F4 FAIL in two-layer frame planning (one plane per CRTC), F3a BLOCKED; no result about LCDIF. | observed 2026-12-22 |
| [in-fence-armadillo-x2-2026-12-23.md](in-fence-armadillo-x2-2026-12-23.md) | F1 to F4 with `galcore` on the Armadillo-X2 in one-layer frame mode (`--frame-layers 1`, imx-drm, display-guard): F1, F2 (median 15.6 ms, max 16.2) and F4 PASS, F3a BLOCKED, F3b FAIL (still two layers; bad-fd refusals not measured); software-timeline results, not GPU completion; supersedes the 2026-12-22 two-layer FAIL rows for F1/F2/F4, which stay as history. | observed 2026-12-23 |
| [in-fence-stm32mp257f-dk-2026-12-22.md](in-fence-stm32mp257f-dk-2026-12-22.md) | `galcore` preflight on the STM32MP257F-DK: ABI `st-6.4.21`, `release_ms` 0.040 to 0.041, `kill -9` orphans set by `galcore-release --signal-id` (ids stayed in the driver table after the holder's exit). | observed 2026-12-22 |
| [in-fence-stm32mp257f-dk-2026-12-23.md](in-fence-stm32mp257f-dk-2026-12-23.md) | F1 to F4 with `galcore` on the STM32MP257F-DK (LTDC, display-guard): F1, F2 (median 16.5 ms), F3b, F4 PASS, F3a BLOCKED; software-timeline results; weston restored. | observed 2026-12-23 |
| [readiness-latch-nanopc-t6-2026-12-23.md](readiness-latch-nanopc-t6-2026-12-23.md) | F5 `readiness-latch` with `panthor` on the NanoPC-T6 (RK3588 VOP2, KVM): below-latch, above-latch and above-hold PASS (H 3000, L 1500, R 1000/2000/4500 ms); in both drop cases `UnexpectedLatch{B}` about 15 ms after the signal; portability evidence only, never M1 to M3. | observed 2026-12-23 |
| [readiness-latch-ok3572-c-2026-12-23.md](readiness-latch-ok3572-c-2026-12-23.md) | F5 `readiness-latch` with `kbase-kcpu` on the OK3572-C (RK3572, VOP2) plus an F4 reference run: three cases PASS (H 5000, L 2500, R 1500/4000/7000 ms); in both drop cases `UnexpectedLatch{B}` about 16 ms after the signal; portability evidence only, never M1 to M3. | observed 2026-12-23 |
| [readiness-latch-reterminal-2026-12-23.md](readiness-latch-reterminal-2026-12-23.md) | F5 `readiness-latch` with `v3d` on the reTerminal (CM4, V3D 4.2, vc4 display, log only, screen not observed): three cases PASS (H 5000, L 2500, R 1500/4000/7000 ms); in both drop cases `UnexpectedLatch{B}`; portability evidence only, never M1 to M3. | observed 2026-12-23 |
| [readiness-latch-stm32mp257f-dk-2026-12-24.md](readiness-latch-stm32mp257f-dk-2026-12-24.md) | F5 `readiness-latch` with `galcore` on the STM32MP257F-DK (LTDC, `stm` DRM, display-guard, KVM): below-latch, above-latch and above-hold PASS (H 5000, L 2500, R 1500/4000/7000 ms); in both drop cases `UnexpectedLatch{B}` about 15 ms after the signal and B on screen; portability evidence only, never M1 to M3. | observed 2026-12-24 |
| [readiness-latch-verdin-am62p-2026-12-24.md](readiness-latch-verdin-am62p-2026-12-24.md) | F5 `readiness-latch` with `pvr-sw` on the Verdin AM62P (tidss, Torizon, display-guard): three cases PASS (H 5000, L 2500, R 1500/4000/7000 ms); `LatchTimeout` in above-latch and above-hold only; screen not watched; `TORIZON UP`; portability evidence only, never M1 to M3. | observed 2026-12-24 |
| [readiness-latch-armadillo-x2-2026-12-24.md](readiness-latch-armadillo-x2-2026-12-24.md) | F5 `readiness-latch` with `galcore` on the Armadillo-X2 in one-layer frame mode (`--frame-layers 1`, imx-drm, display-guard, KVM): three cases PASS (H 5000, L 2500, R 1500/4000/7000 ms); in both drop cases `UnexpectedLatch{B}` and B on screen; portability evidence only, never M1 to M3. | observed 2026-12-24 |
| [readiness-latch-nanopc-t6-2-2026-12-24.md](readiness-latch-nanopc-t6-2-2026-12-24.md) | F5 `readiness-latch` with `panthor` on the NanoPC-T6-2 (RK3588 VOP2, log only): all three cases BLOCKED, no connected output (both HDMI connectors disconnected, nothing committed, no fence created); portability evidence only, never M1 to M3. | observed 2026-12-24 |
| [readiness-latch-rpi5-2026-12-24.md](readiness-latch-rpi5-2026-12-24.md) | F5 `readiness-latch` with `v3d` on the Raspberry Pi 5 (BCM2712, V3D 7.1, vc4 display, KVM stills): three cases PASS (H 5000, L 2500, R 1500/4000/7000 ms); in both drop cases `UnexpectedLatch{B}` about 15 ms after the signal; portability evidence only, never M1 to M3. | observed 2026-12-24 |

Open: GPU-signalled fences, F1/F2/F4 on the X2 (needs a one-layer frame or an overlay plane), whether the display recovers after a `kill -9` during a display run, whether the driver or the engine held the AM62P commit. See [open-questions.md](open-questions.md) Q5 to Q9.

## Planned

Other items are writing these notes. They are plain text, not links, until the files exist.

measurement-plan.md, mcu-gpu-completion.md, panthor-source.md
