# How the refresh period of a DRM mode is derived, read from Linux v6.18

Written 2026-11-29 for plan #475, item `refresh-period-source`. Host-only: no board was used, no code was run, and this page holds **no board measurement**. It says nothing about M1, M2 or M3: the board-side figures it supports (`docs/board-metrics.md`) are non-milestone figures of SoW §10.

The board-metrics work counts a frame as late when its interval exceeds one refresh period. This page records where that period comes from, so that a script picks the right number.

Tags used (as in `docs/platform-capabilities.md`): **read from source** is what the named file says at the pinned tag; **inferred** is a conclusion drawn from it; **observed** is a board or tool result with a date. Only one observed figure appears here, and it is quoted from an earlier page, not measured now.

## Pinned source

- Tag `v6.18`, commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` of torvalds/linux
  (https://raw.githubusercontent.com/torvalds/linux/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/drivers/gpu/drm/drm_modes.c).
- Files and functions read: `drivers/gpu/drm/drm_modes.c` (`drm_mode_set_name`, `drm_mode_vrefresh`, `drm_mode_set_crtcinfo`, `drm_mode_convert_to_umode`) and `drivers/gpu/drm/drm_vblank.c` (`drm_calc_timestamping_constants`).
- The files were first read through a web fetch and then re-read from a direct download of the raw files at that commit (2026-11-29). Line numbers at v6.18: `drm_modes.c`: `drm_mode_set_name` 1270, `drm_mode_vrefresh` 1287, `drm_mode_set_crtcinfo` 1348, `drm_mode_convert_to_umode` 2582, `drm_mode_convert_umode` 2637; `drm_vblank.c`: `drm_calc_timestamping_constants` 612 (`framedur_ns` halved at 643).
- Not read: `include/uapi/drm/drm_mode.h`, libdrm and `modetest` source. Statements about them are `inferred` or stated as not read.
- `drm_mode_convert_umode` (user to kernel, line 2637) was only grepped: it copies `clock` and `vscan`, and checks `vrefresh` against `INT_MAX` (read from source); the rest was not read. The userspace `vrefresh` field is not what the kernel stores.
- Boards run other kernels (for example 6.6.x, 6.12.x, 6.18.x vendor trees). That these functions are unchanged there was not checked (inferred: they are core helpers that rarely change).

## 1. The numbers a mode carries

A `drm_display_mode` has `clock` (pixel clock in kHz), `htotal`, `vtotal`, `flags` (`DRM_MODE_FLAG_INTERLACE`, `DRM_MODE_FLAG_DBLSCAN`, ...) and `vscan`. The user-space struct `drm_mode_modeinfo` is filled by `drm_mode_convert_to_umode`, which copies `clock`, `htotal`, `vtotal`, `vscan` and `flags` unchanged and sets a separate integer `vrefresh` field (read from source (drm_modes.c:drm_mode_convert_to_umode, v6.18)). Nothing is halved or doubled in that copy.

So a client receives the raw timings **and** a precomputed rounded `vrefresh`. The two are not equivalent, as below.

## 2. `drm_mode_vrefresh`: a rounded integer in Hz

Its doc comment says the result is the "vrefresh rate in Hz, rounded to the nearest integer". The body (read from source (drm_modes.c:drm_mode_vrefresh, v6.18)):

- returns 0 if `htotal` or `vtotal` is 0;
- `num = 1`, `den = 1`; `INTERLACE` doubles `num`; `DBLSCAN` doubles `den`; `vscan > 1` multiplies `den` by `vscan`;
- `num = clock * num`, `den = htotal * vtotal * den` (each with an overflow check that returns 0);
- returns `DIV_ROUND_CLOSEST_ULL(num * 1000, den)`.

In words: `vrefresh = round(clock * 1000 * k_i / (htotal * vtotal * k_d * max(vscan, 1)))` with `k_i` 2 for interlace else 1 and `k_d` 2 for doublescan else 1. It uses the raw `mode->` fields, not the `crtc_*` fields.

### The exact period and the rounding error

The exact frame period of a progressive, non-doublescan mode follows from the same fields:

`period_ns = htotal * vtotal * 1_000_000 / clock` (clock in kHz), equivalently the rate is `clock * 1000 / (htotal * vtotal)` Hz, i.e. `clock * 1_000_000 / (htotal * vtotal)` millihertz (inferred: rearranging the formula above without the rounding).

`drm_calc_timestamping_constants` in `drm_vblank.c` computes the kernel's own durations the same way: `linedur_ns = htotal * 1000000 / dotclock` and `framedur_ns = htotal * vtotal * 1000000 / dotclock`, from `crtc_clock`, `crtc_htotal`, `crtc_vtotal` (read from source (drm_vblank.c:drm_calc_timestamping_constants, v6.18)). It does not use `vrefresh`.

What rounding costs at 60 Hz (inferred: arithmetic on the formulas above):

| Mode (clock kHz, htotal x vtotal) | Exact rate | `vrefresh` | Exact period | Period implied by `vrefresh` | Difference |
| --- | --- | --- | --- | --- | --- |
| 148500, 2200 x 1125 | 60.000 Hz | 60 | 16.6667 ms | 16.6667 ms | 0 (inferred) |
| 148352, 2200 x 1125 (the 59.94 Hz variant) | 59.940 Hz | 60 | 16.6833 ms | 16.6667 ms | 16.7 µs, 0.10 % (inferred) |
| a 59.993 Hz mode (see below) | 59.993 Hz | 60 | 16.6686 ms | 16.6667 ms | 1.9 µs, 0.01 % (inferred) |

The rounding can reach half a hertz, which is 0.83 % of 60 Hz, or about 0.14 ms of a 16.7 ms period (inferred: the rounding step of `DIV_ROUND_CLOSEST_ULL` is 0.5 Hz). Two consequences for the "late" rule:

- A threshold of exactly `1 / vrefresh` is **below** the true period for a 59.94 Hz mode. A perfectly paced stream would then have every interval 16.7 µs over the threshold and be counted late. (inferred)
- Even with the exact period, intervals jitter by event-timestamp noise, so "late" needs the exact period plus a stated margin, and the margin must be written on the page that reports the count. The margin is a choice for `docs/board-metrics.md` and is not set here.

Observed value quoted from an earlier page: the Verdin iMX95 LVDS mode was 1280x800 at 59.993 Hz, observed 2026-11-28 (`docs/platform-capabilities.md`, kernel 6.6.157-7.8.0). That is where the third table row comes from; the clock and totals of that mode are not restated here, so the row's period is derived from the quoted rate only.

## 3. Interlace, doublescan, vscan

- **Interlace.** `drm_mode_vrefresh` multiplies the numerator by 2, so for `1920x1080i` at 74250 kHz and 2200 x 1125 (a standard mode, used here as an arithmetic example) it returns 60, which is the **field** rate; the frame rate is 30. `drm_calc_timestamping_constants` agrees: it halves `framedur_ns` for interlaced modes, and its comment says fields of interlaced scanout are only half a frame duration (read from source (drm_vblank.c:drm_calc_timestamping_constants, v6.18)). `drm_mode_set_name` only appends `i` to the mode name (read from source (drm_modes.c:drm_mode_set_name, v6.18)).
  - What a vblank or flip event on an interlaced mode counts, a field or a frame, is not read here. (inferred, not verified: it follows the field interval.)
- **Doublescan.** `drm_mode_vrefresh` doubles the denominator, so the rate is **half** of `clock / (htotal * vtotal)`. `drm_mode_set_crtcinfo` doubles the four vertical `crtc_*` fields for a `DBLSCAN` mode unless the caller passes `CRTC_NO_DBLSCAN`, and leaves `crtc_clock` and `crtc_htotal` unchanged (read from source (drm_modes.c:drm_mode_set_crtcinfo, v6.18)). The hardware therefore sees twice the lines per frame: the `crtc_*` frame period equals the `vrefresh`-derived one.
- **vscan > 1.** Same effect as doublescan with the factor `vscan`, in both `drm_mode_vrefresh` and `drm_mode_set_crtcinfo` (read from source, same functions).
- **Stereo frame packing.** `CRTC_STEREO_DOUBLE` with `DRM_MODE_FLAG_3D_FRAME_PACKING` doubles `crtc_clock` and `crtc_vtotal` in `drm_mode_set_crtcinfo`, so the period is unchanged (read from source, same function).
- Progressive modes without doublescan or vscan are the common case on the boards of this plan; the three special cases are recorded so a script does not silently mishandle them. That the boards' panels use progressive modes is not checked here (no board was read).

## 4. What `m2scene` prints today

Read only from `crates/composition-drm/examples/m2scene.rs` and `crates/composition-drm/src/lib.rs`; nothing was changed.

- `m2scene` prints one line per run of the form `MODE <w>x<h>@<Hz>.<mHz>Hz output <n> (crtc <id>)`, built from `output.refresh_mhz` (read from source (m2scene.rs, the `MODE` println)).
- `refresh_mhz` comes from `refresh_millihertz` in `composition-drm/src/lib.rs`: `clock * 1_000_000 / (htotal * vtotal)` with integer division (read from source (lib.rs:refresh_millihertz)). That is the exact rate in millihertz, truncated (not rounded) to the millihertz: the truncation is below 1 mHz, about 0.002 % at 60 Hz (inferred).
- It does **not** apply interlace, doublescan or vscan. For an interlaced mode it prints the frame rate (half of `vrefresh`); for a doublescan or vscan mode it prints a rate that is 2x or `vscan`x too high compared with `drm_mode_vrefresh` (inferred: the function reads only clock, htotal and vtotal).
- **Finding:** `m2scene` does not print the mode's `clock`, `htotal`, `vtotal`, `flags` or the kernel's `vrefresh`, only the millihertz value. A script cannot tell from the log alone whether the mode is interlaced or doublescan. Adding those fields would be a change in `m2scene`, which this item does not make; it is recorded for the planner. Until then the session pages must add the mode's flags from `modetest` or `drm-info` output next to the log.
- `m2scene` prints the `MODE` line before the frame loop, and it reports the mode of the output it opened, not a live re-read of the CRTC. Whether the mode can change during a run was not checked.

## 5. What `modetest` shows

`modetest` is part of libdrm and was **not read** for this page. Its mode listing is expected to show per mode: name, a refresh figure, the display, sync-start, sync-end and total columns, the clock and the flags (inferred from common use; not read from source). Whether its refresh column is the kernel's integer `vrefresh` or is computed from the timings by libdrm was not verified. A script that takes modetest output should therefore use the printed `clock`, `htotal` and `vtotal` and compute the period itself, and treat the refresh column only as a label.

## 6. Which value a script should use

(inferred from sections 2 to 5)

1. **Frame period for the late rule:** `period_ns = htotal * vtotal * 1_000_000 / clock_kHz`, for a progressive mode without doublescan or vscan. For interlace use the field period (half of that), for doublescan or vscan multiply by the factor, and say so. This is the same quantity the kernel uses for its vblank timestamps.
2. **From `m2scene` output alone:** `period_ns = 1_000_000_000_000 / refresh_mhz`, using the `MODE` line's `<Hz>.<mHz>` value, which is already exact for progressive modes. The error from truncation is below 0.002 %, which is smaller than any margin worth stating. Use it only after the mode is confirmed progressive (section 4 finding).
3. **Do not** use the integer `vrefresh` (from `modetest`, `drm_mode_vrefresh` or the uapi struct) as the period: it is rounded to the nearest Hz, up to 0.83 % away at 60 Hz and 0.10 % at 59.94 Hz (inferred).
4. State on the observed page which source the period came from, the value in nanoseconds, and the margin applied for "late".

## What this page does not hold

- No board measurement and no run of `m2scene`, `modetest` or any script.
- Nothing about M1, M2 or M3.
- No claim about how a particular driver (vc4, LTDC, others) schedules the flip event relative to the refresh period; that is outside this page.
