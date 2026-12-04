# Armbian rockchip64 6.18 patches on the VOP2 path (RK Q2 remainder)

Written 2026-11-29 (host UTC) on the host. No board was logged in to. This
page is the attempt to answer the part of `docs/rk3588-backend-design.md` §7
Q2 (kernel) that [rk3588-kernel-compare.md](rk3588-kernel-compare.md) and
[vc4-rk-kernel-compare.md](vc4-rk-kernel-compare.md) leave open: which
Armbian rockchip64 6.18 patches touch `drivers/gpu/drm/rockchip` (VOP2) or
the RK3588 display device-tree nodes.

Tags: **read from source** is a statement of a file at a named ref;
**inferred** is a conclusion drawn by this page; **observed** is a dated
board fact copied from an existing doc.

## Result: grepped; no patch changes the VOP2 plane or commit path (2026-11-30)

The board's kernel is `6.18.55-current-rockchip64 #1 SMP PREEMPT` (Armbian,
aarch64), observed 2026-11-28 (`docs/platform-capabilities.md` (RK3588 section)).

Read on 2026-11-30 (host UTC): `armbian/build` `main` at
`95e9c374c47b6ddfc1485ef6f71c3f29a0a756dd` (committed 2026-11-29), shallow
sparse clone, `patch/kernel/archive/rockchip64-6.18` (221 entries, including
`dt/` and `overlay/`). `grep -l -E 'vop2|rockchip_drm|display-subsystem|vop@'`
over the directory matched 37 files (read from source, that commit). This
is the `main` tree, not necessarily the tree the board's 6.18.55 was built
from (inferred: the tip may be newer than the board's build).

## Rows

| Match | What it changes (read from source at the commit) | Plane count / formats / zpos / scaling / rotation / AFBC / commit-flip |
|---|---|---|
| `general-drm-rockchip-Set-dma-mask-to-64-bit.patch` | `rockchip_drm_drv.c` only: `rockchip_drm_platform_probe` ends with `dma_coerce_mask_and_coherent(dev, DMA_BIT_MASK(64))` instead of `return 0` | None. It touches the DRM platform device's DMA mask, not `rockchip_drm_vop2.c`. Effect: no swiotlb bounce warnings with RAM above 4 GB (read from source, patch text). A probe failure from that call would now fail the probe (inferred). |
| `rk3308-vop-output.patch` | Adds the RK3308 `display-subsystem` and `rk3308-vop` nodes and `rockchip_vop_reg.c/.h` | None for RK3588: it is the VOP1 driver (`rockchip_vop_reg.c`), not VOP2 (read from source). |
| `media-0001-Add-rkvdec-Support-v5.patch` | Match is a context line `vop: vop@27d00000` in an RK3568-style DTSI hunk | Not a display change; matches only as DTS context (read from source). |
| `media-0007-add-verisilicon-AV1-iommu-driver.patch` | Match is a context line `vop: vop@fdd90000` after the AV1 node | Not a display change; context only (read from source). |
| `rk3588-1040-board-khadas-edge2-add-nodes.patch` | Includes `dt-bindings/soc/rockchip,vop2.h` in a new board DTS | Board DTS enabling its own outputs; not the NanoPC-T6, no driver change (read from source). |
| `overlay/rockchip-rk3588-nanopi-m6-display-dsi1-yx35.dtso` | Includes `rockchip,vop2.h`; a DSI panel overlay for another board | No driver change (read from source). |
| `dt/*.dts`, `dt/*.dtsi` (30 files: rk3399/rk3566/rk3568/rk3576/rk3588 boards) | Whole-file board device trees that enable `&vop`/`&vopb`/`&vopl`, `&vp*` or `display-subsystem` for each board | Board enablement only. None is a NanoPC-T6 file: `dt/rk3588-nanopc-t6-lts-plus.dts` has no `vop` match (read from source). No driver, plane, format or flip change. |

No patch in the directory changes `rockchip_drm_vop2.c`,
`rockchip_vop2_reg.c` or `rockchip_drm_vop2.h`: the only matching patches with
a `drivers/gpu/drm/rockchip` hunk are the RK3308 VOP1 one and
`rockchip_drm_drv.c` (read from source, the two patch texts).

## RK Q2 remainder: answered for the patch directory

Armbian `rockchip64-6.18` at the commit above adds no change to the VOP2
driver. So the compared mainline `v6.18`/`v6.18.55` plane-limit rows stand
for the Armbian kernel (inferred: from the directory read, plus that the
board runs a `-current-rockchip64` build of it). Not covered: patches that
Armbian applies from other directories (for example a family-wide `general`
or `rk35xx`-named set), and the exact commit the board was built from.
