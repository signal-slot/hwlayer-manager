# vop2-summary-parse

`scripts/vop2-summary-parse.py` reads the text of the VOP2 debugfs window
summary (a file, or stdin) and prints one line per window: name, enabled,
format, AFBC on/off, source and display rects, zpos. Python 3 standard library
only. It never opens a device, debugfs, DRM, udev or seat configuration; the
caller captures the text (for example `cat <debugfs>/summary > summary.txt`).

```
vop2-summary-parse.py [FILE|-] [--expect WIN=afbc|linear]...
WINDOW Cluster0-win0 vp=0 enabled=yes format=AR24 afbc=on(32x8) src=0,0+1280x720 dst=100,50+1280x720 zpos=2
VOP2-SUMMARY: PASS 1 expectation(s): Cluster0-win0=afbc
```

`src` and `dst` are `x,y+WxH` (source in whole pixels, as the kernel prints it).
Without `--expect` the last line is `VOP2-SUMMARY: INFO N windows, M enabled` and
the exit status is 0. With `--expect` it is `VOP2-SUMMARY: PASS ...` (exit 0)
or `VOP2-SUMMARY: FAIL <reasons>` (exit 1). An expected window that is absent
from the text or not enabled is a FAIL. Exit 2: bad arguments, unreadable
input, or input with no window lines (message on stderr).
Tests: `sh scripts/vop2-summary-parse.test.sh`.

A window absent from the summary is not necessarily disabled: both printers
walk only the planes attached to an *active* CRTC (`drm_atomic_crtc_for_each_plane`),
so a window on no active CRTC is not listed (read from source).

## Which debugfs files the VOP2 driver provides (read from source)

Source pins: mainline `torvalds/linux` tag **v6.18**,
`drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (2793 lines); Rockchip vendor
kernel `rockchip-linux/kernel` branch `develop-6.12`, commit
**470f9dccbdc42e7b8a824d0a5c5640a10e9457d2** (`rockchip_drm_vop2.c`,
`rockchip_drm_drv.c`), the pin `docs/rk3572-vop2-session-2026-12-14.md` uses as
a stand-in for the Forlinx 6.12.58 tree of the RK3572 board. Line numbers
refer to those two pins. All rows below: read from source.

### Mainline, v6.18 (`rockchip_drm_vop2.c`)

| debugfs file | registered by | prints |
|---|---|---|
| `dri/N/vop2/summary` | `vop2_debugfs_list[]` line 2072, created in `vop2_debugfs_init()` line 2077 (`debugfs_create_dir("vop2", ...)` line 2082), called from `vop2_crtc_late_register()` for CRTC 0 (line 2099) | `vop2_summary_show()` line 1992: window state, below |
| `dri/N/vop2/regs` | list line 2074, `vop2_regs_show()` line 2057 | raw registers, all blocks |
| `dri/N/vop2/active_regs` | list line 2073, `vop2_active_regs_show()` line 2064 | raw registers of enabled blocks; `VOP disabled` when the VOP is off (line 2052) |

`vop2_summary_show()` calls `vop2_crtc_state_dump()` (line 1951) for every
CRTC, which calls `vop2_plane_state_dump()` (line 1895) per plane. Print formats:

| line | `seq_printf` line | format |
|---|---|---|
| CRTC | 1960 | `Video Port%d: ACTIVE\|DISABLED` |
| window | 1910 | `    %s: ACTIVE\|DISABLED` (4 spaces, window name; no further lines if no fb) |
| win_id | 1924 | `\twin_id: %d` |
| format | 1926 | `\tformat: %p4cc%s glb_alpha[0x%x]`, `%s` is `[AFBC]` when `drm_is_afbc(fb->modifier)`, else empty |
| rotate | 1930 | `\trotate: xmirror: %d ymirror: %d rotate_90: %d rotate_270: %d` |
| zpos | 1932 | `\tzpos: %d` (normalized zpos) |
| src | 1933 | `\tsrc: pos[%d, %d] rect[%d x %d]` (16.16 shifted down) |
| dst | 1936 | `\tdst: pos[%d, %d] rect[%d x %d]` |
| buffers | 1944 | `\tbuf[%d]: addr: %pad pitch: %d offset: %d` |

`%p4cc` prints e.g. `XR24 little-endian (0x34325258)`. The mainline line
names AFBC on/off only, not the block size. The register files print a
`\n<block>:` header and lines `%08x:  %08x %08x %08x %08x` (`vop2_regs_print()`
lines 2021, 2025).

`vop2_summary_show` is absent from tag v6.12 and v6.13 and present in v6.14
and v6.15 (checked by grepping those files); the exact first tag was not
bisected. A mainline kernel older than v6.14 therefore has no such file.

### Rockchip vendor kernel, `develop-6.12` @ 470f9dcc (`rockchip_drm_vop2.c`, `rockchip_drm_drv.c`)

| debugfs file | registered by | prints |
|---|---|---|
| `dri/N/summary` | `rockchip_debugfs_files[]` line 2135 of `rockchip_drm_drv.c`, `rockchip_drm_debugfs_init()` line 2139, under `#ifdef CONFIG_DEBUG_FS` (line 2057); `rockchip_drm_summary_show()` line 2075 calls each CRTC's `debugfs_dump` | `vop2_crtc_debugfs_dump()` line 9871 (hooked at line 10877) |
| `dri/N/regs`, `dri/N/active_regs` | same table, lines 2134 and 2133 | `vop2_crtc_regs_dump()`, `vop2_crtc_active_regs_dump()`: same `%08x:  %08x %08x %08x %08x` rows, once for the first active CRTC |
| `dri/N/video_portP/gamma_lut`, `cubic_lut` | `vop2_debugfs_files[]` line 10379, `vop2_crtc_late_register()` | LUT contents, not window state |

(plus, with `CONFIG_ROCKCHIP_DRM_DEBUG`, the per-port `dump_buffer`, `color_bar`,
`regs_write`, ... files, lines 10404-10412; none prints window state.)

Window lines of the vendor dump (`vop2_plane_info_dump()`, line 9747):

| line | `DEBUG_PRINT` line | format |
|---|---|---|
| CRTC | 9885 | `Video Port%d: ACTIVE\|DISABLED` |
| window | 9761 | `    %s: ACTIVE\|DISABLED` (ACTIVE when `pstate->crtc` is set) |
| win_id | 9768 | `\twin_id: %d` |
| format | 9770 | `\tformat: %p4cc%s pixel_blend_mode[%d] glb_alpha[0x%x]`; `%s` is `rockchip_drm_modifier_to_string()` (`rockchip_drm_drv.c` line 679): `_TILE-8x8`, `_TILE-4x4-M0`, `_TILE-4x4-M1`, `_RFBC-64x4`, `_AFBC-32x8`, `_AFBC-16x16`, or empty |
| color, csc | 9773, 9780 | `\tcolor: ...`, `\tcsc: ...` (ignored by the parser) |
| rotate | 9777 | as mainline |
| zpos | 9784 | `\tzpos: %d` |
| src, dst | 9785, 9788 | as mainline |
| buffers | 9796 | as mainline (it reads `fb->obj[0]` for every plane, line 9792) |
| Msmart grids | 9731-9741 | extra `\tgrid...` lines for Msmart windows (ignored) |

The vendor CRTC block also prints `Connector:%s\tEncoder: %s` (line 9813) and
`Variable refresh rate info:` lines; the parser ignores every line that is not
a CRTC header, window header, `win_id`, `zpos`, `format`, `src` or `dst`.
Only the vendor `format` line carries the AFBC block size, so `afbc=on(32x8)`
appears for the vendor text and plain `afbc=on` for mainline.

## RK3572 board (OK3572-C, Forlinx 6.12.58)

The board runs a vendor kernel (`docs/rk3572-vop2-session-2026-12-14.md` §1).
By the vendor source above it provides `dri/N/summary` when its tree matches
the pin and `CONFIG_DEBUG_FS` is set (read from source). Whether that file
exists on the running board was **not measured**: the 2026-12-14 session read
only the `state` file. The Forlinx tree itself is not public, so the pin is a
stand-in (inferred).

If a kernel has neither file, the parser has nothing to read. Feeding it a
`regs`/`active_regs` dump exits 2 with "raw register dump": window state would
have to be decoded from the per-SoC register map, which this script does not
carry (not implemented). For such a kernel use the DRM `state` file with the
DRM atomic state parser instead (a separate item).

## Fixtures

`scripts/vop2-summary-parse-fixtures/`, all tagged **read from source** (built
from the print formats above, synthetic values, not a board log):
`mainline-v6.18-afbc.txt`, `vendor-6.12-afbc.txt`, `regs-dump.txt`,
`vop-disabled.txt` (the `VOP disabled` line), `empty.txt`.
