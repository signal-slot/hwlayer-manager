# STM32 LTDC: when the page-flip event is sent, read from source

Source reading, no measurement. Date of reading: 2026-11-29.

This page says nothing about M1, M2 or M3. It is a non-milestone note
for the board-side figures of SoW §10 (open-issues X-04). It gives no
measurement: nothing here was run on a board, and no timing value is
stated. For the figure itself see `docs/board-metrics.md` (if present on
your branch) and `docs/trace-format.md`.

## What was read

Tags: **read from source** = stated by the code at the cited lines;
**inferred** = a conclusion drawn from that code; **not read** = not
looked at.

- Tree: the NXP `linux-imx` `lf-6.6.52-2.2.2` checkout (kernel 6.6.52
  per its Makefile), local copy, read-only. read from source.
- Files: `drivers/gpu/drm/stm/ltdc.c` (2103 lines) and
  `drivers/gpu/drm/drm_vblank.c`.
- Deviation from the requested procedure: the fetch of upstream tag
  v6.6 over the network was refused in this session, so the pinned tag
  is **not** an upstream tag. NXP's tree is a vendor fork on a 6.6.x
  base. Whether its `ltdc.c` and `drm_vblank.c` are byte-identical to
  upstream v6.6.52 was **not read** (no diff was made). Treat every
  line number below as belonging to that tree, and re-check against
  upstream v6.6 before relying on them.

## Where the driver sends the event

| # | Claim | Lines (`ltdc.c`) | Tag |
|---|-------|------------------|-----|
| 1 | `ltdc_crtc_atomic_flush` takes `crtc->state->event`, clears it from the state, and under `event_lock` calls `drm_crtc_vblank_get`. If that returns 0 it calls `drm_crtc_arm_vblank_event`, else `drm_crtc_send_vblank_event` at once. | 1032-1057 (1047-1055) | read from source |
| 2 | In that function the driver does not complete the event itself in the normal path. It queues it for the next vblank. | 1051-1052 | read from source |
| 3 | On hardware without plane register shadowing (`plane_reg_shadow` false) flush sets `SRCR_VBR`, a reload at vertical blanking. With shadowing it does not set it there; the plane update code writes the per-layer `LXRCR` with `LXRCR_VBR` instead. | 1043-1045, 1479-1482, 1517-1520 | read from source |
| 4 | `plane_reg_shadow` is false for the hardware versions at lines 1844 and 1862 and true for `HWVER_40100` (line 1880). | 1844, 1862, 1880 | read from source |
| 5 | The vblank interrupt is the LTDC **line interrupt** (`IER_LIE`), enabled in `ltdc_crtc_enable_vblank` and only while the CRTC state is enabled. | 1122-1135 | read from source |
| 6 | The line interrupt position is programmed in mode set as `accum_act_h + 1`, i.e. one line after the accumulated active height. | 960-961, 999 | read from source |
| 7 | `ltdc_irq` reads and clears `LTDC_ISR` and wakes the thread. `ltdc_irq_thread` calls `drm_crtc_handle_vblank` when `ISR_LIF` is set. | 707-715, 734-748 | read from source |
| 8 | The register-reload interrupt (`IER_RRIE`/`ISR_RRIF`) is enabled on CRTC enable, but the handler reads no `ISR_RRIF` branch: the event is not tied to reload completion in the code. | 787, 707-732 | read from source |
| 9 | The CRTC funcs set `.get_vblank_timestamp = drm_crtc_vblank_helper_get_vblank_timestamp` (both variants). | 1210, 1223 | read from source |

## What the event carries

- `drm_crtc_arm_vblank_event` stores `pipe`, sets the target sequence to
  the accurate vblank count + 1, and puts the event on the device's
  pending list. `drm_vblank.c` 1098-1109. read from source.
- `drm_handle_vblank_events` (called from `drm_handle_vblank`, itself
  reached from `drm_crtc_handle_vblank`) reads count and time with
  `drm_vblank_count_and_time`, and for each pending event of the pipe
  whose sequence has passed, sends it with that count and time.
  `drm_vblank.c` 1932-1956. read from source.
- So the event timestamp is the **vblank timestamp** DRM keeps for the
  line interrupt, not the time userspace reads the event. The value is
  derived by the helper named in claim 9. Its internals (scanout
  position based correction or interrupt time) were **not read**.
  inferred for the first half of this bullet; not read for the helper.
- The timestamp clock follows the DRM client's clock setting for the
  event (m2scene requests monotonic, per `docs/trace-format.md`). The
  conversion in `send_vblank_event` (`drm_vblank.c` ~1024-1040) was only
  seen as a grep hit. inferred.

## What this means for 'commit to latched'

All of these are **inferred** from the rows above.

1. The `latched` event time is the time of the first LTDC line
   interrupt after the atomic flush armed the event (target sequence is
   count + 1), at one line after the active area ends. It is not the
   moment the shadow registers actually reloaded.
2. Commit to latched therefore includes the wait to the next vblank
   interrupt. Its size is bounded by one refresh period plus the
   commit's own cost, but this page gives no number and measured none.
3. If a commit's flush runs just before the line interrupt, the event
   could be taken at that interrupt and the figure could be short.
   Whether the DRM core's sequence rule (count + 1) prevents this was
   only partly read (`drm_crtc_accurate_vblank_count` not read).
4. Because the event is completed at the line interrupt and the reload
   is requested at vertical blanking (claim 3), the two are close in
   time, but the code does not wait for the reload flag (claim 8), so
   the order between reload and event is not established. inferred.
5. If `drm_crtc_vblank_get` fails (claim 1), the event is sent
   immediately with the current count and time. Then commit to latched
   would be near zero and would not mean a displayed frame. This
   happens when vblank interrupts cannot be enabled, for example when
   the CRTC state is not enabled (claim 5). inferred.
6. Whether a given STM32MP257F-DK kernel runs this code path, and which
   LTDC hardware version the MP25 reports (claim 4 only says
   `HWVER_40100` has shadowing), was **not read**. Linking MP25 to a
   version in the source was not done. not read.

## Not read

- Upstream `v6.6` tag files (network fetch refused). Differences between
  the NXP fork and upstream.
- ST's downstream BSP trees and patches (named only: ST's
  `linux-stm32` kernel tree and the OpenSTLinux/Yocto BSP layers).
- The kernel actually running on the board; its config and device tree.
- `drm_crtc_vblank_helper_get_vblank_timestamp` and
  `drm_crtc_accurate_vblank_count` bodies; `send_vblank_event` body.
- LTDC reference manual behaviour of the reload and the line interrupt.
- `ltdc_crtc_atomic_enable` details beyond the register writes cited,
  the CRC path, the second IRQ's role, and the display-bridge path.
- Any measurement; this page has none.
