# Fence notes: index

These notes support [`../sync-fences.md`](../sync-fences.md). Nothing in them is a hardware measurement, and none of them claims M1 to M3.

Evidence kinds, taken from each file's own tags: **read from source**, **host**, **vkms**, **recorded probe**, **design/proposal**.

## Sources read (kernel drivers and DRM core)

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [vkms-source.md](vkms-source.md) | What the vkms kernel source says about `IN_FENCE_FD` and which `sync_file` sources a vkms test can use. | read from source |
| [vc4-source.md](vc4-source.md) | How vc4 (BCM2711, BCM2712) treats `IN_FENCE_FD`, implicit sync, the flip event and `OUT_FENCE_PTR`. | read from source |
| [imx95-dpu-source.md](imx95-dpu-source.md) | The i.MX95 DPU fence and implicit-sync path, plus two quoted probe lines. | read from source, recorded probe |
| [property-presence.md](property-presence.md) | Which recorded probes list `IN_FENCE_FD` and `OUT_FENCE_PTR`, per kernel and board row. | recorded probe |
| [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md) | The i.MX8MP LCDIF fence path, read from source; companion to `docs/imx8mp-lcdif-source.md`. | read from source, inferred |
| [rk3588-vop2-source.md](rk3588-vop2-source.md) | How the Rockchip VOP2 driver treats plane in-fences, implicit sync, the vblank event and `OUT_FENCE_PTR`. | read from source |
| [stm32mp257-ltdc-source.md](stm32mp257-ltdc-source.md) | How the upstream STM32 LTDC driver treats `IN_FENCE_FD`, `OUT_FENCE_PTR` and implicit dma-buf sync. | read from source |
| [v3d-source.md](v3d-source.md) | How the v3d driver (BCM2711, BCM2712 GPU) produces the job-completion fences a display commit could wait on as `IN_FENCE_FD`. | read from source |

## Design and policy

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [ffi-abi-design.md](ffi-abi-design.md) | C ABI design note for readiness tokens (sync-fences §3.4); every code block is a proposal. | read from source, design/proposal, inferred |
| [syncobj-vs-syncfile.md](syncobj-vs-syncfile.md) | DRM syncobj and `linux-drm-syncobj-v1` versus `sync_file`, as input to the token-or-per-layer-fence question in §7. | read from source, inferred |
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
| [core-size-baseline.md](core-size-baseline.md) | `composition-core` code size on thumbv7em before the readiness token landed; host cross-build sizes. | host |

## Board check (future, plan #453)

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [imx95-board-check-design.md](imx95-board-check-design.md) | Design of the in-fence check on the Verdin iMX95 for plan #453 to run later; no board was touched. | design/proposal |

## Planned

Other items are writing these notes. They are plain text, not links, until the files exist.

event-model.md, timeout-policy.md, measurement-plan.md, implicit-sync.md, producer-fences.md, compositor-practice.md, mcu-gpu-completion.md, trace-design.md, open-questions.md, hwc-fence-model.md, panthor-source.md, kernel-versions.md, am62p-tidss-source.md, zephyr-readiness.md, vkms-fence-sources.md
