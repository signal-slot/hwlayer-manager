# M3-03 candidate scene parameters from the 2026-12-11 Torizon figures (2026-12-12)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

**Status: candidates, not chosen and not measured on the board (inferred).** The values below come from `scripts/am62p-m3-03-params.py` applied to figures that [m3-03-am62p-report-2026-12-11.md](m3-03-am62p-report-2026-12-11.md) observed with Linux `tidss` as the producer. No firmware ran. The board session decides what is used (inferred).

## Inputs

All three inputs were observed on 2026-12-11 under Torizon, with `tidss` as the producer, not the R5F firmware (observed 2026-12-11, report section "GO bit and commit-to-latch (M3-01), measured under Torizon").

| Tool option | Value | Source line | Tag |
| --- | --- | --- | --- |
| `--frame-us` T | 16960 us | [report](m3-03-am62p-report-2026-12-11.md) line 76 (16960.23 us, 58.961 Hz, 1244 periods); `m3-03-am62p/gobit-edges-stats.txt` line 8 (`PERIOD-US 16960.23`) | observed 2026-12-11, Torizon |
| `--go-set-max-us` G | 16933 us | report line 77 (upper bound on the longest set period, 16933 us); `gobit-edges-stats.txt` line 5 (`SETUS-UPPER max=16933.1`) | observed 2026-12-11, Torizon |
| `--commit-to-latch-us` L (upper bound) | 16933 us | report line 87 (GO write to GO clear: under 7 us up to 16933 us, never more, for a producer not synchronised to the frame) | observed 2026-12-11, Torizon; the bound is for `tidss`, not the firmware |
| `--latch-to-callback-us` D | left out | report line 93 (not measured: it needs firmware) | not measured |

L is the time from the GO write to the latch. It was taken as the largest value seen, as the tool asks. The firmware's own commit-to-latch latency is not measured (report line 92). D, the offset between the latch and the firmware's vsync callback, is not measured. Without D the tool keeps the source placeholders for the fine sweep (step 10 us, window 200 us) (read from source: tool output below).

## Tool output

`python3 -I scripts/am62p-m3-03-params.py --frame-us 16960 --go-set-max-us 16933 --commit-to-latch-us 16933` exited 0 (observed 2026-12-12, host). Every rule in it is inferred from the docs; no value is a measurement.

```
m3-03 params: inputs frame-us=16960 go-set-max-us=16933 commit-to-latch-us=16933 (supplied by the caller, not measured here)
latch-to-callback-us: not measured (fine sweep keeps the source placeholders)
go-set-max-us: recorded only, does not size any parameter
tag: every rule below is inferred from the docs; no value is a measurement
PARAM                      | VALUE    | RULE
M3_PRESENT_TIMEOUT_MS      | 1000     | fixed: presented bound 1000 ms, docs/m3-03-test-plan.md s3.2 (read from source there)
M3_VSYNC_TIMEOUT_MS        | 68       | 4 * T, rounded up to ms: docs/m3-03-test-plan.md s3.1 'Wait for a vsync'
M3_POLL_MS                 | 16       | default 20 ms, lowered to one frame if T is shorter; no doc value (tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c)
M3_PERIOD_FRAMES           | 8        | frames to average T over: at least 8 (default) and at least ~100 ms; docs/m3-03-test-plan.md s3.1 (T measured by the firmware)
M3_LATCH_TIMEOUT_MS        | 204      | max(200, 12 * T, 5 * (L + T)) in ms (12 * T rounded to ms): 200 ms ~ 12 frames and never fires on a healthy GO bit, docs/m3-03-test-plan.md s3.2; the 5 * (L + T) floor is this tool's
M3_STOP_C_MS               | 1020     | max(1000, 5 * latch timeout) ms: short hold = at least five latch timeouts, docs/m3-03-test-plan.md s3.2, s5 (9c)
M3_STOP_FRAMES             | 61       | frames spanning the stop-c time (ceil(STOP_C_MS * 1000 / T)): same hold as 9c, docs/m3-03-test-plan.md s5 'Stop duration'
M3_SWEEP_COARSE_STEPS      | 8        | 8: seven fraction offsets plus one in the next frame, docs/m3-03-test-plan.md s4.2 (code spreads them evenly)
M3_SWEEP_FINE_STEP_US      | 10       | 10: source default kept, latch-to-callback offset not measured (give --latch-to-callback-us); docs/m3-03-test-plan.md s4.2
M3_SWEEP_FINE_WINDOW_US    | 200      | 200: source default kept, latch-to-callback offset not measured (give --latch-to-callback-us); docs/m3-03-test-plan.md s3.1, s4.2
M3_SWEEP_REPS              | 20       | 20 per offset: rule of three, docs/m3-03-test-plan.md s4.1
M3_BUSY_RETRIES_MAX        | 8        | default kept: docs/m3-03-test-plan.md s3.2 says 3 retries of one vsync each, but the draft's retry loop does not wait, so no count follows from T or L
M3_BURST_N                 | 3        | 3: the design's example burst, docs/m3-03-test-plan.md s4.3; docs/m3-03-board-test-design.md scene 11
M3_BURST_FLIP_AT           | 1        | N // 2: the flip in the middle of the burst, docs/m3-03-test-plan.md s4.3 (N = 3 gives 1)
M3_BURST_REPS              | 30       | 30 per within-frame row, docs/m3-03-test-plan.md s4.3
M3_BURST_LONG_N            | 64       | 64: the larger 'recorded' burst, meant to reach the event queue limit of 148, docs/m3-03-test-plan.md s4.3
M3_CACHE_LINE_BYTES        | 32       | default kept: Cortex-R5 line, to be read on the board; not derived (tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c, scene 12 block)
note: scene 10 about 960 trials, about 65 s at 4 frames per trial (inferred)
```

The `-DEXTRA_CFLAGS` line, from the same inputs with `--flags-only` (observed 2026-12-12, host; the line equals the last line of the full run):

```
-DEXTRA_CFLAGS='-DM3_PRESENT_TIMEOUT_MS=1000u -DM3_VSYNC_TIMEOUT_MS=68u -DM3_POLL_MS=16u -DM3_PERIOD_FRAMES=8u -DM3_LATCH_TIMEOUT_MS=204u -DM3_STOP_C_MS=1020u -DM3_STOP_FRAMES=61u -DM3_SWEEP_COARSE_STEPS=8u -DM3_SWEEP_FINE_STEP_US=10u -DM3_SWEEP_FINE_WINDOW_US=200u -DM3_SWEEP_REPS=20u -DM3_BUSY_RETRIES_MAX=8u -DM3_BURST_N=3u -DM3_BURST_FLIP_AT=1u -DM3_BURST_REPS=30u -DM3_BURST_LONG_N=64u -DM3_CACHE_LINE_BYTES=32u'
```

Only M3_VSYNC_TIMEOUT_MS (68), M3_POLL_MS (16), M3_LATCH_TIMEOUT_MS (204), M3_STOP_C_MS (1020), M3_STOP_FRAMES (61), M3_SWEEP_REPS (20) and M3_BURST_REPS (30) follow from T or L or differ from the 2026-12-11 report's list of host placeholders (read from source: report line 99 against the table above). The others equal the placeholders. The 2026-12-11 report's earlier attempt with the same figures was refused by the tool (report line 104); the tool has since been changed to take D, not G, for the window (read from source: `scripts/am62p-m3-03-params-README.md`).

## Host checks

All host only, on the machine that wrote this document (observed 2026-12-12). None is a board result.

- `sh scripts/check-am62p-m3-03-params.sh`: `PARAMS PASS (14 sets; host only, not a board result)`, all 14 sets `PASS`, including `d-sized`, which uses a synthetic D fixture and not these inputs.
- `sh scripts/check-am62p-m3-03-c.sh`: `ok: RESULT PASS on the host (not a board result)`; console `RESULT PASS (scenes 9-12, 12b skipped on the host, flush errors 0, vsyncs 277)`. It builds with the source defaults.
- Neither script takes the generated flags. So the host scenes were also built by hand with the same compiler line and sources as `check-am62p-m3-03-params.sh` (`-std=c11 -Wall -Wextra -Werror -pedantic`, `m3_03_host.c`, `m3_03_scenes.c`, `scenes.c`, `ce_twoplane.c`, the engine static library), adding the flags inside `-DEXTRA_CFLAGS='...'` as plain `-D` options, in a scratch directory, nothing committed. It compiled with no warning, ran with exit 0 and printed `RESULT PASS (scenes 9-12, 12b skipped on the host, flush errors 0, vsyncs 2636)` and `HOST: holds 9 (panel wrong 0), cache cleans 9 (not a whole buffer 0), wakes 2636, lock depth 0`. The vsync count is the host fake's, not a frame count of the board. Scene 12b is skipped on the host (the fake panel reads the buffers directly).

## What this does not show

- These are candidates (inferred). They are not chosen and not measured on the board. `src/m3_03_scenes.c` is unchanged.
- D, the latch-to-callback offset of the firmware, is not measured. The fine sweep window and step are therefore the source placeholders, and the window decision is open.
- The firmware's own commit-to-latch latency and GO bit after a commit are not measured. The L used is an upper bound for `tidss`, which does not synchronise to the frame; the firmware may behave differently, and the mode the R5F image programs is not known (not measured: no image).
- G does not size any parameter.
- The board session decides the values, from the firmware's own frame period and latch timing, and its report says what was used.
