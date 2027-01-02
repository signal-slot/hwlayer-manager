# RT1170 eLCDIF: when a new frame buffer is taken, read from source, and how to measure it (2026-12-30)

Host-only source read. Nothing was built or run, and **this page contains no
timing figure from a board**. It concerns the path Zephyr uses by default for
the EVK's MIPI panel: eLCDIF through `display_mcux_elcdif.c`. It serves the
terms `g`, `d` and `c` of
[`precomposition-latch-budget.md`](precomposition-latch-budget.md) §2.

**This is source reading in support of portability and timing evidence only.
It never counts toward M1 to M3 and does not choose the M3-06 third target;
that stays the owner's decision.**

Tags: **read from source** (file and line below), **inferred** (concluded or
computed from those lines, not observed), **not measured**. The reference
manual was not available and is not cited.

Zephyr v4.5.0 (`$ZEPHYR_WORKSPACE`, HEAD `41d10b59730`). Path prefixes:
**Z:** = `zephyr/`, **H:** = `modules/hal/nxp/mcux/mcux-sdk-ng/`,
**D** = `Z:drivers/display/display_mcux_elcdif.c`.

## 1. Short answer

| Question | Answer | Tag |
|---|---|---|
| Register that takes the next buffer | `NEXT_BUF` (offset 0x50); the buffer in use reads back from `CUR_BUF` (0x40). H:`devices/RT/RT1170/periph/PERI_LCDIF.h:181`, `:183` | read from source |
| When the driver writes it | In `display_write`, after any copy, cache clean and PXP pass, then it arms the interrupts and blocks. D:227, D:241-246 | read from source |
| When hardware copies `NEXT_BUF` to `CUR_BUF` | **The source does not say.** No comment in the driver, `fsl_elcdif.h`, `fsl_elcdif.c` or the register header read here states the instant | inferred (absence) |
| Interrupt that reports it | No interrupt is described as reporting the copy. The driver uses `CurFrameDone`, "hardware enters vertical blanking state" (H:`drivers/elcdif/fsl_elcdif.h:104-105`, `:122-123`), and then compares `CUR_BUF` (D:420-421) | read from source |
| What `display_write` waits for | A semaphore given by the ISR when `CurFrameDone` is set **and** `CUR_BUF` equals the queued buffer. D:246, D:420-426 | read from source |

Whether an underflow can leave a stale count behind, so that `display_write`
returns early, is covered in [section 6](#6-can-an-underflow-leave-a-stale-count-behind-2026-12-31).

## 2. The path, step by step

### 2.1 Set-up

| Fact | Where | Tag |
|---|---|---|
| The eLCDIF node is at 0x40804000, IRQ 54, priority 0 | Z:`dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi:399-405` | read from source |
| Init writes the same address to `CUR_BUF` and `NEXT_BUF` | H:`drivers/elcdif/fsl_elcdif.c:150-151` | read from source |
| With `CONFIG_MCUX_ELCDIF_START_ON_INIT` (default y when the driver owns buffers, 2 by default) the controller runs from init, before any `display_write` | D:501-503; Z:`drivers/display/Kconfig.mcux_elcdif:16-43` | read from source |
| Total lines per frame are `vsw + height + vfp + vbp`; the line length is `hfp + hbp + width + hsw` pixel clocks; the vertical wait from VSYNC to data is `vbp + vsw` | H:`drivers/elcdif/fsl_elcdif.c:137-145` | read from source |
| The address is passed to the register unchanged on the cm7: the conversion macro only remaps where `FSL_FEATURE_MEMORY_HAS_ADDRESS_OFFSET` is set, and the RT1176 cm4 features header sets it while the cm7 one does not | H:`drivers/elcdif/fsl_elcdif.h:68-72`; H:`devices/RT/RT1170/MIMXRT1176/MIMXRT1176_cm4_features.h:821` | read from source; identity on cm7 inferred |

### 2.2 `display_write`

| Step | Where | Tag |
|---|---|---|
| A full-screen buffer at (0, 0) is scanned directly: the driver only stores the pointer in `active_fb` | D:104-109 | read from source |
| A partial write needs a driver buffer. If the active buffer is not that one, the **whole** frame is first copied into it, then the rectangle | D:119-148 | read from source |
| With `CONFIG_HAS_MCUX_CACHE` (selected for this SoC, Z:`soc/nxp/imxrt/imxrt11xx/Kconfig:10-14`) the D-cache is cleaned over the **whole** frame, `fb_bytes`, on every call, also for a small partial write | D:151-153 | read from source |
| With the PXP option, the rotation pass runs here and is waited for | D:155-224 | read from source |
| `ELCDIF_SetNextBufferAddr` stores the address in `NEXT_BUF`. It is a single register store | D:227; H:`drivers/elcdif/fsl_elcdif.h:404-409` | read from source |
| Then `CurFrameDone`, VSYNC-edge and TX-FIFO-underflow interrupts are enabled and the caller takes the semaphore with no timeout | D:241-246 | read from source |

### 2.3 The interrupt handler

| Step | Where | Tag |
|---|---|---|
| It reads all status bits and clears all it read | D:418-419 | read from source |
| `CurFrameDone` and `CUR_BUF == active_fb`: it disables the frame-done interrupt and gives the semaphore | D:420-426 | read from source |
| It disables the VSYNC and underflow interrupts after one event each | D:428-433 | read from source |
| It then calls the registered callback for every event flag it read, including a `CurFrameDone` whose `CUR_BUF` did not match | D:435-454 | read from source |
| If `CUR_BUF` does not match, the frame-done interrupt stays enabled and the next one tests again | D:420-427 | inferred |
| The status bit appears to latch whether or not its interrupt is enabled. If so, a `display_write` that comes more than a frame after the previous one takes the interrupt at once; with an unchanged buffer address the test passes and the call returns without waiting for a boundary | D:241-246, D:418-426 | inferred, not measured |

### 2.4 What the source does not settle

- **The copy instant.** It could be the start of vertical blanking (the
  frame-done event), the VSYNC edge, the start of the next active area, or an
  earlier point at which the controller begins to fetch. All four are
  inferred possibilities; none is stated.
- **The order of copy and `CurFrameDone`.** The driver's test (D:420-421)
  succeeds at the first frame-done only if `CUR_BUF` already holds the new
  address when the handler runs. If the copy comes after that event, the test
  succeeds one frame later and `display_write` returns a period late
  (inferred).
- **`CUR_BUF` against the pixels on the wire.** The test reads a register. That
  "latched" means "being scanned", as
  [`rt1170-lcdifv2-source.md`](rt1170-lcdifv2-source.md) §4 puts it, is
  inferred, not measured.
- **The controller's fetch ahead.** Init allows 4 outstanding bus requests
  (H:`drivers/elcdif/fsl_elcdif.c:127`, read from source). How far before a
  line is shown its data is fetched is not stated.

## 3. `g`, `d` and `c` for this path

| Term | What the source gives | What it does not give | Status |
|---|---|---|---|
| `g` (latch window) | The register (`NEXT_BUF`) and that the driver expects the address to appear in `CUR_BUF` by a frame-done event (D:227, D:420-421; read from source) | The copy instant and any duration (§2.4). Relative to the frame-done event, `g` could be negative, that is, a write during blanking could still be taken (inferred) | **not measured**; not stated by source |
| `d` (latch to the engine learning of it) | The chain: interrupt, handler, semaphore, thread wake (D:418-426, D:246; read from source). A backend could instead use the frame-done callback, which runs in the handler (D:435-441; read from source) | Any duration. Whether a whole period is added (§2.4, order of copy and `CurFrameDone`) | **not measured** |
| `c` (blend return to hardware holding the new state) | With the PXP off and a full-screen buffer there is no deferred work: clean (D:152), then the store at D:227 in the caller's thread (read from source). The clean is `m_post`, not `c`, so `c` is the few instructions around it (inferred) | A duration for the call, or for the store to reach the register | **not measured** |

For a budget on this path (inferred): `m_post` through `display_write` is a
clean of the whole frame (D:151-153), not only of the blended rows, and a
partial write adds a whole-frame copy (D:124-132). A backend that writes
`NEXT_BUF` itself would choose its own clean; none exists.

## 4. What `tests/board/rt1170_vsync_probe` already gives

Read from the app's source and README. The README states **host build only, not
run on a board** (2027-01-01), so it has produced no figure.

Names in the "Where" column are in the app's `src/main.c`, except the Kconfig
option.

| It gives, once run | Where | Tag |
|---|---|---|
| The frame period `T` as the mean of the intervals between frame-done callbacks (`CONFIG_VSYNC_PROBE_INTERVALS` of them, 600 by default), after the first `WARMUP` frames (8) are dropped, printed as `mean_ns` on the `VSYNC-PARITY` line, timed with `CYCCNT` | `on_event`, `cycles`, `mean_ns`, `main`, `CONFIG_VSYNC_PROBE_INTERVALS` | read from source |
| The means of the even and of the odd intervals (`even_ns`, `odd_ns` on the same line). If they differ, the log cannot tell whether the frame length changes or the callback is delayed on every second frame. A pattern over three or more frames does not show (README) | `mean_ns`, `main` | read from source; the limits inferred |
| A check that `CYCCNT` counts, the core and LCDIF root clocks, and the candidate period nearer to the mean (`VSYNC-NEAREST`) | `main` (`dwt_cycles_in_1ms_busy_wait`, `core_hz`, `lcdif_hz`, `ns_a`, `ns_b`) | read from source |
| That the public frame-done, VSYNC and underflow events arrive; VSYNC and underflow are only counted | `on_event`, `vsync_events`, `underflow_events` | read from source |
| A way to keep the core out of WFI while waiting | `wait_for_stamps` | read from source |

It does **not** give: the VSYNC edge's position relative to frame-done, any
write of `NEXT_BUF` at a chosen time, any read of `CUR_BUF`, or anything on
`g`, `d` or `c`. Its `writer` thread passes the same buffer, `frame`, to every
`display_write`, so the driver's `CUR_BUF` test cannot tell an old frame from a
new one (inferred).

## 5. Design of the measurement

[`tests/board/rt1170_latch_probe`](../tests/board/rt1170_latch_probe/README.md)
implements this design, with the differences its README lists, and has not been
run on a board. All of what follows is design, and every expectation about the
hardware in it is inferred.

### 5.1 Public API and HAL steps

| Step | Through | Reason |
|---|---|---|
| Device, capabilities, `display_blanking_off` | Zephyr public | |
| Set up two buffers: `display_write(A)`, `display_write(B)`, `display_write(A)` | Zephyr public | Each call cleans its buffer from the D-cache (D:151-153) and returns with the controller on it. The buffers are not written again |
| Frame-done and VSYNC timestamps | Zephyr public `display_register_event_cb`, `in_isr` true (Z:`include/zephyr/drivers/display.h:890-893`; D:368-372) | |
| Keep those interrupts coming: call `ELCDIF_EnableInterrupts` inside the callback | HAL | The driver's handler disables them before it calls the callback (D:420-441), and only `display_write` enables them again (D:241-244) |
| Queue the other buffer at a chosen time: `ELCDIF_SetNextBufferAddr` | HAL | `display_write` cleans the whole frame first and then blocks, so it cannot place the store |
| Read `CUR_BUF`, `NEXT_BUF` | Registers (`base->CUR_BUF`, `base->NEXT_BUF`; no HAL accessor was found) | |
| Which buffer was really sent: `ELCDIF_GetCrcValue` | HAL (`fsl_elcdif.h:474-486`: CRC of the frame sent, read after `CurFrameDone`) | Independent of `CUR_BUF` |

**Starting the interrupt chain.** After the last setup `display_write`
returns, the handler has disabled the frame-done interrupt (D:425; read from
source), and the VSYNC interrupt too if it has seen that flag (D:431-432; read
from source). A callback registered then gets no frame-done event by itself
(inferred). So the order is:

1. The three `display_write` calls, with no callback registered.
2. `display_register_event_cb`, for frame-done and VSYNC.
3. From the thread, one `ELCDIF_EnableInterrupts` with the frame-done and
   VSYNC sources.
4. Discard the callbacks of the first handler entry: they may come from flags
   latched earlier (inferred, §2.3).

Registering before the writes would let the callback re-arm the interrupts
during setup, which can leave the semaphore given, so that a later
`display_write` returns without waiting (inferred).

`base` is `DT_REG_ADDR(DT_NODELABEL(lcdif))`. Use RGB565 and the shield of the
panel on the board. A and B are static full-screen buffers in SDRAM with
clearly different content. The driver's handler may leave its semaphore given
once these re-armed interrupts have run (D:426), so the app must not call
`display_write` during or after the trials and rely on it to wait (inferred).

### 5.2 Times

- `F1`: `CYCCNT` read first thing in the frame-done callback for the boundary
  a trial aims at. `F0` is the one before it.
- `T`: median frame-done interval from the calibration.
- Offset `o`, in **lines** relative to `F1`, negative before it. One line is
  `T / VTOTAL` (`VTOTAL` = 1312 for both RK055 shields,
  [RK055 page](rt1170-rk055-frame-period-source.md) §3-4). The blanking is 32
  lines: VSYNC is expected near +16 and the first data line near +32
  (inferred from §2.1, assuming the order active, front porch, sync, back
  porch).
- The write is scheduled at `F0 + T + o * T / VTOTAL` by busy-waiting on
  `CYCCNT`. The main thread never sleeps (the probe's method).
- `W`: `CYCCNT` read before and after the store, with `irq_lock` around the
  three instructions. The analysis uses the recorded `W`, not the nominal
  offset, because the handler at `F1` can delay a write near `o = 0`.

All times are relative to the callback, which runs some interrupt latency after
the hardware event. To estimate that latency, for 100 frames disable IRQ 54
(`irq_disable`), poll `ELCDIF_GetInterruptStatus` with the frame-done source
enabled, clear the flag after each sighting with
`ELCDIF_ClearInterruptStatus`, and compare the flag's phase modulo `T` with the
callback's phase. Then `irq_enable` again and discard the first callback. If
the flag does not set in this mode, print so and report the figures relative to
the callback.

### 5.3 Calibration

1. 600 frame-done intervals: `T`, min, max.
2. VSYNC-edge time minus the preceding frame-done time: median, min, max.
3. CRC of A and of B, each over 100 frames: must be stable and different. If
   not, stop with `status=fail`.
4. `CUR_BUF` and `NEXT_BUF` read back as the buffer addresses (§2.1).
5. The interrupt latency step of §5.2.

### 5.4 One trial

1. Restore: store A in `NEXT_BUF`, wait 3 frame-done events, check
   `CUR_BUF == A`.
2. At `F0`, compute the target. Busy-wait, then store B and record `W`.
3. Poll `CUR_BUF` until it reads B or 3 periods pass. Record the last time it
   read A (`Clo`) and the first time it read B (`Chi`). The handler's run time
   widens this pair.
4. At `F1`, `F2`, `F3` record the callback time, `CUR_BUF` and the CRC. For
   `o > 0` the `F1` record is taken before the write.

Classification by CRC, where the value at `Fn` belongs to the frame that just
ended:

| Result | CRC at `F1` / `F2` / `F3` | Meaning |
|---|---|---|
| `next` | A / B / B | the write was taken at this boundary |
| `later` | A / A / B | missed it, taken at the following one |
| `never` | A / A / A | not taken within two frames |
| `mixed` | anything else | a frame with a CRC of neither, or B already at `F1` (the address changed during a frame); report, do not average |

The `CUR_BUF` records are compared with the class. A disagreement (B in
`CUR_BUF` but A by CRC in the same frame) is a finding about D:420-421 and is
counted as `disagree`.

### 5.5 Offsets and repeats

- **Pass 1 (coarse), 26 offsets in lines:** -656, -256, -64, -32, -16, -8, -4,
  -2, -1, 0, 1, 2, 4, 8, 14, 15, 16, 17, 18, 24, 30, 31, 32, 33, 40, 64.
  **50 repeats** each, 1300 trials. -656 (half a frame early) is the control:
  it is expected to be `next` every time.
- **Pass 2 (fine):** 9 offsets, evenly spaced in steps of 1/8 of the interval
  from the largest offset that was all `next` to the smallest that had no
  `next`. **100 repeats** each, 900 trials. If pass 1 has no such pair, or
  results are not monotonic in `o`, skip pass 2 and say so.
- Run the offsets round-robin, one trial of each per round, so that drift does
  not line up with an offset.

At 16 to 17 ms per frame and about 7 frames per trial, both passes take a few
minutes (inferred). Keep the boot delay of the other probe apps.

### 5.6 Expected output

Signed times in microseconds relative to `F1`. Values in angle brackets are
placeholders, not results.

```
ELCDIF-BOOT app=rt1170_elcdif_latch starting display drivers
ELCDIF-LATCH v1 board=<target> panel=<compatible> output=<WxH>
ELCDIF-INFO core_hz=<n> lcdif_root_hz=<n> vtotal=<n> line_ns=<n>
ELCDIF-CAL frames=600 t_us_min=<n> t_us_median=<n> t_us_max=<n>
ELCDIF-CAL vsync_after_done_us_min=<n> median=<n> max=<n>
ELCDIF-CAL crc_a=<hex> crc_b=<hex> crc_stable=<0|1> readback_ok=<0|1>
ELCDIF-CAL irq_latency_ns=<n|unavailable>
ELCDIF-TRIAL pass=<1|2> o_lines=<n> rep=<n> w_us=<n> cur_lo_us=<n> cur_hi_us=<n> cur_f1=<A|B> cur_f2=<A|B> class=<next|later|never|mixed>
ELCDIF-OFFSET pass=<1|2> o_lines=<n> n=<n> next=<n> later=<n> never=<n> mixed=<n> disagree=<n> w_us_min=<n> w_us_max=<n>
ELCDIF-RESULT last_all_next_w_us=<n> first_no_next_w_us=<n> cur_change_us_lo=<n> cur_change_us_hi=<n> monotonic=<0|1>
ELCDIF-DONE status=<ok|nopanel|fail>
```

`last_all_next_w_us` is the latest `W` of the last offset at which every trial
was `next`; `first_no_next_w_us` is the earliest `W` of the first offset at
which none was. The latch point lies between them. Measured from the callback,
`g` is `-last_all_next_w_us` (negative if writes after the callback are still
taken). The callback runs the interrupt latency `L` of §5.2 after the hardware
event, so measured from the frame-done event
`g = -(last_all_next_w_us + L)`, with `L` in microseconds. If `L` is
unavailable, report the callback-relative figure and say so.

### 5.7 What the run would and would not settle

It would give (inferred): the latest safe write time (`g`), where `CUR_BUF`
changes relative to frame-done and VSYNC, and whether D:420-421 sees the new
address at the first frame-done, which decides whether this driver adds a
period to `d`.

It would not give: the rest of `d` (handler to engine) or `c` through a
backend, which does not exist; anything about the panel's own refresh or the
glass; or anything for LCDIFv2. Bus load from a concurrent blend may move the
result, so a first run on an idle core says nothing about a loaded one
(inferred).

## 6. Can an underflow leave a stale count behind? (2026-12-31)

**Not determinable from source. The driver does not exclude it.** The path is in
the code. It runs if (a) `CUR_FRAME_DONE_IRQ` can set while its enable bit is
clear and (b) a TX FIFO underflow occurs after `display_write` has returned. The
source read here states neither. Nothing was built or run, and how often either
happens is **not measured**. This section is evidence only, never M1 to M3, and
the M3-06 choice stays with the owner.

Zephyr v4.5.0 (`41d10b59730`), hal_nxp `a8b437ef`, path prefixes as above.
**R** = H:`devices/RT/RT1170/periph/PERI_LCDIF.h`.

### 6.1 Interrupts and the semaphore

| Source | Enabled by | What the handler does when its flag is set | Tag |
|---|---|---|---|
| `CurFrameDone` | each `display_write` (D:242-244) | if `CUR_BUF == active_fb`: disables this interrupt and gives (D:420-426); otherwise nothing, it stays enabled | read from source |
| `TxFifoUnderflow` | the same call | disables this interrupt (D:428-430); no give of its own | read from source |
| `VsyncEdge` | the same call | disables this interrupt (D:431-433); no give of its own | read from source |
| Bus master error, TX FIFO overflow | not enabled by the driver; init writes `CTRL1` with the byte-packing value only (H:`drivers/elcdif/fsl_elcdif.c:125`, `:41-67`) | nothing | read from source |

| Fact | Where | Tag |
|---|---|---|
| The handler reads every pending flag and clears what it read. The read is masked by flag bits, not by enable bits | D:418-419; H:`drivers/elcdif/fsl_elcdif.h:35-37`, `:591-615` | read from source |
| The `CurFrameDone` test looks at the flag and `CUR_BUF` only, not at whether that interrupt is enabled or raised this entry | D:420-421 | read from source |
| The semaphore starts at 0 with limit 1; a give with no waiter stores one count | D:480; Z:`kernel/sem.c:124-127` | read from source |
| The only give is D:426 and the only take is D:246, with no timeout. Nothing resets or drains it | D (whole file) | read from source (absence) |
| Flag and enable are separate bits of `CTRL1`. The register header names the flag values "Interrupt Request Pending" and does not say whether a flag sets while disabled | R:719-747; H:`drivers/elcdif/fsl_elcdif.h:585-601` | read from source (wording and absence) |

### 6.2 The call path

All steps assume (a), and that the interrupt line is raised only by a flag whose
enable is set (both inferred, not measured).

| Step | What happens | Where | Tag |
|---|---|---|---|
| 1 | Write N-1 returns: the handler saw `CurFrameDone` with `CUR_BUF` at its buffer, gave, and disabled frame-done. No underflow has occurred, so the underflow interrupt stays enabled | D:246, D:420-430 | inferred |
| 2 | A later blanking sets `CurFrameDone` again, without an interrupt | - | inferred, not measured |
| 3 | An underflow raises the interrupt. The handler reads both flags. `CUR_BUF` still equals `active_fb`, so it **gives**. Nobody is waiting: count 1 | D:418-430 | inferred, not measured |
| 4 | Write N stores the new address in `active_fb` and `NEXT_BUF`, enables the interrupts, and its take **returns at once** on the old count | D:104-148, D:227, D:241-246 | inferred |
| 5 | Write N's frame-done interrupt is still enabled. When `CUR_BUF` reaches N's buffer the handler gives. Nobody is waiting: count 1 again | D:420-426 | inferred |

A flag left pending from step 2 makes the handler run as soon as D:242-244
enables the interrupts. `CUR_BUF` is then still the old buffer, so that entry
gives nothing and does not prevent step 4 (inferred). The same holds for an
underflow between D:104 and D:227 when the address changes (inferred).

**What the next write does** (inferred):

- **It starts after write N's give** (step 5): it too returns at once, and its
  own give is left for the one after. One underflow can therefore put a caller
  that leaves more than the latch time between writes out of step for many
  calls, with no further underflow.
- **It starts before that give:** the count is 0, so it waits. `active_fb` has
  changed, so write N's give never happens, and the two are in step again. The
  exception is a write that queues the address `CUR_BUF` already holds; §2.3
  covers an unchanged address.

An early return means the buffer the caller or driver writes next may still be
on screen. With two driver buffers, a partial write made before the latch copies
into the one being scanned (D:124-148, D:231). The semaphore does not report
this: `display_write` returns 0 (D:96, D:247).

**Other ways to a spurious give** (inferred, not measured):

- A VSYNC interrupt left enabled after a return fires at the next VSYNC. It
  gives only if its handler entry also finds `CurFrameDone` set, which in the
  usual frame order means the entry was delayed past a following blanking
  (D:420-433).
- An underflow while `display_write` is waiting does not by itself release it:
  the give still needs `CUR_BUF == active_fb` (D:420-421). It can move the
  give to an entry other than the frame-done one.
- Application code that enables these interrupts through the HAL, as the latch
  probe's callback does, causes further gives (§5.1).

If (a) is false, the underflow entry finds no `CurFrameDone` flag after the
give, and the path above does not exist (inferred).

[`rt1170-lcdifv2-source.md`](rt1170-lcdifv2-source.md) §4.1 names this case in
one row of its eLCDIF comparison; its own driver enables a single source, so it
has no underflow path (read from source, Z:`drivers/display/display_mcux_lcdifv2.c:125`,
`:232-242`).

### 6.3 What a board run would show

**`tests/board/rt1170_latch_probe` as written does not test for it** (inferred
from its source, not measured):

- Its only `display_write` calls are three back-to-back ones at set-up
  (`setup_writes`, run by `start_display`, in
  `tests/board/rt1170_latch_probe/src/main.c`). Each is timed and printed as a
  `LATCH-SETUP write=` line, but an early return gives the same return value,
  0. The trials (`run_trial`) store `NEXT_BUF` through the HAL
  (`ELCDIF_SetNextBufferAddr`) and never take the semaphore.
- `underflow_events` is counted in the callback (`on_event`), which
  `start_display` registers after those calls. A count of zero says nothing
  about underflows before that, and a count above zero does not show a stale
  give.
- After those writes, `print_setup_flags` waits `SETUP_WAIT_MS` and prints the
  `CTRL1` flags and enables (`LATCH-SETUP flags`), which is a reading for (a).
- Its latency step (`calibrate_latency`) polls the flag with the eLCDIF
  interrupt disabled in the NVIC, not with the peripheral enable bit cleared on
  purpose, so it is not a test of (a).

The app made for this path is
[`tests/board/rt1170_elcdif_underflow_probe`](../tests/board/rt1170_elcdif_underflow_probe/README.md):
it calls the unmodified driver and records what a board run needs to show it.
Its README states host build only, not run on a board.

Only a board run can show the following (all **not measured**):

- whether (a) holds: after a write returns, wait several frames and read
  `CTRL1`; the frame-done flag set with its enable clear would settle it;
- whether underflows occur with this panel, format and bus load, and when;
- whether step 4 happens: time a `display_write` to a new buffer after such a
  wait with an underflow in it. A return in microseconds when the next blanking
  is far off is the early return.

As a design only (inferred): rather than wait for a real underflow, an app might
set the flag through the `CTRL1` SET alias (R:821) to run the handler. The
header defines the bit; whether the hardware raises the interrupt for a flag set
by software is not stated.
