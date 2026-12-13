# AM62P DSS video-port timing: expected vsyncs per scene (source study)

Date of the study: 2026-11-29. Desk work. No device was used, nothing here is measured, and nothing is `observed`. Every claim carries one of two tags:

- **read from source**: read in a file of this repository (the file is named) or in a document the merged studies cite.
- **inferred**: the author's arithmetic or conclusion. A hypothesis for the board run to test.

The numbers below are what the board report can compare with. They are not results.

## What was read

| Source | Used for |
| --- | --- |
| `tests/board/am62p_r5f/src/scenes.c`, `main.c`, `CMakeLists.txt` | scene order, hold time, how a scene waits for a latch, where the vsync count is printed |
| `backends/twoplane/ce_twoplane.c` | what a vsync does in the backend |
| `docs/am62p-dt-source.md` | pixel clock and size of the panels of the Verdin AM62P overlays |
| `docs/am62p-dss-gobit-source.md` | when a commit latches relative to a frame (GO bit, VFP, VSYNC) |
| `docs/am62p-dss-source.md` | DSS instance, video ports, mode limits |
| `docs/board-test-am62p-r5f.md` | the host run's figures, the `SCENE` and `RESULT` lines |

Not read: the AM62P TRM DSS chapter (the study that cites it could not fetch it, see `docs/am62p-dss-gobit-source.md`), the demo module's DSS driver (`mcui/am62p_dss.h`, in the showcase and not in this repository), and Linux `tidss` timing registers (named below from memory of the driver, not re-read for this study). The merged studies for IRQ bits and limits (`docs/am62p-dss-irq-source.md`, `docs/am62p-dss-limits-source.md`) were not in this tree and are not used.

## 1. Where the vsync count is produced

- **read from source** (`ce_twoplane.c` `vsync_cb`): each call of the backend's vsync callback does `b->vsyncs++`, then `note_latch`, then `port->wake`. `vsyncs` is never reset; it counts from `ce_twoplane_init`, which registers the callback (`hw->set_vsync_callback`), to the end of the run.
- **read from source** (`scenes.c` end of `scenes_run`): the count is printed once, in `RESULT PASS (8 scenes, vsyncs N)` or `RESULT FAIL (... vsyncs N)`. The `SCENE` lines do **not** contain a vsync count, and `SETUP` does not either.
- **inferred**: the report therefore has one measured number, the total N. A per-scene vsync count is not observable from the console as built. The per-scene column below is for reasoning about the total and for a later change that prints the counter (not made here).
- **read from source** (`hw_am62p.c`): the callback is called from the demo driver's vsync interrupt (`vsync_trampoline`). Which interrupt bit the driver unmasks (VSYNC, FRAMEDONE, the even/odd split) is in the showcase driver. **inferred**: the AM62P panels are progressive, so one VSYNC per frame, N equals frames. If the driver counted both VSYNC_EVEN and VSYNC_ODD, or FRAMEDONE as well, N would be a multiple of the frame count. That is an unknown (section 5).
- **read from source** (`docs/am62p-dss-gobit-source.md` b.2): in Linux `tidss`, `VSYNC_EVEN` is bit 1 and `VSYNC_ODD` bit 2 of the VP IRQ map and `FRAMEDONE` bit 0. **inferred**: for a progressive mode one of them fires per frame.

## 2. Scene durations in the C code

- **read from source** (`CMakeLists.txt`, `main.c`): `TEST_HOLD_MS` is 5000 ms by default. `env_hold` is `k_msleep(ms)`.
- **read from source** (`scenes.c` `scene()`): in order: `ce_present`, then (only if the status is `CE_OK`) `wait_presented`, then the `SCENE` line, then `hold(hold_ms)`. So a scene's wall time is: draw time (before `scene()`), present and wait until the engine reports the frame, then 5000 ms of hold.
- **read from source** (`wait_presented`): the wait loop polls the engine and then does `wait_wake(POLL_MS)`, `POLL_MS` = 20 ms, `PRESENT_TIMEOUT_MS` = 1000 ms. `wait_wake` is a `k_sem_take` on a semaphore that the backend gives at every vsync. **inferred**: at 60 Hz (16.7 ms) a vsync gives the semaphore before the 20 ms timeout, so the wait ends at a vsync. At a refresh rate below 50 Hz the 20 ms timeout would fire first and the poll would run between vsyncs; this changes the latency by under a frame, not the total.
- **read from source** (`scene()` for status not `CE_OK`): scenes 6, 7 and 8 are refused by `ce_present` with `CE_ERR_BACKEND_REJECTED`; no wait is made. Their time is the hold only.
- **read from source** (`scenes.c` header comment and the calls): commits per scene are 1, 3, 1, 1, 1, 0, 0, 0 (the board doc's host run shows cumulative counts 1, 4, 5, 6, 7, 7, 7, 7).
- **inferred**: the draw time before scenes 1 to 4 (full-panel fills with `fill_safety` and `fill_app`, then `sys_cache_data_flush_range`) is not bounded by anything read. A 1280 x 800 ARGB8888 fill is 4.1 MB and an RGB565 fill 2.0 MB. It is milliseconds to a few tens of milliseconds on an R5F at several hundred MHz and an uncached or write-through buffer; the figure is a guess and is the main unknown beyond the refresh rate. Scene 2 draws two buffers and scene 3 one; scene 4 one.
- **inferred**: `k_msleep(5000)` sleeps at least 5000 ms, rounded up to the next kernel tick. The Zephyr tick rate of the image was not read (`prj.conf` was not searched for it). Rounding is at most one tick, a few ms at most; negligible against a frame.

## 3. When a commit latches, in frames

- **read from source** (`docs/am62p-dss-gobit-source.md` a, b): in Linux, new settings are taken at VFP with the GO bit cleared at the same time, before the vertical blank interrupt. A GO bit written after VFP latches one frame later.
- **inferred** (same document, board-run item 3): a commit becomes latched at most one vsync after it was made, if GO is set before the VFP of the current frame. The backend notices it at the next vsync callback, or at the end of the commit.
- **read from source** (`ce_twoplane.c` `note_latch`): the backend reports "latched" when `latched_count` reaches the commit's count. The `SCENE` line is printed after `presented`, and the scene's check is `latched == commits`.
- **inferred**: for scenes 1, 3, 4 and 5 (one commit each) the engine reports presented 1 to 2 vsyncs after `ce_present`: the latch at the next frame start, and the callback that runs `note_latch` is that same vsync. Allow 2 because the commit can land just after VFP and the check can need the vsync after.
- **inferred**: scene 2 makes three commits in one `ce_present` (buffer, enable, flip) back to back, so the GO bit is written while it may still read 1 (case c of the GO-bit study). If the three merge into one copy the latch takes 1 to 2 vsyncs and `latched` jumps by 3 only if the driver credits each write; if the driver waits for each GO to clear it takes up to 3 to 4 vsyncs. Which one is not known from sources. A `latched == commits` result is consistent with both.

## 4. The panel and the refresh rate

- **read from source** (`docs/am62p-dt-source.md`, table of overlays): the Verdin AM62P's 10-inch LVDS panels (1280 x 800) have a pixel clock of 68.9 / 71.1 / 73.4 MHz (minimum / typical / maximum) in the overlay's `panel-timing`; the 7-inch DSI panel (1024 x 600) 40.8 / 51.2 / 67.2 MHz; the 1080p dual-channel panel 138.5 MHz at 1920 x 1080. The overlays as read give the clock and the size only. The total width and height (porches and sync) were not recorded in that study.
- **inferred**: refresh rate = pixel clock / (htotal x vtotal), with htotal and vtotal from the mode (the sum of display, front porch, sync, back porch). With the clock alone the rate cannot be computed.
- **inferred** (illustration, not read): if the 1280 x 800 panel has totals 1440 x 823 (an assumption chosen to be typical), then 71.1 MHz / 1 185 120 = 59.99 Hz, 68.9 MHz gives 58.1 Hz and 73.4 MHz gives 61.9 Hz. Likewise 1024 x 600 at 51.2 MHz is about 60 Hz with totals near 1344 x 635 (also an assumption).
- **read from source** (`docs/am62p-dss-gobit-source.md`, `docs/am62p-dt-source.md`): the route is DSS0 VP1 to OLDI on the LVDS overlays, DSS1 VP2 to DSI to a bridge on the DSI overlays. The pixel clock the R5F's DSS driver programs is the driver's own choice. **inferred**: the R5F run uses the same panel mode as Linux only if the showcase driver takes the same totals; the study did not read it.
- **inferred** (names from memory of `tidss_dispc.c`, not re-read): a board-side read of `DISPC_VP_TIMING_H`, `DISPC_VP_TIMING_V` (porch and sync fields) and the pixel clock of the VP gives htotal, vtotal and f. The `am62p-dss-regs` dump tool of this repository is the place the report would get them from once the board is read; this study does not check which registers it parses.

## 5. Expected vsyncs

Let f be the refresh rate in Hz and T_total the time between the callback being registered and the `RESULT` line.

- **inferred**: T_total = 8 x hold + sum of the present waits of scenes 1 to 5 + the draw times of scenes 1 to 4 + the setup and the output-enable time that falls after `ce_twoplane_init`. The first term is 40.000 s at the default hold.
- **inferred**: N = f x T_total, plus or minus one from where the first and last frame start fall.

### 5.1 One hold

| Refresh rate f | vsyncs in one 5000 ms hold | in eight holds (40 s) (inferred) |
| --- | --- | --- |
| 50 Hz | 250 | 2000 (inferred) |
| 58.1 Hz (68.9 MHz example above) | 290.5 | 2324 (inferred) |
| 59.94 Hz | 299.7 | 2397.6 (inferred) |
| 59.99 Hz (71.1 MHz example above) | 299.95 | 2399.6 (inferred) |
| 60 Hz | 300 | 2400 (inferred) |
| 61.9 Hz (73.4 MHz example above) | 309.5 | 2476 (inferred) |
| 75 Hz | 375 | 3000 (inferred) |

All values **inferred**: 5 s times f, and 40 s times f.

### 5.2 Per scene, at 60 Hz, for the total (inferred)

The per-scene vsync count is not printed (section 1). The column "vsyncs in the scene" is what the scene adds to `vsyncs` if the counter were read before the scene's `ce_present` and after its hold. Draw time is before `ce_present` of the same scene and is counted in the previous scene's tail (the counter is read after the previous hold), so it is shown separately.

| Scene | Name | Commits | Present wait, vsyncs | Hold | Vsyncs in the scene at 60 Hz (excl. draw) | Draw before it (inferred) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | safety-only | 1 | 1 to 2 | 5000 ms | 301 to 302 | one 4.1 MB fill (B) (inferred) |
| 2 | app-under-safety | 3 | 1 to 2 if merged, up to 3 to 4 if not | 5000 ms | 301 to 304 | two fills (A, 2.0 MB blue frame) (inferred) |
| 3 | app-replaced | 1 | 1 to 2 | 5000 ms | 301 to 302 | one RGB565 fill (inferred) |
| 4 | safety-flipped | 1 | 1 to 2 | 5000 ms | 301 to 302 | one ARGB8888 fill (B again) (inferred) |
| 5 | app-off | 1 | 1 to 2 | 5000 ms | 301 to 302 | none (inferred) |
| 6 | refused-no-safety | 0 | 0 (no wait) | 5000 ms | 300 | none (inferred) |
| 7 | refused-blank | 0 | 0 | 5000 ms | 300 | none (inferred) |
| 8 | refused-foreign-safety | 0 | 0 | 5000 ms | 300 | none (inferred) |
| | Sum | 7 | 5 to 11 | 40 s | 2405 to 2414 | 5 fills |

All **inferred**. The sum adds 0 to 1 vsync of boundary uncertainty per scene that is not shown. At other rates multiply the hold column by f / 60 and keep the present-wait column (it is in frames, not seconds).

Draw time adds f x t_draw: at 60 Hz, 0.06 vsync per millisecond. For example 5 fills of 10 ms each add 3 vsyncs; of 30 ms each, 9. (inferred)

### 5.3 The number the report compares

| Quantity | Expected at 60 Hz, hold 5000 ms (inferred) | Tag |
| --- | --- | --- |
| `vsyncs N` in `RESULT` | 2405 to 2414 plus f x (total draw time) plus a few for setup after init; use 2400 to 2440 as the first window | **inferred** |
| N / f | 40.0 s plus 0.1 to 0.7 s | **inferred** |
| Implied f from the report: f = N / (wall time from the first to the last line) | equals the panel mode's f within the clock error | **inferred** |
| `commits` and `latched` after each scene | 1, 4, 5, 6, 7, 7, 7, 7 for both, equal | **read from source** (the board doc's host run) and **inferred** for the board |
| vsyncs during a scene with no commit that is pending (scenes 6 to 8 holds, and every hold after its latch) | f x hold; `latched` does not change | **inferred** from `note_latch` (nothing pending, nothing to credit) |

The window 2400 to 2440 (inferred) is a proposal, not a pass criterion: the lower edge is 40 s at 60 Hz, the upper edge allows about 0.7 s of draw, setup and present waits. If f is not 60 Hz, scale both edges by f / 60. A result far outside the scaled window means one of the unknowns below, not a defect of the backend by itself.

The host run's `vsyncs 61` in `docs/board-test-am62p-r5f.md` comes from a fake panel that gives a frame start every 16 ms (read from source) of a held scene with holds of 100 ms (`host/fake_panel` and `hold_ms = 100` in the host test) and is **not** comparable with the board's figure.

## 6. Unknown until the board run

1. The panel mode (htotal, vtotal, pixel clock) the R5F's DSS driver programs, and so f. The overlays give the clock and size only. The `SETUP` line prints the panel size, not the refresh rate; f must come from a register read or from Linux's view of the mode before the R5F takes the display. Neither is in the console as built.
2. Which interrupt the demo driver counts as a vsync, and whether it counts one per frame (section 1).
3. Whether the DSS interrupt is already enabled when `ce_twoplane_init` registers the callback, and when the output is enabled relative to it: `main.c` calls `am62p_dss_output_enable` before `scenes_run`, so the first frames after the output starts may fall before or after `vsyncs` starts to count (a few vsyncs at most; the time between the two calls was not bounded).
4. Draw and cache-flush time per fill (section 2).
5. Whether the three commits of scene 2 merge (section 3), which moves scene 2's wait between 1 and 4 vsyncs (inferred) and nothing else.
6. Whether a layer disable in scene 5 raises `SYNC_LOST` (advisory i2097, in `docs/am62p-dss-gobit-source.md` c). **inferred**: a missing frame or a blank frame in scene 5 does not stop the vsync interrupt, so N would not change; this was not read anywhere and the board run is the test.
7. The kernel tick rate of the image (rounding of `k_msleep`), and the R5F clock; the error of both is far below one vsync over 40 s and is listed only for completeness.
8. The actual `TEST_HOLD_MS` of the built image, if the build passed another value. The table assumes the default.

## 7. For the board report

- Record f as `N / (time from the first to the last console line)` only if the lines are time-stamped; the trace buffer's lines are not (this study did not read that it has time stamps). Otherwise take f from the register read.
- State the hold used and the draw time guess when comparing N with the window.
- Report the refused scenes' vsyncs as no more than the hold's: nothing to latch.
- If N is a clean multiple of the expected value (2x or 3x), suspect section 1 (the driver counts more than one interrupt per frame) before the panel mode.
