# drm-dmesg-scan

`scripts/drm-dmesg-scan.py` marks the kernel lines that signal a refused
commit, a flip or commit timeout, or an underrun in a dmesg capture taken
around a RK3588 VOP2 or Raspberry Pi vc4 HVS board session. It judges text
only, on the host. Python 3, standard library only.

## Use

```sh
scripts/drm-dmesg-scan.py DMESG --soc rk3588|rk3572|bcm2711|bcm2712   # or DMESG = -
scripts/drm-dmesg-scan.test.sh                                  # self-test
```

Output: one line `<lineno>: <category>: <kernel line>` per match, then

```text
DMESG-SCAN: <soc> clean
DMESG-SCAN: <soc> <N> findings
```

Exit status: 0 clean, 1 findings, 2 bad usage (unknown or missing `--soc`,
unreadable file, unknown option). `--soc rk3588` (and `rk3572`, same Rockchip VOP2 driver) applies the generic DRM
helper strings and the VOP2 strings; `bcm2711` and `bcm2712` apply the
generic strings and the vc4 strings (the same set for both). A line takes the
first category it matches.

## Patterns and where they come from

All rows are read from source: the string of a `drm_err`, `DRM_DEV_ERROR`,
`DRM_DEBUG_KMS`, `drm_dbg_kms` or `WARN` call. The refs are those the
kernel-compare docs name: `v6.18` (mainline) and `v6.18.55` (the NanoPC-T6's
closest public ref) from `docs/rk3588-kernel-compare.md`, and the vc4 tree
from `docs/vc4-rk-kernel-compare.md` (`rpi-6.18.y` at
`16ae2649dcfadf9d81445b1177a3191efa3cb82e`).

| Category | String (regex in the script) | File, ref, line | SoCs |
| --- | --- | --- | --- |
| flip_done timeout | `[CRTC:%d:%s] flip_done timed out` | `drivers/gpu/drm/drm_atomic_helper.c`, `v6.18`, 1882 | all |
| commit_done timeout | `[CRTC\|CONNECTOR\|PLANE:%d:%s] commit wait timed out`; `[CRTC:%d:%s] cleanup_done timed out` | `drm_atomic_helper.c`, `v6.18`, 2573-2589 and 2338 | all |
| commit_done timeout | `Timed out waiting for commit` | `drivers/gpu/drm/vc4/vc4_kms.c`, `rpi-6.18.y` 16ae2649 tree as cached, 469 | bcm2711, bcm2712 |
| vblank wait timeout | `[CRTC:%d:%s] vblank wait timed out` | `drm_atomic_helper.c`, `v6.18`, 1842 | all |
| VOP2 POST_BUF_EMPTY / underrun | `POST_BUF_EMPTY irq err at vp%d`; `BUS_ERROR irq err` | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`, `v6.18`, 2193 and 2264 (`v6.18.55`: 2252, 2267) | rk3588, rk3572 |
| vc4 underrun or FIFO | `HVS underrun` | `vc4_hvs.c` `vc4_hvs_report_underrun`, 1426, rpi-6.12.y `8f5f2e15840330091c7116b2ef9454108d4bc423` (see Limits) | bcm2711, bcm2712 |
| vc4 underrun or FIFO | any `vc4` line containing the word `underrun` or `fifo` | inferred catch-all, no source line | bcm2711, bcm2712 |
| atomic check refusal | `Invalid size: %dx%d->%dx%d, min size is 4x4`; `Invalid source: ... max input`; `Invalid Source: Yuv format not support odd xpos` | `rockchip_drm_vop2.c`, `v6.18`, 1035, 1044, 1057 | rk3588, rk3572 |
| atomic check refusal | `Unsupported format modifier 0x%llx`; `Only support 32 bpp format with afbc`; `act_w[%d] MODE 16 == 1`; `actual_w[%d] not 4 pixel aligned`; `stride[%d] not 64 pixel aligned` (these are `drm_dbg_kms`, visible only with `drm.debug` including KMS) | `rockchip_drm_vop2.c`, `v6.18.55`, 408-418, 1242-1298 | rk3588, rk3572 |
| atomic check refusal | `Unsupported FB tiling flag 0x`; `SAND height too large`; `Doublescan mode rejected`; `Invalid crtc state` (`DRM_DEBUG_KMS`, debug output only) | `vc4_plane.c` 586, 1506, 1590; `vc4_crtc.c` 710; rpi-6.12.y `8f5f2e15` | bcm2711, bcm2712 |
| other drm error | `Out of lbm_handles`; `Failed to allocate LBM/UPM entry`; `Failed to allocate DLIST entry` | `vc4_plane.c` 1077, 1094, 1182; `vc4_hvs.c` 623; rpi-6.12.y `8f5f2e15` | bcm2711, bcm2712 |
| other drm error | `unsupported format[%08x]`; `display LUT RAM enable timeout`; `failed to enable dclk for video port%d` | `rockchip_drm_vop2.c`, `v6.18.55`, 215, 899, 1643 | rk3588, rk3572 |
| Cluster AFBC quirk | `Cluster1 should not be enabled before Cluster0` (`DRM_WARN` at commit time in `vop2_plane_atomic_update`, RK3572 without `disable_afbc_mask`; TEST_ONLY cannot show it; not in mainline `v6.18.55`, grep of the file finds no `cluster_once_enabled`) | vendor `rockchip_drm_vop2.c`, `rockchip-linux/kernel` `develop-6.12` `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`, 8766-8767 (flag at 1080-1088, 6211, 8770) | rk3572 only |
| AFBC alignment warning | `actual_w[%d] should align as 4 pixel when enable afbc` (`DRM_WARN`, Cluster, rounds down); `stride[%d] must align as 64 pixel when enable xmirror/rotate_90/rotate_270` (`DRM_ERROR`, no return: the commit goes on). Mainline has the debug-only forms already listed above | vendor, same pin, 8420 and 8518 | rk3572 only |
| atomic check refusal | `Unsupported linear rotation(%d) format at` (Cluster, no AFBC, with x-mirror or rotate); `Unsupported x/y mirror or rotation(%d) tiled format at`; `Can't rotate 90 and 270 at the same time`; `afbc and tiled format can't be enabled at same time`; `Can't support yuv format with afbc in two win mode` (all `DRM_ERROR` + `-EINVAL`) | vendor, same pin, 7788, 7797, 7675, 7753, 6930 | rk3572 only |
| cursor refusal | `Cursor must at the top layer` (`DRM_ERROR` in the commit path, vendor `vop2_setup_layer_mixer`; a Cursor window that is not the top layer is skipped) | vendor, same pin, 14053 | rk3572 only |
| other drm error | any line with `*ERROR*` (the `DRM_ERROR` prefix) | inferred from the dmesg format of the DRM error macros | all |

## Limits

- The vendor rows are read in the `rockchip-linux/kernel` pin of
  `docs/rk3572-vop2-session-2026-12-14.md`, a stand-in for the non-public
  Forlinx 6.12.58 tree. Line numbers are of the copy fetched for this
  change; the session page cites 8757-8771 for the quirk, the lines moved by
  a few in that copy (8766-8767 here), the string is the same.
- Not covered, because the source has no string: an AFBC offset refusal (the
  vendor code zeroes the AFBC offset, 7817, and prints nothing), a cursor
  size or scale refusal (a size error is the already listed
  `Invalid source ... max input`; scale refusal comes silently from
  `drm_atomic_helper_check_plane_state` as `-ERANGE`), and rotation with AFBC
  (no refusal exists; only the stride warning above). Mainline `v6.18.55` has
  no cursor plane and no rotation message. `Cluster window only supports
  format with afbc` (mainline 399) fires on RK3568 only.
- A `DRM_ERROR` line is also caught by the `*ERROR*` catch-all; the new rows
  come first, so they give the finer category.

- Most vc4 strings were read in the cached rpi-6.12.y files
  (`8f5f2e15840330091c7116b2ef9454108d4bc423`), not re-read at the
  `rpi-6.18.y` ref; only `Timed out waiting for commit` was read at the
  6.18 tree. Treat the rest as unconfirmed for 6.18 until read there
  (inferred that they carry over).
- The `v6.18.55` line numbers are from a cached copy of the file; the
  `drm_atomic_helper.c` lines are from the cached `v6.18` tree.
- The atomic-check strings that are debug output appear only when the
  capture was taken with DRM debug messages enabled; a clean scan of a
  capture without them proves nothing about refusals. The probes' own
  errno output is the primary evidence for a refused TEST_ONLY.
- `HVS underrun` and the catch-all rows are the only vc4 underrun
  strings; vc4 FIFO messages from other vc4 files (HDMI, DSI) were not read
  and are covered only by the inferred catch-all.
- The self-test uses synthetic lines only: no board log was read, and a
  pass is not a hardware claim.
