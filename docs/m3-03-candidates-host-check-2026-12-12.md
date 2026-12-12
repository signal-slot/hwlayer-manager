# M3-03 scenes 9-12: host check with the 2026-12-12 candidate parameters (2026-12-12)

**Status: host only. A host pass says nothing about board timing.** The scenes ran behind the fake panel of `tests/board/am62p_r5f/host`, whose vsync is a function call, not a clock (read from source: `scripts/check-am62p-m3-03-c.sh` header, "A host PASS ... is not a board result"). No board was used. No final parameters are chosen here (inferred: that decision belongs to the board session).

## What was checked

[`m3-03-param-candidates-2026-12-12.md`](m3-03-param-candidates-2026-12-12.md) proposes one candidate set (inferred there). It differs from the source placeholders in seven constants (read from source: that doc, against `tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c` lines 52-127):

| Constant | Placeholder | Candidate |
| --- | --- | --- |
| `M3_VSYNC_TIMEOUT_MS` | 200 | 68 |
| `M3_POLL_MS` | 20 | 16 |
| `M3_LATCH_TIMEOUT_MS` | 200 | 204 |
| `M3_STOP_C_MS` | 1000 | 1020 |
| `M3_STOP_FRAMES` | 10 | 61 |
| `M3_SWEEP_REPS` | 1 | 20 |
| `M3_BURST_REPS` | 4 | 30 |

The other ten constants of the candidate set (`M3_PRESENT_TIMEOUT_MS` 1000, `M3_PERIOD_FRAMES` 8, `M3_SWEEP_COARSE_STEPS` 8, `M3_SWEEP_FINE_STEP_US` 10, `M3_SWEEP_FINE_WINDOW_US` 200, `M3_BUSY_RETRIES_MAX` 8, `M3_BURST_N` 3, `M3_BURST_FLIP_AT` 1, `M3_BURST_LONG_N` 64, `M3_CACHE_LINE_BYTES` 32) equal the placeholders (read from source). So M3_BURST_N and the sweep window and step are unchanged by the candidates, and the host run cannot tell them from the placeholders.

## How the script compiles the scenes (read from source)

`scripts/check-am62p-m3-03-c.sh` builds `composition-ffi-staticlib` with cargo and reads the `.a` path from cargo's JSON. It then runs `cc -std=c11 -Wall -Wextra -Werror -pedantic` with the include paths `crates/composition-ffi/include`, `backends/twoplane`, `tests/board/am62p_r5f/{src,host}` and `tests/board/am62p_r5f_m3_03/src`, on `m3_03_host.c`, `m3_03_scenes.c`, `am62p_r5f/src/scenes.c` and `ce_twoplane.c`, linked with the library, `-lpthread -ldl -lm`. It takes no extra flags. Every constant is guarded by `#ifndef`, so a `-D` option overrides it (read from source: `m3_03_scenes.c`).

## Commands (observed 2026-12-12, host)

Scratch directory under `$TMPDIR`; nothing in the repository was changed. `LIB` is the static library the script's cargo step produces (`cargo build --locked -p composition-ffi-staticlib`). `FLAGS` is empty for the placeholders.

```
root=$(pwd); app=$root/tests/board/am62p_r5f_m3_03; base=$root/tests/board/am62p_r5f; tp=$root/backends/twoplane
cc -std=c11 -Wall -Wextra -Werror -pedantic $FLAGS \
  -I$root/crates/composition-ffi/include -I$tp -I$base/src -I$base/host -I$app/src \
  $app/host/m3_03_host.c $app/src/m3_03_scenes.c $base/src/scenes.c $tp/ce_twoplane.c "$LIB" \
  -lpthread -ldl -lm -o "$TMPDIR/chk/set.bin"
"$TMPDIR/chk/set.bin"
```

Candidate `FLAGS` (the `--flags-only` line of the candidates doc, as plain `-D` options):

```
-DM3_PRESENT_TIMEOUT_MS=1000u -DM3_VSYNC_TIMEOUT_MS=68u -DM3_POLL_MS=16u -DM3_PERIOD_FRAMES=8u -DM3_LATCH_TIMEOUT_MS=204u -DM3_STOP_C_MS=1020u -DM3_STOP_FRAMES=61u -DM3_SWEEP_COARSE_STEPS=8u -DM3_SWEEP_FINE_STEP_US=10u -DM3_SWEEP_FINE_WINDOW_US=200u -DM3_SWEEP_REPS=20u -DM3_BUSY_RETRIES_MAX=8u -DM3_BURST_N=3u -DM3_BURST_FLIP_AT=1u -DM3_BURST_REPS=30u -DM3_BURST_LONG_N=64u -DM3_CACHE_LINE_BYTES=32u
```

Each of the seven differing constants was also built alone, `FLAGS=-D<NAME>=<value>u`, to see which one moves what.

## RESULT lines (observed 2026-12-12, host)

All compiled with no warning and exited 0. Host time is wall time of one run of the binary, not including compile; it is under 0.05 s for every set, so the two-decimal figure below is a floor of the clock's resolution, not a measurement of anything on the board.

| Set | Exit | Host time | RESULT line |
| --- | --- | --- | --- |
| placeholders | 0 | 0.00 s | `RESULT PASS (scenes 9-12, 12b skipped on the host, flush errors 0, vsyncs 277)` |
| candidate (all seven) | 0 | 0.02 s | `RESULT PASS (scenes 9-12, 12b skipped on the host, flush errors 0, vsyncs 2636)` |
| `M3_VSYNC_TIMEOUT_MS=68u` alone | 0 | 0.00 s | `RESULT PASS (... vsyncs 277)` |
| `M3_POLL_MS=16u` alone | 0 | 0.00 s | `RESULT PASS (... vsyncs 277)` |
| `M3_LATCH_TIMEOUT_MS=204u` alone | 0 | 0.00 s | `RESULT PASS (... vsyncs 277)` |
| `M3_STOP_C_MS=1020u` alone | 0 | 0.00 s | `RESULT PASS (... vsyncs 278)` |
| `M3_STOP_FRAMES=61u` alone | 0 | 0.00 s | `RESULT PASS (... vsyncs 379)` |
| `M3_SWEEP_REPS=20u` alone | 0 | 0.02 s | `RESULT PASS (... vsyncs 2481)` |
| `M3_BURST_REPS=30u` alone | 0 | 0.00 s | `RESULT PASS (... vsyncs 329)` |

Every "..." is `scenes 9-12, 12b skipped on the host, flush errors 0`. Every run also printed `HOST: holds 9 (panel wrong 0), cache cleans 9 (not a whole buffer 0), wakes <vsyncs>, lock depth 0` (observed 2026-12-12, host), with no `FAIL` line.

`sh scripts/check-am62p-m3-03-c.sh` (unchanged, placeholders) still prints `ok: RESULT PASS on the host (not a board result)` with vsyncs 277 (observed 2026-12-12, host).

## Which candidates pass and why

- **All pass; none fails** on the host (observed 2026-12-12).
- The vsync count rises with the constants that scale repetitions or hold lengths: `M3_SWEEP_REPS` 1 to 20 (277 to 2481 alone), `M3_STOP_FRAMES` 10 to 61 (379), `M3_BURST_REPS` 4 to 30 (329), `M3_STOP_C_MS` 1020 (278, one more frame). The full set gives 2636, which is not the sum of the single runs; no further decomposition was done (not measured). Scene 9 held the stop for 61 and 64 vsyncs under the candidate set, as the frame constants say (observed 2026-12-12, host console).
- `M3_VSYNC_TIMEOUT_MS`, `M3_POLL_MS` and `M3_LATCH_TIMEOUT_MS` left the count unchanged at 277 (observed). That fits the fake panel delivering vsyncs by call without waiting, so these timeouts are never close to firing on the host (inferred). The host therefore cannot show whether 68 ms, 16 ms or 204 ms are right or wrong for a 16960 us frame.
- Scene 12b (cache, uncached read-back) is skipped on the host in every set, because the fake panel reads buffers directly (observed, console line).

## What this does not show

- A host pass says nothing about board timing. The fake panel has no frame period, no GO bit and no latch delay (read from source: `tests/board/am62p_r5f/host`; inferred from the unchanged counts above).
- The candidates are still inferred from `tidss` figures, not the firmware (see the candidates doc). The choice of final parameters is not made here.
- Not measured: wall-clock time of the scenes on the board. With T = 16960 us the vsync count of 2636 would be about 45 s of frames (inferred, arithmetic only, and the candidates doc estimates scene 10 alone at about 65 s with 4 frames per trial); the host figure does not support either number.
- The fine sweep window and step, and `M3_BURST_N`, equal the placeholders in the candidate set, so this check adds nothing on them.
