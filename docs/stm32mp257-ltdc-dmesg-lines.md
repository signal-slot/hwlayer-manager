# STM32MP257 LTDC: the driver's error and warning lines in dmesg (Q-08), read from source

Date of reading: 2026-12-26. **Host-only source note. No board, KVM or console was used; nothing here is `observed`.** Every row is tagged **read from source** unless it says otherwise. Purpose: give the Q-08 diff (`scripts/dmesg-ltdc-diff.py`, made by another item) a list of known lines to check a `dmesg` before/after pair against. This page does not change that script or the open-questions page.

## What was read

| Tree | Ref | Commit | Files | Why |
| --- | --- | --- | --- | --- |
| ST 6.6 (**the board's kernel**) | tag `v6.6-stm32mp-r3.1` of `STMicroelectronics/linux` | `548f960c059bc4b9165cb69895fd67551f6061ca` (kernel 6.6.129) | `drivers/gpu/drm/stm/ltdc.c` (2943 lines), `drv.c` (317 lines) | The board reports `6.6.129` (`stm32mp257-kernel-version-source-2026-12-14.md`, observed 2026-12-14) and the OpenSTLinux release `openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10` pins this tag (`stm32mp257-kernel-config-source.md`). All `L66:` line numbers below are this tree. That the board binary was built from exactly this commit is **inferred** (no commit hash in `uname`) |
| Upstream Linux 6.6.129 | tag `v6.6.129` of the stable tree (`gregkh/linux`), downloaded over https | not recorded (tag read by name) | `drivers/gpu/drm/stm/ltdc.c` (2071 lines), `drv.c` (261 lines), `include/drm/drm_print.h`, `drivers/gpu/drm/drm_print.c` | Upstream reference. Line numbers `U:` are this file |
| ST 6.18 | tag `v6.18-stm32mp-r1` | `3056405e0479330b0889c2a971452bfd10014b70` | `ltdc.c` (2941 lines) | Only to show the newer logging style; line numbers `L618:` |

**Important:** upstream 6.6.129 is much older than ST's 6.6 tree for this driver. It has no rotation path (`IER_FURIE`, `ISR_FURIF`), no layer scaler checks and no `fifo_rot` counter, so the "ltdc fifo rotation error", "Rotation enabled on primary plane…", "Rotation buffer too small" and the scaler `DRM_DEBUG_DRIVER` lines exist **only in ST's tree**. For the board, read the ST column.

## How the lines look in dmesg (read from source: `drm_print.h` and `drm_print.c` at v6.6.129)

`DRM_NAME` is `"drm"`. The ST 6.6 file uses only the old macros (`DRM_ERROR`, `DRM_WARN`, `DRM_DEBUG_DRIVER`) and `dev_err`/`dev_warn`/`dev_err_probe`; ST 6.18 uses `drm_err`/`drm_warn`/`drm_dbg_driver` with a device.

| Macro | Printed as (`dmesg`, level) | Source |
| --- | --- | --- |
| `DRM_WARN(fmt)` | `[drm] <message>` at KERN_WARNING. No function name, no device | `drm_print.h` `_DRM_PRINTK` (585-586), `DRM_WARN` (595-596) |
| `DRM_ERROR(fmt)` | `[drm:<function> [stm]] *ERROR* <message>` at KERN_ERR. `<function>` is the `%ps` of the caller (for example `ltdc_crtc_atomic_enable`); with a module build the symbol may carry ` [stm]` | `drm_print.c` `__drm_err` (329-343), `drm_print.h` `DRM_ERROR` (609-610) |
| `DRM_DEBUG_DRIVER(fmt)` | `[drm:<function> [stm]] <message>` at KERN_DEBUG, **only if** the `drm.debug` module parameter has bit `0x02` (`DRM_UT_DRIVER`) set. Silent by default | `drm_print.h` `DRM_DEBUG_DRIVER` (621-622); `drm_print.c` `___drm_dbg` (308-326) |
| `dev_err(dev, fmt)` / `dev_warn(dev, fmt)` | `<driver> <device>: <message>`, i.e. `stm <ltdc device name>: <message>` (driver name `stm`, see `stm32mp257-ltdc-board.md`) | `dev_printk` core, general kernel behaviour (**inferred**, `device.h` not read) |
| `drm_err(dev, fmt)` / `drm_warn(dev, fmt)` (ST 6.18 only) | `stm <device>: [drm] *ERROR* <message>` / `stm <device>: [drm] <message>` | `drm_print.h` `__drm_printk` (507-508), `drm_err` (520-521), `drm_warn` (517) |

Practical consequence for the Q-08 diff: in the ST 6.6 board kernel the three underrun/transfer/rotation messages start with plain `[drm] ` and contain **no device name, no CRTC and no count except the transfer-error number**, so a filter must match on the message text, not on a device prefix. Kernel timestamps (`[ 123.456789]`) precede every line; with `dmesg -T` a wall-clock prefix replaces them.

## A. Lines that report an LTDC error interrupt (the Q-08 targets)

All three are printed from `ltdc_plane_update` (the plane atomic-update path), **not from the interrupt handlers**. The handlers only count (`ltdc_irq_thread`, L66:1005-1038: `ISR_TERRIF` → `transfer_err++`, `ISR_FUEIF` → `fifo_err++`, `ISR_FUWIF` → `fifo_warn++`, `ISR_FURIF` → `fifo_rot++`, under `err_lock`). The hard handler `ltdc_irq` (L66:1041-1056) reads `LTDC_ISR` into `irq_status`, writes it to `LTDC_ICR` and wakes the thread. The warn block (L66:2019-2040) runs once per plane update, takes `err_lock`, prints if a counter is non-zero and zeroes it. So: no plane update after the error means no line, and several errors between two plane updates give **one** line. The error interrupts are enabled on every CRTC enable: `IER_FUWIE | IER_FUEIE | IER_TERRIE` (L66:1266); `IER_FURIE` is enabled in `ltdc_plane_update` when the rotation path is used (L66:1782) and all four are cleared at CRTC disable (L66:1299).

| # | Format string (exact) | Macro | Trigger | ST 6.6 (board) | Upstream 6.6.129 | ST 6.18 |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | `ltdc transfer error: %d\n` (`%d` = transfer-error count since the last print, last plane update that printed, or CRTC disable) | `DRM_WARN` | `ldev->transfer_err != 0` at the end of a plane update, i.e. at least one `ISR_TERRIF` since the last print | L66:2020-2023 (print at 2021) | U:1486-1489 (print at 1487) | L618:2027 (`drm_warn`) |
| A2 | `ltdc fifo rotation error\n` | `DRM_WARN` | `ldev->fifo_rot != 0`, i.e. `ISR_FURIF` seen (FIFO underrun in the rotation path; only reachable when `IER_FURIE` was set by a rotated plane) | L66:2025-2028 (print at 2026) | **absent** | L618:2032 |
| A3 | `ltdc fifo underrun: please verify display mode\n` (MP25 branch: `caps.fifo_threshold` true) | `DRM_WARN` | `ldev->fifo_err != 0`, i.e. `ISR_FUEIF` (FIFO underrun **error**) seen. On the MP25 (HW 0x040100 / 0x040101) `fifo_threshold` is true | L66:2030-2033 (print at 2032) | U:1491-1494 (print at 1493) | L618:2038 |
| A4 | `ltdc fifo underrun: please verify display mode\n` (same text, other branch: `caps.fifo_threshold` false) | `DRM_WARN` | `ldev->fifo_warn >= ldev->fifo_threshold`, i.e. enough `ISR_FUWIF` (underrun **warning**) counts. Unreachable on the MP25 because that branch is taken only without `fifo_threshold` | L66:2035-2038 (print at 2037) | U:1496-1499 (print at 1498) | L618:2043 |

Reading notes (read from source):

- A3 and A4 are the **same text**; the diff cannot tell them apart and on this board only A3 can occur (**inferred** from the `fifo_threshold` capability, set for the MP25 hardware versions in `ltdc_get_caps`; the sibling note `stm32mp257-ltdc-underrun-source.md` records `ltdc.c:2571-2583` in the 6.18 pin).
- `ISR_FUWIF` alone (underrun warning) prints nothing on the MP25.
- `IER_RRIE` (register reload) and `IER_CRCIE`/`ISR_CRCIF` (CRC error) are never enabled by the driver in ST 6.6 (`IER_RRIE` is only in `IER_MASK`, L66:191/195, used at probe L66:2736; `ISR_RRIF` is never tested). Upstream 6.6.129 does set `IER_RRIE` at U:788 but never tests `ISR_RRIF` either (the handler body is U:715-730). **There is no log line for a register-reload event or a CRC error in either tree.**
- No line is rate-limited and none carries a CRTC or plane id.
- A5 relevance: for these lines to show in a `dmesg` read taken after A5, a plane update must follow the error. A5's modeset path ends with plane updates, so a flush is likely, but whether any error interrupt fires is **not measured**.

## B. Lines that report a refused or degraded plane or CRTC state

`atomic_check` refusals that the driver logs (all `DRM_DEBUG_DRIVER`, so visible only with `drm.debug` bit `0x02`; the ioctl still returns `-EINVAL` whether or not the text appears):

| # | Format string | Macro | Trigger | ST 6.6 (board) | Upstream 6.6.129 | ST 6.18 |
| --- | --- | --- | --- | --- | --- | --- |
| B1 | `Scaling is not supported with yuv pixel format` | `DRM_DEBUG_DRIVER` | plane has scaler (`caps.plane_scaling[index]`), format is YUV and source size ≠ CRTC size; returns `-EINVAL` | L66:1588 (return 1589) | absent | L618 (not cited here) |
| B2 | `Downscaling is not supported` | `DRM_DEBUG_DRIVER` | scaler plane, `src_w > crtc_w` or `src_h > crtc_h`; `-EINVAL` | L66:1594 | absent | L618:1595 |
| B3 | `Scaling is not supported on layer %d` (`%d` = plane index) | `DRM_DEBUG_DRIVER` | plane without scaler and size mismatch; `-EINVAL` | L66:1599 | absent | L618:1600 |
| B4 | `Scaling is not supported` | `DRM_DEBUG_DRIVER` | upstream's single check: any size mismatch; `-EINVAL` | absent (replaced by B1-B3) | U:1251 | absent |

`ltdc_crtc_atomic_check` (L66:1372-1384) logs nothing and refuses nothing (it sets `mode_changed` when `active_changed`). Mode filtering in `ltdc_encoder_mode_valid` (L66:2320 onward) returns `MODE_CLOCK_HIGH` etc. with no log line apart from the debug `clk rate target %d, available %d\n` (L66:2340).

Degraded or silently altered states (printed during `atomic_update` / `atomic_enable`, so the commit itself still succeeds):

| # | Format string | Macro | Trigger | ST 6.6 (board) | Upstream 6.6.129 | ST 6.18 |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | `Rotation enabled on primary plane, do not use another layer` | `DRM_WARN` | `caps.crtc_rotation` and `GCR_ROTEN` set while updating a non-primary plane; the plane update returns without programming | L66:1679 | absent | L618:1681 (`drm_warn`) |
| C2 | `Rotation buffer too small` | `DRM_WARN` | rotation path, `rot_mem->size < hdisplay*vdisplay*2*3`; plane update returns | L66:1754 | absent | L618:1760 |
| C3 | `Pixel format %.4s not supported\n` (fourcc) | `DRM_ERROR` | no `NB_PF` match in the plane format table; hardware programmed as ARGB 32-bit (`val = 0`) | L66:1812 | U:1319 | L618:1818 (`drm_err`) |
| C4 | `Unsupported pixel format: %u\n` (`%u` = DRM format number) | `DRM_ERROR` | `ltdc_set_ycbcr_config` default case (RGB or unsupported YUV); returns without YCbCr setup | L66:964 | U:647 | L618:962 |
| C5 | `color encoding %d not supported, use bt601 by default\n` | `DRM_ERROR` | `COLOR_ENCODING` is neither BT601 nor BT709 (e.g. BT2020); falls back to BT601. **Relevant to Q-04** | L66:987 | U:670 | L618:985 |
| C6 | `color range %d not supported, use limited range by default\n` | `DRM_ERROR` | `COLOR_RANGE` is neither limited nor full; falls back to limited | L66:993 | U:676 | L618:991 |
| C7 | `Invalid dst rectangle\n` | `drm_warn` | **ST 6.18 only**; the board's 6.6 has no such check | absent | absent | L618:1742 |

The two DRM-core properties `COLOR_ENCODING` / `COLOR_RANGE` only offer BT601/BT709 and limited/full on this plane type, so C5 and C6 are expected not to print (**inferred**, property creation not re-read here).

## C. Lines that report a failure to enable the CRTC or a plane

Each prints and `return`s from a `void` helper, so the atomic commit returns success while the controller or plane is not enabled (**inferred** for the commit result; see `stm32mp257-ltdc-underrun-source.md` section 3).

| # | Format string | Macro | Trigger | ST 6.6 (board) | Upstream 6.6.129 | ST 6.18 |
| --- | --- | --- | --- | --- | --- | --- |
| D1 | `Could not set parent clock: %d\n` | `DRM_ERROR` | `clk_set_parent(pixel_clk, lvds_clk or ltdc_clk)` fails in CRTC enable (two sites) | L66:1118, 1126 | absent (U:879 only has the rate error) | L618:1117, 1125 |
| D2 | `Could not set parent clock: %d\n` | `DRM_ERROR` | same call in `ltdc_crtc_atomic_disable`'s clock handling | L66:1325 | absent | L618:1324 |
| D3 | `Cannot set rate (%dHz) for pixel clk\n` (`%d` = `mode->clock * 1000`) | `DRM_ERROR` | `clk_set_rate` returns < 0 in CRTC enable | L66:1133 | U:879 | L618:1132 |
| D4 | `Failed to enable crtc, cannot resume pm\n` | `DRM_ERROR` | `pm_runtime_resume_and_get` fails in CRTC enable | L66:1168 | absent | L618:1167 |
| D5 | `Failed to set plane, cannot resume pm\n` | `DRM_ERROR` | same, in `ltdc_plane_update` | L66:1731 | absent | L618:1734 |
| D6 | `Failed to enable plane, cannot resume pm\n` | `DRM_ERROR` | same, in `ltdc_plane_atomic_enable` | L66:2101 | absent | L618:2107 |

## D. Load-time lines (not an error interrupt or a refused state, listed so the diff does not mistake them)

All `DRM_ERROR` unless noted; these appear at boot or driver bind, not around A5 (**inferred**: the driver is loaded long before the scenarios).

| Format string | Trigger | ST 6.6 line |
| --- | --- | --- |
| `Missing drm device!\n` (`dev_warn`) | clock-notifier/mode callbacks find no `drm_device` | L66:552, 672 |
| `hardware identifier (0x%08x) not supported!\n` | unknown `LTDC_IDR` version in `ltdc_get_caps`; `-ENODEV` | L66:2594 |
| `failed to enable pixel clock (%d)\n`, `Unable to prepare bus clock\n` | `ltdc_resume` | L66:2618, 2624 |
| `Can not create primary plane\n`, `Can not initialize CRTC\n`, `Can not create overlay plane %d\n` | `ltdc_plane_create` / `ltdc_crtc_init` failures | L66:2254, 2287, 2302 |
| `panel-bridge endpoint %d\n`, `init encoder endpoint %d\n` | `ltdc_load` endpoint walk | L66:2681, 2691 |
| `Unable to get ltdc registers\n`, `Unable to regmap ltdc registers\n` | `ltdc_load` | L66:2704, 2711 |
| `Failed to register LTDC interrupt\n`, `Failed to allocate crtc\n`, `Failed to init crtc\n`, `Failed calling drm_vblank_init()\n`, `Failed to load driver, cannot resume pm\n` | `ltdc_load` | L66:2762, 2769, 2776, 2782, 2794 |
| `Unable to get lcd clock\n` (`DRM_ERROR`), and `dev_err_probe` for the bus, lvds and ltdc clocks | `ltdc_get_clk` | L66:2918, 2930; `dev_err_probe` at 2812, 2893, 2908, 2924 |
| `Failed to set DMA segment mask\n`, `Failed to set DMA segment size\n` (`dev_err`) | `stm_drm_platform_probe` in `drv.c` | drv66:229, 235 (upstream drv.c not matched line by line) |

`drv.c` has five `DRM_DEBUG_DRIVER("\n")` trace lines (drv66:127, 142, 154, 165, 184) and no warning line.

## E. Debug-only chatter that is not an error

`DRM_DEBUG_DRIVER` lines with no `drm.debug` bit set print nothing. With `drm.debug=0x02` they appear on every commit: `plane:%d fb:%d src: … -> crtc: …` (L66:1726), `CRTC:%d plane:%d` (L66:2050, 2084, 2095), `Color encoding=%d, range=%d` (L66:998; the actual encoding and range applied, useful for Q-04), `CRTC:%d mode:%s` and `Video mode: …` (L66:1173-1175). These are not error lines; the Q-08 diff should ignore them.

## What the diff script should match (proposal, **inferred**)

For a `dmesg` read before and after A5 the lines that matter are A1-A3 (A4 is unreachable on the MP25). A regex per line, anchored on the text only because the ST 6.6 kernel prints a bare `[drm] ` prefix:

| Line | Pattern |
| --- | --- |
| A1 | `\[drm\] ltdc transfer error: [0-9]+$` |
| A2 | `\[drm\] ltdc fifo rotation error$` |
| A3/A4 | `\[drm\] ltdc fifo underrun: please verify display mode$` |
| any ERROR | `\*ERROR\*` together with one of C3-C6 or D1-D6 above |

The ST 6.18 form (`stm <device>: [drm] …`) also matches these patterns when unanchored at the start, so a diff built this way would work on a later kernel. Lines B1-B3 only appear with `drm.debug` bit `0x02` set. The kernel ring buffer may also wrap, so a long run can lose early lines: the "before" and "after" reads must be taken with the same `dmesg` options and the diff should compare counts of matching lines, not line positions (this is a caution, not something read from source).

## Not read, not measured

- The board's actual `ltdc.c` binary, its `dmesg`, and the value of `drm.debug`: nothing was read from the board. Whether the board image sets `drm.debug` is **not known**.
- `include/linux/device.h`/`printk` behaviour for `dev_err`/`dev_warn` formatting: stated from general kernel knowledge (**inferred**).
- Out-of-tree or other-module lines that mention LTDC (the DSI host `dw-mipi-dsi-stm`, the ADV7535 bridge, `lvds.c`, the RIF/firewall code) were not listed; only `ltdc.c` and `drv.c` were read.
- Whether any of A1-A3 fires during A5 on the board: **not measured**. This page is portability evidence only, never M1, M2 or M3.
