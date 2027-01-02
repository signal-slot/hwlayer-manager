# STM32MP257F-DK: does the in-place blend time move with temperature? 2027-01-01

On the Raspberry Pi 4 the CPU blend of one frame has [two levels about 3 % apart](rpi4-blend-drift-2027-01-01.md) that
follow the board's temperature. This page looks for the same on the STM32MP257F-DK, with the presented in-place path of
the [baseline page](presented-compose-stm32mp257f-dk-2026-12-31.md): 16 runs of 300 frames and 4 bench runs, with a
cooling pause. Plan #506, item `warmup-stm32`. No code change.

**This is CPU-blend timing. A CPU blend is not hardware composition.** It is non-milestone evidence and never counts
toward M1, M2 or M3.

Tags: **observed 2027-01-01** (printed on the board in this session, or a statistic of those values), **inferred**,
**read from source**, **not measured**. Every figure in the two tables is observed 2027-01-01. The date is that of the
task machine; the board clock is not synchronised.

## Result in short

- **No effect was seen.** The run medians of `blend_us` are 167484 to 167703 us over all 16 runs (observed
  2027-01-01), 219 us or 0.13 % apart (inferred). The 12 runs before cooling have a median of run medians of
  167615 us, the 4 after cooling 167598 us (inferred).
- **No step and no slope.** The medians of blocks of 50 submissions, in every run, are 167.23 to 168.09 ms (observed
  2027-01-01). Pooled by the temperature at the frame, without the first 16 submissions of each run, the median is
  167.59 ms at 48.5 °C, 167.57 ms at 49.0 °C and 167.59 ms at 49.5 °C (309, 2050 and 2145 frames; observed 2027-01-01).
- **The board hardly warms.** `cpu-thermal` was 47.4 °C after the first 10 minutes of idling and 51.0 °C at the highest
  sample under load (observed 2027-01-01). Nothing above that was measured.
- **The periods per frame do not change:** the median is 11 refresh periods in every run (observed 2027-01-01, from
  `flip_ns`).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source, harness | `main` at `01d734e7`; `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 values in `conditions.txt` | observed 2027-01-01 |
| Blender mode | none selected: this harness has no mode option, so in place | read from source |
| Board | kernel `6.6.129`, up for 1 h 29 min at the start (so not a cold board), not rebooted by this session | observed 2027-01-01 |
| Output, plane | `HDMI-A-1`, 1920x1080, kernel lease of the primary plane only; R = 16666 us | observed 2027-01-01 |
| Core | `taskset -c 0` for every run and bench; the sampler and the driver script on cpu1 | observed 2027-01-01 |
| Governor | `schedutil` for both idles, `performance` for every bench and run | observed 2027-01-01 |
| Display units | running during the idles, stopped with `display-guard.sh` during the benches and runs | observed 2027-01-01 |

```sh
taskset -c 0 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 0 ./drm-harness precompose-bench --device /dev/dri/card0 --sizes 960x540 --paths blend --iterations 20
```

Order: 10 minutes idle; bench 1; warm runs 1 to 12 back to back (about 56 s each); bench 2; governor and display units
restored; 10 minutes idle; bench 3; cooled runs 1 to 4; bench 4. All 16 runs and 4 benches exited 0 with an empty stderr.
Differences from the baseline page: the harness is a newer build, there is no uncomposed control and no KVM still.

## Every run

Submission 1 (the modeset) is left out: each median and each count is over 299 frames. Times in us. Temperature and clock
are read just before and just after a run. The clock was 1500000 kHz in every 1 s sample, and both cooling devices
(`cpufreq-cpu0`, `thermal-gpufreq-0`, which is what this board reports about throttling) stayed at state 0 (observed
2027-01-01).

| run | start, uptime s | cpu-thermal before / after, °C | soc-thermal before / after, °C | clock before / after, MHz | cooling states | median blend_us | lowest | highest | frames of 11 / 12 / 13 / more periods |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| warm-run01 | 6004 | 48.3 / 49.3 | 47.5 / 48.4 | 1500 / 1500 | 0 | 167611 | 166644 | 192616 | 296 / 3 / 0 / 0 |
| warm-run02 | 6060 | 49.6 / 49.4 | 48.7 / 48.6 | 1500 / 1500 | 0 | 167601 | 166543 | 217454 | 291 / 7 / 0 / 1 |
| warm-run03 | 6115 | 49.8 / 50.2 | 48.9 / 49.4 | 1500 / 1500 | 0 | 167591 | 166490 | 203490 | 293 / 4 / 1 / 1 |
| warm-run04 | 6170 | 50.1 / 50.0 | 49.6 / 49.1 | 1500 / 1500 | 0 | 167542 | 166547 | 195585 | 294 / 3 / 2 / 0 |
| warm-run05 | 6226 | 50.0 / 49.5 | 49.3 / 48.6 | 1500 / 1500 | 0 | 167694 | 166551 | 206461 | 294 / 3 / 2 / 0 |
| warm-run06 | 6281 | 49.8 / 49.6 | 48.9 / 48.7 | 1500 / 1500 | 0 | 167647 | 166562 | 194501 | 294 / 4 / 1 / 0 |
| warm-run07 | 6337 | 49.9 / 50.0 | 49.0 / 49.0 | 1500 / 1500 | 0 | 167527 | 166463 | 205271 | 294 / 3 / 2 / 0 |
| warm-run08 | 6392 | 50.1 / 49.9 | 49.4 / 49.1 | 1500 / 1500 | 0 | 167583 | 166516 | 201214 | 296 / 2 / 1 / 0 |
| warm-run09 | 6447 | 50.1 / 49.8 | 49.3 / 49.0 | 1500 / 1500 | 0 | 167640 | 166550 | 187183 | 292 / 7 / 0 / 0 |
| warm-run10 | 6503 | 50.1 / 49.9 | 49.2 / 49.0 | 1500 / 1500 | 0 | 167665 | 166472 | 281371 | 292 / 5 / 1 / 1 |
| warm-run11 | 6558 | 50.1 / 49.9 | 49.3 / 49.1 | 1500 / 1500 | 0 | 167618 | 166536 | 197591 | 294 / 1 / 4 / 0 |
| warm-run12 | 6614 | 50.2 / 50.0 | 49.4 / 49.1 | 1500 / 1500 | 0 | 167660 | 166611 | 208441 | 296 / 1 / 2 / 0 |
| *cooling, 600 s, `schedutil`, display units running* | | | | | | | | | |
| cooled-run01 | 7296 | 48.5 / 49.5 | 47.9 / 48.7 | 1500 / 1500 | 0 | 167484 | 166609 | 183688 | 298 / 1 / 0 / 0 |
| cooled-run02 | 7351 | 49.7 / 49.7 | 48.8 / 48.8 | 1500 / 1500 | 0 | 167609 | 166501 | 196035 | 295 / 3 / 1 / 0 |
| cooled-run03 | 7406 | 49.9 / 49.6 | 49.2 / 48.7 | 1500 / 1500 | 0 | 167703 | 166581 | 194360 | 294 / 4 / 1 / 0 |
| cooled-run04 | 7462 | 49.9 / 49.7 | 49.1 / 48.9 | 1500 / 1500 | 0 | 167587 | 166448 | 201709 | 293 / 5 / 1 / 0 |

The first trip point of `cpu-thermal` is passive at 110 °C (observed 2027-01-01; not in the raw files, so it cannot be
checked from them).

## Bench, 960x540 opaque `blend`, 20 iterations

| bench | when | cpu-thermal before / after, °C | ns_median, ms | ns_min, ms | ns_max, ms |
| --- | --- | --- | --- | --- | --- |
| 1 | after the first idle | 47.4 / 48.3 | 161.090 | 160.295 | 163.240 |
| 2 | after warm-run12 | 50.1 / 49.6 | 162.800 | 160.876 | 192.703 |
| 3 | after cooling | 47.3 / 48.5 | 161.944 | 161.104 | 167.052 |
| 4 | after cooled-run04 | 50.0 / 49.5 | 164.319 | 160.798 | 217.142 |

The bench medians are 3.2 ms (2.0 %) apart, and the two taken right after runs are the higher ones (inferred). The
smallest iteration of each is within 0.81 ms of the others, and bench 3, on the cooled board, has a higher minimum than
bench 2, on the warm one (inferred). So this is not a level that follows temperature (inferred): the presented runs, with
15 times as many frames each, are the same at 48 °C and at 50 °C. The higher medians are probably a few slow iterations
in a sample of 20 (inferred); their cause is not measured.

## Scatter, late frames and the start of a run

- Between runs on one level (all of them), the run medians are within 219 us (observed 2027-01-01).
- The first 15 steady submissions (2 to 16) of a run have medians of 167.57 to 171.23 ms, against 167.48 to 167.66 ms for
  the rest (observed 2027-01-01). It happens at every temperature, so it belongs to the position in the run (inferred).
  The cause is not measured.
- 78 of 4784 steady frames took more than 11 periods: 56 took 12, 19 took 13, 2 took 14 and 1 took 18 (observed
  2027-01-01, [`periods.txt`](blend-warmup-stm32mp257f-dk-2027-01-01/periods.txt)). `flip_sequence` agrees with
  `flip_ns` on every frame. No frame was dropped.
- The task machine watched the session through ssh logins that polled the driver's output every 10 s, unpinned. They may
  have added to the late frames (inferred, not measured).

## What the data excludes

Within 47 to 51 °C of `cpu-thermal`, this excludes (inferred):

- a step in the presented blend of the Raspberry Pi 4's size (3 %, which here would be about 5 ms): the block medians
  of all runs are within 0.86 ms and the run medians within 0.22 ms;
- a change of CPU clock or a CPU or GPU cooling state as a source of variation: none changed;
- a difference between the board before and after a 10 minute pause.

It does **not** exclude an effect at a higher temperature, such as in a warmer room or a closed case, or with other load:
this load alone did not take the board there. DRAM refresh rate and DRAM clock: not measured.

## Warm-up advice for a later session

- **No warm-up is needed** for the in-place blend on this board as it stood here: no run count or temperature to reach.
  The board was within 1 °C of its working temperature after one run and back to its idle temperature within 30 s of
  stopping (observed 2027-01-01).
- Take medians over a whole run of 300 frames. Do not compare only the first frames of a run.
- Record `cpu-thermal` around every run as usual. A reading above 51 °C is outside what this page covers.
- Do not read a difference of 2 % between two 20-iteration benches as a change of level; presented run medians repeat
  much better than that.
- The direct and shadow modes load memory differently and were not run here.

## Verdict lines, observed 2027-01-01

All 16, from [`verdicts.txt`](blend-warmup-stm32mp257f-dk-2027-01-01/verdicts.txt):

```text
warm-run01: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2983 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run02: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2990 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run03: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2989 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run04: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2986 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run05: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2987 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run06: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2986 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run07: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2986 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run08: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2984 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run09: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2986 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run10: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2987 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run11: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2989 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
warm-run12: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2985 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cooled-run01: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2981 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cooled-run02: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2985 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cooled-run03: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2986 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
cooled-run04: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2987 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
```

## End state, observed 2027-01-01

- Governor restored and read back `schedutil`.
- `weston-graphical-session`, `seatd-weston` and `display-manager` `active`, system state `running`. The picture was not
  looked at (no KVM still).
- The temporary directory is removed; no harness, sampler or driver process left.
- Nothing installed, no module loaded (same module list), no boot, udev or seat setting changed, no reboot.
- Kernel log: 60 new lines, all `icmp: detected local route` network messages, which the baseline session saw too.

## Raw files

In [`blend-warmup-stm32mp257f-dk-2027-01-01/`](blend-warmup-stm32mp257f-dk-2027-01-01/): `warm-run<01..12>.log`,
`cooled-run<01..04>.log`, `bench-<1..4>.log`, `idle1.txt` and `idle2.txt` (30 s samples of the two idles),
`samples1.txt` and `samples2.txt` (1 s samples), `conditions.txt` (snapshots, sha256 and the two session scripts),
`verdicts.txt` and `periods.txt`.
