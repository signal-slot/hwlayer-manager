# Raspberry Pi 4 (vc4): the 3 % step of the presented blend, 2027-01-01

The [baseline page](presented-compose-rpi4-2027-01-01.md) of the same day saw the in-place blend become 3 % slower in the
middle of its session. This page repeats its composed run 31 times with idle periods in between, to see when the step
comes and goes. Plan #506, item `rpi4-drift`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed** (printed on the board on 2027-01-01, or a statistic of those values), **inferred**, **read from
source**, **not measured**. Every figure in the run table, the probe table and the log excerpts is observed 2027-01-01.

## Result in short

- **The step comes back, and it goes away again.** The blend has two levels: 60.1 ms and 61.9 ms per presented 540x540 frame
  (observed 2027-01-01), 3.1 % apart (inferred). The bench has the same two: 58.4 and 60.4 ms (observed 2027-01-01).
- The step up was caught once inside a run: run 24, submission 50, 4.1 s after its first commit (observed 2027-01-01).
  Before the first block it came during the idle between the bench and run 1, so runs 1 to 23 are all on the upper level.
- **Once up, it stays up while the board works**: 18 runs in a row, and 5 more after 6 minutes of idling, have medians of
  61.937 to 61.967 ms (observed 2027-01-01).
- **6 minutes of idling did not undo it** (the board only cooled to about 71 °C). **Cooling for about
  10 and 12 minutes under `ondemand`, down to 65 to 66 °C, did, twice** (observed 2027-01-01).
- It follows **temperature with hysteresis** (inferred): it comes at about 66 to 70 °C on the way up and goes at 65 to
  66 °C on the way down. It does not follow the CPU clock, the firmware's core clock as read between runs, the throttling
  flags or `destination_buffer`.
- The likely mechanism is the firmware refreshing the SDRAM more often when it is warm (inferred, not measured; see
  [Cause](#cause)).
- The level never changed the period count: 5 refresh periods between flips in all 31 runs (inferred from `flip_ns`).
- For the mode session: warm the board up to the upper level, check it, then interleave without long pauses. See
  [Recommendation](#recommendation-for-the-mode-session).

## Set-up

As on the baseline page: `/dev/dri/card1` (`vc4`), `HDMI-A-1`, 1080x1080, R = 16647 us, one-plane kernel lease (plane 89),
opaque 540x540 overlay, harness on core 2, driver script on core 0, output held in memory until the run ends, no sampler
during a timed run.

| Item | Value | Tag |
| --- | --- | --- |
| Source, harness | `main` at `cfb1308c`, `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 `712503b5…18e1`, the same binary as the baseline | observed 2027-01-01 |
| Board | Raspberry Pi 4 Model B Rev 1.4, kernel `6.12.62+rpt-rpi-v8`, bootloader of 2025-12-08, firmware of 2025-08-20 | observed 2027-01-01 |
| State as found | up for 16 minutes (somebody else's reboot), 65.73 °C at first login; not a cold board | observed 2027-01-01 |
| Governor | `ondemand` as found; `performance` for all runs and the three bench references; probes under `ondemand` | observed 2027-01-01 |

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --sizes 540x540 --paths blend
```

Order, by the board's uptime. Session 1 (14:29 to 14:50 UTC): bench, 5 min idle, runs 1 to 18, bench, 6 min idle, runs 19
to 23, bench. All of it was pinned to `performance`, the idles too. Session 2 (from 14:52 UTC) was added because session 1
could not tell temperature from time: idle under `ondemand` with a probe every 30 s until three in a row were on the lower
level, runs 24 to 31, then probes again. A probe is the bench with `--iterations 5`, under 1 s of work.

A smoke test (one 5-frame run, a 3-iteration bench) ran first and is not in the raw files. All 31 runs and 3 bench runs
exited 0 with an empty stderr (observed 2027-01-01).

## The 31 runs

Submission 1 (the modeset) is left out: each median is over 299 frames. Times in us. "Gap" is from
the end of the run before to the start of this one; before runs 19 and 24 it holds a bench and an idle.
Made from the logs with `rows.py`, printed in `conditions.txt`.

| run | start, uptime s | gap before, s | temperature before / after, °C | median blend_us | buffer 1 | buffer 2 | buffer 3 | lowest | highest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1396 | - | 70.11 / 71.09 | 61961 | 61959 | 61965.5 | 61962.5 | 61816 | 68868 |
| 2 | 1422 | 0.7 | 71.58 / 71.58 | 61947 | 61938 | 61952.5 | 61951 | 61819 | 68160 |
| 3 | 1448 | 0.6 | 73.04 / 72.06 | 61942 | 61939 | 61951.5 | 61933.5 | 61820 | 64331 |
| 4 | 1474 | 0.8 | 74.01 / 71.58 | 61941 | 61954 | 61925 | 61940 | 61808 | 65847 |
| 5 | 1499 | 0.6 | 73.52 / 72.55 | 61940 | 61922 | 61964 | 61932.5 | 61810 | 64533 |
| 6 | 1525 | 0.6 | 74.01 / 73.52 | 61957 | 61957 | 61941.5 | 61967 | 61842 | 67886 |
| 7 | 1551 | 0.6 | 73.52 / 73.52 | 61958 | 61957 | 61976.5 | 61937.5 | 61834 | 67101 |
| 8 | 1576 | 0.6 | 73.04 / 73.52 | 61957 | 61947 | 61945.5 | 61984.5 | 61827 | 65640 |
| 9 | 1602 | 0.6 | 73.52 / 74.01 | 61962 | 61963 | 61963 | 61951.5 | 61829 | 68058 |
| 10 | 1628 | 0.6 | 74.98 / 74.01 | 61947 | 61928 | 61951 | 61949 | 61820 | 67724 |
| 11 | 1653 | 0.6 | 75.47 / 73.52 | 61960 | 61968 | 61939 | 61969.5 | 61834 | 67495 |
| 12 | 1679 | 0.6 | 75.47 / 74.98 | 61937 | 61956 | 61931.5 | 61921.5 | 61817 | 65186 |
| 13 | 1705 | 0.6 | 75.47 / 74.50 | 61939 | 61932 | 61942.5 | 61940.5 | 61818 | 68416 |
| 14 | 1730 | 0.6 | 75.96 / 74.98 | 61952 | 61962 | 61937.5 | 61965 | 61824 | 68329 |
| 15 | 1756 | 0.6 | 74.98 / 74.01 | 61952 | 61957 | 61947.5 | 61952 | 61840 | 68425 |
| 16 | 1782 | 0.6 | 74.98 / 74.50 | 61967 | 61964 | 61973.5 | 61962 | 61827 | 68281 |
| 17 | 1807 | 0.6 | 75.47 / 74.50 | 61940 | 61959 | 61919 | 61934.5 | 61823 | 67811 |
| 18 | 1833 | 0.6 | 74.50 / 75.47 | 61949 | 61943 | 61960.5 | 61949.5 | 61828 | 68369 |
| 19 | 2234 | 375.8 | 71.09 / 72.55 | 61958 | 61972 | 61951 | 61950.5 | 61817 | 68621 |
| 20 | 2259 | 0.6 | 73.04 / 74.01 | 61937 | 61926 | 61949 | 61938.5 | 61820 | 66114 |
| 21 | 2285 | 0.6 | 74.01 / 74.50 | 61939 | 61935 | 61967 | 61930 | 61810 | 68435 |
| 22 | 2311 | 0.7 | 74.50 / 73.52 | 61947 | 61947 | 61943 | 61950.5 | 61846 | 68563 |
| 23 | 2336 | 0.6 | 74.50 / 74.98 | 61950 | 61961 | 61940.5 | 61950 | 61825 | 66242 |
| 24 | 3203 | 842.0 | 66.22 / 69.63 | 61918 | 61910 | 61919.5 | 61929 | 59946 | 65152 |
| 25 | 3229 | 0.6 | 70.60 / 71.09 | 61926 | 61937 | 61924.5 | 61925.5 | 61822 | 67951 |
| 26 | 3255 | 0.6 | 70.60 / 71.09 | 61947 | 61967 | 61940.5 | 61929 | 61819 | 68581 |
| 27 | 3280 | 0.6 | 72.06 / 71.09 | 61933 | 61926 | 61929.5 | 61940.5 | 61822 | 68411 |
| 28 | 3306 | 0.6 | 72.55 / 71.58 | 61948 | 61941 | 61966.5 | 61935 | 61828 | 64448 |
| 29 | 3332 | 0.6 | 72.06 / 72.55 | 61937 | 61932 | 61936 | 61941 | 61820 | 68310 |
| 30 | 3357 | 0.6 | 73.04 / 73.04 | 61958 | 61958 | 61960.5 | 61952.5 | 61839 | 67275 |
| 31 | 3383 | 0.6 | 74.01 / 74.01 | 61950 | 61952 | 61960 | 61946.5 | 61828 | 67602 |

| Set | Runs | Median of run medians | Lowest and highest run median |
| --- | --- | --- | --- |
| after 5 min idle under `performance` | 1 to 18 | 61950.5 | 61937 to 61967 |
| after 6 min idle under `performance` | 19 to 23 | 61947 | 61937 to 61958 |
| after 14 min mostly idle under `ondemand` | 24 to 31 | 61942 | 61918 to 61958 |

Within the upper level the run medians are within 49 us of each other, 0.08 % (inferred).

Before and after every run: clock 1800000 kHz, `throttled=0x0` (observed 2027-01-01). The firmware's core clock read
500000992 or 499987808 Hz, with no relation to the level (observed 2027-01-01). Clock and temperature during a run: not
measured.

## The step in run 24

Run 24 started at 66.22 °C and ended at 69.63 °C (observed 2027-01-01).

| Submissions | Median blend_us | buffer 1 | buffer 2 | buffer 3 |
| --- | --- | --- | --- | --- |
| 2 to 49 | 60088.5 | 60077.5 | 60071 | 60108 |
| 50 to 300 | 61931 | 61922 | 61930.5 | 61945 |

`blend_us` of submissions 46 to 53: 60040, 59956, 60116, 60046, **61991**, 61922, 61903, 61980 (observed 2027-01-01). The
step takes one frame and hits all three buffers, so it is not a property of a buffer. The baseline's step (its run 3,
submissions 4 and 5, 68.65 °C just before that run) has the same size and shape.

No step occurred inside or between any of the other runs: a median of 15 frames before against 15 after differs by more
than 600 us only here and across the cooling pause before run 24 (inferred).

## Bench reference, 540x540 `blend`, 100 iterations

| Bench | Uptime, s | Temperature before / after, °C | opaque ns_median, ms | premul100 | premul25 | Level |
| --- | --- | --- | --- | --- | --- | --- |
| before | 1082 | 67.19 / 68.17 | 58.435 | 61.030 | 20.401 | lower |
| middle, after run 18 | 1858 | 74.98 / 75.96 | 60.379 | 62.970 | 21.063 | upper |
| after, after run 23 | 2362 | 75.47 / 74.01 | 60.363 | 62.981 | 21.070 | upper |

Middle against before: opaque +3.3 %, premul100 +3.2 %, premul25 +3.2 % (inferred). So the step is not in the presenting
path, and it is not special to the opaque case. The three bench runs of the baseline page (60.345 to 60.358 ms) were on the
upper level. Presented against bench is 1.026 on the upper level (61.947 / 60.379) and 1.028 on the lower one (60.0885 /
58.435); the baseline's 0.995 for its first two runs compares two different levels (inferred).

## Idling and cooling

Temperature in the two pinned idles, one reading every 30 s (observed 2027-01-01): 67.68 to 70.11 °C in the 5 minutes
before run 1, and from 75.47 down to between 70.11 and 73.04 °C in the last minutes before run 19.

Probes of session 2, all of them, lower-level medians in bold:

First cooling, minutes after the end of bench "after":

| Minutes | Temperature, °C | opaque ns_median, ms |
| --- | --- | --- |
| 1.5 | 70.11 | 60.39 |
| 2.0 | 68.65 | 60.91 |
| 2.5 | 67.68 | 60.56 |
| 3.0 | 68.17 | 60.95 |
| 3.5 | 67.68 | 60.87 |
| 4.0 | 67.19 | 60.43 |
| 4.5 | 66.70 | 60.46 |
| 5.1 | 67.68 | 60.52 |
| 5.6 | 67.68 | 60.56 |
| 6.1 | 66.70 | 60.49 |
| 6.6 | 66.70 | 60.59 |
| 7.1 | 66.70 | 60.40 |
| 7.6 | 66.70 | 60.41 |
| 8.1 | 66.22 | 60.88 |
| 8.6 | 66.22 | 60.77 |
| 9.2 | 66.22 | 60.37 |
| 9.7 | 66.70 | 60.73 |
| 10.2 | 66.22 | 60.46 |
| 10.7 | 65.24 | 60.51 |
| 11.2 | 66.22 | 60.40 |
| 11.7 | 66.70 | 60.57 |
| 12.2 | 66.22 | **58.58** |
| 12.8 | 65.24 | **58.93** |
| 13.3 | 65.73 | **58.48** |

Second cooling, minutes after the end of run 31:

| Minutes | Temperature, °C | opaque ns_median, ms |
| --- | --- | --- |
| 0.0 | 74.01 | 60.43 |
| 0.5 | 70.11 | 60.77 |
| 1.0 | 69.14 | 60.57 |
| 1.5 | 68.17 | 60.48 |
| 2.1 | 67.19 | 60.70 |
| 2.6 | 67.19 | 60.45 |
| 3.1 | 66.22 | 60.54 |
| 3.6 | 67.19 | 60.50 |
| 4.1 | 66.70 | 60.77 |
| 4.6 | 66.22 | 60.47 |
| 5.1 | 66.70 | 60.71 |
| 5.6 | 66.70 | 60.99 |
| 6.2 | 65.73 | 60.44 |
| 6.7 | 66.22 | 60.43 |
| 7.2 | 65.24 | 60.49 |
| 7.7 | 65.24 | 60.57 |
| 8.2 | 65.73 | 60.48 |
| 8.7 | 65.24 | 60.71 |
| 9.2 | 64.76 | 60.68 |
| 9.8 | 65.24 | **58.79** |
| 10.8 | 66.22 | **58.82** |
| 11.3 | 66.22 | **58.51** |

The probe values scatter more than the references, by up to about 0.6 ms, because they have 5 iterations under `ondemand`;
the two levels stay apart.

## Cause

| Candidate | Finding | Tag |
| --- | --- | --- |
| Destination buffer | no: all three move together, and differ by at most 42 us in any run | inferred |
| CPU clock, throttling | no: 1800000 kHz and `throttled=0x0` around every run on both levels | inferred |
| Firmware core clock | no: the same two readings, 0.003 % apart, whatever the level | inferred |
| Time since boot, or number of runs | no: the step was undone and came again in the same boot | inferred |
| Presenting, lease, scanout path | no: the bench, which commits nothing, has the same step | inferred |
| SoC temperature | yes, with hysteresis; the sensor is the SoC's, not the SDRAM's, so the thresholds are rough | inferred |

What fits all of this is the SDRAM refresh rate. Warm LPDDR4 must be refreshed more often, which takes time from memory
accesses, and the in-place blend spends most of its time reading mapped buffers. Raspberry Pi's bootloader notes for this
chip mention "Query all sdram devices for temperature when adjusting refresh" in the release of 2026-01-09, so the firmware
does adjust it by temperature (read from source: `firmware-2711/release-notes.md` of `raspberrypi/rpi-eeprom`; the board has
an older release, and the notes do not say what that one does). **That the refresh rate changed here is not measured.** The
firmware tool on the board lists a `readmr` command that may show the SDRAM's own state; it was not used, because its side
effects are not documented.

## Recommendation for the mode session

All of it inferred from the figures above.

1. **Warm up on purpose, to the upper level.** Under `performance`, run in-place composed runs with no pause until the board
   reads at least 70 °C, at least 5 runs (about 2 minutes), and throw them away. The upper level is the one a working board
   stays on; the lower one lasted 4 s of work here and about 50 s on the baseline page.
2. **Check the level before counting.** The last warm-up run must have a median near 61.9 ms, not 60.1 ms. A
   `precompose-bench` at 540x540 near 60.4 ms (not 58.4 ms) shows the same for the bench.
3. **Interleave in rounds**, each round one run of every mode, with the order rotated from round to round. Keep an in-place run
   in every round: it is the level check. In-place at 60.1 ms means the round is on the other level; repeat it.
4. **5 rounds are enough** on one level: run medians scatter by 0.08 %. A difference between modes under 0.2 % should still
   be called no difference. 3 % is the size of the step: never explain a difference of that size from runs that were not
   interleaved.
5. **No long pauses.** A pause of 6 minutes under `performance` was harmless, 10 to 12 minutes under `ondemand` were not.
   After more than about 5 minutes, or below 70 °C, warm up again. A mode that works less may heat the board less: read the
   temperature before every run.
6. Take the bench references after the warm-up, and compare presented and bench figures only on the same level.

How much the step changes the direct and shadow modes is not measured; they access memory differently, so 3 % need not hold.

## Verdict lines, observed 2027-01-01

All 31 runs printed the same line (each is in its `perf-run<NN>.log`):

```text
VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1192 missed vblanks; composed 300 (layer 1 into layer 0, 87480000 pixels)
```

`missed_vblanks=1192` is 4 per frame over 298 intervals, as on the baseline page. The bench prints no `VERDICT`; its logs end
`BENCH-END cases=3`.

## End state, observed 2027-01-01

- **Governor read back `ondemand`** (`RESTORE ondemand ok` in both sessions), `throttled=0x0`, system state `running`.
- Display clients as before: none was running, none was stopped. `HDMI-A-1` is `connected` and `enabled`, the state of CRTC
  100 is the same as before the session, and `getty@tty1` is active.
- Temporary directory removed; no harness or driver process left.
- Nothing installed, no module loaded (83 `lsmod` lines, same list), no reboot (same boot id); no clock, boot, cooling, DRM,
  udev or seat setting changed beyond the governor pin.
- Kernel log: 523 lines before the first run and after the last probe, identical.

## Raw files

In [`rpi4-blend-drift-2027-01-01/`](rpi4-blend-drift-2027-01-01/): `perf-run01.log` to `perf-run31.log`, `bench-before.log`,
`bench-middle.log`, `bench-after.log`, `probes.txt`, and `conditions.txt` (sha256, snapshots around every run with uptime,
idle readings, kernel log and module comparison, end state, the driver scripts and `rows.py`).

## Not measured

The SDRAM refresh rate and temperature; clock and temperature during a run; a start from a really cold board; the exact
thresholds; the step with other sizes, cores, formats or blender modes; the picture (no KVM is listed for this board).
