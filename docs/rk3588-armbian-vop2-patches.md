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

## Result: file names read, patch bodies not read (2026-11-30)

The board's kernel is `6.18.55-current-rockchip64 #1 SMP PREEMPT` (Armbian,
aarch64), observed 2026-11-28 (`docs/observed/rk3588-topology.md`).

What was read on 2026-11-30 (host UTC): a shallow, blobless, sparse clone of
`armbian/build` (read from the clone's `.git/shallow`, `main` at
`95e9c374c47b6ddfc1485ef6f71c3f29a0a756dd`), and the GitHub contents listing
of `patch/kernel/archive/rockchip64-6.18` (`ref=main`, 2026-11-30). The listing
gives file names only. The host again refused `git sparse-checkout set` (in
the clone and in the earlier `armbian-build-2`) and the download of any patch
body, so **no patch was grepped for `vop2|rockchip_drm|display-subsystem|vop@`**.
The verdicts below are by file name only and are all **inferred**.

## Candidate rows (from file names; verdicts inferred)

Of the 58 listed names that mention rockchip, rk3xxx or dts, none has `vop2`
in its name. These are the ones near the display path:

| Patch (in `rockchip64-6.18`) | Verdict (inferred from the name) |
|---|---|
| `general-drm-rockchip-Set-dma-mask-to-64-bit.patch` | The only name that says `drm-rockchip`. Likely a DMA mask change in the rockchip DRM driver: no change to plane count, formats, zpos, scaling, rotation, AFBC or flip. Body not read, so this stays open. |
| `rk3308-vop-output.patch`, `board-sakurapi-rk3308b-fix-vop-panel.patch` | RK3308 uses the VOP1 driver, not VOP2: not RK3588 (inferred). |
| `rk3588-1301-drm-dw-hdmi-qp-HDMI-2.0-scrambling.patch`, `general-dw-hdmi-qp-error2info-logging-k618.patch`, `general-hdmi-clock-fixes.patch`, `rk356x-*HDMI*` PLL patches | HDMI TX bridge or clock tables, downstream of the VOP port: no plane or commit effect (inferred). |
| `rk3588-1100`, `-1210` (`HDMI1`/second HDMI DTS) | Enable outputs in board DTS for other boards; the NanoPC-T6 DTS is not named (inferred). |
| `rk3588-1051-board-nanopc-t6-fan-support.patch`, `rk3588-1052-board-nanopc-t6-fix-usb3-a.patch` | NanoPC-T6 DTS, fan and USB: not display (inferred). |
| `rk3588-0025-add-missing-op-nodes.patch` | Operating-point nodes, not display (inferred). |
| `iommu-rockchip-drop-global-rk-ops-per-device-ops.patch` | IOMMU ops; VOP2 uses the IOMMU, but this does not name a plane or commit behaviour (inferred). |

No listed name suggests a change to VOP2 planes, formats, zpos, scaling,
rotation, AFBC or flip. That is **inferred from names**, not read from patch
bodies.

## RK Q2 remainder: still open

Still open: whether any patch body touches `rockchip_drm_vop2.c`,
`rockchip_vop2_reg.c` or the `display-subsystem` / `vop@` nodes. The name
triage suggests none changes the compared rows; only the DMA-mask patch is a
`drm-rockchip` candidate, and it was not read (inferred).

## To close it

1. In a clone where `git sparse-checkout set patch/kernel/archive/rockchip64-6.18`
   is permitted, record `git log -1`.
2. `grep -l -E 'vop2|rockchip_drm|display-subsystem|vop@'` over the directory;
   one row per match.
3. Judge each match and tag it **read from source** with the commit.
