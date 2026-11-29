# STM32MP257 LTDC: scale-factor bounds in plane atomic_check, 2026-11-29

Portability evidence only. No board was touched. Tags: **read from source** (a
line of a file read in an earlier, recorded session), **inferred**, **not read**.

## What this note could and could not read

Mainline `drivers/gpu/drm/stm/ltdc.c` at tag `v6.18` was fetched once with
`curl --max-time 60` on 2026-11-29 (2113 lines) and read: those rows carry exact
lines and are tagged **read from source (fetched)**. The first attempt in this
task was refused by the sandbox, so the ST-tree rows (`v6.18-stm32mp`, `v6.6-stm32mp`)
are still **citations of earlier notes**, whose line numbers were not re-counted.

| Source | Pinned to | Used for |
| --- | --- | --- |
| [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) | ST `v6.18-stm32mp` `3056405e0479330b0889c2a971452bfd10014b70`; mainline `v6.18` `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`, checkout read with `git show` | ST line numbers; mainline comparison |
| [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md) | ST `v6.6-stm32mp` `548f960c059bc4b9165cb69895fd67551f6061ca`, raw file with line numbers | scaler registers, check range |
| [`stm32mp257-ltdc-plane-properties-source.md`](stm32mp257-ltdc-plane-properties-source.md) | mainline `v6.18` `7d0a66e4bb90`, `grep` | mainline scaling rejection line |
| [`stm32mp257-ltdc-plane-clip-source.md`](stm32mp257-ltdc-plane-clip-source.md) | ST `v6.6-stm32mp`, relay text, **no line numbers** | `drm_atomic_helper_check_plane_state` absence |

The mainline `v6.18` tag named in the task is the same commit
(`7d0a66e4bb90`) that two of those notes read, so the mainline rows are on the
requested tag, but by citation.

## `ltdc_plane_atomic_check`

| Statement | Where | Tag |
| --- | --- | --- |
| ST `v6.18-stm32mp`: the scaling checks are at `ltdc.c:1585-1602`; the YUV check at `ltdc.c:1586-1592` | `ltdc.c:1585-1602` (ST `3056405e`) | read from source (cited from `stm32mp257-ltdc-source-full.md`) |
| ST `v6.6-stm32mp`: `ltdc_plane_atomic_check` spans `ltdc.c:1566-1605`; the plane path of `v6.18-stm32mp` is identical, with line numbers 5 to 6 higher | `ltdc.c:1566-1605` (ST `548f960c`) | read from source (cited) |
| The function does **not** call `drm_atomic_helper_check_plane_state`. So there are no `min_scale` / `max_scale` arguments to report: the bounds are open-coded comparisons, not helper arguments. The relay text had no line numbers and the whole file range was searched for the helper name with no hit | `ltdc.c:ltdc_plane_atomic_check` (ST `548f960c`, no line) | read from source (cited, ST 6.6 only) |
| Mainline v6.18 `ltdc_plane_atomic_check` is at `ltdc.c:1237-1260`. It returns 0 if `fb` is NULL (`1246`), shifts `src_w`, `src_h` right by 16 (`1250-1251`), and returns `-EINVAL` ("Scaling is not supported", `1256`) if either differs from `crtc_w` / `crtc_h`. It has no call to `drm_atomic_helper_check_plane_state`, so no min/max scale arguments, no clipping, no rotation test and no size limit. Registered at `ltdc.c:1562` | `ltdc.c:1237-1260`, `1562` (mainline v6.18) | read from source (fetched) |

## The bounds the code applies

| Statement | Where | Tag |
| --- | --- | --- |
| On a layer whose `plane_scaling[plane->index]` is true: a YUV format with any `src` / `crtc` size difference returns `-EINVAL` ("Scaling is not supported with yuv pixel format") | `ltdc.c:1586-1592` (ST `3056405e`) | read from source (cited) |
| On such a layer, `src_w > crtc_w` or `src_h > crtc_h` returns `-EINVAL` ("Downscaling is not supported"). Equivalent effective bounds: minimum scale 1.0 (16.16: `0x10000`), no maximum | `ltdc.c:1585-1602` | read from source (cited); the `0x10000` phrasing is inferred |
| On a layer without the ability, any `src_w != crtc_w` or `src_h != crtc_h` returns `-EINVAL` ("Scaling is not supported on layer %d") | `ltdc.c:1585-1602` | read from source (cited) |
| The comparison is on `src >> 16` (integers) against `crtc_w` / `crtc_h`, so a fractional source size is truncated before the check | `ltdc.c:ltdc_plane_atomic_check` | read from source (cited) |
| Mainline `v6.18` is stricter: it rejects every `src` / `dst` size difference, with no scaler path ("Scaling is not supported") | `ltdc.c:1254-1258` (mainline v6.18) | read from source (fetched) |
| Mainline defines `LXCR_C1R_SCA` at `ltdc.c:219` but never uses it; it has no `plane_scaling` field | `ltdc.c:219` (mainline); no `plane_scaling`, `check_plane_state`, `STM_MAX_FB` or `min_scale` in the file (`grep`, 0 hits) | read from source (fetched) |

## Which layers allow scaling

| Statement | Where | Tag |
| --- | --- | --- |
| `plane_scaling[i]` is set in the 4.x hardware-version case from bit 31 (`LXCR_C1R_SCA`, "SCaling Ability") of `LTDC_L1C1R + i * LAY_OFS`, per layer | `ltdc.c:2585-2592` (ST `3056405e`); array `ltdc.h:41`; bit define `ltdc.c:238` | read from source (cited) |
| No source file says which layers have the bit. It is a hardware register value, read at probe | same | read from source (cited) |
| Plane 34 (layer 1) on MP25: **not stated by any source**. Session C's Q4 file records plane 42 scaling and plane 49 not, and plane 34 "not yet probed"; the profile claim that plane 34 scales is not confirmed by source. The public wiki gives the upscaler for the LTDC as a whole, not per layer (see [`stm32mp257-ltdc-q4-manual-short.md`](stm32mp257-ltdc-q4-manual-short.md)) | `stm32mp257-ltdc-session-c-outputs-2026-11-28.md` | observed (42, 49 on 2026-11-27); plane 34 open |
| No per-SoC-variant difference in the scaling check: MP25 and MP21 use the same code; MP251 and MP255 differ only in which register ranges are readable (scaler registers readable on both, rotator only on MP255) | `ltdc.c:588-632`, `709-752` (ST `3056405e`) | read from source (cited) |
| On the ST `v6.6-stm32mp` tree the single `st,stm32mp25-ltdc` compatible gates the scaler registers, with no MP251 / MP255 split | `ltdc_readable_reg` (ST `548f960c`) | read from source (cited, from a fetch summary; exact lines not seen) |
| STM32H7 and STM32MP13 / MP15 have no scaler | [`stm32mp257-ltdc-q4-manual-short.md`](stm32mp257-ltdc-q4-manual-short.md) | read from a public wiki, not from the kernel |

## Scaling factor arithmetic and size limits

| Statement | Where | Tag |
| --- | --- | --- |
| Scale factor `((in - 1) << 12) / (out - 1)` masked with `0xFFFF`, `0x1000` when `out == 1` | `ltdc.c:1611-1618`, used at `1999` and `2006` (ST `3056405e`) | read from source (cited) |
| `LXCR_SCEN` is set only when the layer can scale and the sizes differ | `ltdc.c:1985-1988` | read from source (cited) |
| No numeric maximum upscale factor in the code. With a 12-bit fraction the factor reaches 0 once `out - 1 > (in - 1) * 4096`, so the arithmetic is meaningless beyond about 4096x | `ltdc.c:1611-1618` | inferred |
| The wiki gives "up to 8x8 with decimal ratios" for the upscaler; the board accepted 32x in TEST_ONLY on planes 34 and 42 (as quoted in the Q4 note), which shows the kernel check has no cap, not that the hardware scales cleanly beyond 8x | [`stm32mp257-ltdc-q4-manual-short.md`](stm32mp257-ltdc-q4-manual-short.md) | wiki text read; hardware behaviour inferred |
| Reflection does not interact with the scaler registers; the check has no rotation or reflection test | `ltdc.c:1979-2005`, `1566-1605` (ST `548f960c`) | read from source (cited) |
| The check applies no size or position limit to `crtc_w`, `crtc_h`, `crtc_x`, `crtc_y` and does not clip, so the scaled destination is unbounded here | `ltdc.c:ltdc_plane_atomic_check` (no line) | read from source (cited), clipping by [`stm32mp257-ltdc-plane-clip-source.md`](stm32mp257-ltdc-plane-clip-source.md) |
| The only size limit is the framebuffer: `STM_MAX_FB_WIDTH 2048`, `STM_MAX_FB_HEIGHT 2048` in `drv.c`, bounding the source, not the destination | `drv.c` (no line) | read from source (cited) |

## Consequence for the engine

- Inferred: a layer larger than its destination (downscale) can never use any
  LTDC plane on this tree; the engine must fall back to GPU composition.
- Inferred: a YUV layer must be placed 1:1 on any plane, even one with a scaler.
- Not confirmable from source: whether plane 34 scales. Only the session C
  scaling picture (item session-c-pictures) can settle it.

## Not read

- ST-tree line numbers re-counted (only mainline was fetched).
- The DRM core's `drm_atomic_helper_check_plane_state` (not used by this
  driver in the ST 6.6 text).
- The reference manual's per-layer `SCA` statement (see
  [`stm32mp257-ltdc-q4-manual-short.md`](stm32mp257-ltdc-q4-manual-short.md)).
