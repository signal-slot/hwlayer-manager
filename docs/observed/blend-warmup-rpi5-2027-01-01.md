# Raspberry Pi 5 (vc4): does the in-place blend time move with temperature? 2027-01-01

On the Raspberry Pi 4 the CPU blend of one frame has [two levels about 3 % apart that follow the board's
temperature](rpi4-blend-drift-2027-01-01.md). This page asks the same of the Raspberry Pi 5, so that a later comparison
of blender modes on it knows how to warm up. In-place path only (the harness default). Plan #506, item `warmup-rpi5`.
No code change.

**This is CPU-blend timing. A CPU blend is not hardware composition; this is non-milestone evidence and never counts
toward M1, M2 or M3.**

Tags: **observed** (printed on the board on 2027-01-01, or a statistic of those values), **inferred**, **read from
source**, **not measured**. Figures in the tables and log excerpts are observed 2027-01-01 unless tagged otherwise.

## Result in short

- **No effect in the range reached, 45 to 51 °C.** The median blend of all 25 runs is between 99728 and 99740 us
  (observed 2027-01-01), 0.012 % apart (inferred). There is no step and no slope, within a run or across the session.
- The bench agrees: 98.092, 98.095 and 98.097 ms before the runs, after them and after cooling (observed 2027-01-01).
- **The board did not get warmer than that.** The fan ran during the runs and stopped in the idles (observed 2027-01-01).
  Cooling therefore changed little: the "cooled" runs began at about the same temperature as the warm ones.
- **The usual frame stays at 7 refresh periods.** 160 of 7475 steady frames took longer. That came from this session's
  log files on the SD card, not from the blend (inferred from an [A/B check](#frames-over-7-periods)): with the log held
  in memory, 897 of 897 steady frames took 7 periods.
- **Advice: no warm-up is needed** for the in-place blend on this board. Hold the run's output in memory.

## Set-up

As on the [baseline page](presented-compose-rpi5-2026-12-31.md): `/dev/dri/card1` (`vc4`), `HDMI-A-1` 1920x1080 at
60 Hz, R = 16666 us, one-plane kernel lease (`leased_planes=83 engine_planes=83`), 960x540 opaque overlay on a 1920x1080
base, harness and bench on core 2, driver and 1 s sampler on core 0.

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `01d734e7`, `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 `cb53e313…0126`, equal on host and board. A newer binary than the baseline's | observed 2027-01-01 |
| Board | Raspberry Pi 5 Model B, Raspberry Pi OS arm64, kernel `6.18.50+rpt-rpi-2712` | observed 2027-01-01 |
| State as found | up for about 16 hours, idle, 46.85 °C, `ondemand`, `throttled=0x0`, no display client | observed 2027-01-01 |
| Governor | `ondemand` as found and in both idles; `performance` for every bench and run | observed 2027-01-01 |

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --sizes 960x540 --paths blend
```

Order (18:45 to 19:22 UTC): 10 minutes idle, pin, `bench-a`, 20 runs back to back, `bench-b`, restore `ondemand`,
10 minutes idle, pin, `bench-c`, 5 runs, restore. The board was not heated by other means. All 25 runs and 3 bench runs
exited 0 with an empty stderr. A 5-frame smoke test ran before the session and is not in the raw files. Unlike the
baseline session, the logs were written to the root file system, which is on the SD card behind the OTA bridge.

## Every run

Median, first 50 and last 50 are `blend_us` over submissions 2 to 300, its first 50 and its last 50 (rounded half up).
"Frames over 7 periods" counts `flip_seq_diff` above 7.

| run | start, UTC | temperature before / after, °C | 1 s samples during the run, °C | median blend_us | first 50 | last 50 | frames over 7 periods |
| --- | --- | --- | --- | --- | --- | --- | --- |
| warm-run01 | 18:56:10 | 50.15 / 49.05 | 47.95 to 50.70 | 99735 | 99727 | 99751 | 7 |
| warm-run02 | 18:56:45 | 49.05 / 47.40 | 47.95 to 50.70 | 99737 | 99738 | 99734 | 7 |
| warm-run03 | 18:57:21 | 48.50 / 48.50 | 46.85 to 49.60 | 99740 | 99742 | 99740 | 6 |
| warm-run04 | 18:57:56 | 47.95 / 48.50 | 46.30 to 49.05 | 99730 | 99742 | 99725 | 5 |
| warm-run05 | 18:58:32 | 47.40 / 48.50 | 46.30 to 49.60 | 99740 | 99749 | 99736 | 7 |
| warm-run06 | 18:59:07 | 48.50 / 47.40 | 46.30 to 49.60 | 99731 | 99731 | 99729 | 7 |
| warm-run07 | 18:59:43 | 48.50 / 47.40 | 46.30 to 48.50 | 99733 | 99731 | 99737 | 7 |
| warm-run08 | 19:00:20 | 46.85 / 46.30 | 45.75 to 49.60 | 99734 | 99734 | 99735 | 6 |
| warm-run09 | 19:00:55 | 47.95 / 47.40 | 45.75 to 49.60 | 99733 | 99741 | 99728 | 6 |
| warm-run10 | 19:01:31 | 46.30 / 48.50 | 45.75 to 48.50 | 99736 | 99740 | 99734 | 7 |
| warm-run11 | 19:02:06 | 46.85 / 46.85 | 46.30 to 48.50 | 99733 | 99735 | 99737 | 6 |
| warm-run12 | 19:02:42 | 47.95 / 47.40 | 45.20 to 48.50 | 99734 | 99738 | 99743 | 7 |
| warm-run13 | 19:03:17 | 46.85 / 46.30 | 45.75 to 47.95 | 99737 | 99740 | 99734 | 6 |
| warm-run14 | 19:03:53 | 46.85 / 45.75 | 45.75 to 48.50 | 99738 | 99744 | 99736 | 6 |
| warm-run15 | 19:04:28 | 47.95 / 46.85 | 45.20 to 47.95 | 99733 | 99734 | 99732 | 8 |
| warm-run16 | 19:05:04 | 46.30 / 47.40 | 45.75 to 49.60 | 99735 | 99733 | 99732 | 6 |
| warm-run17 | 19:05:39 | 47.95 / 47.40 | 45.75 to 47.95 | 99733 | 99731 | 99726 | 2 |
| warm-run18 | 19:06:15 | 47.95 / 47.40 | 45.20 to 48.50 | 99735 | 99743 | 99732 | 7 |
| warm-run19 | 19:06:50 | 47.95 / 46.30 | 45.20 to 49.05 | 99733 | 99740 | 99732 | 7 |
| warm-run20 | 19:07:26 | 47.40 / 48.50 | 45.75 to 47.95 | 99728 | 99729 | 99725 | 6 |
| *cooling, about 10 min under `ondemand`, then `bench-c`* | | | | | | | |
| cool-run1 | 19:18:47 | 49.05 / 48.50 | 47.95 to 50.70 | 99735 | 99740 | 99726 | 7 |
| cool-run2 | 19:19:23 | 49.60 / 47.95 | 47.40 to 49.60 | 99733 | 99733 | 99731 | 7 |
| cool-run3 | 19:19:58 | 49.60 / 49.05 | 46.85 to 49.60 | 99736 | 99744 | 99733 | 6 |
| cool-run4 | 19:20:34 | 47.95 / 46.85 | 46.85 to 49.05 | 99737 | 99738 | 99733 | 6 |
| cool-run5 | 19:21:09 | 48.50 / 47.40 | 46.30 to 49.60 | 99735 | 99737 | 99743 | 8 |

| Set | Runs | Median of run medians, us | Lowest and highest run median, us |
| --- | --- | --- | --- |
| warm | 20 | 99734 | 99728 to 99740 |
| after cooling | 5 | 99735 | 99733 to 99737 |

## Bench, 960x540 opaque `blend`, 100 iterations

| Bench | When | Temperature before / after, °C | fan before / after | ns_median, ms |
| --- | --- | --- | --- | --- |
| `bench-a` | after the first idle | 49.05 / 49.05 | off / on | 98.092 |
| `bench-b` | after the 20 runs | 46.85 / 46.30 | on / on | 98.095 |
| `bench-c` | after cooling | 49.60 / 50.15 | off / on | 98.097 |

Presented over bench: 99.734 / 98.092 = 1.017 (inferred), the ratio of the baseline page's `performance` set.

## Temperature, fan, clock, throttling

| Item | Value |
| --- | --- |
| First idle, 21 readings 30 s apart | 46.30 to 48.50 °C, fan off |
| Warm runs, 1 s samples | 45.20 to 50.70 °C, fan on around every run (2529 to 2655 rpm, state 1) |
| Second idle, 21 readings | 44.10 to 49.60 °C; the last one 47.95 °C; fan off after the first reading |
| All 965 samples (bench and runs) | up to 51.80 °C, clock 2400000 kHz in every one |
| Snapshots around every bench and run | arm clock 2400 MHz, core clock 910 MHz, `throttled=0x0` |
| `EXT5V` in all snapshots | 5.02 to 5.07 V |

Clock and temperature between two samples: not measured. Ambient temperature: not measured.

## Steps and slopes

None. For every run the difference between the median of 15 frames before and 15 frames after each submission was
taken; the largest anywhere is 92 us (`cool-run4`, submission 70), against about 1800 us for the Pi 4's step
(`maxstep15` in [`rows.txt`](blend-warmup-rpi5-2027-01-01/rows.txt)). First and last 50 frames of a run differ by at
most 25 us (inferred). The first run of each block was already at the level of the rest.

## Frames over 7 periods

Of 7475 steady frames in the session, 7315 took 7 periods, 63 took 8, 46 took 9 and 51 took 10 to 46. The flip
timestamps and `flip_sequence` agree in every frame
([`periods-session.md`](blend-warmup-rpi5-2027-01-01/periods-session.md)). The baseline page had none in 2990.

- The blend was not slower in these frames: in the 160 of them `blend_us` is 99692 to 100165 us (listed in `rows.txt`),
  within the spread of the other frames. The commit **started** late: 19.7 to 663 ms after the previous flip (inferred),
  against a median of about 0.3 ms.
- In several runs they come every 43 submissions (`warm-run01`: 42, 85, 128, …), which is 5.0 s, the kernel's
  `dirty_writeback_centisecs=500`.
- A/B check in a second short session (19:23 to 19:28 UTC, `performance`, same binary and command, `sync` and 10 s
  before each run), log on the card or in `/dev/shm`, alternating:

| Run | Log on | median blend_us | frames of 299 over 7 periods | missed_vblanks |
| --- | --- | --- | --- | --- |
| card-run1 | SD card | 99723 | 7 | 1801 |
| mem-run2 | memory | 99723 | 0 | 1788 |
| card-run3 | SD card | 99727 | 6 | 1795 |
| mem-run4 | memory | 99723 | 0 | 1788 |
| card-run5 | SD card | 99728 | 6 | 1797 |
| mem-run6 | memory | 99721 | 0 | 1788 |

So the long frames follow the place the log is written to (observed 2027-01-01). That the harness waits in a write while
the card writes back, through the slow bridge, is the likely mechanism (inferred; not traced). They do not touch
`blend_us`.

## What the data excludes

| Candidate | Finding | Tag |
| --- | --- | --- |
| A temperature-dependent blend level between 45 and 51 °C | no: 25 runs within 12 us | inferred |
| A warm-up transient after an idle (10 min) | no: `warm-run01` and `cool-run1` are on the level, first 50 frames included | inferred |
| Drift with time or number of runs (20 back to back) | no | inferred |
| The blend as the cause of the long frames | no: the A/B runs have the same `blend_us` with and without them | inferred |
| Throttling or a lower clock | none seen: `throttled=0x0`, 2400000 kHz in all samples | observed 2027-01-01 |

Whether this board has a second level at a higher temperature is **not measured**: it did not go above 51.80 °C here.
The fan holding it there may be why no step can appear in this set-up (inferred; not tested).

## Warm-up advice

1. **No warm-up is needed** for in-place timing on this board as it is set up (fan working): the first run after an idle
   is already at the level (inferred from the table). No throwaway run and no target temperature.
2. Read the temperature and the fan before and after every run. Readings of 45 to 51 °C are covered by this page; above
   about 55 °C, or with the fan stopped or removed, it says nothing (a suggested margin, inferred).
3. **Hold the output of a timed run in memory** (`/dev/shm`) and copy it afterwards, as
   `scripts/presented-modes-board-run.sh` does by default (read from source). On the card, about 2 % of frames in this
   session took extra periods.
4. An in-place run in each round of a mode session is still a cheap check of the level. How the direct and shadow modes
   respond to temperature is not measured.

## Verdict lines, observed 2027-01-01

All 31 are in [`verdicts.txt`](blend-warmup-rpi5-2027-01-01/verdicts.txt). They differ only in `missed vblanks`. A
sample:

```text
warm-run01: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1800 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run20: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1797 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cool-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1802 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cool-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1889 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
card-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1801 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
mem-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
```

The bench prints no `VERDICT`; its logs end `BENCH-END cases=3`.

## End state, observed 2027-01-01

- **Governor read back `ondemand`** after both sessions (`RESTORE ondemand ok`), `throttled=0x0`, system state
  `running`.
- Display clients: none was running and none was stopped. `HDMI-A-1` `connected` and `enabled`, `getty@tty1` active,
  console on `tty1`.
- Temporary directories on the board and in `/dev/shm` removed; no harness or driver process left.
- Nothing installed, no module loaded (same number of `lsmod` lines), no boot, cooling, udev or seat setting changed,
  no reboot (same boot id). Kernel log: 588 lines before the first run and after the last, identical.

## Raw files

In [`blend-warmup-rpi5-2027-01-01/`](blend-warmup-rpi5-2027-01-01/): `warm-run01.log` to `warm-run20.log`,
`cool-run1.log` to `cool-run5.log`, `bench-a.log` to `bench-c.log`, `card-run*.log` and `mem-run*.log` (the A/B check),
`verdicts.txt`, `conditions.txt` (sha256, snapshots around every run, kernel log comparison, driver scripts),
`idle.txt`, `samples.txt`, `rows.txt` (made by `rows.py`, printed at the end of `conditions.txt`; its `cond.txt` is the
main-session part of that file), `periods-session.md` and `periods-ab.md` (`presented-periods.py`).

## Not measured

A temperature above 51.80 °C; a start from a cold board (it had been up for hours); ambient temperature; other sizes,
cores, governors or blender modes; the trace of the late commits; the picture (the KVM was not leased).
