# What the DRM page-flip event timestamp is, read from Linux v6.6 and m2scene

Written 2026-11-29 for plan #475, item `flip-ts-core-v3`. This is **source reading, not a measurement**: no board was used, no code was run, and the page holds no board figure. It says nothing about M1, M2 or M3. The board-side figures it supports (`docs/board-metrics.md`) are non-milestone figures of SoW §10.

`crates/composition-drm/examples/m2scene.rs` writes the page-flip event of each frame as the `latched` CETRACE event (`docs/trace-format.md`). This page records what the time in that event means, so that commit-to-latched figures are read correctly.

Tags used (as in `docs/drm-refresh-period-source.md`): **read from source** is what the named file says at the pinned tag; **inferred** is a conclusion drawn from it; **not settled** is a question this page leaves open.

## Pinned source

- Tag `v6.6` of torvalds/linux, two raw files only, no clone:
  - https://raw.githubusercontent.com/torvalds/linux/v6.6/drivers/gpu/drm/drm_vblank.c
  - https://raw.githubusercontent.com/torvalds/linux/v6.6/include/uapi/drm/drm.h
- Read through a web fetch on 2026-11-29 (a direct download was not possible in this session). The raw files carry no line numbers in that form, so functions are cited by name only.
- Functions read in `drm_vblank.c`: `send_vblank_event`, `drm_crtc_send_vblank_event`, `drm_crtc_arm_vblank_event`, `drm_vblank_count_and_time`, `drm_crtc_vblank_count_and_time`, `drm_crtc_get_last_vbltimestamp`, `drm_get_last_vbltimestamp`, the timestamp part of `drm_update_vblank_count` and of `drm_crtc_vblank_helper_get_vblank_timestamp_internal`, and the module parameters. In `drm.h`: `struct drm_event`, `struct drm_event_vblank`, `DRM_EVENT_FLIP_COMPLETE`, `DRM_CAP_TIMESTAMP_MONOTONIC`.
- In this repository: `crates/composition-drm/examples/m2scene.rs` and the `LatchInfo` part of `crates/composition-drm/src/lib.rs`, at commit `6aa1222` of this branch's base. Nothing was changed.
- Boards run other kernels (6.6.x, 6.12.x, 6.18.x vendor trees). That these core functions are the same there was not checked when this page was written. Narrowed 2026-12-31: see the open questions.
- Updated 2026-12-31 (plan #505, `flip-pages-align`): the open questions below were closed or narrowed with [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md), and §6 was corrected for vc4 and LTDC. For this, `drm_vblank.c` at `v6.6` was downloaded; the line numbers cited as `v6.6 drm_vblank.c:N` are from that file.

## 1. The event and its fields

- A page-flip completion is `DRM_EVENT_FLIP_COMPLETE` (0x02), sent "in response to an atomic commit or legacy page-flip with the `DRM_MODE_PAGE_FLIP_EVENT` flag set"; its payload is `struct drm_event_vblank` (read from source (Linux v6.6, drm.h:DRM_EVENT_FLIP_COMPLETE)).
- `struct drm_event_vblank` holds `user_data` (u64), `tv_sec` (u32), `tv_usec` (u32), `sequence` (u32) and `crtc_id` (u32) (read from source (Linux v6.6, drm.h:struct drm_event_vblank)).

## 2. Clock: CLOCK_MONOTONIC, always

- `DRM_CAP_TIMESTAMP_MONOTONIC` is documented as: 0 means `CLOCK_REALTIME`, 1 means `CLOCK_MONOTONIC` in `struct drm_event_vblank`; the default has been 1 since 2.6.39 and "Starting kernel version 4.15, this capability is always set to 1" (read from source (Linux v6.6, drm.h:DRM_CAP_TIMESTAMP_MONOTONIC)).
- `send_vblank_event` carries the comment that the 32-bit fields are "safe as we always use monotonic timestamps since linux-4.15" (read from source (Linux v6.6, drm_vblank.c:send_vblank_event)).
- The item brief expected a `drm_timestamp_monotonic` module parameter that could switch to `CLOCK_REALTIME`. There is none in v6.6 `drm_vblank.c`: its only module parameters are `vblankoffdelay` and `timestamp_precision_usec` (read from source (Linux v6.6, drm_vblank.c:module parameters)). On v6.6 the clock is therefore not switchable from this file (inferred).
- The timestamps are `ktime_t` values from `ktime_get()` or from the driver's `get_vblank_timestamp` hook (sections 3 and 4). `ktime_get()` is `CLOCK_MONOTONIC` (inferred: kernel convention; `timekeeping` was not read for this page).

## 3. Which moment: the vblank time, or "now" as a fallback

`drm_crtc_send_vblank_event` (read from source (Linux v6.6, drm_vblank.c:drm_crtc_send_vblank_event)):

- if the device has vblank support, it takes `seq` and the time from `drm_vblank_count_and_time`;
- otherwise it sets `seq = 0` and `now = ktime_get()`, the time the event is sent.

`drm_vblank_count_and_time` does not read a clock. It returns `vblank->count` and `vblank->time` under the vblank seqlock (read from source (Linux v6.6, drm_vblank.c:drm_vblank_count_and_time)). `drm_crtc_vblank_count_and_time` is the per-CRTC wrapper for it (read from source (Linux v6.6, drm_vblank.c:drm_crtc_vblank_count_and_time)). So the time is the one stored for the **most recently processed vblank** (the doc comment says "for the most recently processed vblank"), not the time of sending (read from source (Linux v6.6, drm_vblank.c:drm_crtc_send_vblank_event)).

`vblank->time` is written by `drm_update_vblank_count` through `store_vblank`, from `drm_get_last_vbltimestamp` (read from source (Linux v6.6, drm_vblank.c:drm_update_vblank_count)). That one calls `drm_crtc_get_last_vbltimestamp` (read from source (Linux v6.6, drm_vblank.c:drm_get_last_vbltimestamp)), which (read from source (Linux v6.6, drm_vblank.c:drm_crtc_get_last_vbltimestamp)):

- calls the driver's `crtc->funcs->get_vblank_timestamp` when the driver has one and `timestamp_precision_usec` is above 0 (default 20 µs, read from source);
- otherwise, or when that hook fails, uses `ktime_get()`, i.e. the time the vblank was **processed** (in the vblank interrupt, or whenever the count was updated). The source comment calls this the "best estimate".

When the driver uses the core helper `drm_crtc_vblank_helper_get_vblank_timestamp`, the time is computed from the scanout position: it reads `vpos`/`hpos` with a raw time `etime`, converts the position to `delta_ns = (vpos * crtc_htotal + hpos) * 1000000 / crtc_clock`, and returns `etime - delta_ns`, which its comment calls the "final vblank_time timestamp for **end of vblank**" (read from source (Linux v6.6, drm_vblank.c:drm_crtc_vblank_helper_get_vblank_timestamp_internal)). So the precise timestamp is the start of scanout of the first active line (end of vblank), **not** the start of vblank. It can be later than the interrupt that computed it, because `delta_ns` "can be negative if start of scanout hasn't happened yet" (read from source, same function).

Edge case: `drm_update_vblank_count` stores `t_vblank = 0` when no precise timestamp was obtained and the call was not from the vblank interrupt (read from source (Linux v6.6, drm_vblank.c:drm_update_vblank_count)). Narrowed 2026-12-31. In this function a count that changes without a precise time outside an interrupt needs a hardware frame counter: without one the change is 0 and the function returns before storing (inferred from v6.6 drm_vblank.c:327-330, :353-356, :364-367). `drm_reset_vblank_timestamp`, run when vblank is switched on, also stores 0 when there is no precise time, counter or not (read from source (v6.6 drm_vblank.c:254-261, :1502)). A later vblank interrupt replaces it. Whether an event sent directly, before that interrupt, can carry the 0 is **not settled**.

### The two send paths

- `drm_crtc_send_vblank_event`: the driver sends the event itself (usually from its interrupt handler), with the stored vblank time as above (read from source (Linux v6.6, drm_vblank.c:drm_crtc_send_vblank_event)).
- `drm_crtc_arm_vblank_event`: queues the event on `vblank_event_list` for vblank count `drm_crtc_accurate_vblank_count(crtc) + 1`, the next vblank (read from source (Linux v6.6, drm_vblank.c:drm_crtc_arm_vblank_event)). Its doc comment warns that a vblank racing the commit makes the event go out one vblank late, and says drivers without a "go" bit should send from their interrupt handler instead (read from source, same function). Queued events are sent by `drm_handle_vblank_events`, called from `drm_handle_vblank` after the count is updated; it takes the time from `drm_vblank_count_and_time` and passes it to `send_vblank_event` (read from source (v6.6 drm_vblank.c:1942-1955, :2016)). So this path carries the same stored vblank time as the direct one (read 2026-12-31; earlier not settled).

Which path a driver takes, whether it supplies `get_vblank_timestamp`, and so which of the moments above the event carries, **differs per driver**. For the six presented-frame boards see [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §3.

## 4. Resolution: microseconds, truncated

- `send_vblank_event` converts the `ktime_t` with `ktime_to_timespec64` and writes `tv_sec = tv.tv_sec` and `tv_usec = tv.tv_nsec / 1000` (read from source (Linux v6.6, drm_vblank.c:send_vblank_event)). The event time is therefore in whole microseconds, truncated (integer division) from nanoseconds (inferred).
- The same `now` is passed to `drm_send_event_timestamp_locked`, so a fence signalled for the same event carries the same time (read from source (Linux v6.6, drm_vblank.c:send_vblank_event)).
- The precise helper reports an error bound in `*max_error` (`duration_ns` of the scanout-position read), and the core asks for at most `timestamp_precision_usec` (default 20 µs) (read from source (Linux v6.6, drm_vblank.c:drm_crtc_get_last_vbltimestamp)). Quantisation (1 µs) is finer than that bound (inferred).

## 5. What m2scene records as `latched`

- A `latched` CETRACE line has two times. `t` is m2scene's own clock (`Clock::now`) taken when the trace sink records the event (read from source (m2scene.rs, `Sink::record`)). `tev` is `LatchInfo::timestamp`, the page-flip event's time, added in `Sink::flush` (read from source (m2scene.rs, `Sink::flush`)).
- `LatchInfo::timestamp` is set from the event's `flip.duration` when the backend reads the DRM events, and its doc comment says it is the vblank time (`tv_sec`, `tv_usec`) on the kernel's DRM clock (read from source (crates/composition-drm/src/lib.rs, `LatchInfo` and the page-flip loop)). That `flip.duration` is exactly `tv_sec` s plus `tv_usec` µs is the `drm` crate's conversion, which was not read (inferred).
- m2scene's clock is `Instant`, turned into `CLOCK_MONOTONIC` nanoseconds through its `Debug` form (`monotonic_base`), because the crate has no `clock_gettime` (read from source (m2scene.rs, `monotonic_base` and `Clock`)). `t` and `tev` are therefore on the same clock (inferred from sections 2 and this one). When `monotonic_base` fails, the header says `clock=rel_ns` and the kernel time is written as `vbl_ns` instead of `tev`, because the two clocks then have no common origin (read from source (m2scene.rs, module doc and `Sink::flush`)).
- `docs/trace-format.md` says a tool must prefer `tev` over `t` for `latched`. So the **kernel's event time** is the latch time the metrics use, not m2scene's read time (read from source (docs/trace-format.md, field table); inferred for the scripts, which were not re-read here).

## 6. What this means for commit-to-latched

(inferred from sections 3 to 5)

- Commit-to-latched is `commit t` (m2scene's clock when the commit was recorded, after the call returned) to `latched tev` (the kernel's vblank time). It does **not** include the time from the interrupt to m2scene reading the event (wake-up, `read`, parsing). `latched t - latched tev` is in the log, but no metric uses it today. Corrected 2026-12-31: that difference equals this delay only where the event is sent at or after `tev`. On vc4 and LTDC the event can leave up to about one vblank before the time it carries, so the difference can be negative and is not the delay by itself (inferred; [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §5, §8, §9, read at 6.12.47, 6.18.50 and 6.6.129, not this page's `v6.6`).
- With a driver that supplies precise timestamps, `tev` is the computed end of vblank and can be after the interrupt, on vc4 and LTDC by up to about one vblank (inferred; [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §3). With the `ktime_get()` fallback, `tev` is when the vblank was processed, which adds interrupt latency to commit-to-latched and spreads it by that latency's jitter.
- `tev` has 1 µs steps (read from source). Figures in nanoseconds that come from `tev` end in `000` (expected from section 4; not checked on a log here).
- A missed vblank on the `drm_crtc_arm_vblank_event` path shows up as one extra refresh period in commit-to-latched, not as an error (inferred from its doc comment).
- If `tev` were ever 0 (section 3 edge case), commit-to-latched would come out negative. A script should reject such lines (not settled whether it happens).

## Open questions

- Closed 2026-12-31: the timestamp on the `drm_crtc_arm_vblank_event` path is the stored vblank time, as on the direct path (read from source (v6.6 drm_vblank.c:1942-1955); section 3).
- Narrowed 2026-12-31: time 0 from `drm_update_vblank_count` needs a hardware frame counter, and the drivers of the six presented-frame boards set none (inferred; [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §4). Not settled: whether a directly sent event can carry the 0 that `drm_reset_vblank_timestamp` stores (section 3).
- Narrowed 2026-12-31: the timestamp subtraction, the `ktime_get()` fallback and the use of the stored time on both send paths read the same in the 6.6.129, 6.12.x and 6.18.x trees that [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §2 and §4 name (read from source there). Those are not all the boards' exact sources, and the rest of the core was not compared (not settled).
- Not read: the `drm` crate's conversion of `tv_sec`/`tv_usec` to `Duration`, and the metrics scripts' choice of `tev` over `t`.
- Closed 2026-12-31: vc4 and LTDC both supply `get_vblank_timestamp`. vc4 sends with `drm_crtc_send_vblank_event` from its interrupt handler (read from source, `raspberrypi/linux` `359f37f0faefb712add32a39f98751aea67d5c1f`, `drivers/gpu/drm/vc4/vc4_crtc.c:1192`, `:853`). LTDC arms the event, with a direct send only if `drm_crtc_vblank_get` fails (read from source, `STMicroelectronics/linux` `548f960c059bc4b9165cb69895fd67551f6061ca`, `drivers/gpu/drm/stm/ltdc.c:1544`, `:1364-1367`). Details: [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §5 and §8.

## What this page does not hold

- No board measurement and no run of `m2scene` or any script.
- Nothing about M1, M2 or M3.
- No vc4 or LTDC driver specifics beyond the pointers above.
