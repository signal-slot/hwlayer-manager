# reTerminal CM4 (vc4): does the in-place blend time move with temperature, 2027-01-01

The [Raspberry Pi 4 drift page](rpi4-blend-drift-2027-01-01.md) found two levels of the CPU blend, 3.1 % apart, that
follow temperature. The reTerminal's CM4 has the same BCM2711. This page looks for the same here, with the in-place
path only and the set-up of the [reTerminal presented page](presented-compose-reterminal-2026-12-31.md), pinned to
`performance` as in the [extra session](presented-extra-reterminal-2027-01-01.md). Plan #506, item `warmup-reterminal`.
No code change.

**A CPU blend is not hardware composition.** This is CPU-blend timing, non-milestone evidence that never counts toward
M1, M2 or M3.

Tags: **observed** (printed on the board on 2027-01-01, or a statistic of those values), **inferred**, **read from
source**, **not measured**. Every figure in the tables and the verdict lines is observed 2027-01-01 unless tagged.

## Result in short

- **This board also has two levels, half as far apart as on the Pi 4.** The presented 960x540 blend is 113.21 ms or
  114.95 ms per frame (observed 2027-01-01), 1.5 % apart (inferred). The bench has the same two: 109.55 and 111.19 ms.
- **They come at a much lower temperature.** The upper level set in with the SoC sensor at about 43 °C. The board never
  read above 45.8 °C (observed 2027-01-01), so the Pi 4's 65 to 70 °C was not needed and was not reached.
- **The step is a warm-up effect** (inferred): after each of the two 12-minute idles the board started on the lower
  level and went up under its own load, about 2 to 3 minutes after the first bench in one case and 1.2 to 1.6 minutes
  in the other. 12 minutes under `ondemand` brought the lower level back.
- **At the step the level flips to and fro**, in pieces that are mostly 1 to 2 s long (inferred), before it stays up.
- **The periods per frame do not change**: 8 in 5979 of 5980 steady frames and 9 in one, on both levels (inferred from
  `flip_ns`). Commit start to flip is 127.8 ms on both.
- For a later session: **run 5 composed runs (about 3.5 minutes) and throw them away**, then keep an in-place run in
  every round as the level check (see [Warm-up advice](#warm-up-advice)).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Harness | built from `2a5b5238` with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 `712503b5…18e1`, the binary of both earlier reTerminal sessions. This source has no direct or shadow mode | observed 2027-01-01 |
| Board | reTerminal, Raspberry Pi CM4, kernel `6.12.47+rpt-rpi-v8`, firmware of 2025-08-20, not rebooted (up about 9 hours) | observed 2027-01-01 |
| Output | `HDMI-A-1`, connector 33, 1920x1080, `refresh_mhz=60000`, R = 16666 us | observed 2027-01-01 |
| Lease | `leased_planes=91 engine_planes=91`, the primary plane only; `--planes=` | observed 2027-01-01 |
| Scene | `rotate`: 960x540 opaque overlay on a 1920x1080 base | read from source |
| Cores | harness and bench on core 2; driver script and sampler on cpu0 | observed 2027-01-01 |
| Sampler | temperature and CPU clock every 2 s during every run and bench | observed 2027-01-01 |
| Display clients | none; nothing was stopped | observed 2027-01-01 |

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card0 --sizes 960x540 --paths blend
```

Order (17:46 to 18:26 UTC): 12 min idle under `ondemand`; pin `performance`; bench 1; warm runs 1 to 15 back to back;
bench 2; restore; 12 min idle under `ondemand`; pin; bench 3; cool runs 1 to 5; restore. The driver stops the warm runs
after run 15 or later, once five runs raised the temperature by 1 °C or less. The board was not heated by other means.

## Every run

"Start" is in seconds from the start of bench 1 (first block) or bench 3 (second block). Temperatures are `cpu-thermal`,
before and after the run and the mean of the 2 s samples during it; the sensor moves in steps of about 0.5 °C. Blend is
the median over submissions 2 to 300 (bench: `ns_median` of the opaque case, 100 iterations), in ms. "First" is
submission 1, the modeset frame. Levels are split midway between them, frame by frame on a 9-frame median
([`levels.txt`](blend-warmup-reterminal-2027-01-01/levels.txt)); the level columns are inferred.

| Run | Start, s | Before / after, °C | Mean during, °C | Median blend, ms | First, ms | Level |
| --- | --- | --- | --- | --- | --- | --- |
| bench 1 | 0 | 39.9 / 42.4 | 41.7 | 109.546 | - | lower |
| warm 1 | 27 | 41.9 / 41.9 | 42.1 | 113.209 | 110.798 | lower |
| warm 2 | 68 | 42.8 / 43.8 | 42.6 | 113.212 | 111.107 | lower |
| warm 3 | 109 | 43.3 / 42.4 | 42.6 | 113.313 | 110.913 | both, mostly lower |
| warm 4 | 150 | 42.8 / 43.3 | 42.9 | 114.952 | 111.230 | both, mostly upper |
| warm 5 | 191 | 43.8 / 43.8 | 43.0 | 114.955 | 112.783 | upper |
| warm 6 | 232 | 43.8 / 43.3 | 43.3 | 114.968 | 112.567 | upper |
| warm 7 | 273 | 43.8 / 42.4 | 43.3 | 114.946 | 112.813 | upper |
| warm 8 | 314 | 43.8 / 43.8 | 43.7 | 114.938 | 112.501 | upper |
| warm 9 | 355 | 43.8 / 43.3 | 43.8 | 114.991 | 112.894 | upper |
| warm 10 | 396 | 43.8 / 42.8 | 43.8 | 114.947 | 112.533 | upper |
| warm 11 | 437 | 43.8 / 44.3 | 43.9 | 114.936 | 112.824 | upper |
| warm 12 | 478 | 43.8 / 44.3 | 43.7 | 114.958 | 112.686 | upper |
| warm 13 | 519 | 43.8 / 44.8 | 44.3 | 114.944 | 112.701 | upper |
| warm 14 | 560 | 43.8 / 43.8 | 44.3 | 114.951 | 112.479 | upper |
| warm 15 | 601 | 44.8 / 44.8 | 44.3 | 114.939 | 112.715 | upper |
| bench 2 | 642 | 43.8 / 44.8 | 44.5 | 111.191 | - | upper |
| *12 min idle under `ondemand`* | | 45.3 down to 40.9 | | | | |
| bench 3 | 0 | 41.9 / 43.3 | 42.0 | 109.541 | - | lower |
| cool 1 | 27 | 42.4 / 42.8 | 42.4 | 113.209 | 111.062 | lower |
| cool 2 | 68 | 41.9 / 42.8 | 43.1 | 114.927 | 111.209 | both, mostly upper |
| cool 3 | 109 | 43.8 / 43.8 | 43.2 | 114.938 | 112.631 | upper |
| cool 4 | 150 | 43.3 / 42.8 | 43.1 | 114.950 | 112.453 | upper |
| cool 5 | 191 | 43.3 / 43.8 | 43.4 | 114.937 | 112.566 | upper |

Before the first idle the board read 40.9 °C, and 39.9 to 41.9 °C during it. Around every run: clock 1500000 kHz,
`throttled=0x0`; the firmware's core clock read 500000992 or 499987808 Hz with no relation to the level.

## Scatter on one level

| Set | Runs | Lowest and highest run median, ms | Spread |
| --- | --- | --- | --- |
| lower, presented | warm 1, 2, cool 1 | 113.209 to 113.212 | 3 us |
| upper, presented | warm 5 to 15, cool 3 to 5 | 114.936 to 114.991 | 55 us, 0.05 % (inferred) |
| lower, bench opaque | bench 1, 3 | 109.541 to 109.546 | 5 us |
| upper, bench opaque | bench 2 | 111.191 | one run |

Upper against lower (inferred): presented 114.95 / 113.21 = 1.0154; bench opaque 111.191 / 109.546 = 1.0150; bench
`premul100` 116.638 / 114.902 = 1.0151; `premul25` 38.905 / 38.312 = 1.0155. Within the upper level there is no slope
while the mean temperature goes from 43.0 to 44.3 °C (inferred). The first frame is on two levels too, near 111.0 and
112.7 ms; in warm 4 and cool 2 it was still low.

## Where the step happens

| Run | First switch up: submission, s after the run's first commit | Pieces | Stays up from submission |
| --- | --- | --- | --- |
| warm 3, then warm 4 | warm 3, 136 (18 s) | 5 upper pieces in warm 3; the run ends upper | warm 4, 135 (18 s) |
| cool 2 | 25 (3 s) | 6 upper pieces | 217 (29 s) |

- Between two switches lie 5 to 117 frames, 0.7 to 16 s; most pieces are 7 to 15 frames, 1 to 2 s (inferred from
  [`levels.txt`](blend-warmup-reterminal-2027-01-01/levels.txt)). That looks like something that is re-decided about
  once a second near a threshold (inferred).
- The temperature samples within 5 s of these switches read 41.9 to 43.8 °C (observed 2027-01-01).
- Runs that were wholly lower had mean sample temperatures of 42.1 to 42.6 °C, wholly upper ones 43.0 to 44.3 °C
  (inferred). Single readings of both overlap, at 41.9 to 43.3 °C, so one reading does not tell the level.
- No later step down was seen while the board kept working.

## The two levels of the Raspberry Pi 4

**They appear here, in a smaller form.** Like there: two levels, in presented frames and in the bench, up under load and
down after about 12 minutes of cooling under `ondemand`, periods per frame unchanged. Unlike there: 1.5 % instead of
3.1 %, a switch near 43 °C on the SoC sensor instead of 66 to 70 °C, and a switch that goes to and fro for a while
where the Pi 4's one observed step took a single frame. Whether the CM4 has a further level when much hotter: not
measured.

The two earlier reTerminal sessions already show the step (inferred from their logs): `asfound-run1` of 2026-12-31 goes
from 114.1 to 115.8 ms in its last third, and `performance-run1` of 2027-01-01 from 113.2 to 114.9 ms about 180 frames
in. That explains why run 1 was the fast one on the first page, which left it as not measured. The first page's levels
are about 0.8 % higher than today's on the same binary (inferred); why: not measured.

## Cause

| Candidate | Finding | Tag |
| --- | --- | --- |
| CPU clock, throttling, governor | excluded: 1500000 kHz and `throttled=0x0` around every run on both levels, `performance` throughout the runs | inferred |
| Firmware core clock | excluded: the same two readings on both levels | inferred |
| Presenting, lease, scanout | excluded as the only cause: the bench, which commits nothing, has the same step | inferred |
| One of the three destination buffers | excluded: all three are on the same level, their medians within 61 us in every run that is wholly on one level | inferred |
| Time since boot, number of runs | excluded: the step was undone and came again in the same boot | inferred |
| Temperature | fits: warm-up under load brings the upper level, cooling takes it away. The SoC sensor resolves it poorly | inferred |

A likely mechanism is the firmware changing the SDRAM refresh rate with the SDRAM's temperature, as suggested on the
Pi 4 page (inferred, **not measured**; the sensor read here is the SoC's). Time under load and temperature move together
in this session, so a pure load-time effect in the firmware is not separated from temperature.

## Warm-up advice

All inferred from the figures above.

1. **Warm up with 5 composed runs of 300 frames back to back** under `performance` (about 3.5 minutes), and discard
   them. Here the upper level stayed from inside the 4th run after an idle of hours, and from inside the 2nd after a
   12-minute idle; the 5th and 3rd were the first runs wholly on it.
2. **Check the level, not the thermometer.** The last warm-up run must be upper from end to end: median near 114.95 ms,
   not 113.2 ms, with no stretch near 113.2 ms. A 960x540 opaque bench near 111.2 ms (not 109.5 ms) says the same. A
   temperature of 43 °C or more is only a hint.
3. **Interleave in rounds** with one in-place run in each; if it reads 113.2 ms, or is mixed, repeat the round.
4. **On one level, run medians scatter by 0.05 %.** 1.5 % is the size of the step, so do not explain a difference of
   that size from runs that were not interleaved.
5. **Do not pause for long.** 12 minutes under `ondemand` undid the warm-up; shorter pauses: not measured. A mode that
   works less may heat the board less, so the level check matters more there. How large the step is in the direct and
   shadow modes: not measured.

## Verdict lines, observed 2027-01-01

19 of the 20 presented runs printed the first line, and one (with the 9-period frame, warm 9) the second:

```text
VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2087 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
```

The bench prints no `VERDICT`; its logs end `BENCH-END cases=3`. `presented-periods.py --refresh-us 16666` over the 20
logs ends `Verdict: agree` (inferred).

## End state, observed 2027-01-01

- **Governor read back `ondemand`** (`RESTORE ondemand ok` twice, and read again after the session), `throttled=0x0`,
  system state `running`.
- Display clients as before: none was running, none was stopped. `DSI-1` and `HDMI-A-1` are `connected` and `enabled`,
  and the DRM state file is identical before and after.
- Temporary directory removed; no harness, sampler or driver process left.
- Nothing installed, no module loaded, no reboot (same boot id); no boot, udev or seat setting changed.
- Kernel log: 830 lines before and after, identical.

## Raw files

In [`blend-warmup-reterminal-2027-01-01/`](blend-warmup-reterminal-2027-01-01/): `warm-run01.log` to `warm-run15.log`
and `cool-run01.log` to `cool-run05.log` with `-metrics.txt`, `bench-1.log` to `bench-3.log`, `samples.txt`,
`levels.txt`, and `conditions.txt` (sha256, snapshots around every run, idle readings, driver script, `levels.py`).

## Not measured

The SDRAM refresh rate and temperature; the exact thresholds; a level above 45.8 °C; a start from a cold power-up; how
long a pause keeps the upper level; other sizes, formats, cores and blender modes; the panel; the picture (the KVM was
not part of this lease).
