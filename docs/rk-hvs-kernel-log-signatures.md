# Kernel log signatures for refused commits, flip timeouts and underruns (RK3588 VOP2, vc4 HVS)

Written 2026-11-29 (host UTC) for plan #467, item `kernel-log-signatures`.
Host-only: no board was used and no code was run. The board sessions
(`t6-commit-session`, `rpi5-hvs6-session`, `cm4-hvs5-session`,
`cm4-hvs5-pending-session`) record `dmesg` next to each run; this page lists
the exact strings to grep for in that capture and what condition prints each
one. It changes no configuration: a session reads the kernel log as it is and
does not touch `drm.debug` or any boot or DRM setting.

Tags: **read from source** is a statement of a file at a named revision with
`file:line`. **inferred** is a conclusion drawn here. Nothing on this page is
measured; no row says a string appeared on a board.

## Source revisions and how they were read

| Tag in rows | Tree | Revision | Files |
| --- | --- | --- | --- |
| `V2C`, `REG` | mainline `drivers/gpu/drm/rockchip` | tag `v6.18.55` (the NanoPC-T6's running kernel number); `V2C` = `rockchip_drm_vop2.c` (2796 lines), `REG` = `rockchip_vop2_reg.c` (2622 lines). Lines in the `v6.18` column are the same statement at tag `v6.18` (`V2C` 2793 lines, `REG` 2577 lines). | local copies in the project dependency cache |
| `CRTC`, `KMS` | raspberrypi/linux `drivers/gpu/drm/vc4` | `rpi-6.18.y` @ `16ae2649dcfadf9d81445b1177a3191efa3cb82e`, `vc4_crtc.c` (1577 lines), `vc4_kms.c` (1235 lines) | local copies in the dependency cache, line numbers counted by the tools |
| `HVS` | same tree, `vc4_hvs.c` | same pin `16ae2649dcfadf9d81445b1177a3191efa3cb82e` (2384 lines) | raw file downloaded at the SHA on 2026-11-29, lines from `grep -n` |
| `PLN` | same tree, `vc4_plane.c` | same pin `16ae2649dcfadf9d81445b1177a3191efa3cb82e` | Sourcegraph regexp search at that commit on 2026-11-29, see below |
| `HELP`, `ATOM` | mainline `drivers/gpu/drm` | tag `v6.18`, `drm_atomic_helper.c` (4002 lines), `drm_atomic.c` (1922 lines) | local copies in the dependency cache |

The RK revisions are the ones of
[rk3588-kernel-compare.md](rk3588-kernel-compare.md) and
[rk3588-vop2-layer-wait-source.md](rk3588-vop2-layer-wait-source.md) (tags
`v6.18` and `v6.18.55`); the vc4 pin is the one of
[vc4-rk-kernel-compare.md](vc4-rk-kernel-compare.md). That doc found the Pi 5
and the reTerminal CM4 do not run the pinned tree row for row (Pi 5:
`6.18.50+rpt`, CM4: `6.12.47+rpt`, both observed 2026-11-28 there), so a
vc4 string below is a string of the pin, not proof that the board's kernel
prints it. Inferred: the strings in these two drivers are old and stable, but
a session that sees no match should not conclude the condition did not occur.

**How the `vc4_hvs.c` and `vc4_plane.c` lines were obtained (2026-11-29).**
`vc4_hvs.c` was downloaded as the raw file at
`16ae2649dcfadf9d81445b1177a3191efa3cb82e` (2384 lines, git blob
`83386ed2b1d7816ec5a178d6d1c50a8017015459`) and every `HVS` line below is
`grep -n` output of that file. `vc4_plane.c` could not be downloaded on this
node; its `PLN` lines are from a Sourcegraph regexp search of
`drivers/gpu/drm/vc4/vc4_plane.c` in `github.com/raspberrypi/linux` at that
commit. The search reported the commit it searched as `16ae2649...`, and it
gives each match with its line number (converted from 0-based to 1-based) and
the line's text. Each `PLN` row quotes the logging statement found at that
line. Cross-check: the search's `Out of lbm_handles` at 1142 and
`Failed to allocate LBM entry` at 1159 are the lines that
[vc4-scale-limits-source.md](vc4-scale-limits-source.md) grepped from its own
raw copy of the pin. The hand-counted pin lines and the `rpi-6.12.y` lines of
the earlier version of this page were dropped.

## Reading the level and drm.debug columns

- **error**: printed at `KERN_ERR` (`drm_err`, `DRM_ERROR`, `DRM_DEV_ERROR`,
  `dev_err`, `dev_err_probe`, `drm_err_ratelimited`). Always in `dmesg`. No
  `drm.debug` needed.
- **warn**: `drm_warn`, or `WARN` / `WARN_ON` / `WARN_ONCE` (a kernel
  `WARNING:` banner with a backtrace). Always in `dmesg`. No `drm.debug`.
- **info**: `drm_info`, `dev_info`, `DRM_INFO`. Always printed.
- **debug**: `drm_dbg*`, `DRM_DEBUG*`. Printed **only if** the matching
  `drm.debug` category bit is already set on the board
  (`drm_dbg_atomic` = ATOMIC, `drm_dbg_kms` and `DRM_DEBUG_KMS` = KMS,
  `drm_dbg_driver` and `DRM_DEBUG_DRIVER` = DRIVER, `drm_dbg` and `DRM_DEBUG`
  = core or driver bit; inferred from the `drm_print.h` categories, which were
  not re-read here). A session reads the current `drm.debug` value and does not
  change it. If it is zero, debug rows can never match, so a refused atomic
  commit shows only as the ioctl's errno and these rows are **silent**. This
  matters for the TEST_ONLY sweeps: a refused commit usually prints nothing
  that is not a debug row.
- "needs drm.debug" in the tables is `yes (BIT)` for debug rows and `no`
  otherwise.
- `drm_err_ratelimited` may drop repeats; a count of lines is a lower bound.

## 1. Generic DRM atomic helper strings (both SoCs)

Revision `v6.18` (mainline), `HELP` = `drm_atomic_helper.c`, `ATOM` =
`drm_atomic.c`. All tagged read from source.

| String | file:line | Condition | Level | drm.debug |
| --- | --- | --- | --- | --- |
| `[CRTC:%d:%s] flip_done timed out` | `HELP:1882` (`drm_atomic_helper_wait_for_flip_done`) | the CRTC's `flip_done` completion did not fire within 10 s (`10 * HZ`) after the commit's hardware programming; the driver never delivered the vblank event or `drm_crtc_commit_flip_done` | error | no |
| `[CRTC:%d:%s] cleanup_done timed out` | `HELP:2338` (stall check in `drm_atomic_helper_wait_for_dependencies`) | an earlier commit's `cleanup_done` did not complete within 10 s | error | no |
| `[CRTC:%d:%s] commit wait timed out` | `HELP:2573` (same function) | `drm_crtc_commit_wait` of a previous commit on this CRTC returned an error (it printed one of the two lines below first) | error | no |
| `[CONNECTOR:%d:%s] commit wait timed out` | `HELP:2581` | same, for the connector's previous commit | error | no |
| `[PLANE:%d:%s] commit wait timed out` | `HELP:2589` | same, for the plane's previous commit | error | no |
| `hw_done timed out` | `ATOM:78` (`drm_crtc_commit_wait`) | the previous commit's `hw_done` did not fire within 10 s; returns `-ETIMEDOUT` | error | no |
| `flip_done timed out` (no CRTC prefix) | `ATOM:88` (`drm_crtc_commit_wait`) | the previous commit's `flip_done` did not fire within 10 s; returns `-ETIMEDOUT` | error | no |
| `[CRTC:%d:%s] vblank wait timed out` | `HELP:1842` (`drm_atomic_helper_wait_for_vblanks`) | no vblank counted within 100 ms (read from source) after the commit on a CRTC the helper waits on; printed with `WARN`, so a backtrace follows | warn | no |
| `[CRTC:%d:%s] busy with a previous commit` | `HELP:2315` (`stall_checks`) | a **nonblocking** commit arrived while the CRTC's previous commit had no `flip_done` yet; the ioctl returns `-EBUSY` | debug (ATOMIC) | yes (ATOMIC) |
| `[PLANE:%d:%s] inflight previous commit preventing async commit` | `HELP:2086` (`drm_atomic_helper_async_check`) | an async (cursor-style) update arrived while the plane's previous commit had no `hw_done`; returns `-EBUSY` | debug (ATOMIC) | yes (ATOMIC) |
| `Invalid scaling of plane` | `HELP:935` (`drm_atomic_helper_check_plane_state`) | the horizontal or vertical scale is outside the driver's min/max scale passed to the helper (`-ERANGE`); followed by two `src:`/`dst:` rect lines from `drm_rect_debug_print` | debug (KMS) | yes (KMS) |
| `[PLANE:%d:%s] atomic driver check failed` | `HELP:1044` | the driver's plane `atomic_check` returned an error | debug (ATOMIC) | yes (ATOMIC) |
| `[CRTC:%d:%s] atomic driver check failed` | `HELP:1061` | the driver's CRTC `atomic_check` returned an error | debug (ATOMIC) | yes (ATOMIC) |
| `[CRTC:%d:%s] mode_valid() failed` | `HELP:539` | the CRTC's `mode_valid` rejected the mode | debug (ATOMIC) | yes (ATOMIC) |
| `[ENCODER:%d:%s] mode_valid() failed`, `[BRIDGE] mode_valid() failed` | `HELP:523`, `HELP:533` | an encoder or bridge rejected the mode | debug (ATOMIC) | yes (ATOMIC) |
| `[CRTC:%d:%s] requires full modeset` | `ATOM:1514` | the check found the commit needs a modeset but `allow_modeset` is unset; returns `-EINVAL` | debug (ATOMIC) | yes (ATOMIC) |
| `atomic driver check for %p failed: %d` | `ATOM:1505` | the driver's `atomic_check` returned the printed errno (the end of any refusal chain) | debug (ATOMIC) | yes (ATOMIC) |
| `Invalid [CRTC:%d:%s] for [PLANE:%d:%s]` | `ATOM:627` | plane not in the CRTC's `possible_crtcs`; `-EINVAL` | debug (ATOMIC) | yes (ATOMIC) |
| `[PLANE:%d:%s] invalid pixel format %p4cc, modifier 0x%llx` | `ATOM:636` | the (format, modifier) pair is not in the plane's list; `-EINVAL` | debug (ATOMIC) | yes (ATOMIC) |
| `[PLANE:%d:%s] invalid CRTC coordinates %ux%u+%d+%d` | `ATOM:648` | destination rectangle overflows; `-ERANGE` | debug (ATOMIC) | yes (ATOMIC) |
| `[PLANE:%d:%s] invalid source coordinates ... (fb %ux%u)` | `ATOM:664` | source rectangle lies outside the framebuffer; returns `-ENOSPC` (`ATOM:676`) | debug (ATOMIC) | yes (ATOMIC) |
| `[PLANE:%d:%s] switching CRTC directly` | `ATOM:703` | a plane moved from one CRTC to another in one commit without first being disabled; `-EINVAL` | debug (ATOMIC) | yes (ATOMIC) |
| `driver added CRTC to commit: requested 0x%x, affected 0x%0x` and the `WARN` `adding CRTC not allowed without modesets` | `ATOM:1538`, `ATOM:1540` | the driver's check pulled in another CRTC (for example through zpos normalisation or a shared resource) and the commit had no `ALLOW_MODESET`; the `WARN` prints a backtrace | debug (ATOMIC) + warn | debug line yes, `WARN` no |

Inferred: of this family, only the `*timed out*` rows and the `WARN` rows can
be seen with `drm.debug` left at its default. A TEST_ONLY refusal (the
`kms_sweep`, `scale_probe`, `zpos_probe`, `rotation_probe` and
`downscale_probe` runs) normally prints nothing at default log level; the
errno the example prints is then the only evidence.

## 2. Rockchip VOP2 (RK3588), `rockchip_drm_vop2.c` and `rockchip_vop2_reg.c`

Revision `v6.18.55`; the `v6.18` column gives the same statement at tag
`v6.18`. Tagged read from source unless a row says inferred.

### 2a. Refused commits (atomic_check and format/modifier checks)

| String | file:line (`v6.18.55` / `v6.18`) | Condition | Level | drm.debug |
| --- | --- | --- | --- | --- |
| `Invalid scaling of plane` (the helper row above) | `HELP:935`; VOP2 passes `min_scale = 1/8`, `max_scale = 8` (`V2C:1007-1008` / `V2C:1004-1005`, `vop2_plane_atomic_check` start) | scale beyond 8x up or 1/8 down is refused by the helper before VOP2's own checks; the per-window limits are tighter in `vop2_win` data, see [rk3588-vop2-scale-transform-source.md](rk3588-vop2-scale-transform-source.md) | debug (KMS) | yes (KMS) |
| `Invalid size: %dx%d->%dx%d, min size is 4x4` | `V2C:1038` / `V2C:1035` (`vop2_plane_atomic_check`) | source or destination smaller than 4x4 pixels. The code sets `visible = false` and **returns 0**, so the commit is accepted and the window is silently not shown. Inferred: a sweep that sees this string with a successful TEST_ONLY has an invisible window, not a refused one | error | no |
| `Invalid source: %dx%d. max input: %dx%d` | `V2C:1047` / `V2C:1044` | source width or height above the SoC's `max_input` (the limit is data in `rockchip_vop2_reg.c`); returns `-EINVAL` | error | no |
| `Invalid Source: Yuv format not support odd xpos` | `V2C:1060` / `V2C:1057` | YUV framebuffer with odd source x1 after clipping; returns `-EINVAL` | error | no |
| `unsupported format[%08x]` | `V2C:215` / `V2C:215` (`vop2_convert_format`) | the fourcc has no VOP2 hardware code; the function returns `-EINVAL` and `vop2_plane_atomic_check` returns it | error | no |
| `Cluster window only supports format with afbc` | `V2C:398` / `V2C:395` (`rockchip_vop2_mod_supported`) | RK3568 only: a linear modifier asked of a Cluster window. Not reachable on RK3588 (version test `VOP_VERSION_RK3568`) | debug (KMS) | yes (KMS) |
| `Only support 32 bpp format with afbc` | `V2C:408` / `V2C:405` | RK3588: `XRGB2101010`/`XBGR2101010` offered without an AFBC modifier | debug (KMS) | yes (KMS) |
| `Unsupported format modifier 0x%llx` | `V2C:418` / `V2C:415` | modifier is neither linear nor an AFBC modifier this window accepts | debug (KMS) | yes (KMS) |

Inferred: at default log level a refused RK3588 plane request prints at most
the two `drm_err` lines `Invalid source` and `Invalid Source: Yuv ...` and the
`unsupported format` line (`Invalid size` is not a refusal); scaling, format
and modifier refusals print nothing. The window
count limit of Q4 (eight windows) has no string of its own in these files: no
`drm_err` or `drm_dbg` was found for "no free window" or "too many layers" in
either file (grep of both files at both tags for every logging macro, listed in
section 2e). A refusal there is silent apart from the errno.

### 2b. Layer-config and port-mux wait timeouts

| String | file:line (`v6.18.55` / `v6.18`) | Condition | Level | drm.debug |
| --- | --- | --- | --- | --- |
| `wait layer cfg done timeout: 0x%x--0x%x` | `REG:2129` / `REG:2094` (`rk3568_vop2_wait_for_layer_cfg_done`) | `OVL_LAYER_SEL` did not read back the expected `cfg` value within 50 ms (read from source) (poll step 10 us at `v6.18.55`: `REG:2126-2127`). The two numbers are the register value read and the value waited for. See [rk3588-vop2-layer-wait-source.md](rk3588-vop2-layer-wait-source.md) for when the wait is entered | error | no |
| `wait port_mux done timeout: 0x%x--0x%x` | `REG:2109` / `REG:2074` (`rk3568_vop2_wait_for_port_mux_done`) | `OVL_PORT_SEL` did not read back `old_port_sel` within 50 ms (read from source) | error | no |

Inferred, per the layer-wait doc: on an idle second port the wait is not
entered at `v6.18.55`, so these two strings are expected to be **absent** in
the single-overlay commit session. Their presence would mean two ports
committing a changed layer map close together, or a kernel that runs the
`v6.18` ordering. A flip-latency outlier of tens of milliseconds without these
strings is not explained by them.

### 2c. Underrun and bus error (the "post-buffer-empty" family)

| String | file:line (`v6.18.55` / `v6.18`) | Condition | Level | drm.debug |
| --- | --- | --- | --- | --- |
| `POST_BUF_EMPTY irq err at vp%d` | `V2C:2196` / `V2C:2193` (`vop2_vp_isr`, per-VP interrupt path) and `V2C:2252` / `V2C:2249` (`vop2_isr`, RK3568/RK3588 path, `version < VOP_VERSION_RK3576`) | the video port's `POST_BUF_EMPTY` interrupt status bit is set: the post-processing line buffer ran empty, i.e. the display underran. Both use `drm_err_ratelimited`. `vp%d` is the video-port index | error (ratelimited) | no |
| `BUS_ERROR irq err` | `V2C:2267` / `V2C:2264` (`vop2_isr`) | a system AXI interrupt status has `VOP2_INT_BUS_ERRPR` set (a bus error, not a scanout underrun). `drm_err_ratelimited` | error (ratelimited) | no |

Inferred: the two interrupts are enabled by the driver only if it unmasks them
(not read here); the strings can only print if the bits are enabled. A clean
run therefore proves little unless the interrupt is known to be on.

### 2d. Flip, standby, and clock lines near a commit

| String | file:line (`v6.18.55` / `v6.18`) | Condition | Level | drm.debug |
| --- | --- | --- | --- | --- |
| `wait for vp%d dsp_hold timeout` | `V2C:970` / `V2C:967` (`vop2_crtc_atomic_disable`'s standby wait) | after writing standby, the `DSP_HOLD_VALID` completion did not fire within 50 ms (read from source); the driver only logs and continues. Seen on CRTC disable, so at the end of a run or between modesets, not on a plane flip | info | no |
| `failed to enable dclk for video port%d - %d` | `V2C:1643` / `V2C:1640` | `clk_prepare_enable` of the port's pixel clock failed in `atomic_enable` | error | no |
| `Could not switch to HDMI0 PHY PLL: %d`, `Could not switch to HDMI1 PHY PLL: %d` | `V2C:1756`, `V2C:1770` / `V2C:1753`, `V2C:1767` | reparenting `dclk` to the HDMI PHY PLL failed during a modeset; the mode is still programmed using the old parent | warn | no |
| `DP dclk_out_rate out of range, dclk_out_rate: %ld Hz`, `MIPI dclk out of range, dclk_out_rate: %ld Hz` | `REG:1621`, `REG:1638` / `REG:1602`, `REG:1619` | the DP or MIPI output rate computed from the mode is out of the allowed range | error | no |
| `Invalid interface id %d on vp%d` | `REG:1455`, `REG:1522`, `REG:1786` / `REG:1436`, `REG:1503`, `REG:1767` | an output interface id the port cannot drive | error | no |
| `display LUT RAM enable timeout!` | `V2C:899` / `V2C:896` | the gamma LUT RAM did not report ready | error | no |
| `Gamma LUT can be enabled for only one CRTC at a time` | `V2C:1812` / `V2C:1809` | a gamma LUT was requested on a second CRTC | info | no |
| `vp%d %s dest->x1[%d] + dsp_w[%d] exceed mode hdisplay[%d]`, `vp%d %s dest->y1[%d] + dsp_h[%d] exceed mode vdisplay[%d]` | `V2C:1215`, `V2C:1227` / `V2C:1212`, `V2C:1224` (`vop2_plane_atomic_update`) | the window rectangle runs past the mode; the driver clamps it (minimum 4) instead of refusing. Inferred: an overlay larger than the screen is accepted and cropped, with this line only if `drm.debug` has KMS | debug (KMS) | yes (KMS) |
| `vp%d %s act_w[%d] MODE 16 == 1`, `vp%d %s actual_w[%d] not 4 pixel aligned`, `vp%d %s stride[%d] not 64 pixel aligned` | `V2C:1242`, `V2C:1249`, `V2C:1298` / `V2C:1239`, `V2C:1246`, `V2C:1295` | workarounds applied in the update path (Esmart downscale width, AFBC width alignment, AFBC stride with mirror or rotate); the commit still goes through | debug (KMS) | yes (KMS) |
| `vp%d update %s[%dx%d->%dx%d@%dx%d] fmt[%p4cc_%s] addr[%pad]` | `V2C:1260` / `V2C:1257` | one line per plane update (the best per-flip marker if the bit is on); `drm_dbg` core | debug (core) | yes |
| `%s disable` | `V2C:1074` / `V2C:1071` | a window is being disabled (`drm_dbg`) | debug (core) | yes |
| `Update mode to %dx%d%s%d, type: %d for vp%d` | `V2C:1635` / `V2C:1632` | a modeset is being programmed on a port | debug (core) | yes |
No per-flip string is
printed at default log level on VOP2: the flip itself sends the event from
`vop2_isr` without logging (`V2C:2184-2188`, `V2C:2240-2244`). Inferred:
flip and latch counts must therefore come from the userspace events, not from
`dmesg`; a flip that never completes shows up, 10 s later, as the generic
`flip_done timed out` of section 1.

### 2e. Other error strings, not part of a commit

For completeness, these exist and are unrelated to a plane commit: `failed to
enable hclk - %d` (`V2C:766`), `failed to enable aclk - %d` (`V2C:772`),
`failed to enable pclk - %d` (`V2C:778`), `failed to get pm runtime: %d`
(`V2C:809`), `failed to attach dma mapping, %d` (`V2C:821`), `Hardware
version(0x%08x) mismatch` (`V2C:827`), `failed to initialize plane %d`
(`V2C:2292`) and the `dev_err_probe` family in the bind path (`V2C:2362` to
`V2C:2750`); all error level, all `v6.18.55` lines, no `drm.debug`. The
`v6.18` lines are 3 lower (hunk shift of the stable backport, read from the
two line listings). The `WARN_ON` rows at `V2C:1020`, `V2C:1171`, `V2C:1868`
(`WARN_ON(drm_crtc_vblank_get(crtc))` where the CRTC's flip event is taken, after `vop2_cfg_done`) and `V2C:2111`
are internal-consistency warnings: a backtrace there is a driver or helper
bug, not a refused commit.

## 3. vc4 HVS (BCM2711 HVS5, BCM2712 HVS6), `rpi-6.18.y` @ `16ae2649`

Every `HVS`, `PLN`, `CRTC` and `KMS` line is a line of
`16ae2649dcfadf9d81445b1177a3191efa3cb82e` (see "How the `vc4_hvs.c` and
`vc4_plane.c` lines were obtained" above). Tagged read from source unless a
row says inferred.

### 3a. Dlist, LBM and UPM allocation failures

| String | file:line | Condition | Level | drm.debug |
| --- | --- | --- | --- | --- |
| `Failed to allocate DLIST entry. Requested size=%zu. ret=%d. DISPCTRL is %08x` | `HVS:649` (`vc4_hvs_alloc_dlist_entry`, `HVS:623`; the first `drm_mm_insert_node` at `HVS:644`, the retry after freeing stale entries at `HVS:663`) | the first `drm_mm_insert_node` for the plane list of this CRTC failed. Stale entries are then freed and the insert retried, so the line can be followed by a successful commit. Inferred: this is the string for "too many windows on this CRTC for the HVS display list"; the value of `Requested size` is in 32-bit words | error | no |
| `[CRTC:%d:%s] Found [PLANE:%d:%s] with DLIST size: %u` | `HVS:1164` (`vc4_hvs_atomic_check`, `HVS:1144`) | per-plane dlist size in this commit | debug (DRIVER) | yes (DRIVER) |
| `[CRTC:%d:%s] Allocating DLIST block with size: %u` | `HVS:1174` (same function; the allocation follows at `HVS:1176`) | the total dlist words the CRTC asks for; precedes `Failed to allocate DLIST entry` when that fails | debug (DRIVER) | yes (DRIVER) |
| `Failed to allocate space for filter kernel: %d` | `HVS:489` (`vc4_hvs_upload_linear_kernel`, `HVS:476`) | no room in the HVS dlist RAM for the scaler filter kernel at probe | error | no |
| `[PLANE:%d:%s] Computed DLIST size: %u` | `PLN:2439` (the function just above `vc4_plane_atomic_check` at `PLN:2452`; its name was not read) | the size the plane's own dlist needs | debug (DRIVER) | yes (DRIVER) |
| `[PLANE:%d:%s] LBM Allocation Size: %u` | `PLN:1115` (`vc4_plane_allocate_lbm`, `PLN:1089`) | the line-buffer size asked for by a scaled plane | debug (DRIVER) | yes (DRIVER) |
| `Out of lbm_handles` | `PLN:1142` (same function) | no free LBM handle (64, `VC4_NUM_LBM_HANDLES`): too many planes that need a line buffer (vertically scaled planes) at once | error | no |
| `Failed to allocate LBM entry: %d` | `PLN:1159` (same function) | LBM RAM exhausted: scaled planes' line buffers do not fit | error | no |
| `Out of upm_handles` | `PLN:1231` (`vc6_plane_allocate_upm`, `PLN:1189`, HVS6 only) | no free UPM (unpack memory) handle; `drm_dbg` | debug (core) | yes |
| `Failed to allocate UPM entry: %d` | `PLN:1247` (same function) | UPM RAM exhausted (HVS6 only) | error | no |

`vc4_plane_atomic_check` calls the LBM allocation at `PLN:2486` and the UPM
allocation at `PLN:2491`. Inferred: because they run in the plane check,
the four `PLN` failures above also end a `TEST_ONLY` commit.

Inferred: the HVS5/HVS6 refusal for "too many or too large planes" is one of
`Failed to allocate DLIST entry`, `Out of lbm_handles`, `Failed to allocate
LBM entry` and `Failed to allocate UPM entry`. All four are `drm_err`, so they
are visible at default log level. The ioctl errno is the allocator's return
(typically `-ENOSPC` from `drm_mm`; not confirmed by line here; the
`Failed to allocate UPM entry: -28` lines recorded on the Pi 5 in
[docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)
are `-ENOSPC`). The downscale ladder sessions should grep `LBM` and `UPM`
together: a ladder that stops at a ratio while one of these appears was stopped by line-buffer memory,
and one that stops with none of them was stopped by a check that logs nothing
(next table).

### 3b. Refusals that print nothing

The scale-limit refusals of `vc4_plane.c` are `-EINVAL` returns without a
log statement: the TPZ refusal at `PLN:689` and the vertical `vdownsample`
refusal at `PLN:1450`. These two lines are second-hand, taken from
[vc4-scale-limits-source.md](vc4-scale-limits-source.md), which grepped the
pin. The search used for this page (for `drm_err`, `drm_dbg`, `DRM_DEBUG`
and `WARN_ON`) found no match between `PLN:589` and `PLN:701` (around the
TPZ refusal) and none between `PLN:1404` and `PLN:1459` (around the
`vdownsample` refusal). So neither refusal prints through those macros. The
search did not cover `DRM_ERROR` or `dev_err`. Inferred: the **scale-limit
refusal on vc4 is silent at every log level**: an over-limit downscale is rejected with an errno and no
`dmesg` line, unless the rejection comes from the generic `Invalid scaling of
plane` (debug, KMS) or from an allocation failure in 3a.

Plane refusals that do log, all `DRM_DEBUG_KMS` followed by `-EINVAL`, so
they need the KMS bit:

| String | file:line | Condition |
| --- | --- | --- |
| `Invalid crtc state` | `PLN:589` (`vc4_plane_setup_clipping_and_scaling`, `PLN:576`) | the plane has no CRTC state |
| `SAND height too large (%d)` | `PLN:1631` (`vc4_plane_mode_set`, `PLN:1459`), `PLN:2141` (`vc6_plane_mode_set`, `PLN:2020`) | the SAND column height does not fit the tile-height field |
| `Unsupported FB tiling flag 0x%16llx` | `PLN:1718` (`vc4_plane_mode_set`), `PLN:2237` (`vc6_plane_mode_set`) | a modifier the mode-set switch does not handle |

`WARN_ON` checks in `vc4_plane.c` (warn, backtrace, no `drm.debug`):
`PLN:345` and `PLN:355` (missing CRTC or plane state), `PLN:1118`
(`WARN_ON(!vc4_state->lbm_offset)`, in `vc4_plane_allocate_lbm`),
`PLN:2556` (`WARN_ON_ONCE(plane->state->crtc_x < 0 || plane->state->crtc_y < 0)`)
and the generation checks `WARN_ON_ONCE(vc4->gen ...)` at `PLN:701`, `:740`,
`:1002`, `:1199`, `:1276`, `:1341`, `:1367` and `:1404`. Inferred: `:1118` and
`:2556` are the two a stress run could plausibly trip; the generation checks
cannot fire on a supported SoC.

### 3c. Underrun and CRTC/commit timeouts

| String | file:line | Condition | Level | drm.debug |
| --- | --- | --- | --- | --- |
| `HVS underrun` | `HVS:1491` (`vc4_hvs_report_underrun`, `HVS:1486`; called at `HVS:1530` from `vc4_hvs_irq_handler`, `HVS:1494`) | a channel's `SCALER_DISPSTAT_EUFLOW` is set and the channel's `DSPEISLUR` underrun-interrupt enable is set in `DISPCTRL` (`HVS:1527-1528`). The handler masks the channel's underrun interrupt first (`HVS:1529`). `DRM_DEV_ERROR`, not rate-limited. Inferred: one line per underrun until the interrupt is unmasked again, so a count of lines undercounts; the debugfs `hvs_underrun` counter (`atomic_inc` at `HVS:1490`, file registered at `HVS:1602`) counts the same events | error | no |
| `Timed out waiting for commit` | pin `vc4_kms.c:469` (`vc4_atomic_commit_tail`) | `drm_crtc_commit_wait` of an HVS channel's previous pending commit failed (10 s); preceded by the `hw_done timed out` or `flip_done timed out` of section 1. This is the vc4 form of "the earlier commit never latched" | error | no |
| `Timeout waiting for !PV_VCONTROL_VIDEN` | pin `vc4_crtc.c:530` (`vc4_crtc_disable`'s `WARN_ONCE`) | the pixel valve's enable bit did not clear within 1 ms (read from source) on disable; a `WARNING:` with backtrace, once | warn | no |
| `[CRTC:%d] Doublescan mode rejected.` | pin `vc4_crtc.c:721` (`vc4_crtc_mode_valid`) | mode has the doublescan flag; `MODE_NO_DBLESCAN`, so a mode listed but unusable | debug (KMS) | yes (KMS) |
| `Unhandled encoder type for PV muxing %d` | pin `vc4_kms.c:375` (HVS5 output mux) | an encoder type with no mux rule for HVS channel 2 | error | no |
| `Too many CTM configured` | pin `vc4_kms.c:675` | a colour matrix on a second FIFO in the same commit; `-EINVAL` | debug (DRIVER) | yes (DRIVER) |
| `Failed to look up GEM BO %d` | pin `vc4_kms.c:606` | framebuffer creation with a bad GEM handle; `-ENOENT` | debug (core) | yes |
| `%s: Trying to find a channel.`, `%s: Already enabled, reusing channel %d.`, `%s: Disabled, ignoring.`, `%s: Disabling, Freeing channel %d`, `Assigned HVS channel %d to CRTC %s` | pin `vc4_kms.c:1012`, `:1017`, `:1020`, `:1032`, `:1048` | the HVS channel assignment in `vc4_atomic_check`; with `drm.debug` DRIVER-or-core on, one set per commit. Silent otherwise | debug (core) | yes |
| `Core clock min rate %lu Hz, actual rate: %lu Hz` | pin `vc4_kms.c:405` | the HVS min-clock request done in the commit tail | debug (core) | yes |
| `HVS ctx:` and the register dump lines | `HVS:217`, `HVS:219` (`vc4_hvs_dump_state`, `HVS:206`) | called from the debugfs path; not printed during a commit | info | no |
| `CRTC %d HVS before:`, `CRTC %d HVS after:` | `HVS:1314`, `HVS:1432` (`vc4_hvs_atomic_flush`, `HVS:1282`) | guarded by `debug_dump_regs`, a local initialised to `false` at `HVS:1296`, so dead code | info | n/a |

Note on the flip event: vc4 completes the event from the HVS end-of-frame
interrupt and `vc4_crtc.c:1050` takes the vblank reference with
`WARN_ON(drm_crtc_vblank_get(crtc) != 0)` (legacy page-flip path; a backtrace
there means vblank could not be enabled). There is no per-flip log line at
default level on vc4 either; a flip that never latches shows up as the generic
`flip_done timed out` rows (10 s) and then `Timed out waiting for commit`.

### 3d. Rare probe-time errors (not part of a session run)

`Couldn't get core clock`, `Couldn't get disp clock`, `Couldn't enable the core
clock`, `Couldn't enable the disp clock` (`HVS:2191`, `:2198`, `:2215`,
`:2221`) and `Couldn't get %s interrupt: %d` (`dev_err` at `HVS:2272`, string
on `HVS:2273`), all in `vc4_hvs_bind` (`HVS:2129`); `Unknown VC4 generation:
%d` (`HVS:871` in `vc4_hvs_get_fifo_frame_count`, `HVS:1666` and `HVS:1713`
in `__vc4_hvs_alloc`, and pin `vc4_kms.c:514`); `failed to construct primary
plane` (pin `vc4_crtc.c:1489`) and `failed to initialize vblank` (pin
`vc4_kms.c:1197`). All error level, no `drm.debug`. Seeing any of them means
the DRM device did not come up; a session would not have reached the commit.

`vc4_hvs.c` also has `WARN_ON` checks: generation checks
`WARN_ON_ONCE(vc4->gen ...)` (for example `HVS:509`, `:827`, `:885`), channel
state checks in the channel stop paths (`HVS:1092`, `:1094`, `:1098`,
`:1126`), a missing dlist allocation (`WARN_ON(!vc4_state->mm)` at
`HVS:1196`, `:1233`, `:1354`), the dlist length check at `HVS:1355`, and
`WARN_ON(drm_crtc_vblank_get(crtc) != 0)` at `HVS:1221` in
`vc4_hvs_update_dlist` (`HVS:1211`), where the flip event is armed. Inferred:
of these, `:1355` and `:1221` are the ones a commit session could trip; the
rest point at a driver bug.

## 4. How a session should use this page

The four sessions record `dmesg` (the whole buffer, or the lines after a
timestamp mark) beside each run and then search it:

| Session | Grep for (extended regex, case-sensitive) | What a hit means (inferred) |
| --- | --- | --- |
| `t6-commit-session` (RK3588 flip and latch) | `flip_done timed out\|hw_done timed out\|wait layer cfg done timeout\|wait port_mux done timeout\|POST_BUF_EMPTY\|BUS_ERROR\|Invalid size\|Invalid source` | a lost flip (first two), a ten-millisecond-scale flip delay (the two waits), an underrun or bus error during the run (`POST_BUF_EMPTY`, `BUS_ERROR`), a window that was accepted but not shown (`Invalid size`), a refused source (`Invalid source`) |
| `rpi5-hvs6-session`, `cm4-hvs5-session` (downscale ladder) | `HVS underrun\|Failed to allocate\|Out of lbm_handles\|Out of upm_handles\|LBM\|UPM\|DLIST\|flip_done timed out\|Invalid scaling` | line-buffer or dlist exhaustion (allocation rows); an underrun after a successful ladder step; `Invalid scaling` appears only with KMS debug already on |
| `cm4-hvs5-pending-session` (`replace_pending`) | `flip_done timed out\|hw_done timed out\|Timed out waiting for commit\|busy with a previous commit\|inflight previous commit\|HVS underrun` | a second commit that waited past 10 s on the first (timeouts); a refusal by `-EBUSY` only logs if the ATOMIC debug bit is already set, so the errno recorded by `pending_probe` is the primary evidence ([drm-nonblock-commit-source.md](drm-nonblock-commit-source.md), [vc4-replace-pending-source.md](vc4-replace-pending-source.md)) |

Run `dmesg` read-only, with a boundary mark so a hit can be tied to a probe
run: record the kernel's uptime seconds just before and after, or the last
line's timestamp. Do not clear the buffer, and do not change `drm.debug`.
Record the value of `/sys/module/drm/parameters/debug` (read only) next to the
capture: it decides whether the debug rows above can ever appear. Also note the
kernel string against the table in
[vc4-rk-kernel-compare.md](vc4-rk-kernel-compare.md) before quoting a line
number: the line numbers here are for source trees, not for the board's binary.

## 5. Open points

- The `PLN` lines come from a code search of the pin, not from a local
  `grep -n`: this node could not download `vc4_plane.c`. The two that
  [vc4-scale-limits-source.md](vc4-scale-limits-source.md) also grepped (1142,
  1159) agree. The TPZ and `vdownsample` refusal lines (689, 1450) are taken
  from that doc. A later item with a copy of the file should confirm them all
  with `grep -n`.
- Other silent `-EINVAL` returns of `vc4_plane.c` (`vc4_plane_margins_adj`,
  `vc6_plane_allocate_upm` when the UPM size is zero) are not listed with a
  line here. The earlier version of this page named them without line
  numbers. Inferred: they print nothing either.
- The `drm.debug` category of `DRM_DEBUG` and `drm_dbg` was taken from memory
  of `drm_print.h` and was not re-read; the "yes" in the drm.debug column is
  right either way, only the exact bit name could differ.
- Whether `POST_BUF_EMPTY` and the AXI bus-error interrupts are unmasked at
  runtime on the T6 was not read; a quiet log is weak evidence of no underrun
  (see 2c).
- The number of `-ENOSPC` against `-EINVAL` returns for the vc4 allocation
  failures was not traced; use the example's recorded errno.
