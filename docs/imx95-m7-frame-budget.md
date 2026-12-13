# Per-frame budget of the engine on the i.MX95 M7 (not measured)

Status: design only, written 2026-11-29. **Nothing here is measured.** No board
was used and no M7 image was run for this note. Every figure is tagged
**inferred** (arithmetic or reasoning from the cited documents) or
**not measured** (a line that needs a board run). Host timing of the engine is
cited only as host timing; it is never an M7 figure.

It supports milestone M2 (SoW §9) and WP3. It is a budget *shape*: which phases
a frame on the M7 has, what bounds each, and what the board would have to
measure. It sets no pass threshold.

Inputs, all in this repository: panel timings in
[imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md); the interrupt and
latch facts in [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md); the timestamp design
in [imx95-m7-latch-measure.md](imx95-m7-latch-measure.md); the event grammar in
[trace-format.md](trace-format.md); the comparison method in
[m2-comparison-plan.md](m2-comparison-plan.md); host planner timing in
[host-metrics.md](host-metrics.md).

## 1. The frame period

From the panel's original timing set (read in the panel doc, section 3; the
board's live node matches it, observed 2026-11-27 there), the typ values are
1280 x 800 active, h porches 60 + 60, hsync 40, v porches 7 + 7, vsync 9, pixel
clock 71.1 MHz. (read from source)

| Quantity | Value | Tag |
|---|---|---|
| Total pixels per line (1280 + 60 + 60 + 40) | 1440 | inferred |
| Total lines per frame (800 + 7 + 7 + 9) | 823 | inferred |
| Refresh rate, 71.1 MHz / (1440 x 823) | about 59.99 Hz | inferred |
| Frame period | about 16.67 ms | inferred |
| Line period | about 20.3 µs | inferred |
| Vertical blanking (23 lines) | about 0.47 ms | inferred |
| Refresh across the min/typ/max set (68.9, 71.1, 73.4 MHz with each set's porches) | about 63.0, 60.0, 60.1 Hz | inferred |
| Refresh the board actually runs | not known | not measured |

The V2 set (64.5 MHz) gives about 60.0 Hz by the same arithmetic (inferred); the
board shows the original set, not V2. The frame period an M7 run really has
depends on the pixel clock the M7 or Linux programs through SCMI, which the
panel doc leaves open; it is **not measured**. All budget lines below are
fractions of "one refresh period" so they carry over if the clock differs.

The core clock is nominally 800 MHz (dtsi value, read in the latch note, section (read from source)
3.1), which would make one frame about 13.3 million core cycles (inferred). The
real clock is not known (not measured); the run must read it from the running
system.

## 2. The WP3 scene

Stage A is one full-panel `XRGB8888` layer; stage B adds one overlay of about a
third of the panel (m2-comparison-plan.md section 2). Two update modes: mode R
(one commit per refresh) and mode O (over-submitted). The budget below is for
mode R, because mode O's point is to overrun the budget.

Buffer sizes, for the scanout side (inferred, 4 bytes per pixel): the base
buffer is 1280 x 800 x 4 = 4 096 000 bytes; the overlay is about 427 x 267 x 4 =
about 456 000 bytes. Scanout bandwidth and buffer placement are not budgeted
here (not measured).

## 3. The phases and what bounds them

One frame in mode R is five phases. The first four belong to the submit side
and must fit inside one refresh period; the fifth is the hardware's.

| # | Phase | Starts at | Ends at | Owner |
|---|---|---|---|---|
| P1 | Producer work (frame fill, marker strip) | `released` of the buffer to be reused | buffer ready | application, not the engine |
| P2 | Engine planning: `validate` | call into the engine | `validate` event | `composition-core`, through the FFI staticlib |
| P3 | Backend commit: buffer cache clean, DPU register writes, shadow-load trigger | `commit` called | `commit` event (returns) | M7 backend and DPU driver |
| P4 | Shadow-load wait: DPU takes the new state | `commit` event | `latched` event (ExtDst0 shadow-load interrupt) | DPU hardware, M7 ISR |
| P5 | Scanout of the frame | the latch | the frame's last line | DPU, LVDS; not software-observable |

### 3.1 Per-phase budget lines

No line is a measured duration. "Share of period" is the upper bound a line may
take if the frame is to stay on time (inferred); it is not a target from the SoW.

| Line | Bound or expectation | Tag | Would be measured by | Trace events |
|---|---|---|---|---|
| P1 producer fill | outside the engine; reported separately from the M-4 engine cost (m2-comparison-plan.md M-4) | not measured | cycle counter around the fill in the application | none in the engine format; a platform line pair, as `commit` `dur=` is |
| P2 planning, host | a host-only median of about 140 ns for 1 layer on 2 planes up to about 770 ns for 4 layers on 16 planes, with the fake backend's trivial `check` (host-metrics.md, desktop host, not M7) | host timing only | not applicable on the M7 | not applicable (read from source) |
| P2 planning, M7 | stage A has one layer and stage B two; the planner search is bounded by the engine's limits. Expected to be a small fraction of the period; the M7 cost is unknown because the core, cache state and compiler differ from the host | not measured | cycle counter before and after the FFI validate call, written as `dur=` on the `validate` line | `validate` (`dur`, `result`, `n`, `assign`); `check` for the backend's per-candidate verdicts |
| P3 backend commit | cache clean of the changed buffer range plus a handful of DPU register writes plus the shadow-load trigger; its cost scales with the buffer bytes cleaned (design in [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md)) | not measured | cycle counter after the clean to the return of the commit call, as `dur=`; the clean is stamped separately and the report says which | `commit` (`t`, `dur`, `sub`, `result`) |
| P3 stock driver | `display_write` blocks on a semaphore until the shadow-load interrupt (latch note, section 2), so the stock driver folds P3 and P4 into one span | not measured | a patched driver copy that stamps the ISR (latch note, section 2, consequence 1) separates them | `commit`, `latched` with `tev` |
| P4 shadow-load wait | at most about one refresh period if the trigger is taken at the next frame boundary; the actual placement of the shadow-load event inside the frame is **not established** (latch note, section 2, consequence 3) | inferred bound, value not measured | cycle counter at return of commit to the cycle counter read first in the ISR (`tev`) | `commit` (`t`), `latched` (`tev`, `sub`); M-2a is their difference per `sub` |
| P5 scanout and latch-to-light | about one frame period to draw all lines (inferred from section 1); latch-to-light is not observable by software | not measured | external only: panel-side probe or camera (m2-comparison-plan.md M-2b) | none (trace-format.md section 8: not computable from the log) |
| Frame interval | one refresh period in mode R | not measured | consecutive `latched` `tev` values | `latched` (M-1) |
| Late and missed frames | none expected in mode R if the sum of P2 and P3 is below the period | not measured | `latched` interval above 1.5 periods; `dropped`; `latch_timeout` | `latched`, `dropped` (`reason=`), `latch_timeout` |
| ISR cost | the ISR is short: read counter, clear flags, give a semaphore or push a ring entry | not measured | cycles from entry to exit, ring entry written | `latched` (`t` against `tev` differs by ISR entry latency only if both are taken in the ISR) |
| Interrupt entry latency | one-sided, always late (latch note, section 5) | not measured | `t` minus `tev` for a timer interrupt of known period | none; a calibration run |
| CPU share (M-4) | P2 + P3 + ISR cycles divided by elapsed cycles | not measured | accumulated cycle counts over the run | `validate dur`, `commit dur`, ISR cycles from the run ring |

### 3.2 The budget inequality (inferred)

For mode R to hold without drops, the submit side must satisfy, per frame, with
the refresh period T from section 1:

    P1 + P2 + P3  <  T - (time the DPU needs before the shadow-load window)

The right-hand term is the one the stock driver does not expose and the latch
note leaves open (shadow-load placement inside the frame). So the inequality
cannot be evaluated until the board gives P2, P3 and the latch offset
(**not measured**). A second condition, inferred from SoW §7: one submission may
be in flight per output; the engine reports `busy` or drops the earlier one
(`dropped reason=replaced`), so any frame whose P1 + P2 + P3 spills over T is
visible as a `dropped` or `latch_timeout`, never silent.

Two accounting caveats (inferred):

- The 32768 Hz LPTMR tick (about 30.5 µs) is too coarse for these lines; the (inferred)
  budget needs the DWT cycle counter (latch note, sections 3.1, 3.2).
- Logging in the measured path adds cycles to P3 and P4. The log is a RAM ring
  of raw counts written out after the run (latch note, section 5); if the
  console is used during the run, the affected lines are marked.

## 4. Trace events and the lines they measure

Every event is in [trace-format.md](trace-format.md) section 3.4. The M7 would
emit `src=zephyr`, clock `cyc32`, `freq_hz` read at run time (section 3.5 there).

| Event | Fields used | Budget line |
|---|---|---|
| `validate` | `t`, `dur`, `result`, `n`, `assign` | P2 (M7 planning cost), M-5 |
| `commit` | `t`, `dur`, `sub`, `result` | P3; start of P4 |
| `latched` | `tev` (cycle count in the ISR), `sub` | end of P4 (M-2a); frame interval (M-1) |
| `released` | `buf`, `sub` | start of P1 (when a buffer may be refilled); event-order check (M-6) |
| `dropped` | `reason=replaced` or `device_lost` | missed frames (M-3) |
| `latch_timeout` | `out`, `sub` | the one-second watchdog |
| `check` | `n`, `result` | backend candidate cost, if stamped |

`dur` is not provided by the core (trace-format.md section 2.3): the M7 wrapper
around the FFI call and around the backend commit has to measure it with the same
clock. Until that wrapper exists, P2 and P3 on the M7 are **not measured**, and
trace-format.md section 8 already lists "plane assignment time" as needing it.

## 5. What would have to be measured on the board

Per line, in the order a board run would do them (all **not measured**; none has
a result):

1. The real refresh period and pixel clock: external probe or Linux's mode;
   compare with section 1's about 16.67 ms (inferred).
2. The M7 core clock and its CYCCNT behaviour across sleep (latch note, 3.2).
3. Interrupt entry latency, from a timer interrupt of known period.
4. P2 on the M7, stage A then stage B, median / p95 / max over at least 1000
   frames (the plan's minimum, m2-comparison-plan.md section 2.3).
5. P3 with and without the cache clean, bytes cleaned recorded.
6. P4 / M-2a with a patched driver ISR stamp; the stock driver only gives the
   folded P3 + P4 span.
7. Frame interval and late frames (M-1, M-3) in mode R, then mode O.
8. The shadow-load placement inside the frame: GPIO toggle against the panel
   signal (latch note, section 4.1).

## 6. Comparison with Linux

Following m2-comparison-plan.md section 4: Linux's submit side is the
`composition-drm` `validate` (TEST_ONLY) and `commit`, with the page-flip event
as the latch; the harness's `latched` `tev` is the DRM event timestamp. The
budget lines that compare are the same names on both sides: P2 as `validate dur`,
P3 + P4 as submit-to-latch (M-2a), the frame interval M-1, and the dropped and
late counts M-3. Rules carried over:

- Intervals and counts are compared; absolute timestamps of the A55 and the M7
  are never subtracted (different counters).
- CPU share (M-4) is core-relative; A55 and M7 shares are not added or ranked as
  one scale.
- Host timing of the engine (section 3.1, P2 row) is not a Linux-on-board
  figure either; the Linux column needs its own board run (not measured).
- Parity is never claimed from another SoC. The AM62P results (M1's board) say
  nothing about these lines.
- The M7 may not own the DPU on this board at all; the ownership verdict is in
  [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md). If it does not,
  this budget is for the reduced-scope bring-up or does not apply, and the
  blocker report replaces stage B.

## 7. What this note does not establish

- Any measured duration on the M7 or on the board's Linux.
- The shadow-load interrupt's position within the frame, and so the real slack.
- Memory bandwidth of scanout against the M7's own accesses.
- That the M7 can run the DPU interrupt path at all (ownership, TRDC, IRQ routing).
- A threshold for pass or fail: the SoW gives none for this budget.
