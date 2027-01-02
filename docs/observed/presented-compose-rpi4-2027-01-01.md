# Raspberry Pi 4 (vc4): presented composed frames, `rotate --precompose --frame-records`, 2027-01-01

What a frame costs on the Raspberry Pi 4 (BCM2711, Cortex-A72, vc4) when the engine's in-place CPU blend is really
presented: 5 runs of 300 composed frames through a one-plane kernel lease, 2 uncomposed control runs, and the blend bench
in the same session, all under `performance`. Plan #506, item `base-rpi4`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2027-01-01** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction between records, a ratio or a conclusion), **read from source**, **not measured**. Host names, addresses,
serial numbers, UART paths and credentials are left out.

Derived figures recomputed from the raw logs on 2027-01-01 with `compose-latch-metrics.py`, `presented-compose-summary.py`,
`presented-frame-terms.py` and a throwaway calculation over the `frame_times` records; no new measurement. Not checkable,
as the raw files do not hold them: board model, kernel version, source commit, smoke test.

Updated on 2027-01-02, from the same raw logs and from the later [drift page](rpi4-blend-drift-2027-01-01.md): the two
blend levels are named, and presented and bench times are compared on the same level only. No new measurement.

## Result in short

- The board composes: 300 of 300 frames in each of the 5 runs, 0 dropped (observed 2027-01-01).
- **The display is 1080x1080, so the overlay is 540x540: 291600 pixels per frame, 0.5625 times the 518400 of the pages
  made at 1920x1080** (observed 2027-01-01; ratio inferred). Do not compare times per frame with those pages directly.
- Two flips are 5 refresh periods apart in all 1495 steady frames (observed 2027-01-01): 83.2 ms per frame, 12.0 frames
  per second (inferred).
- Without the first frame, the blend takes 60.0 to 62.0 ms (run medians; median 61.9 ms, observed 2027-01-01). The rest of
  the commit call takes 0.2 ms, which includes printing the `compose` record (inferred).
- The blend has two levels. Runs 1 and 2 are on the lower one (about 60.1 ms), runs 4 and 5 on the upper one (about
  61.9 ms); run 3 starts on the lower and is on the upper from submission 5 (observed 2027-01-01; naming the levels
  inferred). The [drift page](rpi4-blend-drift-2027-01-01.md) found that the level follows the board's temperature, with
  hysteresis (inferred). The likely cause is the memory refresh rate (inferred, not measured).
- The commit returns 67.4 ms (runs 1 and 2) or 69.3 ms (runs 3 to 5) after the previous flip. That misses 4 periods
  (66.6 ms) by 0.8 or 2.7 ms (inferred).
- Periods counted from the flip timestamps (flip-to-flip time over R, rounded) equal `flip_seq_diff` in every steady
  frame (inferred).
- Uncomposed on two planes, the same scene flips every period, with a 0.06 ms commit (observed 2027-01-01).

## Set-up

The board model, kernel version and source commit are the session's record; the raw files do not hold them.

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `6693aefa`, unchanged | observed 2027-01-01 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl, sha256 `712503b5…18e1` (the binary of the Raspberry Pi 5 pages of 2026-12-31); equal on host and board, like the scripts, see [`conditions.txt`](presented-compose-rpi4-2027-01-01/conditions.txt) | observed 2027-01-01 |
| Board | Raspberry Pi 4 Model B Rev 1.4, kernel `6.12.62+rpt-rpi-v8`, not rebooted | observed 2027-01-01 |
| Device, output | `/dev/dri/card1` (`vc4`), `HDMI-A-1` (connector 33, CRTC 100), 1080x1080, `refresh_mhz=60069` | observed 2027-01-01 |
| Refresh period R | floor(1000000000 / 60069) = 16647 us; the harness prints `period_us=16647` too | inferred |
| Planes of the output | primary 89, overlays 125 to 268 in steps of 11, cursor 686 | observed 2027-01-01 |
| Lease | `lease_check leased_planes=89 engine_planes=89` in all 5 composed runs: the primary plane only | observed 2027-01-01 |
| Control planes | `planes=89,125` over `--source master`: nothing composed | observed 2027-01-01 |
| Scene | `rotate`: an opaque overlay of half the width and height, here 540x540 at (270, 270), in a 1080x1080 base | read from source; sizes observed 2027-01-01 |
| Core | `taskset -c 2` for every harness and bench run; the driver script on core 0; **no sampler** | observed 2027-01-01 |
| Harness output | held in memory by the reader of a pipe, written to the card after the run, then `sync` | observed 2027-01-01 |
| Display clients | none before or after any run, `display-guard.sh detect` empty; nothing was stopped, so nothing had to be restored | observed 2027-01-01 |

Commands, one after another, 10:09 to 10:17 UTC. Order: governor pinned, control 1, `perf` 1 to 5, control 2, bench 1 to 3,
governor restored.

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source master --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --sizes 960x540,540x540 --paths blend,blend+sync,shadow-frame
```

All 10 exited 0 with an empty stderr (observed 2027-01-01). The bench has 540x540 besides 960x540 because that is the
overlay presented here. A smoke test (5 frames per source, 3 bench iterations) ran first; it is in no figure here, and its
output is not in the raw files. The driver script is printed in `conditions.txt`.

## Governor, clock, temperature, throttling

The governor was `ondemand` as found, pinned for the whole session with `precompose-board-conditions.sh` (`PIN performance`)
and put back (`RESTORE ondemand ok`). The governor file is writable by root only; `sudo` was used for the pin, the restore,
removing the state file, reading the kernel log, and read-only checks before the session (open DRM files, debugfs).

| Item | Value | Tag |
| --- | --- | --- |
| Clock | 1800000 kHz (the maximum) in every snapshot, before and after each run | observed 2027-01-01 |
| Temperature (`cpu-thermal`), start and end | 64.76 °C as found, 74.98 °C after the restore | observed 2027-01-01 |
| Temperature before / after `perf` 1 to 5 | 65.73 / 67.19, 67.68 / 67.68, 68.65 / 69.14, 69.14 / 69.14, 68.65 / 70.11 °C | observed 2027-01-01 |
| Temperature before / after control 1 and 2 | 64.76 / 64.76, 70.60 / 70.11 °C | observed 2027-01-01 |
| Temperature before / after bench 1 to 3 | 70.11 / 71.58, 72.55 / 73.04, 73.04 / 74.01 °C | observed 2027-01-01 |
| Throttling flags | `throttled=0x0` in every snapshot | observed 2027-01-01 |
| Clock and temperature during a run | no sampler ran | not measured |

## Composed runs: `STAT` lines, first frame included

Copied from the `-metrics.txt` files (`compose-latch-metrics.py --refresh-us 16647`). `blend_us` and `flip_seq_diff`
are observed 2027-01-01 (the latter a count between two flips); `commit_minus_blend_us` and `commit_to_flip_us` are
subtractions, inferred. The maximum of `commit_minus_blend_us` is the first frame in every run.

| log | metric | n | of | median | p95 | max |
|---|---|---|---|---|---|---|
| perf-run1 | blend_us | 300 | 300 | 60058 | 60373 | 64607 |
| perf-run1 | commit_minus_blend_us | 300 | 300 | 196 | 272 | 7756 |
| perf-run1 | commit_to_flip_us | 300 | 300 | 76136 | 76238 | 76298 |
| perf-run1 | flip_seq_diff | 299 | 300 | 5 | 5 | 5 |
| perf-run2 | blend_us | 300 | 300 | 60049 | 60323 | 64855 |
| perf-run2 | commit_minus_blend_us | 300 | 300 | 187.5 | 280 | 14000 |
| perf-run2 | commit_to_flip_us | 300 | 300 | 76097 | 76226 | 76301 |
| perf-run2 | flip_seq_diff | 299 | 300 | 5 | 5 | 5 |
| perf-run3 | blend_us | 300 | 300 | 61942.5 | 62224 | 67945 |
| perf-run3 | commit_minus_blend_us | 300 | 300 | 197 | 294 | 14489 |
| perf-run3 | commit_to_flip_us | 300 | 300 | 76092.5 | 76217 | 76322 |
| perf-run3 | flip_seq_diff | 299 | 300 | 5 | 5 | 5 |
| perf-run4 | blend_us | 300 | 300 | 61954.5 | 62291 | 66181 |
| perf-run4 | commit_minus_blend_us | 300 | 300 | 207.5 | 284 | 16312 |
| perf-run4 | commit_to_flip_us | 300 | 300 | 76097 | 76223 | 76291 |
| perf-run4 | flip_seq_diff | 299 | 300 | 5 | 5 | 5 |
| perf-run5 | blend_us | 300 | 300 | 61982 | 62336 | 67151 |
| perf-run5 | commit_minus_blend_us | 300 | 300 | 205.5 | 295 | 17934 |
| perf-run5 | commit_to_flip_us | 300 | 300 | 76063 | 76181 | 77245 |
| perf-run5 | flip_seq_diff | 299 | 300 | 5 | 5 | 5 |

## Steady state, without submission 1

The full outputs of `presented-compose-summary.py --refresh-us 16647` are
[`summary-perf.md`](presented-compose-rpi4-2027-01-01/summary-perf.md) and
[`summary-control.md`](presented-compose-rpi4-2027-01-01/summary-control.md) (`--control`). The flip-to-flip,
previous-flip and commit-return rows are not printed by that script; they are subtractions of `frame_times` fields.

Medians over submissions 2 to 300 of each run, then the median, lowest and highest of the run medians. `blend_us`,
`commit_us` and `flip_seq_diff` are observed 2027-01-01; the other rows are inferred (subtractions, a rounding up).

| set | metric | per-run medians, run 1 first | median | min | max |
| --- | --- | --- | --- | --- | --- |
| perf | blend_us | 60058 / 60049 / 61943 / 61955 / 61982 | 61943 | 60049 | 61982 |
| perf | commit_us | 60258 / 60239 / 62139 / 62168 / 62199 | 62139 | 60239 | 62199 |
| perf | commit_minus_blend_us | 196 / 187 / 197 / 207 / 205 | 197 | 187 | 207 |
| perf | commit_to_flip_us | 76137 / 76097 / 76093 / 76097 / 76062 | 76097 | 76062 | 76137 |
| perf | commit return to flip, us | 15870 / 15871 / 13953 / 13918 / 13872 | 13953 | 13872 | 15871 |
| perf | previous flip to commit start, us | 7100 / 7136 / 7142 / 7139 / 7172 | 7139 | 7100 | 7172 |
| perf | previous flip to commit return, us | 67367 / 67367 / 69285 / 69319 / 69363 | 69285 | 67367 | 69363 |
| perf | flip to flip, us | 83236 / 83236 / 83236 / 83236 / 83236 | 83236 | 83236 | 83236 |
| perf | flip_seq_diff | 5 / 5 / 5 / 5 / 5 | 5 | 5 | 5 |
| perf | ceil(commit_to_flip_us / R) | 5 / 5 / 5 / 5 / 5 | 5 | 5 | 5 |
| control | commit_us | 64 / 63 | 63.5 | 63 | 64 |
| control | commit_to_flip_us | 15386 / 15354 | 15370 | 15354 | 15386 |
| control | commit return to flip, us | 15319 / 15293 | 15306 | 15293 | 15319 |
| control | previous flip to commit start, us | 1261 / 1293 | 1277 | 1261 | 1293 |
| control | previous flip to commit return, us | 1327 / 1355 | 1341 | 1327 | 1355 |
| control | flip to flip, us | 16647 / 16647 | 16647 | 16647 | 16647 |
| control | flip_seq_diff | 1 / 1 | 1 | 1 | 1 |
| control | ceil(commit_to_flip_us / R) | 1 / 1 | 1 | 1 | 1 |

The control has no blend, so it has no `blend_us` or `commit_minus_blend_us`.

**The blend has two levels** ([drift page](rpi4-blend-drift-2027-01-01.md): about 60.1 ms and 61.9 ms). By run, from the
`compose` records, without submission 1:

| Run | Level | Median blend_us |
| --- | --- | --- |
| perf-run1, perf-run2 | lower | 60058, 60049 |
| perf-run3, submissions 2 and 3 | lower | 60067 and 59999 (single values) |
| perf-run3, submission 4 | in the step | 60935 |
| perf-run3, submissions 5 to 300 | upper | near 61.9 ms; the run median is 61942.5 |
| perf-run4, perf-run5 | upper | 61954.5, 61982 |

The times are observed 2027-01-01, the level names inferred. A few single frames in runs 1 and 2 are above 61 ms, never
more than two in a row (observed 2027-01-01): spikes, not a change of level (inferred). The step is about 1.9 ms, 3 %
(inferred). The clock read the same 1800000 kHz before and after every run and no throttling flag was set; the temperature
was 68.65 °C just before run 3 (observed 2027-01-01). The change did not alter the period count.

The [drift page](rpi4-blend-drift-2027-01-01.md) repeated this run later the same day. It saw the same step inside a run,
and saw it undone by cooling and come back. It found that the level follows the SoC temperature with hysteresis, and that
the bench has the same step (inferred there). The likely cause is that the firmware refreshes the SDRAM more often when it
is warm (inferred, not measured).

Where the 5 periods come from (inferred):

- 4 periods are 66.59 ms. The median commit return is 0.78 ms past that in runs 1 and 2, and 2.70 to 2.77 ms past it in
  runs 3 to 5. The earliest return of all 1495 steady frames is 67.06 ms, still 0.47 ms too late. So every frame
  waits for the 5th flip, 15.9 or 13.9 ms later.
- `commit_start_ns` plus `latency_us` is about 0.44 ms before `flip_ns` (median of every run, composed and control), so the
  harness sees the latch before the flip's timestamp, as on the Raspberry Pi 5. If the cut-off for a flip lies there too,
  the margins are about 1.2 and 3.1 to 3.2 ms. The exact cut-off: not measured.
- About 7.1 ms of each composed frame lies between the previous flip and the commit start; in the control it is 1.3 ms.
  With `--precompose` the harness redraws the whole base there before each commit, without it only the bars (read from
  source). The median commit call alone (run medians 60.2 to 62.2 ms) is shorter than 4 periods; it is longer in 2 of the 1495
  steady frames, one in run 3 and one in run 5 (inferred). So **the 5th period is not the blend's
  alone**: redraw and blend together pass 4 periods.

## First frame (modeset), submission 1

| log | blend_us | commit_us | commit_to_flip_us | commit return to flip, us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| perf-run1 | 59153 | 66909 | 65251 | -1657 | 4 |
| perf-run2 | 59192 | 73192 | 71534 | -1658 | 5 |
| perf-run3 | 59099 | 73588 | 70244 | -3343 | 5 |
| perf-run4 | 60995 | 77307 | 75641 | -1666 | 5 |
| perf-run5 | 60989 | 78923 | 77245 | -1677 | 5 |
| control-run1 | - | 12723 | 11096 | -1626 | 1 |
| control-run2 | - | 10190 | 8574 | -1616 | 1 |

`blend_us` and `commit_us` are observed 2027-01-01, the rest inferred. The modeset commit returns after its own flip
timestamp, hence the negative values. The first frame has no `flip_seq_diff`.

## Periods, dropped and late frames

| log | frames with flip_seq_diff 5 | 1 | frames with ceil(commit_to_flip_us / R) 5 | 1 | dropped | missed_vblanks | latch_timeouts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| perf-run1 | 299 | 0 | 299 | 0 | 0 | 1192 | 0 |
| perf-run2 | 299 | 0 | 299 | 0 | 0 | 1192 | 0 |
| perf-run3 | 299 | 0 | 299 | 0 | 0 | 1192 | 0 |
| perf-run4 | 299 | 0 | 299 | 0 | 0 | 1192 | 0 |
| perf-run5 | 299 | 0 | 299 | 0 | 0 | 1192 | 0 |
| control-run1 | 0 | 299 | 0 | 299 | 0 | 0 | 0 |
| control-run2 | 0 | 299 | 0 | 299 | 0 | 0 | 0 |

`flip_seq_diff` and the last three columns (from `rotate_result`) are observed 2027-01-01; the ceil columns are inferred.
The rounded flip-to-flip time over R (`flip_ns` of a frame minus that of the one before, over 16647 us) equals
`flip_seq_diff` in all 1495 steady composed frames (5 periods) and all 598 steady control frames (1 period) (inferred).
The Armadillo-X2 differs: there the two do not agree.

Submission 1 is not in the frame counts. `missed_vblanks` leaves out the interval after the first frame: 298 x 4 = 1192
(inferred). Every steady composed frame is 4 periods late against one flip per refresh; none took longer than 5 (inferred).

## Against the bench, same core and governor

Kind `opaque`, 100 iterations per run, observed 2027-01-01. The bench commits nothing.

| size, covered pixels | bench path | ns_median, runs 1 / 2 / 3, in ms | median ms | smallest ns_min ms | largest ns_max ms |
| --- | --- | --- | --- | --- | --- |
| 540x540, 291600 (the presented overlay) | blend | 60.357 / 60.345 / 60.358 | 60.357 | 60.264 | 66.710 |
| 540x540, 291600 | blend+sync | 60.362 / 60.353 / 60.362 | 60.362 | 60.267 | 65.768 |
| 540x540, 291600 | shadow-frame (refresh, blend and copy) | 46.974 / 46.953 / 46.970 | 46.970 | 46.816 | 53.247 |
| 960x540, 518400 | blend | 107.258 / 107.276 / 107.276 | 107.276 | 107.136 | 115.676 |
| 960x540, 518400 | blend+sync | 107.316 / 107.282 / 107.286 | 107.286 | 107.135 | 113.995 |
| 960x540, 518400 | shadow-frame (refresh, blend and copy) | 82.735 / 82.768 / 82.759 | 82.759 | 82.552 | 89.237 |

All three bench runs here are on the **upper** level: 60.345 to 60.358 ms, against 60.4 ms upper and 58.4 ms lower on the
[drift page](rpi4-blend-drift-2027-01-01.md) (inferred). This session has **no bench on the lower level**.

| Comparison | Value | Tag |
| --- | --- | --- |
| Upper level, both sides: presented blend, median of the run medians of runs 3 to 5 / bench `blend`, 540x540 | 61.955 / 60.357 = 1.026 | inferred |
| Upper level, both sides: the same, each of runs 3 to 5 (61.943 to 61.982 ms) | 1.026 to 1.027 | inferred |
| Lower level, both sides, from the drift page (not this session): presented / bench | 60.0885 / 58.435 = 1.028 | inferred |
| Bench, upper level: `shadow-frame` / `blend`, 540x540 | 0.778 | inferred |
| Bench, upper level: `shadow-frame` / `blend`, 960x540 (level inferred from the run order and the 540x540 cases) | 0.771 | inferred |

An earlier version of this page gave 0.995 for runs 1 and 2. That divided presented times on the lower level by a bench on
the upper level, so it is withdrawn. The drift page's ratios are 1.026 on the upper level, as here, and 1.028 on the lower
one. A presented frame through a shadow buffer: not measured, `DrmBlender` had none in the source of this session. The logs
also hold the bench's two premultiplied kinds, not used here.

## Picture

Not measured: no KVM or camera is listed for this board.

## Verdict lines, observed 2027-01-01

```text
perf-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels)
perf-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels)
perf-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels)
perf-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels)
perf-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

The bench prints no `VERDICT` line; each bench log ends `BENCH-END cases=36`.

## End state, observed 2027-01-01

- Display clients as before (none). `HDMI-A-1` is `connected` and `enabled`, its CRTC shows the console framebuffer it had
  before the session, and `getty@tty1` is active.
- Governor read back `ondemand`, `throttled=0x0`, system state `running`.
- Temporary directory removed (one `mktemp -d` directory on the card); no harness or driver process left.
- Nothing installed, no module loaded (83 `lsmod` lines, same list), no reboot; no boot, DRM, udev or seat setting changed.
- Kernel log: 523 lines before the first run and after the last, identical.

## Raw files

In [`presented-compose-rpi4-2027-01-01/`](presented-compose-rpi4-2027-01-01/): `perf-run<1..5>.log`, each with `-metrics.txt`;
`summary-perf.md` and `summary-control.md`; `control-run<1..2>.log`; `bench-run<1..3>.log`; `conditions.txt` (sha256,
snapshots around every run, kernel log and module comparison, end state, driver script).

## Not measured

The picture; the governor as found (`ondemand`); a 1920x1080 output (the sink has one mode, 1080x1080, on the
[2026-12-21 page](../board-regression-rpi4-2026-12-21.md)); other cores, sizes and formats; clock and temperature during a run;
whether the memory refresh rate causes the 3 % step (see the
[drift page](rpi4-blend-drift-2027-01-01.md)); a presented frame through a shadow buffer; the split of `blend_us` into mapping and blending;
the latest commit time that still makes a flip.
