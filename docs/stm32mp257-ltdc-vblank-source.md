# STM32MP257 LTDC: vblank, page-flip event and shadow-register reload, read from source

Status: **read from source, 2026-11-29.** No board was accessed. **No timing in this document is measured**: every timing is marked `not measured`. It is a baseline for reasoning about `Stm32Ltdc` commit timing (SoW §5.4, §10) and for reading later board traces.

This note goes deeper on one path than [stm32mp257-ltdc-sync-source.md](stm32mp257-ltdc-sync-source.md) (which has line numbers and an ST-versus-mainline table). It adds the DRM core side (commit tracking, `flip_done`, the stall checks) and the question "how many frames can a commit take".

## Sources (public only)

| Tree | Commit | Files read |
|---|---|---|
| ST, `STMicroelectronics/linux`, branch `v6.18-stm32mp` | `3056405e0479330b0889c2a971452bfd10014b70` (tip resolved through the GitHub commits API on 2026-11-29; the files were fetched by branch name in the same session) | `drivers/gpu/drm/stm/ltdc.c`, `drivers/gpu/drm/stm/drv.c` |
| Mainline, `torvalds/linux`, tag `v6.18` | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (Linux 6.18, 2025-11-30) | `drivers/gpu/drm/stm/ltdc.c`, `drivers/gpu/drm/stm/drv.c`, `drivers/gpu/drm/drm_atomic_helper.c`, `drivers/gpu/drm/drm_vblank.c`, `drivers/gpu/drm/drm_atomic_uapi.c` |

URLs (commit-pinned):

- https://raw.githubusercontent.com/STMicroelectronics/linux/3056405e0479330b0889c2a971452bfd10014b70/drivers/gpu/drm/stm/ltdc.c
- https://raw.githubusercontent.com/STMicroelectronics/linux/3056405e0479330b0889c2a971452bfd10014b70/drivers/gpu/drm/stm/drv.c
- https://raw.githubusercontent.com/torvalds/linux/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/drivers/gpu/drm/stm/ltdc.c
- https://raw.githubusercontent.com/torvalds/linux/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/drivers/gpu/drm/drm_atomic_helper.c
- https://raw.githubusercontent.com/torvalds/linux/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/drivers/gpu/drm/drm_vblank.c

Method and limits of the reading:

- The files were read through a web fetch tool, not a local checkout. Long files came in several pieces. The function bodies below were taken from the returned raw text. The tool's own summaries were wrong in places and were ignored.
- Because of that, citations are by **file, function and commit**, not by line number. Line numbers for the same commits are in the sync note.
- ST's `ltdc.c` has no `ltdc_crtc_mode_set_nofb`. Timing registers and `LTDC_LIPCR` are written inside `ltdc_crtc_atomic_enable` there. Mainline still has `ltdc_crtc_mode_set_nofb`.
- Not read in this pass: `drm_atomic_helper_wait_for_vblanks`, `drm_update_vblank_count`, `drm_atomic_commit` / `drm_atomic_nonblocking_commit` (`drm_atomic.c`), the tail of the `drm_mode_atomic_ioctl` flag handling (the fetch was cut inside it), the STM32MP25 reference manual (RM0457). Rows that need them say `not read`.

Tags: `read from source` = the statement is in the code of the commit named in the row. `inferred` = reasoned from code that was read, not stated in it. `not read` = needs a file or document not read. `not measured` = a timing; nothing here was timed.

## 1. The path, step by step

| # | Step | Where (file, function, commit) | Tag |
|---|---|---|---|
| 1 | The core runs `drm_atomic_helper_commit`. For a non-async state it calls `drm_atomic_helper_setup_commit(state, nonblock)`, then `drm_atomic_helper_prepare_planes`, then (blocking only) `drm_atomic_helper_wait_for_fences`, then `drm_atomic_helper_swap_state`. A nonblocking commit then runs `commit_tail` on `system_unbound_wq`; a blocking one runs it in the caller. | `drm_atomic_helper.c`, `drm_atomic_helper_commit`, `7d0a66e4` | read from source |
| 2 | The driver sets `.atomic_commit = drm_atomic_helper_commit`, so the generic helper above is the driver's commit entry. | `drv.c`, `drv_mode_config_funcs`, `3056405e` and `7d0a66e4` | read from source |
| 3 | `commit_tail` waits for fences again (`drm_atomic_helper_wait_for_fences(dev, state, false)`), then for the previous commits' `hw_done` (`drm_atomic_helper_wait_for_dependencies`), then calls the driver's `atomic_commit_tail`. | `drm_atomic_helper.c`, `commit_tail`, `7d0a66e4` | read from source |
| 4 | The ST tree sets `atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`. Order there: modeset disables, modeset enables, `commit_planes(..., DRM_PLANE_COMMIT_ACTIVE_ONLY)`, `fake_vblank`, `commit_hw_done`, `wait_for_vblanks`, `cleanup_planes`. Mainline `drv.c` sets no tail, so it uses `drm_atomic_helper_commit_tail` (planes before modeset enables, no active-only flag). | `drv.c`, `drv_mode_config_helpers`, `3056405e`; `drm_atomic_helper.c`, `drm_atomic_helper_commit_tail_rpm`, `drm_atomic_helper_commit_tail`, `7d0a66e4` | read from source |
| 5 | `drm_atomic_helper_commit_planes` calls `atomic_begin`, then each plane's `atomic_disable` or `atomic_update` (plus `atomic_enable` when a plane is being enabled), then the CRTC's `atomic_flush`. Plane register writes therefore come before `ltdc_crtc_atomic_flush`. | `drm_atomic_helper.c`, `drm_atomic_helper_commit_planes`, `7d0a66e4` | read from source |
| 6 | **MP25 class (`plane_reg_shadow == true`, HW versions 0x040100 and 0x040101).** Each plane writes its own reload register as part of the update: `regmap_write_bits(LTDC_L1RCR + lofs, LXRCR_IMR \| LXRCR_VBR \| LXRCR_GRMSK, LXRCR_VBR)`, commented "update plane at next vblank". ST does this at the end of `ltdc_plane_update` and in `ltdc_plane_atomic_disable`; mainline does it in `ltdc_plane_atomic_update` and `ltdc_plane_atomic_disable`. | `ltdc.c`, `ltdc_plane_update` / `ltdc_plane_atomic_disable` (ST `3056405e`); `ltdc_plane_atomic_update` / `ltdc_plane_atomic_disable` (mainline `7d0a66e4`) | read from source |
| 7 | The value written is `LXRCR_VBR` only (vertical-blanking reload). The mask includes `LXRCR_IMR` and `LXRCR_GRMSK`, so both are written as 0. `GRMSK` is only ever cleared in this file. Its meaning is by name only ("Global (centralized) Reload MaSKed"); no text here says what a cleared bit does in hardware. | `ltdc.c` defines `LXRCR_*` and the writes above, both trees | read from source (effect of GRMSK: not read) |
| 8 | **Older IP (`plane_reg_shadow == false`).** `ltdc_crtc_atomic_flush` sets `SRCR_VBR` in `LTDC_SRCR` ("update planes at next vblank"). On MP25 class this branch is not taken; `atomic_flush` writes no reload bit. | `ltdc.c`, `ltdc_crtc_atomic_flush`, both trees | read from source |
| 9 | Immediate reload (`IMR`) is used only on the way off: in ST `ltdc_crtc_atomic_enable` (when the pipe is already powered, before reprogramming) and `ltdc_crtc_atomic_disable`, per layer through `LTDC_L1RCR` on shadow hardware, or `SRCR_IMR` on older IP. Mainline uses `SRCR_IMR` in `atomic_disable` for the older IP only. | `ltdc.c`, `ltdc_crtc_atomic_enable`, `ltdc_crtc_atomic_disable`, ST `3056405e`; mainline `7d0a66e4` | read from source |
| 10 | The line interrupt is placed one line after the end of the active area: `regmap_write(LTDC_LIPCR, accum_act_h + 1)`. ST does this in `ltdc_crtc_atomic_enable`, mainline in `ltdc_crtc_mode_set_nofb`. It is the only `LTDC_LIPCR` write in either file. `GC1R_LNIP` is defined and unused. | `ltdc.c`, both trees | read from source |
| 11 | `ltdc_crtc_enable_vblank` sets `IER_LIE` (the line interrupt) and returns `-EPERM` if `crtc->state->enable` is false. ST also sets `vblank_active = true`. `IER_RRIE` (register-reload interrupt) is defined but never enabled and `ISR_RRIF` is never tested. | `ltdc.c`, `ltdc_crtc_enable_vblank`, both trees; defines | read from source |
| 12 | `ltdc_crtc_atomic_flush`: if the new CRTC state carries an event, take it (`crtc->state->event = NULL`), then under `event_lock`: `drm_crtc_vblank_get(crtc) == 0` arms it with `drm_crtc_arm_vblank_event`; otherwise `drm_crtc_send_vblank_event` sends it at once. | `ltdc.c`, `ltdc_crtc_atomic_flush`, both trees | read from source |
| 13 | `drm_crtc_arm_vblank_event` stores `e->sequence = drm_crtc_accurate_vblank_count(crtc) + 1` and queues the event on `dev->vblank_event_list`. | `drm_vblank.c`, `drm_crtc_arm_vblank_event`, `7d0a66e4` | read from source |
| 14 | Hard IRQ `ltdc_irq`: reads `LTDC_ISR` into `ldev->irq_status`, writes the same value to `LTDC_ICR`, returns `IRQ_WAKE_THREAD`. Registered with `devm_request_threaded_irq(..., ltdc_irq, ltdc_irq_thread, IRQF_ONESHOT, ...)`, once per IRQ line (`nb_irq` lines). | `ltdc.c`, `ltdc_irq`, `ltdc_load`, both trees | read from source |
| 15 | Threaded handler `ltdc_irq_thread`: if `ISR_LIF` is set, call `drm_crtc_handle_vblank(crtc)` (ST: only if `vblank_active`). Error flags only bump counters (`transfer_err`, `fifo_err`, `fifo_warn`, and in ST `fifo_rot`). | `ltdc.c`, `ltdc_irq_thread`, both trees | read from source |
| 16 | `drm_crtc_handle_vblank` -> `drm_handle_vblank`: returns `false` if `vblank->enabled` is false; else updates the vblank count, wakes waiters, and `drm_handle_vblank_events` sends every queued event on this pipe whose `e->sequence` has passed (`drm_vblank_passed(seq, e->sequence)`) through `send_vblank_event`. | `drm_vblank.c`, `drm_handle_vblank`, `drm_handle_vblank_events`, `send_vblank_event`, `7d0a66e4` | read from source |
| 17 | `send_vblank_event` ends in `drm_send_event_timestamp_locked`. The event's `completion` (set in `drm_atomic_helper_setup_commit` to `&commit->flip_done`) is completed there. So `flip_done` completes when the event is sent, which for LTDC is inside the threaded line-interrupt handler. | `drm_vblank.c`, `send_vblank_event`; `drm_atomic_helper.c`, `drm_atomic_helper_setup_commit`, `7d0a66e4` | `send_vblank_event` and `setup_commit` read; the completion firing inside `drm_send_event_timestamp_locked` is inferred (that function was not read) |

## 2. Where the pixels change versus where the event fires

| Question | Answer | Tag |
|---|---|---|
| Does the driver ever signal "reload done"? | No. `IER_RRIE` / `ISR_RRIF` exist but are unused. The event is tied to the line interrupt, not to a reload-done interrupt. The driver therefore does not know when a reload happened; it only knows a line interrupt occurred. | read from source |
| Is the line interrupt at the start of vertical blanking? | `LTDC_LIPCR = accum_act_h + 1`, where `accum_act_h = vtotal - vsync_start - 1 + vdisplay` in the driver's own arithmetic. That is the first line after the active area, i.e. the start of the vertical front porch. | read from source (arithmetic of `ltdc_crtc_atomic_enable` / `ltdc_crtc_mode_set_nofb`); the "first line after active" reading is inferred from `LIPCR` semantics, which the reference manual defines and which was not read |
| At which line does a `VBR` reload latch? | Not stated in the driver. The comments say only "at next vblank". Whether the latch happens before, at or after the line the line interrupt fires on is a hardware fact in the reference manual. | not read |
| So is the event before or after the new picture is on the wire? | Unknown from source. If the reload latches at or before the line interrupt line, the event follows the latch. If it latches later in the blanking period, the event can fire before the latch, and the new picture is scanned out one frame after the event. This is the main thing a board trace has to settle. | inferred; not measured |
| Can the event be one frame early or late relative to the register write? | The `drm_crtc_arm_vblank_event` kerneldoc (same commit) warns that a vblank between the hardware commit and the arm call makes the event go one frame late, and says safe use needs a way to hold off the vblank. The LTDC code has no such hold-off: it writes `L1RCR` in `atomic_update` and arms in `atomic_flush` with no lock against the line interrupt. A line interrupt that falls between the two can make the event one frame late for a latch that already happened. | read from source (kerneldoc and absence of hold-off); the effect on LTDC is inferred |
| Is the vblank count exact when the event is armed? | `drm_crtc_arm_vblank_event` uses `drm_crtc_accurate_vblank_count`. The vblank count is advanced in the threaded handler, so the IRQ thread wake-up delay lies between the hardware line and the count. `get_vblank_timestamp = drm_crtc_vblank_helper_get_vblank_timestamp` with the driver's `get_scanout_position` (reads `LTDC_CPSR`, `LTDC_BPCR`, `LTDC_AWCR`, `LTDC_TWCR`) is there to correct for this. How `drm_crtc_accurate_vblank_count` uses it was not read (`drm_update_vblank_count`). | read from source (hooks); the correction itself: not read |

## 3. How many frames can a commit take to appear

All durations are in frame periods of the active mode. One frame period is `htotal * vtotal / pixel clock` of the mode. For example a nominal 1920x1080 mode at 60 Hz has a frame period of about 16.7 ms; this is arithmetic on the nominal mode, `not measured` on the board.

| Case | Frames from the plane register write to the new picture | Tag |
|---|---|---|
| A. The write lands before this frame's reload point. | The new picture appears at that reload, so at most one frame period after the write. Event: at the next line interrupt after arming. Timing: `not measured`. | inferred from the `VBR` comment and the arm/IRQ code; reload point not read |
| B. The write lands after this frame's reload point. | The new picture appears one reload later: between one and two frame periods after the write. Timing: `not measured`. | inferred |
| C. Several writes in one commit. | MP25 class: each plane writes its own `L1RCR` with `VBR`. All writes happen in one `commit_planes` call, so they normally precede the same reload, but nothing in the driver makes the reload atomic across layers. If the commit's writes straddle the reload point, one layer can appear a frame before another. The probability and the real window are `not measured`. Older IP: one global `SRCR_VBR` after all plane updates gives one reload for all. | read from source (per-layer writes, global write on older IP); straddle risk inferred |
| D. Planes not touched by the commit. | A plane that is not updated gets no `L1RCR` write in that commit, so it is not reloaded by it. A CRTC-only change (for example the CLUT; mainline `atomic_flush` calls `ltdc_crtc_update_clut`, the ST `atomic_flush` read here does not) has no reload write on MP25 class in the ST code read here. Whether this matters for a backend depends on which CRTC properties are used; not read. | read from source; consequence inferred |
| E. Commit work before the register write. | The write happens in `commit_tail` after the fence waits and after the previous commits' `hw_done`. The driver does not bound that wait. For a nonblocking commit it also includes the work-queue start delay. All of this is added in front of cases A and B. | read from source (`commit_tail`); duration `not measured` |
| F. Modeset commit. | Different path: the ST tail runs modeset enables before planes. `ltdc_crtc_atomic_enable` powers the pipe, reprograms the timing registers, sets `GCR_LTDCEN`, and `drm_crtc_vblank_on`. Plane updates for a disabled pipe return early (`pm_runtime_active` test). Time to a first stable picture, including the connector chain (DSI host, ADV7535), is `not measured` and is outside this driver. | read from source; duration `not measured` |
| G. 90-degree plane rotation (ST). | A review note from the fetch says `ltdc_plane_update` clears `GCR_LTDCEN`, waits two frames with `mdelay`, then sets `IER_FURIE` and `GCR_ROTEN`. This was reported by the fetch tool as a summary, not quoted. If it is right, a rotation change blocks the commit thread for about two frame periods. **Re-read before relying on it.** | read from source (not quoted; second-hand), `not measured` |

Summary for a reader in a hurry: from source, one flip is expected to appear within one to two frame periods of the register write, plus the commit-tail delay of case E. The event is generated at the line interrupt and is not a measured proof that the picture has latched. `not measured`.

## 4. Commit tracking and blocking

| Finding | Where | Tag |
|---|---|---|
| Every CRTC in a commit gets a `drm_crtc_commit` with three completions: `flip_done`, `hw_done`, `cleanup_done`. If the CRTC is off before and after, `flip_done` is completed at once. | `drm_atomic_helper.c`, `init_commit`, `drm_atomic_helper_setup_commit` | read from source |
| If the commit has no user event, `setup_commit` allocates one so that `flip_done` still depends on the vblank event. So even a commit that did not ask for `DRM_MODE_PAGE_FLIP_EVENT` has its `flip_done` completed by the same line-interrupt path. | `drm_atomic_helper_setup_commit` | read from source |
| `hw_done` is completed by `drm_atomic_helper_commit_hw_done` after the planes and CRTC are programmed, before the wait for the vblank. `cleanup_done` is completed at the very end of `commit_tail`. | `drm_atomic_helper.c`, `drm_atomic_helper_commit_hw_done`, `drm_atomic_helper_commit_cleanup_done`, `commit_tail` | read from source |
| **A nonblocking commit returns `-EBUSY`** if the previous commit on the same CRTC has not completed `flip_done` (`stall_checks`: `!completed && nonblock`). The same test applies to each connector and each plane whose old state has a commit. So userspace cannot queue a second nonblocking commit until the first flip event was sent. At most one flip per CRTC is in flight. | `drm_atomic_helper.c`, `stall_checks`, `drm_atomic_helper_setup_commit` | read from source |
| A commit also waits on `cleanup_done` of the **second** previous commit, with an interruptible wait and a 10 s timeout (`drm_err` on timeout). The comment says this keeps triple buffering from stalling. So the ioctl of a "nonblocking" commit can still block in `stall_checks` when the commit two back has not finished its cleanup. | `stall_checks` | read from source; how often this blocks: `not measured` |
| `drm_atomic_helper_wait_for_flip_done` waits on `flip_done` with a 10 s timeout and logs `flip_done timed out`. The LTDC code does not call it; a driver tail that does would show a stuck line interrupt as that log. `drm_atomic_helper_commit_tail_rpm` as read does not call it; it calls `wait_for_vblanks`, which was not read. | `drm_atomic_helper_wait_for_flip_done`, `drm_atomic_helper_commit_tail_rpm` | read from source; `wait_for_vblanks` body: not read |
| The driver offers neither async page flips nor `prepare_fb`/fence code of its own. `ltdc_plane_helper_funcs` has `atomic_check`, `atomic_update`, `atomic_disable` and (ST) `atomic_enable`. With no `prepare_fb`, `drm_atomic_helper_prepare_planes` calls `drm_gem_plane_helper_prepare_fb` because `DRIVER_GEM` is set. That resolves the open point in the sync note. In-fences are waited for before the register write (`wait_for_fences`), so a late GPU fence delays the commit, not the display. | `drm_atomic_helper.c`, `drm_atomic_helper_prepare_planes`, `drm_atomic_helper_wait_for_fences`; `ltdc.c`, `ltdc_plane_helper_funcs`; `drv.c` | read from source |
| `DRM_MODE_ATOMIC_NONBLOCK` is turned into the `nonblock` argument of `drm_atomic_helper_commit` by the core. The ioctl code that does this (`drm_atomic_uapi.c`, `drm_mode_atomic_ioctl` tail, and `drm_atomic.c`) was not fully read. | n/a | not read |
| Async (tearing) flips: no `atomic_async_check` / `atomic_async_update` in either `ltdc.c`, no `async_page_flip` in the mode-config setup of `drv.c` as quoted. `drm_atomic_helper_commit` has an async branch, which the LTDC driver cannot enter. | `drv.c`, `drv_load`; `drm_atomic_helper_commit` | read from source (re-confirmed only on the `drv.c` excerpts of this pass; the full grep is in the sync note) |
| The CRTC-off path flushes the event: in `ltdc_crtc_atomic_disable` (ST), an event still in `crtc->state->event` on an inactive CRTC is sent at once. `drm_crtc_vblank_off` also sends every queued vblank event on that pipe ("Sending premature vblank event on disable"). So a flip pending when the pipe is turned off completes without a real vblank. | `ltdc.c`, `ltdc_crtc_atomic_disable` (ST); `drm_vblank.c`, `drm_crtc_vblank_off` | read from source |
| If `drm_crtc_vblank_get` fails in `atomic_flush` (vblank not enabled, for example because `enable_vblank` returned `-EPERM`), the event is sent immediately, before the picture has latched. | `ltdc_crtc_atomic_flush`; `drm_vblank_get`; `ltdc_crtc_enable_vblank` | read from source |

## 5. What limits any timing claim

| Limit | Why | Tag |
|---|---|---|
| Event is software, not a hardware latch signal. | The only vblank source is the line interrupt at `LIPCR`. The reload-done interrupt is unused. A trace of event times shows line-interrupt times, not scan-out of the new data. | read from source |
| Where the `VBR` reload latches is not in the driver. | The reference manual defines it. It was not read. Until it is, "event after latch" is an assumption. | not read |
| Threaded IRQ. | The event is sent from `ltdc_irq_thread`. Event time stamps include scheduling delay unless the scanout-position helper corrects them. The correction was not read. | read from source (threaded handler); correction not read |
| Shared `irq_status` field and several IRQ lines. | `ldev->irq_status` is a single field written by the hard handler, and the same handler pair is registered for each of `nb_irq` lines (2 on the 0x0401xx versions, from `ltdc_get_caps`). A second hard handler could overwrite the status before the thread reads it. `IRQF_ONESHOT` is per line. Whether the MP25 really routes the line interrupt to more than one of these lines was not read. | read from source (field, loop); race inferred |
| Mainline and ST differ. | ST checks `vblank_active` in the thread, sends a leftover event in `atomic_disable`, uses the commit-tail `_rpm` variant, programs timings in `atomic_enable`. Mainline does none of these. A claim for one tree is not a claim for the board kernel until its source is read. | read from source |
| The board kernel is not these commits. | The tested board runs a Torizon kernel whose exact tree is not what was read here. Pins in this note are the public ST branch tip and mainline v6.18. A backported fix or a different ST revision can change the path. | inferred |
| Display chain. | Everything after the LTDC pixel output (DSI host, ADV7535, panel or HDMI sink) can add latency or hold off a picture. None of it is in this note; see [stm32mp257-ltdc-board.md](stm32mp257-ltdc-board.md) for the recorded topology. | n/a |
| Compositor behaviour. | A client that waits for the event before the next commit is limited by `stall_checks` to one flip per frame period. A client that does not wait gets `-EBUSY`. Real frame pacing depends on the client. | read from source (`stall_checks`) |
| Fence waits are unbounded here. | `dma_fence_wait` in `drm_atomic_helper_wait_for_fences` has no timeout in the code read. | read from source |
| The model used here (line interrupt + VBR) was not exercised. | No trace, no `drm.debug`, no oscilloscope. | not measured |

## 6. What a later board run would have to measure

Nothing below was done; these are the questions this reading leaves open, and the measurements that would answer each. All are `not measured`.

1. Event time against the real scan-out of a changed frame: for example a plane toggled between two pictures and a camera or CRC (see [stm32mp257-ltdc-crc-source.md](stm32mp257-ltdc-crc-source.md)) to find the first frame that shows it, compared with the event's frame sequence number.
2. The spread of the event sequence number between the commit and the change on screen (does the event ever lead the picture by one frame, section 2).
3. The rate of `-EBUSY` on nonblocking commits at full frame rate (section 4).
4. The latency of the commit tail before the register write (case E).
5. The reference-manual statement of where `VBR` latches relative to `LIPCR`, which could turn section 2 from inferred to read.

## Not claimed

- No timing value, jitter, latency or frame count measured on any board.
- No claim that the board kernel matches either pinned tree.
- No claim about hardware behaviour that is only in the reference manual.
- No change to the `Stm32Ltdc` profile or to any code is proposed here.
