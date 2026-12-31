# Raspberry Pi 5 (vc4): presented composed frames, `rotate --precompose --frame-records`, 2026-12-31

What a frame costs on the Raspberry Pi 5 (BCM2712, Cortex-A76, vc4) when the engine's CPU blend is really presented:
2 sets of 5 runs of 300 composed frames through a one-plane kernel lease (governor as found, then `performance`), 2
uncomposed control runs, and the blend bench for the same pixels in the same session. Plan #505, item `present-rpi5`.
No code change.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2026-12-31** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction between records, a ratio or a conclusion), **read from source**, **not measured**. Host names, addresses,
serial numbers, UART paths and credentials are left out.

## Result in short

- The board composes: 300 of 300 frames in each of the 10 runs, 518400 pixels per frame, 0 dropped (observed 2026-12-31).
- Without the first frame, the blend takes 101.3 ms with the governor as found and 99.7 ms under `performance` (median
  of the five run medians, observed 2026-12-31). The rest of the commit call takes 0.03 ms, which includes printing
  the `compose` record (inferred).
- From commit start to flip: 116.3 ms and 116.4 ms, within 7 refresh periods (inferred). Two flips are 7 periods apart in
  all 2990 frames (observed 2026-12-31): 116.7 ms per frame, 8.6 frames per second (inferred).
- Under `performance` the commit returns 100.1 ms after the previous flip, just past 6 periods (100.0 ms). A blend about
  1 ms shorter might reach 6 periods (inferred; not measured).
- Uncomposed on two planes, the same scene flips every period, with a 0.03 ms commit (observed 2026-12-31).
- The presented blend is 1.032 times (as found) and 1.017 times (`performance`) the bench's 960x540 opaque blend, 98.1 ms (inferred).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `bf6ee83d`, unchanged. A fetch from the remote failed, so a newer tip is not ruled out | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl. The sha256 values of the binary and the copied scripts were equal on host and board, see [`conditions.txt`](presented-compose-rpi5-2026-12-31/conditions.txt) | observed 2026-12-31 |
| Board | Raspberry Pi 5 Model B, Raspberry Pi OS arm64, kernel `6.18.50+rpt-rpi-2712`, not rebooted | observed 2026-12-31 |
| Device, output | `/dev/dri/card1` (`vc4`), `HDMI-A-1` (connector 35, CRTC 94), 1920x1080, `refresh_mhz=60000` | observed 2026-12-31 |
| Refresh period R | floor(1000000000 / 60000) = 16666 us | inferred |
| Lease | `lease_check leased_planes=83 engine_planes=83` in all 10 composed runs: the primary plane only | observed 2026-12-31 |
| Control planes | `planes=83,107` over `--source master`: nothing composed | observed 2026-12-31 |
| Scene | `rotate`: a 960x540 opaque overlay in a 1920x1080 base | read from source |
| Core | `taskset -c 2` for every harness and bench run, the core of the [bench page](precompose-bench-rpi5-2026-12-30.md); the driver script and the 1 s sampler on other cores | observed 2026-12-31 |
| Display clients | none before or after any run, `display-guard.sh detect` empty; nothing was stopped, so nothing had to be restored | observed 2026-12-31 |

Commands, one after another, 03:44 to 03:56 UTC. Order: control 1, `asfound` 1 to 5, control 2, bench 1 to 3, governor
pinned, `perf` 1 to 5, bench-perf 1 to 3, governor restored.

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source master --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card1 --sizes 960x540 --paths blend,blend+sync,shadow-frame
```

All 18 exited 0 with an empty stderr (observed 2026-12-31).

## Governor, clock, temperature, throttling

In `asfound`, the control and `bench-run<N>` the governor was `ondemand`, as found. For `perf` and `bench-perf<N>` it was
pinned with `precompose-board-conditions.sh` (`PIN performance`), then put back (`RESTORE ondemand ok`).

| Item | Value | Tag |
| --- | --- | --- |
| Clock, `asfound` runs | 2400000 kHz (the maximum) in 145 of 175 samples, 1500000 to 2300000 kHz in 30 | observed 2026-12-31 |
| Clock, `perf` runs | 2400000 kHz in all 175 samples | observed 2026-12-31 |
| Clock, control runs | 1500000 to 2000000 kHz in all 12 samples | observed 2026-12-31 |
| Clock, bench runs | `ondemand`: 2400000 kHz in 159 of 162 samples; `performance`: in all 162 | observed 2026-12-31 |
| Temperature (`cpu-thermal`) | 46.85 °C before the first run; 45.75 to 50.70 °C in the samples during the runs; 49.05 °C at the end | observed 2026-12-31 |
| Throttling flags | `throttled=0x0` before and after every run | observed 2026-12-31 |

A sample every 1 s can miss short clock changes. The control ran only with the governor as found; under `performance`: not measured.

## Composed runs: `STAT` lines, first frame included

Copied from the `-metrics.txt` files (`compose-latch-metrics.py --refresh-us 16666`). `blend_us` and `flip_seq_diff`
are observed 2026-12-31 (the latter a count between two flips); `commit_minus_blend_us` and `commit_to_flip_us` are
subtractions, inferred. `commit_minus_blend_us` includes printing the `compose` record. Its maximum is the first frame in every run.

| log | metric | n | of | median | p95 | max |
|---|---|---|---|---|---|---|
| asfound-run1 | blend_us | 300 | 300 | 101229 | 102014 | 105526 |
| asfound-run1 | commit_minus_blend_us | 300 | 300 | 30 | 68 | 4128 |
| asfound-run1 | commit_to_flip_us | 300 | 300 | 116301 | 116442 | 116451 |
| asfound-run1 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| asfound-run2 | blend_us | 300 | 300 | 101323 | 102086 | 104980 |
| asfound-run2 | commit_minus_blend_us | 300 | 300 | 34 | 74 | 14456 |
| asfound-run2 | commit_to_flip_us | 300 | 300 | 116278 | 116410 | 116454 |
| asfound-run2 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| asfound-run3 | blend_us | 300 | 300 | 101266 | 102093 | 103473 |
| asfound-run3 | commit_minus_blend_us | 300 | 300 | 30 | 68 | 7159 |
| asfound-run3 | commit_to_flip_us | 300 | 300 | 116282.5 | 116438 | 116454 |
| asfound-run3 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| asfound-run4 | blend_us | 300 | 300 | 101292.5 | 102191 | 104308 |
| asfound-run4 | commit_minus_blend_us | 300 | 300 | 30 | 69 | 13608 |
| asfound-run4 | commit_to_flip_us | 300 | 300 | 116275.5 | 116440 | 116463 |
| asfound-run4 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| asfound-run5 | blend_us | 300 | 300 | 101235.5 | 102048 | 105094 |
| asfound-run5 | commit_minus_blend_us | 300 | 300 | 31 | 69 | 9801 |
| asfound-run5 | commit_to_flip_us | 300 | 300 | 116179 | 116402 | 116466 |
| asfound-run5 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| perf-run1 | blend_us | 300 | 300 | 99748 | 100146 | 102838 |
| perf-run1 | commit_minus_blend_us | 300 | 300 | 28 | 66 | 15324 |
| perf-run1 | commit_to_flip_us | 300 | 300 | 116366.5 | 116445 | 116472 |
| perf-run1 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| perf-run2 | blend_us | 300 | 300 | 99743 | 100114 | 102560 |
| perf-run2 | commit_minus_blend_us | 300 | 300 | 28 | 65 | 9969 |
| perf-run2 | commit_to_flip_us | 300 | 300 | 116368 | 116447 | 116469 |
| perf-run2 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| perf-run3 | blend_us | 300 | 300 | 99745.5 | 100149 | 101737 |
| perf-run3 | commit_minus_blend_us | 300 | 300 | 27 | 65 | 6586 |
| perf-run3 | commit_to_flip_us | 300 | 300 | 116365.5 | 116447 | 116461 |
| perf-run3 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| perf-run4 | blend_us | 300 | 300 | 99742 | 100195 | 102583 |
| perf-run4 | commit_minus_blend_us | 300 | 300 | 27 | 68 | 8453 |
| perf-run4 | commit_to_flip_us | 300 | 300 | 116368 | 116446 | 116478 |
| perf-run4 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |
| perf-run5 | blend_us | 300 | 300 | 99742 | 100124 | 101696 |
| perf-run5 | commit_minus_blend_us | 300 | 300 | 27 | 68 | 2488 |
| perf-run5 | commit_to_flip_us | 300 | 300 | 116369.5 | 116448 | 116460 |
| perf-run5 | flip_seq_diff | 299 | 300 | 7 | 7 | 7 |

## Steady state, without submission 1

Medians over submissions 2 to 300 of each run, then the median, lowest and highest of the run medians. `blend_us`,
`commit_us` and `flip_seq_diff` are observed 2026-12-31; the other rows are inferred (subtractions, a rounding up).

| set | metric | per-run medians, run 1 first | median | min | max |
| --- | --- | --- | --- | --- | --- |
| asfound | blend_us | 101233 / 101323 / 101267 / 101293 / 101236 | 101267 | 101233 | 101323 |
| asfound | commit_us | 101269 / 101356 / 101303 / 101327 / 101267 | 101303 | 101267 | 101356 |
| asfound | commit_minus_blend_us | 30 / 34 / 30 / 30 / 31 | 30 | 30 | 34 |
| asfound | commit_to_flip_us | 116301 / 116279 / 116283 / 116279 / 116180 | 116279 | 116180 | 116301 |
| asfound | commit return to flip, us | 14972 / 14897 / 14908 / 14902 / 14821 | 14902 | 14821 | 14972 |
| asfound | previous flip to commit start, us | 365 / 385 / 372 / 384 / 476 | 384 | 365 | 476 |
| asfound | flip to flip, us | 116666 / 116666 / 116666 / 116666 / 116666 | 116666 | 116666 | 116666 |
| asfound | flip_seq_diff | 7 / 7 / 7 / 7 / 7 | 7 | 7 | 7 |
| asfound | ceil(commit_to_flip_us / R) | 7 / 7 / 7 / 7 / 7 | 7 | 7 | 7 |
| perf | blend_us | 99748 / 99743 / 99746 / 99742 / 99742 | 99743 | 99742 | 99748 |
| perf | commit_us | 99777 / 99771 / 99773 / 99770 / 99770 | 99771 | 99770 | 99777 |
| perf | commit_minus_blend_us | 28 / 28 / 27 / 27 / 27 | 27 | 27 | 28 |
| perf | commit_to_flip_us | 116367 / 116368 / 116366 / 116368 / 116370 | 116368 | 116366 | 116370 |
| perf | commit return to flip, us | 16571 / 16579 / 16574 / 16578 / 16582 | 16578 | 16571 | 16582 |
| perf | previous flip to commit start, us | 296 / 296 / 299 / 296 / 296 | 296 | 296 | 299 |
| perf | flip to flip, us | 116666 / 116666 / 116666 / 116666 / 116666 | 116666 | 116666 | 116666 |
| perf | flip_seq_diff | 7 / 7 / 7 / 7 / 7 | 7 | 7 | 7 |
| perf | ceil(commit_to_flip_us / R) | 7 / 7 / 7 / 7 / 7 | 7 | 7 | 7 |
| control | commit_us | 32 / 26 | 29 | 26 | 32 |
| control | commit_to_flip_us | 16825 / 16829 | 16827 | 16825 | 16829 |
| control | commit return to flip, us | 16792 / 16804 | 16798 | 16792 | 16804 |
| control | previous flip to commit start, us | -159 / -163 | -161 | -163 | -159 |
| control | flip to flip, us | 16667 / 16667 | 16667 | 16667 | 16667 |
| control | flip_seq_diff | 1 / 1 | 1 | 1 | 1 |
| control | ceil(commit_to_flip_us / R) | 2 / 2 | 2 | 2 | 2 |

The control has no blend, so it has no `blend_us` or `commit_minus_blend_us`.

**The flip timestamp is later than the latch the harness sees.** `commit_start_ns` plus `latency_us` is about 0.65 ms before
`flip_ns` (median of every run, composed and control; inferred). So the control starts its next commit about 0.16 ms
before the timestamp of the previous flip, and its `commit_to_flip_us` is just over one period: the rounding up gives 2,
although the flips are 1 period apart. For the control, `flip_seq_diff` is the figure to use.

Where the 7 periods come from (inferred), with the median time from the previous flip timestamp to the commit's return:

| set | previous flip to commit return, median ms | lowest ms | 6 periods, ms | 7 periods, ms |
| --- | --- | --- | --- | --- |
| asfound | 101.76 | 99.96 | 100.00 | 116.67 |
| perf | 100.09 | 99.94 | 100.00 | 116.67 |

- The commit returns too late for the 6th flip, so the frame waits for the 7th, 14.9 ms (`asfound`) or 16.6 ms (`perf`) later.
- 177 of the 1495 steady frames, 175 of them in `perf`, returned less than 100.00 ms after the previous flip and still took
  7 periods. That fits a cut-off before the timestamp, as the 0.65 ms above suggests. The exact cut-off: not measured.
- So the blend here sits close to a step: a small saving could change 7 periods into 6. No run showed 6.

## First frame (modeset), submission 1

| log | blend_us | commit_us | commit_to_flip_us | commit return to flip, us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| asfound-run1 | 98693 | 102821 | 103451 | 631 | 7 |
| asfound-run2 | 98730 | 113186 | 113810 | 624 | 7 |
| asfound-run3 | 98655 | 105814 | 106442 | 628 | 7 |
| asfound-run4 | 98804 | 112412 | 113009 | 598 | 7 |
| asfound-run5 | 98816 | 108617 | 109236 | 620 | 7 |
| perf-run1 | 98277 | 113601 | 114235 | 634 | 7 |
| perf-run2 | 98386 | 108355 | 108984 | 630 | 7 |
| perf-run3 | 98323 | 104909 | 105541 | 633 | 7 |
| perf-run4 | 98316 | 106769 | 107400 | 631 | 7 |
| perf-run5 | 98295 | 100783 | 101414 | 631 | 7 |
| control-run1 | - | 4988 | 5629 | 642 | 1 |
| control-run2 | - | 11871 | 12505 | 634 | 1 |

`blend_us` and `commit_us` are observed 2026-12-31, the rest inferred. The first frame has no `flip_seq_diff`.

## Periods, dropped and late frames

| log | frames with flip_seq_diff 7 | 1 | frames with ceil(commit_to_flip_us / R) 7 | 2 | 1 | dropped | missed_vblanks | latch_timeouts |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| asfound-run1 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| asfound-run2 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| asfound-run3 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| asfound-run4 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| asfound-run5 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| perf-run1 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| perf-run2 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| perf-run3 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| perf-run4 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| perf-run5 | 299 | 0 | 299 | 0 | 0 | 0 | 1788 | 0 |
| control-run1 | 0 | 299 | 0 | 295 | 4 | 0 | 0 | 0 |
| control-run2 | 0 | 299 | 0 | 289 | 10 | 0 | 0 | 0 |

`flip_seq_diff` and the last three columns (from `rotate_result`) are observed 2026-12-31; the ceil columns are inferred.
Submission 1 is not in the frame counts. `missed_vblanks` leaves out the interval after the first frame: 298 x 6 = 1788
(inferred). No composed frame took longer than the others' 7 periods.

## Against the bench, same pixels, same core

`960x540`, `opaque`, `covered=518400`, 100 iterations per run, observed 2026-12-31. The bench commits nothing.

| governor | bench path | ns_median, runs 1 / 2 / 3, in ms | median ms | smallest ns_min ms | largest ns_max ms |
| --- | --- | --- | --- | --- | --- |
| ondemand | blend | 98.127 / 98.127 / 98.126 | 98.127 | 98.093 | 100.907 |
| ondemand | blend+sync | 98.128 / 98.141 / 98.125 | 98.128 | 98.099 | 100.866 |
| ondemand | shadow-frame (refresh, blend and copy) | 34.402 / 34.365 / 34.379 | 34.379 | 34.259 | 36.514 |
| performance | blend | 98.110 / 98.105 / 98.105 | 98.105 | 98.060 | 100.825 |
| performance | blend+sync | 98.104 / 98.109 / 98.107 | 98.107 | 98.060 | 99.941 |
| performance | shadow-frame (refresh, blend and copy) | 34.338 / 34.389 / 34.368 | 34.368 | 34.236 | 36.714 |

| Comparison | Governor as found (`ondemand`) | `performance` | Tag |
| --- | --- | --- | --- |
| Presented blend / bench `blend` | 101.267 / 98.127 = 1.032 (run medians 1.032 to 1.033) | 99.743 / 98.105 = 1.017 (all five runs) | inferred |
| Presented blend minus bench `blend` | 3.1 ms | 1.6 ms | inferred |
| Bench `shadow-frame` / bench `blend` | 0.350 | 0.350 | inferred |

The lower clock in some `asfound` samples fits its slower blend (inferred, not isolated). Why the presented blend is also
slower than the bench under `performance`: not measured. A presented frame through a shadow buffer: not measured,
`DrmBlender` has none. The logs also hold the bench's two premultiplied kinds, not used here.

## Picture

Not measured: no KVM was leased.

## Verdict lines, observed 2026-12-31

```text
asfound-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## End state, observed 2026-12-31

- Display clients as before (none). The text console is back on `HDMI-A-1`, `connected` and `enabled`.
- Governor read back `ondemand`, `throttled=0x0`, system state `running`.
- Temporary directory removed; no harness, sampler or driver process left.
- Nothing installed, no module loaded, no reboot; no boot, udev or seat setting changed.
- Kernel log: 588 lines before the first run and after the last, identical.

## Raw files

In [`presented-compose-rpi5-2026-12-31/`](presented-compose-rpi5-2026-12-31/): `asfound-run<1..5>.log` and `perf-run<1..5>.log`, each with
`-metrics.txt`; `control-run<1..2>.log`; `bench-run<1..3>.log` (governor as found) and `bench-perf<1..3>.log`
(`performance`); `conditions.txt` (snapshots around every run, samples, sha256, kernel log comparison).

## Not measured

Other cores, sizes and formats; the control under `performance`; a presented frame through a shadow buffer; the split of
`blend_us` into mapping and blending; the commit's own time without printing the record; the latest commit time that
still makes a flip.
