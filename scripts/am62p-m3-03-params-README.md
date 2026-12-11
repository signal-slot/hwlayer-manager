# am62p-m3-03-params.py: M3-03 scene parameters from timing inputs

`am62p-m3-03-params.py` turns three timing numbers into the `M3_*` compile-time constants of scenes 9 to 12 (`tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c`), which the source marks "to be chosen on the board". Run it with `python3 -I`; it uses the standard library only and touches no device and no file.

**No value it prints is a measurement.** The three inputs are numbers the caller supplies (from a board session, once there is one); the tool only applies rules. Every rule below is **inferred** from the docs. Nothing here comes from a board run. The values are a starting point for the board session, not a result; the session's report says what was actually used.

## Use

```sh
python3 -I scripts/am62p-m3-03-params.py --frame-us 16667 --go-set-max-us 200 --commit-to-latch-us 8000
python3 -I scripts/am62p-m3-03-params.py ... --set M3_SWEEP_REPS=5 --set BURST_N=4
python3 -I scripts/am62p-m3-03-params.py ... --flags-only
```

The numbers above are examples to show the format, not measured values.

- `--frame-us` T, the frame period.
- `--go-set-max-us` G, the longest time the GO bit stays set after a commit (M3-01). It is the wait from the GO write to the next frame boundary and ranges over a whole frame (16933 us of 16960 us under Torizon on 2026-12-11), so it is **recorded only** and sizes no parameter.
- `--latch-to-callback-us` D (optional), the offset between the latch (GO clear) and the firmware's vsync callback (TP section 4.2). It sizes the fine sweep. Without it the tool prints `not measured` and keeps the source placeholders (step 10 us, window 200 us).
- `--commit-to-latch-us` L, the commit-to-latch latency, the largest seen (M3-01, still open).
- `--set M3_NAME=VALUE` (repeatable; the `M3_` prefix and a `u` suffix are optional) overrides any constant. Derived values do not follow an override: the caller owns the combination, and it is checked.

Output: a table (parameter, value, the rule and the doc section it came from), a note with the estimated number of scene 10 trials, and as the last line one argument `-DEXTRA_CFLAGS='-DM3_...=...u ...'` for `west build -- <that argument>`. The app's `CMakeLists.txt` has no option of its own for these constants; its comment says to pass them with `-DEXTRA_CFLAGS`, which Zephyr's build adds to the compile flags. With `--flags-only` only that line is printed. All 17 constants are always in the line, so the build does not depend on the source's defaults.

Exit status: 0 printed, 1 refused (message on stderr), 2 usage error.

## Rules

Section numbers are those of `docs/m3-03-test-plan.md` (TP) and `docs/m3-03-board-test-design.md` (DES). Tag of every rule: inferred.

| Parameter | Rule | Where |
| --- | --- | --- |
| `M3_PRESENT_TIMEOUT_MS` | 1000, the presented bound | TP section 3.2 |
| `M3_VSYNC_TIMEOUT_MS` | 4 * T, rounded up to ms | TP section 3.1, "Wait for a vsync" |
| `M3_POLL_MS` | 20, lowered to one frame in ms if T is shorter; the docs give no value | source defaults |
| `M3_PERIOD_FRAMES` | at least 8 and at least about 100 ms of frames | TP section 3.1, T measured by the firmware |
| `M3_LATCH_TIMEOUT_MS` | max(200, 12 * T, 5 * (L + T)); the last term is this tool's floor, so a slow latch does not trip it | TP section 3.2 |
| `M3_STOP_C_MS` | max(1000, 5 * latch timeout): a short hold is at least five latch timeouts | TP section 3.2 and section 5 |
| `M3_STOP_FRAMES` | ceil(`M3_STOP_C_MS` * 1000 / T): the same hold in frames | TP section 5, "Stop duration" |
| `M3_SWEEP_COARSE_STEPS` | 8: seven fraction offsets plus one in the next frame | TP section 4.2 |
| `M3_SWEEP_FINE_STEP_US` | max(10, D / 10 rounded up to 10 us); 10 without D | TP section 4.2 (microsecond offsets) |
| `M3_SWEEP_FINE_WINDOW_US` | max(200, 2 * D), rounded up to a whole step; 200 without D | TP sections 3.1 and 4.2 (the latch is a little before the callback) |
| `M3_SWEEP_REPS` | 20 | TP section 4.1 (rule of three) |
| `M3_BUSY_RETRIES_MAX` | 8, the source default kept: the plan's 3 retries are one vsync apart, the draft's loop does not wait, so no count follows from the inputs | TP section 3.2 |
| `M3_BURST_N` | 3 | TP section 4.3, DES scene 11 |
| `M3_BURST_FLIP_AT` | N // 2 | TP section 4.3 |
| `M3_BURST_REPS` | 30 | TP section 4.3 |
| `M3_BURST_LONG_N` | 64 | TP section 4.3 |
| `M3_CACHE_LINE_BYTES` | 32, kept; to be read on the board | scene 12 block of the source |

## Refusals

The tool refuses (exit 1) when the result would break one of the `_Static_assert`s of the source: `M3_STOP_C_MS` not above `M3_LATCH_TIMEOUT_MS`; `M3_BURST_N` below 2 or `M3_BURST_FLIP_AT` not below it; a zero coarse-step count or fine step; a zero `M3_PERIOD_FRAMES` or `M3_BURST_LONG_N`. It also refuses, as inferred preconditions of its own: a fine window not below T (scene 10 then reports no usable period) or below the fine step; a latch timeout above half the presented bound (TP section 3.2: well inside it) or under two times (L + T) (it would fire on a healthy GO bit); a vsync timeout under two frames; a cache line that is not a power of two; and a scene 10 estimated over the 300 s host watchdog (TP section 3.2; four frames per trial is this tool's guess). Inputs that are not positive, G or D not below T (a D whose window reaches T is refused by the window rule), or any value above 32 bits are refused too.

## Not covered

- The inputs are not read from any file or from `scripts/am62p-gobit-*` output; join them by hand.
- Burst class (within or split by a frame start) depends on how long `ce_present` takes on the R5F, which no input here describes.
- Test: `sh scripts/am62p-m3-03-params.test.sh`.
