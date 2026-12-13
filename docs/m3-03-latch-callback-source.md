# M3-03: latch-to-callback time D on the MCU R5F, from sources (2026-12-12)

**Status: source study, inferred, not measured on the board.** No device was used and no firmware ran. D is estimated as a range from public sources. Every step of the path is tagged *read from source*; the numbers built on it are tagged *inferred*. Whatever was not measured says *not measured*.

Tags: **read from source** = read in a public file at the version named; **inferred** = the author's conclusion; **not measured** = no board figure exists.

## What D is

[m3-03-param-candidates-2026-12-12.md](m3-03-param-candidates-2026-12-12.md) sized the M3-03 candidates with `scripts/am62p-m3-03-params.py` and left `--latch-to-callback-us` D out (not measured). D is "the offset between the latch (GO clear) and the firmware's vsync callback" (read from source: `--help` text and rule of `M3_SWEEP_FINE_WINDOW_US` in `scripts/am62p-m3-03-params.py`). The tool sizes `M3_SWEEP_FINE_STEP_US` = max(10, D/10 rounded up to 10 us) and `M3_SWEEP_FINE_WINDOW_US` = max(200, 2 * D) rounded up to a step (read from source: same file).

The scene code waits for the **vsync counter**, not for a semaphore: `wait_vsync` polls `backend.vsyncs` and sleeps in `wait_wake` (read from source: `tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c`, `vsyncs()` and `wait_vsync`). The counter is incremented in the backend's `vsync_cb` (read from source: `backends/twoplane/ce_twoplane.c`, `vsync_cb`: `b->vsyncs++`, `note_latch`, `port->wake`). So "the callback" below is `vsync_cb`.

## Sources

| Source | Version | Reached |
| --- | --- | --- |
| yakogl, `driver/rust/src/ip/ti_dss7.rs`, `driver/rust/src/soc/am62p/dss.rs`, `driver/drivers/display/display_am62p_dss_rust.c` | `main`, commit `75ef5572142897439eb213d013543b1b9831567b` (shallow clone, 2026-12-12) | yes |
| Zephyr `drivers/interrupt_controller/intc_vim.c`, `arch/arm/core/cortex_a_r/isr_wrapper.S`, `soc/ti/k3/common/cortex_r/soc.c` | v4.5.0, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` | yes |
| TI AM62P TRM | | **not read.** The repository's studies carry AM67/AM69 TRM snippets and Linux `tidss` v6.12 facts ([am62p-dss-gobit-source.md](am62p-dss-gobit-source.md)); they are used as the public excerpts. |

Zephyr v4.5.0 has no AM62P SoC directory (read from source: `soc/ti/k3/` lists am62lx, am62x, am64x, common, j721e, j722s). The VIM driver is shared by the K3 Cortex-R SoCs; that the AM62P MCU R5F uses the same VIM is inferred, not read.

## The path, step by step

| # | Step | Tag | Where |
| --- | --- | --- | --- |
| 1 | A commit writes shadow registers and sets GO (`DISPC_VP_CONTROL` bit 5). | read from source | yakogl `dss.rs` `commit` / `write_and_go`; [am62p-dss-gobit-source.md](am62p-dss-gobit-source.md) (a) |
| 2 | The DSS copies shadow to work registers at the vertical front porch (VFP) and clears GO at the same time. This is the **latch**. | read from source (Linux `tidss_crtc.c` comment: "New settings are taken into use at VFP, and GO bit is cleared at the same time. This happens before the vertical blank interrupt", quoted in the GO-bit study). That the AM62P R5F case behaves the same: inferred. | [am62p-dss-gobit-source.md](am62p-dss-gobit-source.md) (a) |
| 3 | The video port raises the VSYNC event in `DISPC_VP_IRQSTATUS`; yakogl enables `VP_IRQ_VSYNC` and `VP_IRQ_SYNCLOST`, not FRAMEDONE. | read from source | yakogl `ti_dss7.rs` `irq_enable` |
| 4 | The interrupt reaches the R5F's VIM. Zephyr's `_isr_wrapper` calls `z_soc_irq_get_active`, which is `z_vim_irq_get_active`: reads `VIM_IRQVEC`, reads `VIM_ACTIRQ`, writes `VIM_IRQSTS` (three register accesses), then looks the handler up in `_sw_isr_table`. | read from source | Zephyr `isr_wrapper.S`, `soc.c`, `intc_vim.c` |
| 5 | `dss_isr` (the Zephyr driver) calls `yd_am62p_dss_isr`. | read from source | yakogl `display_am62p_dss_rust.c` `dss_isr` |
| 6 | `irq_service` reads `DISPC_IRQSTATUS`, reads the VP status, writes it back (W1C), reads and clears both plane status registers if flagged, writes `DISPC_IRQSTATUS` and `DISPC_IRQ_EOI`: about 3 reads and 3 to 5 writes of DSS registers. | read from source | yakogl `ti_dss7.rs` `irq_service` |
| 7 | `dss_isr` in the Rust driver does `vsyncs += 1`, then `latch_settled` reads GO (one more read) and settles the pending commit if GO is clear. The latch is thus noticed here, after the VSYNC event, never at the latch itself. | read from source | yakogl `dss.rs` `dss_isr`, `latch_settled` |
| 8 | The C shim gives the vsync semaphore and calls the callback (`vsync_cb`), which counts `backend.vsyncs`, runs `note_latch` and wakes the waiting thread. | read from source | `display_am62p_dss_rust.c` `dss_isr`; `ce_twoplane.c` `vsync_cb` |
| 9 | The scene thread, asleep in `wait_wake`, runs after the ISR returns and sees `backend.vsyncs` change. | read from source | `m3_03_scenes.c` `wait_vsync` |

D is the time from step 2 to step 8 (the scene's own reading at step 9 adds a thread wake-up, counted with step 4 to 8 below).

## Estimate of D

D = (A) latch to VSYNC event + (B) VSYNC event to callback.

### A: latch to VSYNC event (inferred)

The latch is in the front porch and the VSYNC event is after it (step 2, read from source). The panel mode the board drives is the Riverdi RVT70 mode in yakogl's `ti_dss7.rs` test constants, "the board devicetree's `&dss1` mode" (read from source): 51 200 000 Hz pixel clock, horizontal 1024 + 160 + 5 + 160 = 1349 clocks, vertical front porch 12, sync 10, back porch 23 lines.

- Line time = 1349 / 51.2 MHz = 26.35 us (inferred, arithmetic).
- Frame = 645 lines = 16.996 ms at that clock, against 16.960 ms observed under Torizon on 2026-12-11 (0.2 % apart; the Torizon pixel clock is not known here). The firmware's own T is not measured. With T = 16960 us the line time is 26.30 us. Both are used below, the difference is under 1 us per porch.
- Front porch = 12 lines = about 316 us. If the copy is at the start of VFP and the VSYNC event at the start of the sync pulse, A is about 316 us (inferred).
- If the VSYNC event is at the end of the sync pulse, A is 22 lines = about 580 us (inferred). Which edge raises VSYNC on the AM62P was not read (not measured; the AM62P TRM was not reached).
- If the copy is at the end of VFP, A would be near 0. The Linux comment says "at VFP" and does not say where in it; this extreme is not excluded by the sources but is outside the range used below.

### B: VSYNC event to callback (inferred)

Steps 4 to 8 are about 6 register accesses in the VIM path and the wrapper (3 VIM accesses plus entry, `_sw_isr_table` lookup), about 7 to 9 DSS accesses from the MCU domain, and Zephyr's semaphore give, the callback and the thread switch. **No source gives a cycle or microsecond figure for these accesses** and none was measured on the board (not measured). The path is a few hundred instructions plus about 10 to 12 device register accesses; with 0.3 to 3 us per access across the bridge (inferred assumption, no source), B is about 4 to 40 us. Another interrupt or an `irq_lock` section (`twoplane_commit` holds it) could delay it further (read from source: `ce_twoplane.c` `port->irq_lock`); no figure.

### Range (inferred)

| End | Rule | D |
| --- | --- | --- |
| low | A = 12 lines (316 us), B = 4 us | **320 us** (inferred) |
| high | A = 22 lines (580 us), B = 40 us | **620 us** (inferred) |

Both ends are inferred; D is **not measured**. The AM62P TRM's statement of where VSYNC rises and the board's firmware figure would replace this range. Both ends are well below T = 16960 us.

## Tool rerun

Host only, `python3 -I scripts/am62p-m3-03-params.py --frame-us 16960 --go-set-max-us 16933 --commit-to-latch-us 16933 --latch-to-callback-us D` (observed 2026-12-12, host; exit 0 for both). The first three inputs are the 2026-12-11 Torizon figures of the candidates document; D is the inferred value. Tool unchanged. The rule column is cut off at 110 characters here.

### D = 320 us (low end) (inferred)

```
m3-03 params: inputs frame-us=16960 go-set-max-us=16933 commit-to-latch-us=16933 (supplied by the caller, not 
latch-to-callback-us: 320 (supplied by the caller)
go-set-max-us: recorded only, does not size any parameter
tag: every rule below is inferred from the docs; no value is a measurement
PARAM                      | VALUE    | RULE
M3_PRESENT_TIMEOUT_MS      | 1000     | fixed: presented bound 1000 ms, docs/m3-03-test-plan.md s3.2 (read fro
M3_VSYNC_TIMEOUT_MS        | 68       | 4 * T, rounded up to ms: docs/m3-03-test-plan.md s3.1 'Wait for a vsyn
M3_POLL_MS                 | 16       | default 20 ms, lowered to one frame if T is shorter; no doc value (tes
M3_PERIOD_FRAMES           | 8        | frames to average T over: at least 8 (default) and at least ~100 ms; d
M3_LATCH_TIMEOUT_MS        | 204      | max(200, 12 * T, 5 * (L + T)) in ms (12 * T rounded to ms): 200 ms ~ 1
M3_STOP_C_MS               | 1020     | max(1000, 5 * latch timeout) ms: short hold = at least five latch time
M3_STOP_FRAMES             | 61       | frames spanning the stop-c time (ceil(STOP_C_MS * 1000 / T)): same hol
M3_SWEEP_COARSE_STEPS      | 8        | 8: seven fraction offsets plus one in the next frame, docs/m3-03-test-
M3_SWEEP_FINE_STEP_US      | 40       | max(10, D / 10 rounded up to 10 us): about ten steps across the latch-
M3_SWEEP_FINE_WINDOW_US    | 640      | max(200, 2 * D) rounded up to a step: D is the offset between the latc
M3_SWEEP_REPS              | 20       | 20 per offset: rule of three, docs/m3-03-test-plan.md s4.1
M3_BUSY_RETRIES_MAX        | 8        | default kept: docs/m3-03-test-plan.md s3.2 says 3 retries of one vsync
M3_BURST_N                 | 3        | 3: the design's example burst, docs/m3-03-test-plan.md s4.3; docs/m3-0
M3_BURST_FLIP_AT           | 1        | N // 2: the flip in the middle of the burst, docs/m3-03-test-plan.md s
M3_BURST_REPS              | 30       | 30 per within-frame row, docs/m3-03-test-plan.md s4.3
M3_BURST_LONG_N            | 64       | 64: the larger 'recorded' burst, meant to reach the event queue limit 
M3_CACHE_LINE_BYTES        | 32       | default kept: Cortex-R5 line, to be read on the board; not derived (te
note: scene 10 about 800 trials, about 54 s at 4 frames per trial (inferred)
```

Flags: `-DM3_SWEEP_FINE_STEP_US=40u -DM3_SWEEP_FINE_WINDOW_US=640u`; the full `-DEXTRA_CFLAGS` line is the last line of the tool's output (other values as in the candidates document).

### D = 620 us (high end) (inferred)

```
m3-03 params: inputs frame-us=16960 go-set-max-us=16933 commit-to-latch-us=16933 (supplied by the caller, not 
latch-to-callback-us: 620 (supplied by the caller)
go-set-max-us: recorded only, does not size any parameter
tag: every rule below is inferred from the docs; no value is a measurement
PARAM                      | VALUE    | RULE
M3_PRESENT_TIMEOUT_MS      | 1000     | fixed: presented bound 1000 ms, docs/m3-03-test-plan.md s3.2 (read fro
M3_VSYNC_TIMEOUT_MS        | 68       | 4 * T, rounded up to ms: docs/m3-03-test-plan.md s3.1 'Wait for a vsyn
M3_POLL_MS                 | 16       | default 20 ms, lowered to one frame if T is shorter; no doc value (tes
M3_PERIOD_FRAMES           | 8        | frames to average T over: at least 8 (default) and at least ~100 ms; d
M3_LATCH_TIMEOUT_MS        | 204      | max(200, 12 * T, 5 * (L + T)) in ms (12 * T rounded to ms): 200 ms ~ 1
M3_STOP_C_MS               | 1020     | max(1000, 5 * latch timeout) ms: short hold = at least five latch time
M3_STOP_FRAMES             | 61       | frames spanning the stop-c time (ceil(STOP_C_MS * 1000 / T)): same hol
M3_SWEEP_COARSE_STEPS      | 8        | 8: seven fraction offsets plus one in the next frame, docs/m3-03-test-
M3_SWEEP_FINE_STEP_US      | 70       | max(10, D / 10 rounded up to 10 us): about ten steps across the latch-
M3_SWEEP_FINE_WINDOW_US    | 1260     | max(200, 2 * D) rounded up to a step: D is the offset between the latc
M3_SWEEP_REPS              | 20       | 20 per offset: rule of three, docs/m3-03-test-plan.md s4.1
M3_BUSY_RETRIES_MAX        | 8        | default kept: docs/m3-03-test-plan.md s3.2 says 3 retries of one vsync
M3_BURST_N                 | 3        | 3: the design's example burst, docs/m3-03-test-plan.md s4.3; docs/m3-0
M3_BURST_FLIP_AT           | 1        | N // 2: the flip in the middle of the burst, docs/m3-03-test-plan.md s
M3_BURST_REPS              | 30       | 30 per within-frame row, docs/m3-03-test-plan.md s4.3
M3_BURST_LONG_N            | 64       | 64: the larger 'recorded' burst, meant to reach the event queue limit 
M3_CACHE_LINE_BYTES        | 32       | default kept: Cortex-R5 line, to be read on the board; not derived (te
note: scene 10 about 880 trials, about 60 s at 4 frames per trial (inferred)
```

Flags: `-DM3_SWEEP_FINE_STEP_US=70u -DM3_SWEEP_FINE_WINDOW_US=1260u`.

## Result

| D (inferred) | `M3_SWEEP_FINE_STEP_US` | `M3_SWEEP_FINE_WINDOW_US` | Scene 10 trials (tool note, inferred) |
| --- | --- | --- | --- |
| left out (candidates doc) | 10 | 200 | 960, about 65 s |
| 320 us | 40 | 640 | 800, about 54 s (inferred) |
| 620 us | 70 | 1260 | 880, about 60 s (inferred) |

All other parameters are identical for the three runs (read from the outputs). The placeholder window of 200 us is smaller than D at both ends of the range: it would not straddle the latch. A window of 640 to 1260 us does (inferred). Which end to use is a board decision; the larger window covers both ends (inferred).

## What this does not show

- D is not measured. The R5F's interrupt latency, the DSS register access time from the MCU domain and the position of the VSYNC event in the frame were not measured; the AM62P TRM was not read.
- The R5F image's video mode is not known (not measured: no image links, see [am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md)). If it differs from the RVT70 mode, A changes with its front porch and sync length.
- The tool's step rule (D/10) and window rule (2 * D) are the tool's; this study did not change them.
- No board was used and nothing was changed in the tool, `src/m3_03_scenes.c` or other docs.
