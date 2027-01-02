# RT1170 cm7: what the latch and underflow probes should show, worked out before the measurement

Host-only page, 2027-01-02. **Nothing here is measured.** No board was used.

**Portability and timing evidence only.** This page never counts toward M1 to M3
and does not choose the M3-06 third target; that choice stays with the owner.

It covers every figure and verdict that two report scripts print:

- [`rt1170-latch-report.py`](../scripts/rt1170-latch-report-README.md), for
  [`rt1170_latch_probe`](../tests/board/rt1170_latch_probe/README.md): section 4;
- [`rt1170-elcdif-underflow-report.py`](../scripts/rt1170-elcdif-underflow-report-README.md),
  for [`rt1170_elcdif_underflow_probe`](../tests/board/rt1170_elcdif_underflow_probe/README.md):
  section 5.

"The latch page" is [`rt1170-elcdif-latch-source.md`](rt1170-elcdif-latch-source.md),
"the period page" [`rt1170-rk055-frame-period-source.md`](rt1170-rk055-frame-period-source.md).
The style is that of [`rt1170-sync-mem-expectation.md`](rt1170-sync-mem-expectation.md).

Tags: **[S]** read from source; the file and function are named there or in
section 2. **[I]** inferred: calculated or concluded. **[N]** not predictable from
source, so no number is given. A number without a tag of its own is **[I]**. Code is
cited by name, not by line.

## 1. Short answer

**The source does not say when the eLCDIF takes the address, so this page does
not predict `g`.** It predicts what each possible instant would print, and that
all lines of one run must point to the same instant.

| question | expected | tag |
|---|---|---|
| Frame period | 17.041 ms (candidate b). 16.035 ms (candidate a) needs a clock that the programmed divider does not give (section 2.1) | [I] |
| `g` | one of the columns of section 3: about 0, about -16 lines, about -32 lines, or positive with no number | [I], the choice [N] |
| Does `display_write` return at the first frame-done event? | yes if the copy comes before the handler reads `CUR_BUF`, else one period later | [I], the choice [N] |
| Does the frame-done flag set while its interrupt is off (condition (a))? | the latch page, section 2.3, leans to yes; its section 6 leaves it open | [N] |
| Does the underflow path exist? | yes if (a) holds. Parts 3 and 4 can show it only if an injected flag raises the interrupt; otherwise only a natural underflow can | [I], both conditions [N] |
| Are there natural underflows? | no prediction. And a count of 0 says little about a clean that writes data back (section 5.6) | [N] |

To avoid confusion, this page writes "condition (a)" for the flag and "period a",
"period b" for the candidates. Only directly after a value, as in "12.2 us (a) or
13.0 us (b)", do the letters mean the periods.

## 2. Values used

### 2.1 Frame period

| | period a | period b | from |
|---|---|---|---|
| pixel clock | 62 346 240 Hz | 58 666 667 Hz | devicetree `clock-frequency` [S]; 528 MHz / 9 [I] |
| `T` = 999 744 pixels / clock | 16.0354 ms | 17.0411 ms | period page, section 4 [I] |
| one line = `T` / 1312 | 12.222 us | 12.989 us | [I] |
| 1/8 line, the finest step of pass 2 | 1.528 us | 1.624 us | [I] |
| 16 lines: frame-done to VSYNC | 195.6 us | 207.8 us | `vfront-porch` 16 [S], product [I] |
| 32 lines: frame-done to first data line | 391.1 us | 415.6 us | 16 + 2 + 14 lines [S], product [I] |

**Period b is the expected one [I].** `clock_init` (`soc.c`) passes `div` =
528 000 000 / 62 346 240 + 1 = 9, `CLOCK_SetRootClock` writes `div - 1` into the
field, and `CLOCK_GetRootClockDiv` adds the 1 again (`fsl_clock.h`) **[S]**. No
whole divider of 528 MHz gives 62.346 MHz: 8 gives 66 MHz and `T` = 15.148 ms, 10
gives 52.8 MHz and 18.935 ms **[I]**. So a measured period a would mean that the
pixel clock is not that root clock divided by 9.

The latch probe can also be built for the older panel `rk055hdmipi4m`. Its
candidates are 16.667 and 17.712 ms (period page, section 4), and a line is 12.703 or
13.500 us **[I]**. Scale the tables of sections 3 and 4 by lines. The
script prints the panel: `himax,hx8394` is the one used below, `raydium,rm68200`
the older one.

### 2.2 The D-cache clean in `display_write`

`mcux_elcdif_write` cleans the whole buffer with `DCACHE_CleanByRange` before it
stores the address **[S]**. 720 x 1280 x 2 = 1 843 200 bytes = 57 600 lines **[I]**.

| | cycles | time at 996 MHz | reasoning |
|---|---|---|---|
| floor | 115 200 | 0.116 ms | 2 cycles per line: 5 instructions, as in [`rt1170-sync-mem-expectation.md`](rt1170-sync-mem-expectation.md), section 4.1. The same loop was found in host builds of both probes (revision B, section 8) |
| question above, nothing dirty | 1 152 200 | 1.157 ms | 20 cycles per line (assumed there) + 200 |
| question above, cache full of dirty lines | 1 306 722 | 1.312 ms | + 1024 write-backs of 150.9 cycles (assumed there) |

**In both probes almost every clean finds nothing to write back [I].** The buffers
are written once, before the first `display_write` (`draw_buffers`) **[S]**.

### 2.3 Terms

- **`L`**: the time from the hardware flag to the callback. **[N]**: the source
  gives the steps (`mcux_elcdif_isr`, then the callback), no duration.
- **`F1`**: the callback at the boundary that a trial aims at.

## 3. The possible latch instants, and what each prints

The latch page, section 2.4, names four possibilities and prefers none. They
differ only in when the hardware copies `NEXT_BUF` to `CUR_BUF`, counted from the
frame-done flag.

| | **E**: earlier than the flag | **F**: at the flag | **V**: the VSYNC edge | **D**: first data line |
|---|---|---|---|---|
| copy, lines after the flag | below 0, amount [N] | 0 | +16 | +32 |
| pass 1, last offset all `next` | -1 or lower, [N] | -1 | 15 | 31 |
| pass 1, first offset without `next` | 0 or lower, [N] | 0 | 16 | 32 |
| step of pass 2 | [N] | 1/8 line | 1/8 line | 1/8 line |
| `g`, lines | above 0, [N] | 0 to 0.25 | -16 to -15.75 | -32 to -31.75 |
| `g`, period a | [N] | 0 to 3.1 us | -195.6 to -192.5 us | -391.1 to -388.1 us |
| `g`, period b | [N] | 0 to 3.2 us | -207.8 to -204.6 us | -415.6 to -412.4 us |
| `disagree` | n at every offset | n at every offset | 0 | 0 |
| letters `cur` of a `next` trial written before `F1` | `BBB` | `BBB` | `ABB` | `ABB` |
| `cur_f1_b` | n where `next`, else 0 | n where `next`, else 0 | 0 | 0 |
| set-up writes 2 and 3; `latch_frames` | 1 period; 1 | 1 period; 1 | 2 periods; 2 (or 1, below) | 2 periods; 2 (or 1, below) |

Every cell is **[I]** unless marked [N]. Reasoning:

- **`g` range.** The last offset that is always taken lies at most one step
  before the copy; a second step is allowed for jitter of single trials. The
  script's `g` can read higher by up to `poll_gap_ns_max`, because
  `irq_latency_ns` reads low by that much (the probe's README, "The widened
  window") **[S]**.
- **Near offset 0** the handler at `F1` delays the write (`run_trial`) **[S]**. In
  column F the first offset without `next` can therefore have a write time above
  0, and the window is wider by the handler's run time **[N]**.
- **If `L` is longer than one line**, or trials at a coarse offset split between
  `next` and `later`, the coarse pair moves out by one offset and the step
  doubles or more. `g` stays near the same line.
- **`disagree` and `cur`.** The callback (`on_event`) reads `CUR_BUF` and the CRC
  of the frame that just ended **[S]**. If the copy comes first, `CUR_BUF` is B
  while the ended frame was still A. That happens once in each trial, at `F1` or
  `F2`. If the copy comes later, both change at the same record.
- **One or two periods.** The handler gives the semaphore only when `CUR_BUF` is
  the queued buffer (`mcux_elcdif_isr`) **[S]**. With a copy after that test, the
  first frame-done event finds the old address and the second one ends the call.
- **The exception "or 1".** The next call starts just after a frame-done event.
  If its clean ends before the copy, the address is still taken in the same
  blanking, and the call lasts one period:

| column | the clean must be shorter than, period a | period b | cycles per cache line |
|---|---|---|---|
| V | 195.6 us | 207.8 us | 3.4 (a), 3.6 (b) |
| D | 391.1 us | 415.6 us | 6.8 (a), 7.2 (b) |

So read one or two periods only together with `clean_ns` of the underflow probe.

**A latch that alternates** between frames is not expected: `ELCDIF_RgbModeInit`
writes `CTRL1` with the byte packing only, so the interlace and alternate-field
bits are 0 **[S]**; that nothing else alternates is **[I]**.

## 4. Latch probe: every figure of the report

**n** is 50 in pass 1 and 100 in pass 2 **[S]**.

### 4.1 Run facts, set-up and frame period

| figure | expected, period a | period b | tag and reason | outside it |
|---|---|---|---|---|
| board | `mimxrt1170_evk@<rev>/mimxrt1176/cm7` | same | [S] `CONFIG_BOARD_TARGET` | another image |
| panel, output, vtotal | `himax,hx8394`, 720x1280, 1312 | same | [S] shield overlay; 1280 + 2 + 16 + 14 | `raydium,rm68200`: other periods, section 2.1 |
| core Hz | 996000000 | same | [I] 24 MHz x 166 / 4 from the clock registers ([memory page](rt1170-cm7-memory-source.md), section 4) | every ns figure scales with it. More than 1 % from the built value is refused |
| underflows | [N] | [N] | no FIFO depth or threshold in the source read. The interrupt is not enabled again by the callback, so this is a lower bound | above 0: see 5.6, and repeat the run |
| store max ns | [N] | [N] | one store between two counter reads; above 0 | above one line: an access stalled; the widened window grows with it |
| counts | "checked against the trials" | same | [S] trial lines are on by default | the image was built without them |
| write 1 ns | 0.1 to 17.4 ms in E and F; 15.7 to 33.4 ms in V and D | 0.1 to 18.4 ms; 16.7 to 35.4 ms | [I] it starts anywhere in a frame. Clean of 0.116 to 1.312 ms, then up to 1 period (E, F), or from 1 period less 32 lines up to 2 periods (V, D). So a write 1 clearly below a period speaks for E or F, or is an early return | longer: `display_write` waited for one more event; an address stored too late costs one |
| write 2, write 3 ns | 16.04 ms (E, F) or 32.07 ms (V, D) | 17.04 or 34.08 ms | [I] section 3; each within a line of the period or its double | shorter than a period: an early return (latch page, section 6.2). Writes 2 and 3 different: a clean close to the limits of section 3 |
| wait ms | 100 | same | [S] `SETUP_WAIT_MS` | refused |
| frame done (enable) | `1 (0)` if (a), else `0 (0)` | same | value [N], enable 0 [S]: the handler turns it off when it gives | enable 1: the last write did not end through that branch: contradiction |
| vsync (enable) | `1 (0)` if (a) also holds for this flag, else `0 (0)` | same | value [N]; enable 0 [I]: 5 (b) or 6 (a) frames pass in 100 ms, and the first VSYNC turns it off | enable 1: no VSYNC flag for 5 frames |
| underflow (enable) | `0 (1)` without an underflow | same | [I] only the handler clears the enable, after an underflow [S] | enable 0: an underflow was handled |
| frame done sets while off | `yes` if (a), `no` if not | same | [N] | `not settled`: use part 1 of the underflow probe |
| frames | 600 | same | [S] `CAL_FRAMES` | refused |
| period ns | 16035354 | 17041091 | [I] section 2.1. Accept 0.1 % either way for the crystal and the counter (assumed) | 15.148 or 18.935 ms: a divider of 8 or 10. Anything else: another clock or other porches. Compare `lcdif_root_hz` in the raw log |
| min ns, max ns | within one line, 12.2 us, of the period | 13.0 us | [I] only the callback's latency varies | see off by a line |
| off by a line | 0 | 0 | [I] a line is about 12 000 or 13 000 cycles, far more than a handler needs | above 0: a missed event or a blocked interrupt. Trials may turn `bad` |
| line ns | 12222 | 12988 | [I] `T` in cycles / 1312, rounded down, as the app does | refused if it does not fit the period |

### 4.2 Write offsets, even and odd frames

| figure | expected | tag and reason | outside it |
|---|---|---|---|
| write ns min, max | the offset in lines times 12.222 us (a) or 12.989 us (b), within one line. Later than that near 0, and near 16, where the VSYNC callback runs | [I] `target` in `run_trial`; a trial is `bad` if `F1` is a line off [S] | above 4 lines: refused |
| n | 50 and 100 | [S] | refused |
| next boundary | n up to the copy, 0 after it; at most the one or two offsets next to the copy in between | [I] section 3 | several split offsets: the instant moves; see even and odd |
| one later | n minus `next` | [I] a missed address waits for the next copy | |
| never | 0 | [I] | the address waited two frames: contradicts a copy once per frame |
| mixed | 0 | [I] one address per frame | the address changed inside a frame, or the CRC is not that of the frame just ended |
| disagree | n at all offsets, or 0 at all offsets | [I] section 3; which one [N] | another value: the copy is close to the handler's read, or moves |
| offset lines 33, 40, 64 | `next` = 0 | [I] they come after all four instants | `next` = n: the address is taken after the first data line, which the latch page does not list |
| offset line -656, the control | `next` = n | [I] half a frame early: 8.02 ms (a), 8.52 ms (b) | the app fails. The CRC lags by a frame, or the copy is more than half a frame early |
| Even and odd frames: offsets listed | `none`, or the one or two split offsets | [I] | many: a moving instant |
| next in even, in odd frames | similar shares in a split offset | [I] jitter does not know the parity | see the next row |
| depends on parity | `no` | [I] section 3, last paragraph | **yes**: two alternating instants. Quote the window, not `g` |
| warning "no LATCH-SEQ and LATCH-PARITY lines" | absent | [S] `run_pass` prints them | an old image: rebuild |

### 4.3 Result, window and spread

| figure | expected | tag and reason | outside it |
|---|---|---|---|
| last all-next, first no-next write, pass 1 | the two offsets of section 3: 12.2 us (a) or 13.0 us (b) apart in F, V and D; E: [N] | [I] coarse offsets next to each other | wider: a split offset, or column E |
| the same, pass 2 | 1 or 2 steps of 1/8 line apart: 1.5 to 3.1 us (a), 1.6 to 3.2 us (b); in F plus the handler's time | [I] | wider: jitter above a step, or a moving instant |
| no figure | `-` in both passes | [I] | `not_monotonic`: no fixed instant. `no_offset_without_next`: later than +64 lines. `only_mixed_without_next`: see `mixed`. `write_times_overlap`: the handler moved the writes near 0; look at `w_ns`. `no_offset_all_next` in pass 2: it disagrees with pass 1, repeat |
| g ns, pass | section 3; pass 2 | [I], the column [N] | between the columns: a fifth instant; the report still gives a valid `g` |
| irq latency ns | [N]; can be slightly negative | [S] the poll sees the flag late | above one line: the callback was held up; quote no `g` before that is explained. `unavailable`: the flag does not set with the interrupt off in the NVIC |
| measured from | the frame-done event | [I] the peripheral's enable stays set in that step, so the flag should set | relative to the callback: `g` lacks `L` |
| spread of g: logs, lowest, highest, difference | all logs; difference at most 2 steps, 3.1 us (a) or 3.2 us (b), plus the change of `irq_latency_ns` between runs, which is [N] | [I] | more: the instant or the latency differs between boots; take the longest `g` |
| window ns | from `g` down by the distance of the two pass 2 writes | [S] arithmetic of the script | |
| poll interval max ns | [N]; above 0 | [S] | above one line: the widened window says little |
| widened window ns | contains 0 (F), -195.6 or -207.8 us (V), -391.1 or -415.6 us (D) | [I] | contains none of them and is negative: a fifth instant |
| why none | `-` | [I] the three inputs are printed | names the missing input |

### 4.4 In the log, not in the report

| line | expected, a | b | tag |
|---|---|---|---|
| `LATCH-CAL vsync_after_done` median | 195.6 us | 207.8 us | [I] 16 lines, both callbacks with a similar latency. Another value means another porch order or another meaning of frame-done: then move columns V and D |
| `crc_stable`, `readback_ok` | 1, 1 | same | [I] `ELCDIF_GetCrcValue`: "CRC value of the frame sent out" [S] |
| `LATCH-CUR change_ns` | around 0 (F), 195.6 us (V), 391.1 us (D), before 0 (E) | 0, 207.8, 415.6 us, before 0 | [I] from a write half a frame early, so independent of `g`. **It must agree with `g`** |

## 5. Underflow probe: every figure of the report

Sizes are the defaults: 20 flag trials, 8 delays x 20, 20 sequences per gap, 600
writes **[S]**. "Periods" is `latch_frames`: 1 in columns E and F, 2 in V and D,
with the exception of section 3. Trial times assume that the clean is shorter than
`T`/4 (4.01 or 4.26 ms), which section 2.2 gives.

### 5.1 Run facts and calibration

| figure | expected, period a | period b | tag and reason | outside it |
|---|---|---|---|---|
| board, panel, output | as in 4.1 | same | [S] | as in 4.1 |
| fb_num | 0 | same | [S] `prj.conf` | 2: the variant for a display that does not start |
| core clock Hz | 996000000 | same | [I] as in 4.1 | as in 4.1 |
| pixel clock root Hz | **58666666 in both cases** | same | [I] computed from the CCM registers, not measured | another value: `clock_init` did not program divider 9 |
| period ns from the clock root | **17041091 in both cases** | same | [I] 999 744 / 58 666 666 s | differs from the measured `T`: the pixel clock is not this root |
| sizes | 20x5 frames, 8x20, 2x20x5, 600 | same | [S] | another build |
| after 8 writes: ctrl1 | `0x000f5000` or `0x000f4000` | same | [I] byte packing 0xF for RGB565 [S]; frame-done off, underflow enable on. Bit 12 (VSYNC enable) stays set only if no VSYNC came between the end of the last clean and the return: 1 period and a clean longer than 16 lines | bit 10 set or bit 14 clear: an underflow. Bit 13 set: contradiction. Bit 25: a bus error, possible at the start, when the address is 0 [S] |
| CUR_BUF, NEXT_BUF | a, a | same | [S] the app starts with b and alternates: the 8th is a | `CUR_BUF` b: the last write returned early |
| display_blanking_off | no line | same | [I] the shield has a backlight pin | a code: backlight only |
| display_write calls | 2132 if the path does not show. If it does: 2412 in E and F; about 2254 in V and D, up to 2332 with a slow clean | 2132; 2412; about 2254 | [I] "The number of calls" below; the choice [N]. No natural underflow | with the path, the count depends on the time a line takes to print: another value alone is no fault. Without early returns, above 2132: some trials needed more than two tries to get in step |
| cases | 980 | same | [S] | refused |
| uptime ms at start, at end | at least 45000 [S]; end [N] | same | the README estimates 2 to 4 minutes | |
| clean ns, median, min, max | 115 663 to 1 156 827 | same | [I] section 2.2, nothing dirty | above: a clean operation costs over 20 cycles; the sync and memory page then moves as well. Below: fewer lines visited, or a wrong counter |
| same buffer: median, min, max | 16035354, all within 0.25 ms | 17041091, 0.27 ms | [I] `CUR_BUF` already matches, so each event ends one call; `T`/64 is the app's limit | double: events are missed |
| other buffer: median, min, max | 16.04 ms (1 period) or 32.07 ms (2) | 17.04 or 34.08 ms | [I], which one [N] | between the two: some writes meet the same blanking and some do not; the clean is close to a limit of section 3 |
| calls, irregular | 120, 0 | same | [S]; [I] | above 12 for the same buffer: the app stops. Above 0 for the other: as the row above |
| Period T, latch_frames | 16035354; 1 or 2 | 17041091; 1 or 2 | [I]; choice [N] | 3 or 4: no reading of the source gives this |

`T` here and the period of the latch probe are the same quantity: a difference
above 0.1 % (assumed) needs an explanation first.

**The number of calls.** Without early returns every `lock` takes two writes
**[S]** `LOCK_STREAK`, so the run makes 8 (settle) + 242 (calibration) + 40
(part 1) + 480 (part 2) + 602 (part 5) + 480 (part 3) + 280 (part 4) = 2132 **[I]**.

If the path shows, 140 trials end with an early return: 120 in part 3 (delays 10
to 36) and the last write of the 20 long sequences. The next `lock` can then need
more writes. It depends on whether the early write's *own* give has come before
that `lock` starts:

- **It has come:** try 1 returns at once on that count, not latched. Try 2 queues
  the buffer that `CUR_BUF` still holds, which does not count as in step. Tries 3
  and 4 count. **Two more calls [I].**
- **It has not come**, and `CUR_BUF` already holds the early buffer (V and D):
  try 1 changes `active_fb`, so that give never happens. Tries 1 and 2 count.
  **No more calls [I].**

In between lie the clean and the printing of the trial's line. The console is
`lpuart1` at 115200 baud and `printk` waits for each byte (`console_out`,
`mcux_lpuart_poll_out`) **[S]**. An injected `ELCDIF-UF-DELAY` line has 261 to 263
bytes with its line end, counted in the emulator's log, so it takes 22.7 to
22.8 ms at 10 bits per byte. With the clean of section 2.2 the next `lock` starts
22.8 to 24.0 ms after the early write's entry **[I]**.

| early trials | own give after the entry, period a | period b | more calls |
|---|---|---|---|
| E and F: all 120 of part 3 | 4.01 to 12.03 ms | 4.26 to 12.78 ms | 2 each: 240 |
| V and D: delays 14 and 22 (40) | 20.04 ms | 21.30 ms | 2 each: 80 |
| V and D: delays 28 and 36 (40) | 24.05 ms | 25.56 ms | 0, but 2 for the last trial of the part, which two more lines follow: 2 |
| V and D: delays 10 and 18 (40) | 28.06 ms | 29.82 ms | 0 |
| all columns: long sequences (20), five lines, about 88 ms | 12.03 or 28.06 ms | 12.78 or 29.82 ms | 2 each: 40 |

So 2132 + 240 + 40 = **2412** in E and F, and 2132 + 80 + 2 + 40 = **2254** in V
and D **[I]**. Two limits for V and D:

- With period a the third row is close: 24.0 against 24.05 ms. If the clean is
  near 1.157 ms and the lines are slightly longer, all 40 trials need two more
  calls: 2132 + 160 + 40 = 2332 **[I]**.
- A `lock` that starts near a blanking can change the count by one or so **[I]**.

A faster or slower console gives other numbers. Read the count only after the
latch column is known from `g`; do not use it to choose the column.

### 5.2 Part 1, flag

| figure | (a) holds | (a) does not hold | tag |
|---|---|---|---|
| n, unlocked, uf_seen | 20, 0, 0 | same | [S]; [I]; [I] without an underflow |
| fd_set_en_clear | 20 | 0 | [I] |
| fd_clear_en_clear | 0 | 20 | [I] |
| fd_en_set | 0 | 0 | [I] the give and the disable are one branch [S] |
| wait_ns | from 88.19 ms (a) or 93.73 ms (b), up to a few us more | same | [I] 5.5 `T`, then one read |
| ctrl1 values | `0x000f4300` (20) | `0x000f4000` (20) | [I] VSYNC assumed to behave like frame-done |
| verdict | "(a) holds" | "(a) does not hold" | [N] which |

Must agree with "frame done sets while off" of the latch probe. Otherwise:

- **Both counts above 0** ("holds sometimes"): no reading of the source predicts it.
- **`fd_en_set` above 0:** contradicts `mcux_elcdif_isr` for a call in step.
- **"Not settled"** (`uf_seen` or `unlocked` in most trials): underflows are
  frequent. Go to part 5.

### 5.3 Part 2, control

| delay8 | time from entry to the next frame-done, a | b | dur_ns if 2 periods, a | b | fd1 / fd0 if (a) holds |
|---|---|---|---|---|---|
| 2, 10, 18 | 12.03 ms | 12.78 ms | 28.06 ms | 29.82 ms | 0 / 20 at 2; 20 / 0 at 10 and 18 |
| 6, 14, 22 | 4.01 ms | 4.26 ms | 20.04 ms | 21.30 ms | 0 / 20 at 6; 20 / 0 at 14 and 22 |
| 28, 36 | 8.02 ms | 8.52 ms | 24.05 ms | 25.56 ms | 20 / 0 |

With 1 period `dur_ns` is the time in the second and third column. **[I]**: eighths
of `T`. Here the exception of section 3 does not apply: the earliest entry, 2/8 `T`
after the event, is past the blanking.

| figure | expected | tag and reason |
|---|---|---|
| n, used, latched | 160, 160, 160 | [S]; [I] |
| unlocked, uf_seen, not_latched | 0, 0, 0 | [I] a pending flag makes the handler run at once, but `CUR_BUF` is still the old buffer, so it does not give |
| fd1, fd0 | 120, 40 if (a) holds; 0, 160 if not | [I] |
| fd1_not_latched, fd0_not_latched | 0, 0 | [I] |
| before_boundary | 0 | [I] |
| not latched dur_ns | none | [I] |
| verdict | "not_latched=0 ... makes part 3 readable" | [I] |

**`not_latched` above 0** is an early return from another cause: the latch page,
section 6.2, lists some. Part 3 then proves nothing. **`dur_ns` of 2 periods with
`latch_frames` 1** (or the other way round) is possible only through the exception
of section 3: the back-to-back clean ended before the copy.

### 5.4 Part 3, injected

| figure | injection works, (a) holds | injection works, (a) does not hold | no interrupt from the injection | tag |
|---|---|---|---|---|
| n | 160 | 160 | 160 | [S] |
| ran, no_effect, not_armed | 160, 0, 0 | 160, 0, 0 | 0, 160, 0 | which column [N] |
| unlocked | 0 | 0 | 0 | [I] |
| used | 160 | 160 | 0 | [I] |
| latched, not_latched | 40, 120 | 160, 0 | 0, 0 | [I] |
| fd1, fd1_not_latched | 120, 120 | 0, 0 | 0, 0 | [I] the flag is pending from 8 eighths on; the injection comes 1 eighth before the write |
| fd0, fd0_not_latched | 40, 0 (delays 2 and 6) | 160, 0 | 0, 0 | [I] |
| before_boundary | 120 | 0 | 0 | [I] clean + `T`/16 is below `T`/4 |
| latched dur_ns | delays 2 and 6 as in 5.3 | as in 5.3 | none | [I] |
| not latched dur_ns | `clean_ns` to one line more | none | none | [I]; the one line allows for the rest of the call (assumed) |
| verdict | **"The path exists"** | **"The path does not exist"** | "Not settled ... had no effect" | [I] |

The source does not say whether a flag set through `CTRL1_SET` raises the
interrupt (latch page, section 6.3). `bit 10 of inj_after` is then **[N]**: 160 of 160
if the bit was set, 0 of 160 if the store did nothing.

Other outcomes:

- **`fd1` above 0 and `not_latched` 0** contradicts the latch page, section 6.2, step 3.
- **`fd0_not_latched` above 0** is an early return without a pending flag. The
  give needs that flag **[S]**, so this contradicts the page.
- **`not_armed` above 0:** real underflows. Read part 5 first.
- **A not latched `dur_ns` far above `clean_ns`:** the call did wait for
  something. Read its single lines.

### 5.5 Part 4, follow-on

With an injection that works and (a). In every other case `first_not_latched` is 0,
all counts are 0, `dur_ns` is `none`, and both verdicts are "Not settled" **[I]**.

| figure | follow-long | follow-short | tag and reason |
|---|---|---|---|
| sequences; ran, no_effect, not_armed | 20; 20, 0, 0 | same | [S]; [I] |
| first_not_latched | 20 | 20 | [I] |
| not latched, seq 0 to 4 | 20,20,20,20,20 | 20,0,0,0,0 | [I] latch page, section 6.2, "What the next write does" |
| before_boundary, seq 0 to 4 | 20,20,20,20,20 | 20,0,0,0,0 | [I] long: each entry is 6/8 `T` before an event |
| dur_ns, early writes | `clean_ns` to one line more | seq 0: the same | [I] as in 5.4 |
| dur_ns, short seq 1, a | - | 8.87 to 9.91 ms | [I] 5/8 `T` minus the clean of seq 0. In all columns of section 3: it queues the address that `CUR_BUF` still holds |
| the same, b | - | 9.49 to 10.54 ms | |
| dur_ns, short seq 2 to 4, a | - | 14.03 ms, or 30.07 ms with 2 periods | [I] 7/8 or 15/8 `T` |
| the same, b | - | 14.91 or 31.95 ms | |
| verdict | "out of step for at least four more writes" | "in step again" | [I] |

- **Long counts that fall to 0:** the calls get in step by themselves.
  Contradicts the latch page, section 6.2, step 5.
- **Short, seq 1 early by its `dur_ns`:** a second old count, which the page does
  not predict.
- **Short, seq 2 to 4 above 0:** the same, and the report gives no reading.

### 5.6 Part 5, natural

| figure | expected, period a | period b | tag and reason |
|---|---|---|---|
| n, locked | 600, 1 | same | [S]; [I] |
| ms, 1 period | 28868 | 30678 | [I] 1800.25 `T`: 599 x 3 + 1 + 2.25 |
| ms, 2 periods | 38489 | 40903 | [I] 2400.25 `T`: 599 x 4 + 2 + 2.25. One `T` less if the first write meets the exception of section 3 |
| dur_ns, 1 period | 12.03 to 16.04 ms | 12.78 to 17.04 ms | [I] 6/8 `T`; the first write a whole `T` |
| dur_ns, 2 periods | 28.06 to 32.07 ms | 29.82 to 34.08 ms | [I] 14/8 `T`; the first write 2 `T`, or 1 `T` by the exception |
| cb_writes, cb_call, cb_wait | [N] | [N] | below |
| underflow_writes, uf_call, uf_wait | [N]; `underflow_writes` at most `cb_writes` | same | [I] blind during the clean |
| not_latched | 0 if no underflow; otherwise [N] | same | [I] the path needs one |
| verdict | "No underflow was seen", or "Underflows happen" | same | [N] |

**Why there is no prediction.** The source read gives no FIFO depth, threshold or
bus priority (also [`rt1170-scanout-contention-source.md`](rt1170-scanout-contention-source.md),
section 7). What can be calculated: during a line the eLCDIF needs 1440 bytes in
762 pixel clocks, 110.9 MB/s with period b, against 792 MB/s for the SDRAM at its
peak (32 bytes in 40.4 ns, [`rt1170-blend-expectation.md`](rt1170-blend-expectation.md),
section 5): 14 % **[I]**. So 0 would be no
surprise, and a count above 0 would mean that latency, not the rate, is the limit.

**`cb_writes=0` is a weak answer to "does a clean cause underflows?"** All cleans
in this part find clean or absent lines (section 2.2), so they put almost no
write-back on the bus **[I]**. A clean after a real blend writes back up to 1024
lines ([`rt1170-blend-cache-clean-source.md`](rt1170-blend-cache-clean-source.md),
section 2). The app does not test that case, nor a running blend.

**If underflows happen:**

- mostly in `cb_call`, and with `cb_writes` above `underflow_writes`: they come
  with the clean or while the call waits. Even the clean's register writes are
  then enough;
- mostly in `cb_wait`: the idle scanout underflows by itself. The 110.9 MB/s are
  then not served in time, and every figure with the panel on is suspect;
- with (a) and a `cb_wait` after a frame-done event, all following writes return
  early (section 5.5, long). One underflow is enough for hundreds of `not_latched`;
- `underflow_writes` above 0 with `cb_writes` 0 contradicts `mcux_elcdif_isr`,
  which calls the callback whenever it sees the flag.

"Both routes" (no injection effect and no natural underflow) appears only in the
last column of 5.4 with `cb_writes` 0 **[S]**. The question then stays open.

## 6. What would contradict the latch page

| outcome | statement it contradicts |
|---|---|
| `next` at +33 lines or later | section 2.4: its four instants end with the start of the active area |
| a window that excludes 0, +16 and +32 lines but lies after the flag | the same list: a fifth instant |
| `cur` at `F2` is B and the CRC at `F3` is A | section 2.4, third item: "latched" means "being scanned" (inferred there) |
| `mixed` or `never` above 0 in an undisturbed run | section 5.4: one copy per frame |
| `frame_done_en=1` after the set-up, or `fd_en_set` above 0 | section 2.3: the handler disables the interrupt and gives in one branch |
| VSYNC not near +16 lines | section 5.2: the assumed order active, front porch, sync, back porch |
| set-up writes of 1 period with `disagree` = 0, and a clean longer than the limits of section 3 | section 2.4, second item: a copy after the event costs a period |
| the flag does not set while its interrupt is off | section 2.3, last row, which leans the other way. **Not** section 6, which leaves it open |
| `fd1` above 0 without early returns; `fd0_not_latched` above 0; long counts that fall | section 6.2, steps 3 to 5 |

**These do not contradict it:** any of the columns E, F, V and D; either answer on
(a) as far as section 6 is concerned; an injection without effect; any number of
underflows; either frame period; `irq_latency_ns=unavailable`, for which its
section 5.2 provides (`g` is then relative to the callback).

**The run contradicts itself** if its lines point to different columns. Check
`g`, `LATCH-CUR`, `disagree`, the set-up writes, and `latch_frames` with
`clean_ns`. Then quote no `g`.

## 7. Reading a board run against this page

1. **Valid run:** `status=ok`, the report is not refused, core clock 996000000.
   Check the clock against host time first
   ([`rt1170-clock-check.py`](../scripts/rt1170-clock-check-README.md)).
2. **Period:** a or b, the same in both probes. Use that column from here on.
3. **Latch column:** `disagree` separates E and F from V and D. `g` then gives the
   column, and `LATCH-CUR` confirms it.
4. **Set-up writes and `latch_frames`** against that column, with `clean_ns`.
5. **Condition (a)** from part 1 and from the set-up flags. They must agree.
6. **Underflow path:** part 2 first, then the injection line, then parts 3 and 4,
   then part 5.
7. **For the budget:** `g` of
   [`precomposition-latch-budget.md`](precomposition-latch-budget.md) is the
   script's `g`, idle core and bus only. Columns V and D have a negative `g`, but
   a driver like this one then learns of the latch a period late, which goes into
   `d` **[I]**.

A figure inside its range is plausible, not confirmed. Take several runs:
nothing in the log repeats `irq_latency_ns`.

## 8. Method

Read at repository commit `9580f1b28190`, Zephyr v4.5.0 (`41d10b59730`) and its
hal_nxp. Functions and constants used:

| file | names |
|---|---|
| Zephyr `drivers/display/display_mcux_elcdif.c` | `mcux_elcdif_write`, `mcux_elcdif_isr`, `mcux_elcdif_init`, `mcux_elcdif_display_blanking_off` |
| Zephyr `soc/nxp/imxrt/imxrt11xx/soc.c` | `clock_init` |
| Zephyr `drivers/console/uart_console.c`, `drivers/serial/uart_mcux_lpuart.c` | `console_out`; `mcux_lpuart_poll_out` |
| Zephyr `boards/nxp/mimxrt1170_evk/mimxrt1170_evk.dtsi` | `lpuart1`, `current-speed` |
| hal_nxp `fsl_elcdif.c`, `fsl_elcdif.h` | `ELCDIF_RgbModeInit`, `s_pixelFormatReg`, `ELCDIF_GetInterruptStatus`, `ELCDIF_GetCrcValue` |
| hal_nxp `fsl_clock.h`, `fsl_cache.c` | `CLOCK_SetRootClock`, `CLOCK_GetRootClockDiv`, `CLOCK_GetRootClockFreq`; `DCACHE_CleanByRange` |
| `rt1170_latch_probe/src/main.c` | `setup_writes`, `print_setup_flags`, `on_event`, `calibrate_period`, `calibrate_latency`, `run_trial`, `classify`, `run_pass`, `print_result`, `coarse_lines` |
| `rt1170_elcdif_underflow_probe/src/main.c` | `lock`, `calibrate`, `part_flag`, `run_delay`, `inject`, `run_follow`, `part_natural`, `delay_eighths` |

Both apps were built for revision B on the host (Zephyr SDK 1.0.1) to read the
clean loop and the options `CONFIG_MCUX_ELCDIF_FB_NUM` and
`CONFIG_MCUX_ELCDIF_START_ON_INIT`; nothing was run on a board.

The numbers of `display_write` calls were checked with a small host model of
`mcux_elcdif_write`, `mcux_elcdif_isr` and the app's sequence of calls, outside
this repository. It was run for both periods, copies from 20 lines before to 32
lines after the flag, cleans of 0.116 to 1.157 ms and lines of 256 to 266 bytes.
With early returns it gave 2412 for every copy before the handler's test. For a
later copy it gave 2253 to 2255, and with period a also 2332. Without early
returns it always gave 2132 **[I]**.

With the sizes of the
[emulated underflow probe](../tests/board/mps2_an500_elcdif_underflow_probe/README.md)
and a console that takes no time, the model also gives the 667 calls of that
probe's committed log. **That match does not carry over to the board:** the
emulator's console costs almost no time, so each early return there costs one
more call, not two. It checks the app's logic and says nothing about the RT1170.
