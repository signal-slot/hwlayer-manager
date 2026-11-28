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

## Design and policy

No file of this group exists yet; see Planned.

## Tests and checks

No file of this group exists yet; see Planned.

## Board check (future, plan #453)

| Note | Summary | Evidence kind |
| --- | --- | --- |
| [imx95-board-check-design.md](imx95-board-check-design.md) | Design of the in-fence check on the Verdin iMX95 for plan #453 to run later; no board was touched. | design/proposal |

## Planned

Other items are writing these notes. They are plain text, not links, until the files exist.

event-model.md, timeout-policy.md, test-matrix.md, measurement-plan.md, implicit-sync.md, producer-fences.md, compositor-practice.md, igt-kms-fence-tests.md, syncobj-vs-syncfile.md, mcu-gpu-completion.md, ffi-abi-design.md, trace-design.md, status.md, open-questions.md, writeback-out-fence.md, sow-mapping.md, error-catalogue.md, hwc-fence-model.md, panthor-source.md, kernel-versions.md, am62p-tidss-source.md, imx8mp-lcdif-source.md, rk3588-vop2-source.md, stm32mp257-ltdc-source.md, zephyr-readiness.md, twoplane-readiness.md, vkms-fence-sources.md, core-size-baseline.md
