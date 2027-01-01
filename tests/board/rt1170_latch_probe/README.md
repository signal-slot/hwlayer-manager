# When the RT1170's eLCDIF takes a new frame buffer (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. It stores a
new frame buffer address in the eLCDIF's `NEXT_BUF` at chosen times around a
frame boundary and counts how often the address was taken at that boundary and
how often one frame later. It implements the design in §5 of
[`docs/rt1170-elcdif-latch-source.md`](../../../docs/rt1170-elcdif-latch-source.md)
("the page"), for the term `g` of
[`docs/precomposition-latch-budget.md`](../../../docs/precomposition-latch-budget.md).

**Status: host build only, not run on a board** (2026-12-30). **Nothing is
measured yet**, and that includes the `LATCH-SETUP` lines added on 2026-12-31
and the `LATCH-SEQ` and `LATCH-PARITY` lines added on 2027-01-01; no number in
this file is a board figure.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target; that stays the owner's decision. There
is no LCDIFv2 code and no display backend for the engine here.

## Does it need a panel?

**No, as far as the source shows (inferred, not tried on a board).** Every
quantity comes from the eLCDIF's registers and interrupts, and the panel is
only written to, never read
([`../rt1170_vsync_probe`](../rt1170_vsync_probe/README.md), "Build"). A build
always needs a panel *shield*, because the display timings come from it. With a
panel attached, use the shield that matches its label.

The two buffers are inverses of each other and swap several times a second:
**an attached panel flickers strongly** during the run.

## Build

Needs a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`) and the Zephyr SDK with `arm-zephyr-eabi`. Both
board revisions, from the repository root:

```sh
sh scripts/build-rt1170-apps.sh --app rt1170_latch_probe
```

Or one at a time from the workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>`
the repository root:

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/latch_B <repo>/tests/board/rt1170_latch_probe
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/latch_A <repo>/tests/board/rt1170_latch_probe
```

Without `--shield`, `CMakeLists.txt` selects `rk055hdmipi4ma0`. For the older
panel add `--shield rk055hdmipi4m`. The header line names the panel controller
that was built in.

| Option (`-- -DCONFIG_...=...`) | Default | Meaning |
|---|---|---|
| `CONFIG_LATCH_PROBE_COARSE_REPEATS` | 50 | Trials per offset in pass 1 (26 offsets) |
| `CONFIG_LATCH_PROBE_FINE_REPEATS` | 100 | Trials per offset in pass 2 (9 offsets) |
| `CONFIG_LATCH_PROBE_PRINT_TRIALS` | y | One `LATCH-TRIAL` line per trial, printed after each pass |
| `CONFIG_BOOT_DELAY` | 45000 | ms of uptime before the header, to attach the console again after a power cycle. `main` waits for it itself, as in [`../rt1170_blend_bench`](../rt1170_blend_bench/README.md) ("Boot delay"). `LATCH-BOOT` and driver messages come before it. |

With the defaults expect 5 to 6 minutes from reset to `LATCH-DONE` (inferred:
2200 trials of 6 frames and 1050 frames between them at 16 to 17 ms, and about
310 kB of log at 115200 baud).

### Host build 2026-12-30 (task image)

Zephyr v4.5.0, Zephyr SDK 1.0.1. All four builds exited 0 with no compiler
warning. With `rk055hdmipi4ma0`, Kconfig prints the upstream warning about
`LV_Z_VDB_SIZE` that `../rt1170_vsync_probe` describes.

| Shield | Revision | FLASH | RAM (SDRAM) |
|---|---|---|---|
| `rk055hdmipi4ma0` | A | 62688 B of 16 MB | 11107904 B of 64 MB |
| `rk055hdmipi4ma0` | B | 62888 B of 64 MB | 11107904 B of 64 MB |
| `rk055hdmipi4m` | A | 66940 B of 16 MB | 11107904 B of 64 MB |
| `rk055hdmipi4m` | B | 67140 B of 64 MB | 11107904 B of 64 MB |

With the set-up lines (2026-12-31), `rk055hdmipi4ma0` only: FLASH 63396 B for A
and 63592 B for B, no compiler warning.

With `poll_gap_ns_max` (2027-01-01), FLASH for A and B: 63504 B and 63700 B with
`rk055hdmipi4ma0`, 67760 B and 67956 B with `rk055hdmipi4m`. All four builds
exited 0 with no compiler warning.

With the frames between the trials and the parity lines (2027-01-01), FLASH for
A and B: 64224 B and 64424 B with `rk055hdmipi4ma0`, 68480 B and 68680 B with
`rk055hdmipi4m`. All four builds exited 0 with no compiler warning.

## The page's method in the code

All functions are in [`src/main.c`](src/main.c).

| Page | Step | Code |
|---|---|---|
| §5.1 | Device, capabilities, `display_blanking_off`; RGB565 | `main`, `start_display` |
| §5.1 | Two static full-screen buffers in SDRAM with different content | `buf_a`, `buf_b`, `draw_buffers` (B is A inverted, so every line differs) |
| §5.1, 1 | `display_write` of A, B, A with no callback registered | `setup_writes`, in its own thread so that a hang ends in `status=fail` |
| §6.3 | Time each set-up `display_write`; read the interrupt flags and enables 100 ms after the last one, before the callback is registered | `setup_writes`, `join_setup`, `print_setup_flags` |
| §5.1, 2 and 3 | Register the callback, then one `ELCDIF_EnableInterrupts` | `start_display` |
| §5.1, 4 | Discard the first handler entry | `wait_frames(2)`: the second frame-done event cannot be an old flag |
| §5.1 | Enable the interrupts again inside the callback | `on_event` |
| §5.1 | No `display_write` during or after the trials | There is none after `setup_writes` |
| §5.2 | `F0`, `F1`: `CYCCNT` first thing in the callback; `T`: the median | `on_event`, `calibrate_period` |
| §5.2 | Store at `F0 + T + o * T / VTOTAL`, by busy-waiting | `run_trial`, part 2 |
| §5.2 | `W`: `CYCCNT` before and after the store, under `irq_lock` | `run_trial`, part 2. `w_ns` is the reading before; `store_ns_max` is the longest difference |
| §5.2, §5.3 step 5 | Interrupt latency: poll the flag with IRQ 54 disabled, 100 frames, compare phases | `calibrate_latency`, `phase` (modulo the mean interval, which drifts less than the median). Not in the page: the longest interval between two polls, `poll_gap_ns_max` |
| §5.3 step 1 | 600 frame-done intervals | `calibrate_period` |
| §5.3 step 2 | VSYNC after frame-done | `on_event`, `calibrate_period` |
| §5.3 steps 3 and 4 | CRC of A and B over 100 frames each; `CUR_BUF` and `NEXT_BUF` read back | `watch_buffer`, `calibrate_crc`; stops with `status=fail` if the CRC is not stable and different, or the addresses do not read back |
| §5.4 step 1 | Restore A, wait 3 frame-done events, check `CUR_BUF` | `run_trial`, part 1 |
| §5.4 step 3 | Poll `CUR_BUF` until B or the event `F3`. The page says 3 periods, which can end after `F4`: the next trial would then start a frame late | `run_trial`, part 3 |
| §5.4 step 4 | Records at `F1`, `F2`, `F3` | `on_event` (`ring`), `run_trial`, part 4 |
| §5.4 | Classes by CRC; `disagree` | `classify`, `run_pass` |
| §5.5 | Pass 1 (26 offsets, 50 repeats), pass 2 (9 offsets, 100 repeats), round-robin; pass 2 skipped when pass 1 gives no pair or is not monotonic. Not in the page: 7 trials of each round start one frame later | `coarse_lines`, `pick_extra`, `run_pass`, `measure` |
| §5.6 | Output and result | `run_pass`, `print_cur_change`, `print_result` |

Left out:

- **`g` itself is not printed.** The page derives it from the result and the
  latency, for a reader to do: `g = -(last_all_next_w_ns + irq_latency_ns)`,
  or `-last_all_next_w_ns`, relative to the callback, if the latency is
  unavailable.
- **`c`, the rest of `d`, the glass, LCDIFv2 and a loaded bus.** §5.7 says the
  method does not give them, so there is no line for them.

Differences from §5.6 and additions:

- Lines start with `LATCH-`, not `ELCDIF-`, and times are in ns, because a step
  of pass 2 can be 1/8 of a line, about 1.6 us (inferred).
- The page's `status=nopanel` is `status=fail` with a `LATCH-ERROR` line.
- `cur` and `crc` give all three records as letters; `cur_change` has its own
  line `LATCH-CUR`.
- **`bad` class:** a trial in which one of the three frame intervals is more
  than one line away from `T`. Its frames cannot be numbered safely, so it is
  in no other class, there is no result for that pass, and the run fails.
- **The control decides:** if offset -656 is not `next` every time, the app
  prints no result and fails. A `CRC_STAT` that lags by a frame, which the CRC
  calibration cannot see, would show there.
- **Mixed trials:** the page's first offset where no trial was `next` must also
  have no `mixed` trial here ("An offset with mixed trials").
- **Counter guard** of the blend bench (`dwt_init`, `span_ok`): each trial and
  every 100 calibration frames are compared with the uptime, and a stopped
  counter ends the run with `status=fail`.

## Next boundary or one later

`F1` is the frame-done callback at the boundary a write aims at. The CRC read
at `Fn` belongs to the frame that has just ended.

| Class | CRC at `F1`, `F2`, `F3` | Meaning |
|---|---|---|
| `next` | A, B, B | taken at this boundary |
| `later` | A, A, B | missed it, taken one frame later |
| `never` | A, A, A | not taken within two frames |
| `mixed` | anything else | for example a frame with a CRC of neither |

## Console output

Angle brackets are placeholders. Times are signed and, in the trial, offset,
`LATCH-CUR` and result lines, relative to `F1`.

```
LATCH-BOOT app=rt1170_latch_probe starting display drivers
LATCH-PROBE v1 board=<target> panel=<compatible> output=<WxH> vtotal=<n> coarse=<offsets>x<repeats> fine=<offsets>x<repeats>
LATCH-INFO display=<name> ready=<0|1> panel=<name> ready=<0|1>
LATCH-INFO core_hz=<n> sys_clock_hw_cycles_per_sec=<n> lcdif_root_hz=<n>
LATCH-INFO dwt lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n>
LATCH-INFO buffers a=<hex> b=<hex>
LATCH-INFO at=start uptime_ms=<n>
LATCH-SETUP write=<1|2|3> buf=<A|B> ns=<n>
LATCH-SETUP flags wait_ms=100 ctrl1=<hex> frame_done=<0|1> frame_done_en=<0|1> vsync=<0|1> vsync_en=<0|1> underflow=<0|1> underflow_en=<0|1>
LATCH-CAL frames=600 t_ns_min=<n> t_ns_median=<n> t_ns_max=<n> off_by_a_line=<n> line_ns=<n>
LATCH-CAL vsync_after_done n=<n> ns_min=<n> ns_median=<n> ns_max=<n>
LATCH-CAL crc_a=<hex> crc_b=<hex> crc_stable=<0|1> readback_ok=<0|1>
LATCH-CAL irq_latency_ns=<n>
LATCH-CAL poll_gap_ns_max=<n>
LATCH-TRIAL pass=<1|2> o_lines=<decimal> rep=<n> w_ns=<n> cur_lo_ns=<n> cur_hi_ns=<n|none> cur=<3 letters> crc=<3 letters> class=<next|later|never|mixed|bad>
LATCH-SEQ pass=<1|2> seed=<n> trial_frames=6 extra=<one 0 or 1 per offset> round_frames=<n> f1_first=<n> f1_last=<n>
LATCH-OFFSET pass=<1|2> o_lines=<decimal> n=<n> next=<n> later=<n> never=<n> mixed=<n> bad=<n> disagree=<n> cur_f1_b=<n> w_ns_min=<n> w_ns_max=<n>
LATCH-PARITY pass=<1|2> o_lines=<decimal> even_next=<n> even_later=<n> even_never=<n> even_mixed=<n> even_bad=<n> odd_next=<n> odd_later=<n> odd_never=<n> odd_mixed=<n> odd_bad=<n> depends=<0|1>
LATCH-PARITY pass=<1|2> dependent_offsets=<n>
LATCH-CUR n=<n> change_ns_lo=<n> change_ns_hi=<n>
LATCH-RESULT pass=<1|2> last_all_next_w_ns=<n> first_no_next_w_ns=<n> monotonic=1
LATCH-INFO underflow_events=<n> store_ns_max=<n>
LATCH-INFO at=end uptime_ms=<n>
LATCH-DONE status=<ok|fail>
```

Other forms: `LATCH-CAL vsync_after_done unavailable (...)`,
`LATCH-CAL irq_latency_ns=unavailable (...)` (then there is no
`poll_gap_ns_max` line), `LATCH-CUR none (...)`,
`LATCH-RESULT pass=<n> none reason=<word> monotonic=<0|1>`,
`LATCH-INFO pass=2 skipped: ...`, `LATCH-INFO display_blanking_off returned <n>`
and `LATCH-ERROR ...`, which says why a run failed.

- **The frame period seen** is `t_ns_median`. `off_by_a_line` counts intervals
  more than a line away from it.
- **`irq_latency_ns`** is the median phase of the callback minus the median phase
  of the polled flag. The poll sees the flag late, so it reads low and can even
  be negative.
- **`poll_gap_ns_max`** bounds how low. It is the longest time in the polling
  half from just before one poll of the flag to just before the next, or, for
  the poll that saw the flag, to the time taken for it. Always above 0. Logs
  from before 2027-01-01 do not have the line.
- **`o_lines`** is the nominal offset; `w_ns` is when the write really was.
  They differ near 0, where the frame-done handler delays the write.
- **`cur`, `crc`:** the buffer in `CUR_BUF` and the frame CRC at `F1`, `F2`,
  `F3`: `A`, `B` or `?`.
- **`cur_lo_ns`, `cur_hi_ns`:** the last read of `CUR_BUF` that gave A (the
  write, if there was none) and the first that gave B; `none` if no read up to
  `F3` did.
- **`disagree`:** trials with B in `CUR_BUF` but A by CRC in the same record.
  Not a fault of the run: it is expected if the address is copied before the
  handler runs, because the frame that just ended was still A.
- **`cur_f1_b`:** trials with B already in `CUR_BUF` at `F1`. For the `next`
  trials written before the boundary it answers whether the driver's test
  succeeds at the first frame-done (page §2.4).
- **`LATCH-SEQ`:** which frames the trials of the pass met ("Which frames a trial
  meets"). `f1_first` and `f1_last` are the frame numbers of `F1` in the first
  and the last trial, as counted by the callback.
- **`LATCH-PARITY`:** the classes of each offset, split by whether the frame
  number of `F1` is even or odd. `depends=1`: the share of one class differs by
  3/4 or more between the two, with at least 2 trials of each. Which of the two
  is called even has no meaning. `dependent_offsets` counts these offsets.
- **`LATCH-CUR`:** when `CUR_BUF` changed, over the control trials: smallest
  `cur_lo_ns`, largest `cur_hi_ns`. The handler's run time widens it.
- **`LATCH-RESULT`:** the latest write of the last offset where every trial was
  `next`, and the earliest write of the first offset where none was `next` or
  `mixed`. The latch point lies between them, apart from the delays in "The
  widened window". Pass 2 is the finer one.
- **Reasons for no result:** `bad_trials`, `not_monotonic`,
  `no_offset_all_next`, `no_offset_without_next`, `only_mixed_without_next`
  (every offset without `next` has `mixed` trials), `write_times_overlap`.

`status=ok` means that every step ran, the control held and no trial was bad.
It does not mean that a result was found: read the `LATCH-RESULT` lines. If the
log stops after `LATCH-BOOT`, a display driver hung in its init (see
`../rt1170_vsync_probe`).

## Which frames a trial meets

A trial lasts 6 frames whatever its class: it ends at `F3`, and the next one
starts there. Until 2027-01-01 nothing came between two trials, so an
offset came again after 54 frames (pass 2) or 156 (pass 1) and met the same one
of two alternating latch points every time. In the emulator that gave a `g` too
short by 15 us, with `status=ok`.

Now 7 trials of each round over the offsets start one frame later. A small
generator with the fixed seed 1 picks them; `extra=` shows the pick. The pick is
the same in every round of a pass, so that an offset comes again after exactly
one round: **61 frames in pass 2 and 163 in pass 1, both prime.** An offset
therefore meets the frames of a shorter period in turn, each equally often give
or take one. With an even number of repeats, half of its trials are in even
frames and half in odd ones. A new pick for every round would be less even.

A latch point that alternates now shows as offsets with `next` and `later`
trials and `depends=1`; they lie inside the window, which is then the range of
the latch points. Other periods show as such offsets with `depends=0`.

**What a period can still hide:**

- **61 frames, in pass 2** (163 in pass 1): an offset meets the same frame of the
  period in every repeat. Of a multiple of 61 it meets only every 61st frame.
  Neighbouring offsets meet other frames, so the result can be `not_monotonic`,
  but it can also be a figure that is wrong.
- **A period longer than the repeats** (100 in pass 2, 50 in pass 1): an offset
  meets only some of its frames. With fewer repeats this starts earlier. All
  other periods up to the number of repeats are met completely.
- **A rare latch point without a pattern** is met by chance only.
- **A latch point that depends on the trial,** not on the frame: every trial does
  the same writes in the same order.
- **The calibration:** `irq_latency_ns` is one median for all frames. If the
  latency alternates, the times are off by the difference.

## An offset with mixed trials

`mixed` says that the picture of a frame was neither buffer, or that the order
was unexpected. It does not say that the write came too late. So such an offset
never gives `first_no_next_w_ns`: **the next offset with no `next` and no
`mixed` trial does.** This was chosen over printing no figure because it can only
widen the window, and one disturbed trial in a long run does not cost the
result. If no such offset follows, there is no figure
(`only_mixed_without_next`). An offset with a `mixed` trial is not one where
every trial was `next` either, so `g` can only get longer.

## The set-up lines

**Not measured yet: no board has printed them** (2026-12-31). They are for the
question of the page's §6: can an underflow leave a stale semaphore count, so
that a later `display_write` returns before its frame is latched? That needs the
frame-done flag to set while its interrupt is off. The app does not provoke an
underflow, so it can show that condition but not the whole path. The readings
below are inferred from the driver source.

**`LATCH-SETUP flags`** is one read of `CTRL1`, about 6 frames (at 16 to 17 ms)
after the last set-up `display_write` returned. `_en` is the interrupt enable.
The driver's handler turns the frame-done interrupt off when it releases
`display_write`, and clears every flag it reads.

| `frame_done` | `frame_done_en` | `underflow_en` | Meaning |
|---|---|---|---|
| 1 | 0 | any | the flag sets while its interrupt is off: the condition holds |
| 0 | 0 | 1 | it did not set in the wait: the condition does not hold |
| 0 | 0 | 0 | not settled: the handler took an underflow and may have cleared the flag just before the read |
| any | 1 | any | not settled: the interrupt was not off |

`underflow_en=0` means that the handler has seen an underflow since the last
`display_write`; `underflow=1` with it means another one since. The second row
needs frames to have run during the wait; the `LATCH-CAL frames=` line of the
same run shows that the controller runs.

**`LATCH-SETUP write`** is the time of the whole call: the D-cache clean of the
full buffer, then the wait. Writes 2 and 3 start just after a frame-done event,
so each should take about one frame period (`t_ns_median`), or two if the
address is copied after that event. One that is much shorter than a period
returned early. Write 1 starts at any point of a frame, so a short time there
says nothing. If a write never returns, the lines of those that did are still
printed before the `LATCH-ERROR`.

**The trials start from the same state as without this step.** It reads `CTRL1`
and writes no register; flags are cleared only by a write to `CTRL1_CLR`. A flag
that latches during the wait makes the first handler entry come at once, which
is the entry that the wait for the second frame-done event discards already. A
semaphore count left by the wait would have no effect, because no
`display_write` follows. While the writes run, `main` polls at a priority below
theirs instead of sleeping, so that the idle thread's WFI cannot stop the cycle
counter; its priority is restored before the callback is registered.

## The widened window

The window for the latch point, in ns before the frame-done flag, is
`-(first_no_next_w_ns + irq_latency_ns)` to `-(last_all_next_w_ns +
irq_latency_ns)`. Two delays make a write look earlier than it was: the store
comes after `w_ns`, by at most `store_ns_max`, and `irq_latency_ns` is too low,
by at most `poll_gap_ns_max`. So a write that missed the boundary may have come
later than its figure says, and the near end (the one closer to the flag, or
further behind it) has to move by both:

```
-(first_no_next_w_ns + irq_latency_ns) - poll_gap_ns_max - store_ns_max
```

The far end, `g`, does not move. The same delays can only mean that the last
write that was always taken came later, so that the true `g` is smaller: the
printed one is on the safe side.

[`scripts/rt1170-latch-report.py`](../../../scripts/rt1170-latch-report-README.md)
prints both windows. In an emulator with a known deadline the widened window
contained it in all ten runs, the other one in three
([`../mps2_an500_latch_probe`](../mps2_an500_latch_probe/README.md)).

It covers only those two delays. It does **not** cover:

- a callback at `F1` that ran later or earlier than the median callback of the
  calibration: `irq_latency_ns` is one figure for all trials;
- the time a store needs from the core to the register, if that lasts beyond the
  counter read after it (no barrier);
- an error of the mean frame interval, which the phases are taken against;
- a latch point that moves, for example with the bus load, except as in "Which
  frames a trial meets".

## Limits

- **Idle core and bus.** A blend that runs at the same time may move the latch
  point.
- **Registers, not glass.** The CRC is of the frame the eLCDIF sent. The panel
  is not observed.
- **Relative to the callback.** `irq_latency_ns` corrects for it. The polling
  sees the flag up to one poll late, so the latency reads low, by at most
  `poll_gap_ns_max` ("The widened window").
- **`w_ns` is when the core issued the store**, not when it reached the
  register; no barrier is used, as in the page. `store_ns_max` is the longest
  time between the counter reads around the store.
- **`CRC_STAT` is an assumption until a board run:** that it is stable and
  different for the two buffers without extra set-up. The app checks it first.
- **Clock:** ns figures scale with `core_hz`, a register reading. To check it,
  compare the host's arrival times of `at=start` and `at=end` with the uptimes.
- **`underflow_events`:** distrust a run with a high count. The interrupt is not
  enabled again, but the driver reports the flag when another event comes.

Flash path and console are facts of the board session and are not recorded
here.
