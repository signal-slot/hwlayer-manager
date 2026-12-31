# Presented composed frames on the NanoPC-T6 (RK3588, VOP2), 2026-12-31

What a frame costs when the engine's CPU blend is really presented: `drm-harness --precompose --frame-records rotate`
on `HDMI-A-1` at 1920x1080@60, 5 runs of 300 frames on a Cortex-A76 core and 5 on a Cortex-A55 core. Each frame blends a
960x540 opaque overlay (518400 covered pixels) in place into the 1920x1080 base buffer, which is then scanned out.
Plan #505, item `present-t6`.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2026-12-31** (printed on the board in this session, or computed by the named script from such a log),
**inferred** (a subtraction, ratio or statistic over observed values), **read from source**, **not measured**.
Host names, addresses and serial numbers are left out.

## Result

Steady state: submission 1 (the modeset) is left out, medians of the 5 run medians.

| | A76 (cpu4) | A55 (cpu0) | Control, uncomposed (cpu4) | Tag |
| --- | --- | --- | --- | --- |
| Blend | 138.4 ms | 112.6 ms | none | inferred from observed 2026-12-31 |
| Commit call without the blend | 0.094 ms | 0.156 ms | 0.031 ms (whole commit call) | inferred |
| Commit start to flip | 147.4 ms | 126.8 ms | 15.7 ms | inferred |
| Refresh periods between flips | 9 (6 to 11) | 8 (every frame) | 1 (every frame) | inferred |
| Dropped frames | 0 | 0 | 0 | observed 2026-12-31 |

- Every composed run composed and presented 300 of 300 frames, and every flip has a kernel timestamp (observed 2026-12-31).
- The blend is almost the whole cost. It misses the 16.667 ms frame period by a factor of about 8 (A76) and 7 (A55)
  (inferred).
- The presented blend agrees with the bench's blend for the same pixels: 1.03 to 1.07 times the bench's median (inferred).
- The 960x540 opaque in-place blend takes less time on the A55 core than on the A76 core, presented and in the bench
  (inferred). The bench's `shadow-frame` paths are faster on the A76 core. The A76 blend time also varies much more. The
  cause is not measured.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Source | `2a5b52387041`, no code changed | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1` on host and board | observed 2026-12-31 |
| Scripts on the board | `display-guard.sh`, `precompose-board-conditions.sh`, `precompose-bench-board-run.sh`; sha256 equal on host and board. They and the harness were in one `mktemp -d` directory on the board's disk, with a driver script that ran the commands below one after the other | observed 2026-12-31 |
| Board, kernel | NanoPC-T6, Armbian 26.8.10 trixie, `6.18.55-current-rockchip64` | observed 2026-12-31 |
| Output | `/dev/dri/card0` (`rockchip`), `HDMI-A-1`, connector 84, CRTC 81, 1920x1080, `refresh_mhz=60000`, so R = floor(1000000000 / 60000) = 16666 us | observed 2026-12-31 (R inferred) |
| Display clients | none: `display-guard.sh detect` printed nothing, `display-manager` inactive, no process held `card0`, `card1` or `renderD128`. Nothing was stopped. Planes 33 and 75 were active on the CRTC | observed 2026-12-31 |
| Governor | found `ondemand` on all three policies. `performance` was set for both sets, as on the [2026-12-30 bench page](precompose-bench-nanopc-t6-2026-12-30.md), on the policy of the core in use only, and restored after each set | observed 2026-12-31 |
| Clock | before and after: cpu0 1800000 kHz, cpu4 408000 kHz. During the presented runs, sampled about once a second from cpu6: cpu4 2400000 kHz in all 243 samples, cpu0 1800000 kHz in all 198 | observed 2026-12-31 |
| Temperature (7 SoC zones) | before 49.9 to 51.8 °C; A76 presented runs 49.9 to 54.5 °C; A55 presented runs 53.6 to 55.5 °C; both bench sets 52.7 to 55.5 °C. After 53.6 to 54.5 °C | observed 2026-12-31 |
| Order (UTC) | primary-only check 02:37:14; A76 composed 02:37:14 to 02:41:11; control to 02:41:21; A76 bench 02:41:22 to 02:45:14; A55 composed 02:45:14 to 02:48:35; A55 bench 02:48:36 to 02:52:34. Nothing overlapped | observed 2026-12-31 |

Commands, each under `taskset -c 4` (A76) or `taskset -c 0` (A55):

```sh
# composed, 5 runs per core
drm-harness --device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --frame-records --frames 300 rotate
# control, 2 runs on the A76 core
drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
# bench reference, 3 runs per core, through precompose-bench-board-run.sh --cpu N --pin-governor --runs 3
drm-harness precompose-bench --device /dev/dri/card0 --soc friendlyarm,nanopc-t6 --sizes 960x540 --paths blend,blend+sync,shadow-frame
```

Raw files: [`presented-compose-nanopc-t6-2026-12-31/`](presented-compose-nanopc-t6-2026-12-31/). `<set>-run<N>.log` is the
harness's complete output, `<set>-run<N>-metrics.txt` the output of `compose-latch-metrics.py --refresh-us 16666` on it.
`summary-<set>.md` and `summary-control.md` are the output of `presented-compose-summary.py --refresh-us 16666` (with
`--control` for the control).
`control-run<N>.log`, `bench-<set>-run<N>.log`, `lease-primary-only.log` and `conditions.txt` (run times, exit codes,
snapshots, governor lines, sampler counts, end state) are as named.

## Lease

- The lease that composes holds the primary plane 33 and Esmart plane 57. All 10 composed logs have the same record
  (observed 2026-12-31):
  `lease route=kernel device=/dev/dri/card0 lessee=1 connector=84 connector_name=HDMI-A-1 crtc=81 primary=33 overlays=57 objects=4`.
  Layer 0 goes to plane 57 and layer 1 is blended into it (`plan step=rotate layers=2 assigned=1 planes=57`).
- The lease of the primary plane only (`--planes=`), run once, is still refused by the planner, exit 1 (observed 2026-12-31):
  `VERDICT rotate FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); 0 of 300 frames presented; ...`.
  The kernel granted that lease; the engine sees only AFBC formats on plane 33, as on the
  [2026-12-27 page](nanopc-t6-precompose-fill-multi-2026-12-27.md).
- The control over `--source master` shows the same scene uncomposed, on planes 57 and 63 (observed 2026-12-31).

## All frames, as printed by compose-latch-metrics.py

The `STAT` lines unchanged, submission 1 included (observed 2026-12-31; the script's subtractions are inferred).
`commit_minus_blend_us` includes printing the `compose` record.

| log | metric | n | of | median | p95 | max |
| --- | --- | --- | --- | --- | --- | --- |
| a76-run1 | blend_us | 300 | 300 | 138392 | 169011 | 169370 |
| a76-run1 | commit_minus_blend_us | 300 | 300 | 92.5 | 133 | 11710 |
| a76-run1 | commit_to_flip_us | 300 | 300 | 147398 | 179730 | 180741 |
| a76-run1 | flip_seq_diff | 299 | 300 | 9 | 11 | 11 |
| a76-run2 | blend_us | 300 | 300 | 138353 | 168532 | 168855 |
| a76-run2 | commit_minus_blend_us | 300 | 300 | 95 | 138 | 11436 |
| a76-run2 | commit_to_flip_us | 300 | 300 | 147365.5 | 179713 | 180727 |
| a76-run2 | flip_seq_diff | 299 | 300 | 9 | 11 | 11 |
| a76-run3 | blend_us | 300 | 300 | 137364.5 | 168562 | 169130 |
| a76-run3 | commit_minus_blend_us | 300 | 300 | 94.5 | 131 | 5046 |
| a76-run3 | commit_to_flip_us | 300 | 300 | 147366 | 179741 | 180789 |
| a76-run3 | flip_seq_diff | 299 | 300 | 9 | 11 | 11 |
| a76-run4 | blend_us | 300 | 300 | 137581.5 | 168671 | 168907 |
| a76-run4 | commit_minus_blend_us | 300 | 300 | 93 | 135 | 8427 |
| a76-run4 | commit_to_flip_us | 300 | 300 | 147375.5 | 179706 | 180772 |
| a76-run4 | flip_seq_diff | 299 | 300 | 9 | 11 | 11 |
| a76-run5 | blend_us | 300 | 300 | 141165.5 | 168588 | 170197 |
| a76-run5 | commit_minus_blend_us | 300 | 300 | 94 | 137 | 9323 |
| a76-run5 | commit_to_flip_us | 300 | 300 | 147382.5 | 179728 | 180749 |
| a76-run5 | flip_seq_diff | 299 | 300 | 9 | 11 | 11 |
| a55-run1 | blend_us | 300 | 300 | 112476.5 | 112755 | 112859 |
| a55-run1 | commit_minus_blend_us | 300 | 300 | 156 | 203 | 10878 |
| a55-run1 | commit_to_flip_us | 300 | 300 | 126961.5 | 127068 | 127117 |
| a55-run1 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| a55-run2 | blend_us | 300 | 300 | 112778.5 | 113061 | 113155 |
| a55-run2 | commit_minus_blend_us | 300 | 300 | 156 | 204 | 11053 |
| a55-run2 | commit_to_flip_us | 300 | 300 | 126816 | 127013 | 127073 |
| a55-run2 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| a55-run3 | blend_us | 300 | 300 | 112523.5 | 112761 | 122051 |
| a55-run3 | commit_minus_blend_us | 300 | 300 | 157 | 209 | 12177 |
| a55-run3 | commit_to_flip_us | 300 | 300 | 126789.5 | 127014 | 127050 |
| a55-run3 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| a55-run4 | blend_us | 300 | 300 | 112640 | 112923 | 113159 |
| a55-run4 | commit_minus_blend_us | 300 | 300 | 155 | 206 | 11732 |
| a55-run4 | commit_to_flip_us | 300 | 300 | 126749 | 126955 | 127016 |
| a55-run4 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| a55-run5 | blend_us | 300 | 300 | 112591 | 112833 | 122094 |
| a55-run5 | commit_minus_blend_us | 300 | 300 | 155 | 208 | 11725 |
| a55-run5 | commit_to_flip_us | 300 | 300 | 126792.5 | 126943 | 127020 |
| a55-run5 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |

The control has no composed frame, so the script has no figures for it. Its figures below come from its `frame_times` records.

## Steady state, without submission 1

Medians per run, in us (inferred from the observed records):

| run | frames | blend_us | commit_minus_blend_us | commit_us | commit_to_flip_us | flip_seq_diff |
| --- | --- | --- | --- | --- | --- | --- |
| a76-run1 | 299 | 138449 | 92 | 138525 | 147399 | 9 |
| a76-run2 | 299 | 138408 | 95 | 138522 | 147366 | 9 |
| a76-run3 | 299 | 137287 | 94 | 137375 | 147366 | 9 |
| a76-run4 | 299 | 137610 | 93 | 137678 | 147376 | 9 |
| a76-run5 | 299 | 141211 | 94 | 141318 | 147383 | 9 |
| a55-run1 | 299 | 112476 | 156 | 112631 | 126962 | 8 |
| a55-run2 | 299 | 112778 | 156 | 112939 | 126817 | 8 |
| a55-run3 | 299 | 112523 | 157 | 112676 | 126790 | 8 |
| a55-run4 | 299 | 112641 | 155 | 112791 | 126749 | 8 |
| a55-run5 | 299 | 112591 | 155 | 112753 | 126793 | 8 |
| control-run1 | 299 | n/a | n/a | 32 | 15692 | 1 |
| control-run2 | 299 | n/a | n/a | 30 | 15703 | 1 |

Over the runs, in us (inferred):

| set | metric | runs | median of run medians | min | max |
| --- | --- | --- | --- | --- | --- |
| a76 | blend_us | 5 | 138408 | 137287 | 141211 |
| a76 | commit_minus_blend_us | 5 | 94 | 92 | 95 |
| a76 | commit_us | 5 | 138522 | 137375 | 141318 |
| a76 | commit_to_flip_us | 5 | 147376 | 147366 | 147399 |
| a76 | flip_seq_diff | 5 | 9 | 9 | 9 |
| a55 | blend_us | 5 | 112591 | 112476 | 112778 |
| a55 | commit_minus_blend_us | 5 | 156 | 155 | 157 |
| a55 | commit_us | 5 | 112753 | 112631 | 112939 |
| a55 | commit_to_flip_us | 5 | 126793 | 126749 | 126962 |
| a55 | flip_seq_diff | 5 | 8 | 8 | 8 |
| control | blend_us | 0 | n/a | n/a | n/a |
| control | commit_minus_blend_us | 0 | n/a | n/a | n/a |
| control | commit_us | 2 | 31 | 30 | 32 |
| control | commit_to_flip_us | 2 | 15697.5 | 15692 | 15703 |
| control | flip_seq_diff | 2 | 1 | 1 | 1 |

Distribution of `blend_us` over the 1495 steady frames of each set (inferred):

| set | min | first quartile | median | third quartile | max |
| --- | --- | --- | --- | --- | --- |
| a76 | 81921 | 130508 | 138335 | 158981 | 170197 |
| a55 | 112098 | 112464 | 112601 | 112736 | 122094 |

After a flip, `rotate` draws the next frame before it commits. The commit starts a median 2.7 ms (A76), 6.5 ms (A55)
or 1.0 ms (control) after the previous flip, so its place in the refresh period follows from the drawing time (inferred).

## First frame (modeset)

Submission 1, one value per run, in us (observed 2026-12-31, subtractions inferred). It has no `flip_seq_diff`.

| run | blend_us | commit_minus_blend_us | commit_us | commit_to_flip_us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| a76-run1 | 82892 | 11710 | 94602 | 94549 | 6 |
| a76-run2 | 130369 | 11436 | 141805 | 141682 | 9 |
| a76-run3 | 153468 | 5046 | 158514 | 158380 | 10 |
| a76-run4 | 130697 | 8427 | 139124 | 138990 | 9 |
| a76-run5 | 130605 | 9323 | 139928 | 139792 | 9 |
| a55-run1 | 112626 | 10878 | 123504 | 123407 | 8 |
| a55-run2 | 112937 | 11053 | 123990 | 123898 | 8 |
| a55-run3 | 112669 | 12177 | 124846 | 124761 | 8 |
| a55-run4 | 112604 | 11732 | 124336 | 124234 | 8 |
| a55-run5 | 112842 | 11725 | 124567 | 124483 | 8 |
| control-run1 | n/a | n/a | 10885 | 10778 | 1 |
| control-run2 | n/a | n/a | 807 | 679 | 1 |

Without the blend, the first commit call of a composed run takes 5.0 to 12.2 ms, against 0.09 to 0.16 ms in steady state
(inferred).

## Refresh periods, dropped and late frames

Number of steady frames with each `flip_seq_diff` value (299 per run), and two fields of `rotate_result`
(counts inferred, `dropped` and `missed_vblanks` observed 2026-12-31):

| run | 1 | 6 | 7 | 8 | 9 | 10 | 11 | dropped | missed_vblanks |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a76-run1 | 0 | 24 | 2 | 20 | 129 | 65 | 59 | 0 | 2474 |
| a76-run2 | 0 | 20 | 0 | 36 | 107 | 78 | 58 | 0 | 2482 |
| a76-run3 | 0 | 0 | 0 | 36 | 142 | 60 | 61 | 0 | 2530 |
| a76-run4 | 0 | 0 | 0 | 27 | 152 | 53 | 67 | 0 | 2544 |
| a76-run5 | 0 | 0 | 0 | 32 | 135 | 67 | 65 | 0 | 2549 |
| a55-run1 | 0 | 0 | 0 | 299 | 0 | 0 | 0 | 0 | 2086 |
| a55-run2 | 0 | 0 | 0 | 299 | 0 | 0 | 0 | 0 | 2086 |
| a55-run3 | 0 | 0 | 0 | 299 | 0 | 0 | 0 | 0 | 2086 |
| a55-run4 | 0 | 0 | 0 | 299 | 0 | 0 | 0 | 0 | 2086 |
| a55-run5 | 0 | 0 | 0 | 299 | 0 | 0 | 0 | 0 | 2086 |
| control-run1 | 299 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| control-run2 | 299 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

- `ceil(commit_to_flip_us / R)` equals `flip_seq_diff` for every one of these frames, so the table holds for both (inferred).
- No frame was dropped and none timed out. Every composed frame is late against a 60 Hz schedule: the shortest took 6
  periods.
- `missed_vblanks` equals the sum of `flip_seq_diff - 1` over the frames from submission 3 on, in every run (inferred).

## Presented blend against the bench

Bench: 960x540 opaque, 518400 covered pixels, 100 iterations per run, same session and core, `performance` governor in both.
The bench's per-run medians are observed 2026-12-31; the medians over its runs and the ratios are inferred. The presented
value is the steady-state median above.

| core | bench path | run medians ms | median ms | presented blend ms | presented / bench |
| --- | --- | --- | --- | --- | --- |
| a76 | blend | 129.797, 133.393, 129.880 | 129.880 | 138.408 | 1.066 |
| a76 | blend+sync | 134.054, 135.257, 132.503 | 134.054 | 138.408 | 1.032 |
| a76 | shadow-frame-blend | 39.796, 39.739, 39.689 | 39.739 | 138.408 | other method |
| a76 | shadow-frame | 42.661, 42.582, 42.513 | 42.582 | 138.408 | other method |
| a55 | blend | 108.885, 109.254, 108.942 | 108.942 | 112.591 | 1.033 |
| a55 | blend+sync | 108.873, 109.263, 108.970 | 108.970 | 112.591 | 1.033 |
| a55 | shadow-frame-blend | 58.195, 58.205, 58.178 | 58.195 | 112.591 | other method |
| a55 | shadow-frame | 70.438, 70.353, 70.403 | 70.403 | 112.591 | other method |

- The rows are close but not the same work. `DrmBlender` maps and unmaps the dumb buffers in every presented frame; the
  bench maps them once (read from source: `crates/composition-drm/src/blend.rs`, `tools/drm-harness/src/precompose.rs`).
- The A76 bench has the same wide spread as the presented runs: its `blend` iterations go from 81.7 to 168.0 ms
  (observed 2026-12-31), so the spread does not come from presenting (inferred).
- `shadow-frame` (refresh, blend in a heap shadow, copy) is a different method and is a bench figure only. A presented
  frame through a shadow is not measured: `DrmBlender` has none.

## VERDICT lines

Observed 2026-12-31:

```
a76-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2474 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a76-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2482 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a76-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2530 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a76-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2544 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a76-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2549 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a55-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a55-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a55-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a55-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a55-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
lease-primary-only: VERDICT rotate FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); 0 of 300 frames presented; precompose: no composition, the frames fit the planes
```

## End state

Read back after the scratch directory was removed (observed 2026-12-31, last block of `conditions.txt`):

- Display clients as before: none. Planes 33 and 75 are active on the CRTC, as before; `HDMI-A-1` connected and enabled.
- Governor `ondemand` on all three policies.
- Temporary directory removed; no harness process left.
- Nothing installed, no module loaded (same module list before and after), no reboot, and no boot, udev or seat setting
  changed. The kernel log had 887 lines before and after the runs.

## Not measured

- The picture: no KVM was leased. The records show flips, not what the screen showed.
- The control on the A55 core, and any run with the governor left at `ondemand`.
- The memory clock, and the cause of the A76 spread.
- The split of `blend_us` into mapping and blending.
