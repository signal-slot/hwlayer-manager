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
| other drm error | any line with `*ERROR*` (the `DRM_ERROR` prefix) | inferred from the dmesg format of the DRM error macros | all |

## Limits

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
