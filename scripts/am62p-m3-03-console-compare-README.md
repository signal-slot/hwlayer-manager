# am62p-m3-03-console-compare

Compares the console of the M3-03 board test (`tests/board/am62p_r5f_m3_03/`, scenes 9 to 12) with the host reference, the console of `scripts/check-am62p-m3-03-c.sh` (the same scenes behind the fake panel). Sibling of `am62p-console-compare.py`, which does the same for scenes 1 to 8. Host tool only. It claims no board result: it says whether two files agree.

```sh
sh scripts/check-am62p-m3-03-c.sh > host.txt
python3 -I scripts/am62p-m3-03-console-compare.py board.txt host.txt
sh scripts/am62p-m3-03-console-compare.test.sh
```

Exit 0 on `COMPARE PASS`, 1 on `COMPARE FAIL`, 2 on a usage or read error.

## What is read

Lines that contain `SCENE <n> ...`, `HOLD <n> ...`, `SWEEP 10 ...`, `BURST 11 ...`, `FLUSH <n> ...`, `RESULT PASS|FAIL (...)`, `SETUP: ...` or the `DRAW`/`FLUSH:` error lines of `src/m3_03_scenes.c`. Whatever precedes that text (a `[trace] ` prefix, a timestamp) is dropped; every other line (`BEGIN`, `PANEL`, `HOST:`, cargo output) is ignored. If a line repeats (a console holding two runs), the last one wins; `SWEEP` and `BURST` lines are summed up by the `SCENE 10 flip-sweep: period` and `SCENE 11 burst:` lines that close them.

## Output

```
SCENE <n>: MATCH | DIFF <field> board=<x> host=<y> | DIFF soft (not a failure): ... | MISSING ...
HOLD <n> <name>: MATCH | DIFF ... | MISSING ...
RESULT: ...
COMPARE PASS | COMPARE FAIL
```

A `SCENE <n>` line covers every line of that scene (steps, stop, sweep, burst, flush); the detail names the line. Each scene 9 to 12 must appear on both sides, else it is MISSING. `SETUP:` is printed after RESULT.

## Hard and soft

`docs/m3-03-board-test-design.md` says the timing, sweep and burst constants are parameters chosen on the board, and that which cases occurred in the sweep ("before", "mid-write", "dropped") is a result, not a requirement. The host fake panel simulates the latch at frame start; the board latches at real VSYNC.

Hard (a difference fails): scene and hold names, status and expected status, `+d` and expected `+d`, `presented`, `released` and expected, `events` (expected 0), buffer state and expected state, the `ok`/`FAIL` verdict of every line, `failed runs`, the count of `FAIL` sweep and burst lines, `other` in burst-long (expected 0), cache-flush alignment, line size and return code, the HOLD expectation (app colour, safety rectangle side, note), the RESULT verdict, failed-check count and flush errors, and any `SETUP:` failure or `DRAW`/`FLUSH:` error line present on one side only.

Soft (reported, not failed): absolute `commits` and `latched` (depend on what ran before), `busy retries`, `stopped for N vsyncs`, the measured frame `period`, the sweep's offset count and repetitions, the sums of before/mid-write/dropped, burst counts, `crossed a frame start`, burst-long `presents`/`accepted`/`busy`/`queue full`, the flushed `bytes` (panel size), the `SETUP: panel` line, the commit counts in the "changed while held" line, and `vsyncs` in RESULT. `SWEEP`/`BURST` lines are compared only as a total (offsets differ with the period).

Scene 12b (`cache-no-flush`) is skipped on the host (`SCENE 12 skipped (host)`). Its lines that the host lacks, and the `skipped` marker in RESULT, are reported as `SKIPPED` or soft, not failed.

The picture of each HOLD state is not read here: a photograph is judged with the console and register log (`scripts/camera-check.py`), never by this tool alone.
