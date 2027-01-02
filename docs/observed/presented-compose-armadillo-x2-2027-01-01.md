# Armadillo-X2 (i.MX 8M Plus): presented composed frames, `rotate --precompose --frame-records`, 2027-01-01

What a frame costs on the Armadillo-X2 (i.MX 8M Plus, Cortex-A53, LCDIFv3) when the engine's in-place CPU blend is really
presented: 2 sets of 5 runs of 300 composed frames on the output's only plane (`performance`, then governor as found), one
refused uncomposed control, the blend bench for the same pixels in the same session, and KVM stills. Plan #506, item
`base-x2`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2027-01-01** (printed on the board or seen in a KVM still in this session, or a statistic of those
values), **inferred** (a subtraction, a ratio or a conclusion), **read from source**, **not measured**. Host names,
addresses, serial numbers, UART paths and credentials are left out.

Recomputed 2027-01-02 from the raw logs and `conditions.txt` with `compose-latch-metrics.py`, `presented-compose-summary.py`, `presented-frame-terms.py` (also `--periods-from-flips`), `presented-periods.py` and one-off calculations; `presented-modes-table.py` does not accept these file names.

## Result in short

- The board composes: 300 of 300 frames in each of the 10 runs, 518400 pixels per frame, 0 dropped (observed 2027-01-01).
- **A composed frame takes 8 refresh periods**, 133.3 ms or 7.5 frames per second, in 2989 of the 2990 steady frames; one
  took 9 (inferred from the flip timestamps).
- **`flip_seq_diff` reads 9 here, one more than the 8 periods.** The sequence number on this board advances one extra count
  per flip. Use the timestamps, not `flip_seq_diff`, for periods on this board; see "Sequence number against time".
- Without the first frame, the blend takes 124.1 ms under `performance` and 124.3 ms with the governor as found (median of
  the five run medians, observed 2027-01-01). The rest of the commit call takes 0.19 ms, which includes printing the
  `compose` record (inferred). Commit start to flip is 129.1 ms and 128.9 ms (inferred).
- To reach 7 periods the commit has to return about 12 ms earlier; to reach 1 period, about 112 ms earlier (inferred).
- The presented blend is 1.011 times the bench's 960x540 opaque `blend`, 122.8 ms, both under `performance` (inferred).
- control: not possible. The output has one plane, and the engine refuses the two-layer scene with `NoPlane`.
- The picture is right: blue background, red rectangle in the middle, a white bar in each (observed 2027-01-01).

## Set-up

Board model, operating system and kernel version are the session's record; the raw files do not hold them.

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `6693aefa`, unchanged | observed 2027-01-01 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl, sha256 `712503b5…18e1`, the same as the Raspberry Pi 5 page's binary; equal on host and board ([`conditions.txt`](presented-compose-armadillo-x2-2027-01-01/conditions.txt)) | observed 2027-01-01 |
| Board | Armadillo-X2, Armadillo Base OS 3.24-at.3, kernel `6.12.105-0-at`, not rebooted | observed 2027-01-01 |
| Device, output | `/dev/dri/card1` (`imx-drm`), `HDMI-A-1` (connector 41, CRTC 37), 1920x1080, `refresh_mhz=60000`, `clock_khz=148500` | observed 2027-01-01 |
| Refresh period R | floor(1000000000 / 60000) = 16666 us | inferred |
| Planes | one primary plane (35), no overlay (`overlays=-`) | observed 2027-01-01 |
| Lease | `lease_check leased_planes=35 engine_planes=35` in all runs | observed 2027-01-01 |
| Scene | `rotate`: a 960x540 opaque overlay in a 1920x1080 base; the base is redrawn whole before each commit | read from source |
| Core | **unpinned**: the board has no `taskset`; all four cores share one cpufreq policy | observed 2027-01-01 |
| Display clients | no process had a `/dev/dri` node open before or after any run; nothing was stopped. `display-guard.sh detect` was empty too, but it asks `systemctl`, which this OpenRC board lacks, so it proves nothing | observed 2027-01-01 |
| Harness output | through a pipe, held in memory until the run ended, then written to the eMMC; `sync` before each run | observed 2027-01-01 |
| Sampler | none during the timed runs | observed 2027-01-01 |

Commands, one after another, 10:13 to 10:25 UTC. Order: control, governor pinned, `perf` 1 to 5, bench 1 to 3, governor
restored, `asfound` 1 to 5.

```sh
./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --frame-records --frames 300 rotate
./drm-harness precompose-bench --device /dev/dri/card1 --sizes 960x540 --paths blend,blend+sync,shadow-frame
```

The control exited 1 (its refusal), the other 13 exited 0; every stderr was empty (observed 2027-01-01). Two smoke tests of 5
frames ran first; they are in no figure here, and their output is not in the raw files.

## Governor, clock and temperature

The governor was `ondemand` as found, pinned with `precompose-board-conditions.sh` (`PIN performance`) for `perf` and the
bench, and put back (`RESTORE ondemand ok`). Snapshots were taken before and after each run, none during a run, so the clock
and temperature inside a run are not measured.

| Runs | Governor | Clock in the snapshots, kHz | Temperature soc / cpu, °C | Tag |
| --- | --- | --- | --- | --- |
| start, as found | `ondemand` | 1600000 | 51 / 53 | observed 2027-01-01 |
| control | `ondemand` | 1600000 | 52 / 54 | observed 2027-01-01 |
| `perf` 1 to 5 | `performance` | 1600000 in all 10 | 52 to 54 / 55 to 56 | observed 2027-01-01 |
| bench 1 to 3 | `performance` | 1600000 in all 6 | 54 / 55 to 57 | observed 2027-01-01 |
| `asfound` 1 to 5 | `ondemand` | 1600000 in 5, 1200000 in 5 | 53 to 54 / 55 to 56 | observed 2027-01-01 |
| end of the timed runs | `ondemand` | 1200000 | 54 / 56 | observed 2027-01-01 |
| end of the session, after the still run and clean-up | `ondemand` | 1600000 | 52 / 55 | observed 2027-01-01 |

The range of the clock is 1200000 to 1600000 kHz (observed 2027-01-01). Every snapshot of each run is in `conditions.txt`.

## Composed runs: `STAT` lines, first frame included

Copied from the `-metrics.txt` files (`compose-latch-metrics.py --refresh-us 16666`). `blend_us` and `flip_seq_diff`
are observed 2027-01-01; `commit_minus_blend_us` and `commit_to_flip_us` are subtractions, inferred.

| log | metric | n | of | median | p95 | max |
|---|---|---|---|---|---|---|
| perf-run1 | blend_us | 300 | 300 | 124099 | 124345 | 125514 |
| perf-run1 | commit_minus_blend_us | 300 | 300 | 188 | 263 | 5152 |
| perf-run1 | commit_to_flip_us | 300 | 300 | 129020 | 129378 | 129487 |
| perf-run1 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| perf-run2 | blend_us | 300 | 300 | 124182 | 124605 | 125206 |
| perf-run2 | commit_minus_blend_us | 300 | 300 | 189 | 266 | 419 |
| perf-run2 | commit_to_flip_us | 300 | 300 | 129090.5 | 129438 | 129510 |
| perf-run2 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| perf-run3 | blend_us | 300 | 300 | 124130 | 124378 | 125243 |
| perf-run3 | commit_minus_blend_us | 300 | 300 | 188 | 263 | 9498 |
| perf-run3 | commit_to_flip_us | 300 | 300 | 129063.5 | 129295 | 133604 |
| perf-run3 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| perf-run4 | blend_us | 300 | 300 | 124218 | 124575 | 124896 |
| perf-run4 | commit_minus_blend_us | 300 | 300 | 188 | 266 | 8632 |
| perf-run4 | commit_to_flip_us | 300 | 300 | 129061 | 129413 | 132914 |
| perf-run4 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| perf-run5 | blend_us | 300 | 300 | 124110 | 124279 | 124534 |
| perf-run5 | commit_minus_blend_us | 300 | 300 | 186 | 262 | 9493 |
| perf-run5 | commit_to_flip_us | 300 | 300 | 129008 | 129325 | 133587 |
| perf-run5 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| asfound-run1 | blend_us | 300 | 300 | 124302.5 | 125066 | 125369 |
| asfound-run1 | commit_minus_blend_us | 300 | 300 | 189 | 266 | 2267 |
| asfound-run1 | commit_to_flip_us | 300 | 300 | 128871.5 | 129358 | 129492 |
| asfound-run1 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| asfound-run2 | blend_us | 300 | 300 | 124511.5 | 125167 | 125658 |
| asfound-run2 | commit_minus_blend_us | 300 | 300 | 190 | 271 | 11714 |
| asfound-run2 | commit_to_flip_us | 300 | 300 | 129058 | 129445 | 136020 |
| asfound-run2 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| asfound-run3 | blend_us | 300 | 300 | 124356.5 | 125194 | 126016 |
| asfound-run3 | commit_minus_blend_us | 300 | 300 | 190 | 266 | 10550 |
| asfound-run3 | commit_to_flip_us | 300 | 300 | 128848 | 129398 | 134622 |
| asfound-run3 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |
| asfound-run4 | blend_us | 300 | 300 | 124343.5 | 125143 | 127531 |
| asfound-run4 | commit_minus_blend_us | 300 | 300 | 189 | 265 | 4546 |
| asfound-run4 | commit_to_flip_us | 300 | 300 | 128913.5 | 129400 | 144410 |
| asfound-run4 | flip_seq_diff | 299 | 300 | 9 | 9 | 10 |
| asfound-run5 | blend_us | 300 | 300 | 124281.5 | 125061 | 127065 |
| asfound-run5 | commit_minus_blend_us | 300 | 300 | 190 | 263 | 745 |
| asfound-run5 | commit_to_flip_us | 300 | 300 | 128745.5 | 129304 | 129364 |
| asfound-run5 | flip_seq_diff | 299 | 300 | 9 | 9 | 9 |

## Steady state, without submission 1

The full outputs of `presented-compose-summary.py --refresh-us 16666` are [`summary-perf.md`](presented-compose-armadillo-x2-2027-01-01/summary-perf.md) and
[`summary-asfound.md`](presented-compose-armadillo-x2-2027-01-01/summary-asfound.md). The flip-to-flip, previous-flip and commit-return rows are not printed by
that script; they are subtractions of `frame_times` fields.

Medians over submissions 2 to 300 of each run, then the median, lowest and highest of the run medians. `blend_us`,
`commit_us` and `flip_seq_diff` are observed 2027-01-01; the other rows are inferred.

| set | metric | per-run medians, run 1 first | median | min | max |
| --- | --- | --- | --- | --- | --- |
| perf | blend_us | 124100 / 124181 / 124129 / 124218 / 124110 | 124129 | 124100 | 124218 |
| perf | commit_us | 124295 / 124377 / 124329 / 124425 / 124312 | 124329 | 124295 | 124425 |
| perf | commit_minus_blend_us | 188 / 189 / 188 / 188 / 186 | 188 | 186 | 189 |
| perf | commit_to_flip_us | 129017 / 129091 / 129063 / 129061 / 129000 | 129061 | 129000 | 129091 |
| perf | commit return to flip, us | 4678 / 4621 / 4657 / 4592 / 4649 | 4649 | 4592 | 4678 |
| perf | previous flip to commit start, us | 4303 / 4238 / 4262 / 4265 / 4310 | 4265 | 4238 | 4310 |
| perf | flip to flip, us | 133333 / 133334 / 133334 / 133333 / 133333 | 133333 | 133333 | 133334 |
| perf | flip_seq_diff | 9 / 9 / 9 / 9 / 9 | 9 | 9 | 9 |
| perf | ceil(commit_to_flip_us / R) | 8 / 8 / 8 / 8 / 8 | 8 | 8 | 8 |
| asfound | blend_us | 124302 / 124513 / 124357 / 124343 / 124284 | 124343 | 124284 | 124513 |
| asfound | commit_us | 124502 / 124712 / 124575 / 124560 / 124507 | 124560 | 124502 | 124712 |
| asfound | commit_minus_blend_us | 189 / 190 / 190 / 189 / 190 | 190 | 189 | 190 |
| asfound | commit_to_flip_us | 128873 / 129058 / 128847 / 128903 / 128747 | 128873 | 128747 | 129058 |
| asfound | commit return to flip, us | 4425 / 4323 / 4375 / 4410 / 4319 | 4375 | 4319 | 4425 |
| asfound | previous flip to commit start, us | 4376 / 4252 / 4325 / 4342 / 4577 | 4342 | 4252 | 4577 |
| asfound | flip to flip, us | 133334 / 133335 / 133334 / 133334 / 133333 | 133334 | 133333 | 133335 |
| asfound | flip_seq_diff | 9 / 9 / 9 / 9 / 9 | 9 | 9 | 9 |
| asfound | ceil(commit_to_flip_us / R) | 8 / 8 / 8 / 8 / 8 | 8 | 8 | 8 |

Where the 8 periods come from (inferred), with the time from the previous flip timestamp to the commit's return over the
1495 steady frames of each set:

| set | median ms | lowest ms | highest ms | 7 periods, ms | 8 periods, ms |
| --- | --- | --- | --- | --- | --- |
| perf | 128.69 | 128.31 | 130.29 | 116.67 | 133.33 |
| asfound | 128.94 | 128.40 | 133.30 | 116.67 | 133.33 |

- About 4.3 ms pass between a flip and the next commit start. The harness redraws the base and the bar in that time, so it is
  not the blend's cost; its split is not measured.
- The median commit returns 12.0 ms (`perf`) and 12.3 ms (`asfound`) too late for the 7th flip, and 4.6 ms and 4.4 ms
  before the 8th.
- Reaching 1 period needs the median return 112.0 ms (`perf`) and 112.3 ms (`asfound`) earlier. With the harness's 4.3 ms redraw and the 0.2 ms rest of the commit
  unchanged, the blend would have to take about 12 ms at most (inferred; the exact cut-off before a flip is not measured).

## Sequence number against time

`flip_seq_diff` and the flip timestamps disagree by one in every steady frame:

| Evidence | Value | Tag |
| --- | --- | --- |
| `flip_seq_diff` | 9 in 2989 steady frames, 10 in 1 | observed 2027-01-01 |
| Flip to flip over 1/60 s, rounded | 8 in the same 2989 frames, 9 in the same 1 | inferred |
| `missed_vblanks` of the harness, which uses the timestamps | 2086 = 298 x 7 in nine runs, 2087 in `asfound-run4` | observed 2027-01-01 |
| Interrupts of the display controller's CRTC during the still run | 2701 in 45.02 s | observed 2027-01-01 |
| The same per second | 60.0, so the output really refreshes at 60 Hz | inferred |
| Sequence counts per second, 9 per 133.3 ms | 67.5, more than the refreshes there were | inferred |

So a frame takes 8 periods, and the sequence number gains one count per flip that no refresh stands for (inferred). Why the
kernel does that, and whether it also happens when a flip follows every refresh: not measured. The `STAT` and summary
tables print the 9 unchanged; `ceil(commit_to_flip_us / R)` gives 8.

## First frame (modeset), submission 1

| log | blend_us | commit_us | commit_to_flip_us | commit return to flip, us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| perf-run1 | 124061 | 129213 | 129109 | -104 | 8 |
| perf-run2 | 124342 | 124761 | 124660 | -100 | 8 |
| perf-run3 | 124214 | 133712 | 133604 | -108 | 9 |
| perf-run4 | 124388 | 133020 | 132914 | -105 | 8 |
| perf-run5 | 124200 | 133693 | 133587 | -106 | 9 |
| asfound-run1 | 124925 | 127192 | 127081 | -111 | 8 |
| asfound-run2 | 124426 | 136140 | 136020 | -120 | 9 |
| asfound-run3 | 124177 | 134727 | 134622 | -104 | 9 |
| asfound-run4 | 124514 | 129060 | 128961 | -99 | 8 |
| asfound-run5 | 124166 | 124911 | 124810 | -101 | 8 |

`blend_us` and `commit_us` are observed 2027-01-01, the rest inferred. The first frame has no `flip_seq_diff`. Its commit
returns about 0.1 ms after its flip, so the modeset commit waits for the flip (inferred).

## Periods, dropped and late frames

Submission 1 is not in the frame counts. "Late" is a frame that took more than the usual 8 periods.

| log | flip_seq_diff 9 | 10 | flip to flip 8 periods | 9 (late) | dropped | missed_vblanks | latch_timeouts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| perf-run1 to perf-run5, each | 299 | 0 | 299 | 0 | 0 | 2086 | 0 |
| asfound-run1, 2, 3 and 5, each | 299 | 0 | 299 | 0 | 0 | 2086 | 0 |
| asfound-run4 | 298 | 1 | 298 | 1 | 0 | 2087 | 0 |

The flip-to-flip columns are inferred, the others observed 2027-01-01. Against a refresh of 60 Hz every composed frame is late,
by 7 periods; the one 9-period frame below is late by 8.

The late frame is submission 60 of `asfound-run4`: its blend took 127.5 ms and its commit started 5.6 ms after the
previous flip (usual: 124.3 and 4.3). It returned 133.30 ms after that flip, 0.04 ms before the 8th, and was shown at the
9th (inferred). The cause is not measured.

## Against the bench, same pixels

`960x540`, `opaque`, `covered=518400`, 100 iterations per run, `performance`, unpinned, observed 2027-01-01. The bench commits nothing.

| bench path | ns_median, runs 1 / 2 / 3, in ms | median ms | smallest ns_min ms | largest ns_max ms |
| --- | --- | --- | --- | --- |
| blend | 122.866 / 122.815 / 122.769 | 122.815 | 122.687 | 124.392 |
| blend+sync | 122.854 / 122.823 / 122.762 | 122.823 | 122.662 | 124.734 |
| shadow-frame (refresh, blend and copy) | 84.782 / 84.968 / 84.677 | 84.782 | 84.596 | 85.691 |

| Comparison | Value | Tag |
| --- | --- | --- |
| Presented blend (`perf`) / bench `blend` | 124.129 / 122.815 = 1.011 | inferred |
| Presented blend (`perf`) minus bench `blend` | 1.3 ms | inferred |
| Bench `shadow-frame` / bench `blend` | 0.690 | inferred |

The bench ran under `performance` only, so there is no ratio for `asfound`. Why the presented blend is slower than the bench:
not measured. The logs also hold the bench's two premultiplied kinds, not used here.

## Control

control: not possible. Without `--precompose` the engine refuses the first frame, because the output has one plane for two
layers: `validate: Plan(NoPlane { layer: 1, reasons: IN_USE })`, 0 frames presented
([`control-run1.log`](presented-compose-armadillo-x2-2027-01-01/control-run1.log), observed 2027-01-01). The cost of an uncomposed frame on this board is not measured.

## Picture

One further composed run of 450 frames (`still-run.log`, governor `ondemand`, 0 dropped), not used for timing. The KVM gives
a 1920x1080 JPEG, and the first capture after a pause is the previous screen: the first one during the run still showed
the text console, and the first one after the run still showed the scene (observed 2027-01-01). Each still kept is the second
capture of its batch. The console pictures are not kept: they show identifiers.

| still | base bar, screen x | rectangle's bar, screen x | frame index that draws this (submission) | captured (UTC) |
| --- | --- | --- | --- | --- |
| [`still-1.jpg`](presented-compose-armadillo-x2-2027-01-01/still-1.jpg) | 200 to 231 | 680 to 711 | 25 (26) | 10:25:16 |
| [`still-2.jpg`](presented-compose-armadillo-x2-2027-01-01/still-2.jpg) | 480 to 511 | 960 to 991 | 60 (61) | 10:25:20 |

Bar positions (read by eye) and times are observed 2027-01-01; the frame indexes are inferred.

They show the scene (read from source, `rotate` in `tools/drm-harness/src/scenarios.rs`): a blue background, the opaque red
rectangle from x 480 to 1439 and y 270 to 809, and one 32-pixel white bar in each, at 8n in the base and 480 + 8n in the
rectangle for frame index n. Both bars of a still agree with one n. In `still-2.jpg` the base's bar is hidden where the
rectangle covers it. No split bar, leftover bar or text is visible (observed 2027-01-01). Colour values were not compared,
and tearing in other frames is not measured.

## Verdict lines, observed 2027-01-01

```text
control-run1: VERDICT rotate FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); 0 of 300 frames presented
perf-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
perf-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2087 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
still-run: VERDICT rotate PASS 450 frames, 3 buffers per plane, 899 releases in order, 0 dropped, 3136 missed vblanks; composed 450 (layer 1 into layer 0, 233280000 pixels)
```

The bench prints no verdict; its three logs end with `BENCH-END cases=18`.

## End state, observed 2027-01-01

- Governor read back `ondemand` after the last run and after the clean-up.
- Temporary directory removed; no harness, driver or counter process left.
- No process has a `/dev/dri` node open, as before. The text console is back on `HDMI-A-1` (seen through the KVM),
  `connected` and `enabled`.
- Nothing installed, no module loaded (module list identical), no reboot (same boot id); no boot, DRM, udev or seat setting changed.
- Kernel log: 424 lines before the first run and after the last, identical.

## Raw files

In [`presented-compose-armadillo-x2-2027-01-01/`](presented-compose-armadillo-x2-2027-01-01/): `perf-run<1..5>.log` and `asfound-run<1..5>.log`, each with `-metrics.txt`; `summary-perf.md` and
`summary-asfound.md`; `control-run1.log`; `bench-run<1..3>.log` (`performance`); `still-run.log` and `still-<1..2>.jpg`;
`conditions.txt` (snapshots around every run, sha256, kernel log and module comparison, interrupt counts, end state, the scripts).

## Not measured

An uncomposed frame; the clock and temperature during a run; a fixed core; the bench with the governor as found; other sizes
and formats; a presented frame through a shadow buffer or the direct path; the split of `blend_us` into mapping and blending;
why the sequence number gains one count per flip; the latest commit time that still makes a flip.
