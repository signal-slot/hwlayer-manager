# Luna SL1680: presented composed frames, observed 2026-12-31

What a frame costs on the Toradex Luna SL1680 (Synaptics SL1680, 4x Cortex-A73) when the engine's CPU blend is really
presented: `drm-harness --precompose --frame-records --frames 300 rotate`, 5 runs over DRM master and 5 over a one-plane
kernel lease, all on cpu3. Plan #505, item `present-sl1680`.

**A CPU blend is not hardware composition.** This is non-milestone portability and timing evidence and never counts
toward M1, M2 or M3.

Tags: **observed 2026-12-31** (seen in this session; times are the board's UTC), **inferred** (computed from tagged
values), **read from source**, **not measured**. Board identifiers are not written here.

## Result in short

- All 10 runs composed and presented 300 of 300 frames: 518400 pixels blended per frame, 0 dropped, every flip with a
  kernel timestamp and sequence number (observed 2026-12-31).
- Without the first frame, the blend takes 117.28 ms, the rest of the commit call 0.18 ms, and commit start to flip
  128.82 ms (medians over the 10 per-run medians; blend observed 2026-12-31, the two differences inferred).
- Every frame after the first flipped exactly 8 refresh periods after the one before it, in all 2990 frames
  (`flip_seq_diff`, inferred from observed sequence numbers): 7.5 new frames per second on a 60 Hz output (inferred).
- The presented blend is 1.011 times the bench's `blend` of the same 960x540 opaque overlay (inferred).
- The lease set and the master set agree within 0.02 % on blend time and commit-to-flip time (inferred).
- An uncomposed control of this scene is not possible on this output: the engine refuses it with `NoPlane`
  (observed 2026-12-31).

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | `2a5b5238`, no change to harness or scripts | observed 2026-12-31 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static aarch64 musl, 2615088 bytes, sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1`, equal on host and board. The sha256 of the three copied scripts was also equal | observed 2026-12-31 |
| Board | Toradex Luna SL1680, Common Torizon OS, kernel `6.12.11`, up since 2026-12-25 04:18:41 UTC before and after | observed 2026-12-31 |
| Device, output | `/dev/dri/card0` (`synaptics`), HDMI-A-1, CRTC 45, 1920x1080, `refresh_mhz=60000`, so R = 16666 us. No sudo or container needed | observed 2026-12-31 |
| Planes on the output | 40 primary (XR24, AR24, XB24, AB24); 32 overlay (YUV formats only) | observed 2026-12-31 |
| Scene | `rotate`: opaque 960x540 overlay blended into a 1920x1080 base, 3 buffers per layer, shown on plane 40 alone (`plan ... assigned=1 planes=40`) | observed 2026-12-31 |
| Core | `taskset -c 3` for every presented, control and bench run | observed 2026-12-31 |
| Display clients | `display-guard.sh detect` listed no active unit before or after, so nothing was stopped or restored. The guard knows a fixed list of units, so this is not exhaustive | observed 2026-12-31 |

Commands, on the board, with `H` = `taskset -c 3 ./drm-harness --device /dev/dri/card0`:

| Logs | Command | Exit |
| --- | --- | --- |
| `master-run1` to `master-run5` | `$H --source master --precompose --frame-records --frames 300 rotate` | 0 each |
| `lease-run1` to `lease-run5` | `$H --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate` | 0 each |
| `control-run1` | `$H --source master --frame-records --frames 300 rotate` | 1 |
| `bench-ref-run1` to `bench-ref-run3` | `sh precompose-bench-board-run.sh --runs 3 --cpu 3 ... -- --device /dev/dri/card0 --sizes 960x540 --paths blend,blend+sync,shadow-frame` | 0 each |

They ran one after the other, 02:44:28 to 02:55:34 UTC; no bench ran during a presented run. Before them, one 10-frame
probe of each of the three presented commands was run to check the arguments; its output is not kept and no figure here
uses it. stderr was empty for every kept run (observed 2026-12-31).

## Conditions

| Item | Before | After the presented runs | After the bench | Tag |
| --- | --- | --- | --- | --- |
| Governor (policy0, cpu0-3) | `schedutil` | `schedutil` | `schedutil` | observed 2026-12-31 |
| Clock | 2100000 kHz | 2100000 kHz | 2100000 kHz | observed 2026-12-31 |
| Temperature (`bsm_thermal`) | 36.0 °C | 38.0 °C | 38.0 °C | observed 2026-12-31 |

- `scaling_governor` is writable by root only. It was left as found and no pin was tried; `performance` is not measured.
- Sampled every second: 398 of 398 samples during the presented runs and 263 of 263 during the bench at 2100000 kHz;
  36.0 to 38.0 °C and 38.0 °C (observed 2026-12-31). The one other reading is 1400000 kHz, taken just after
  `master-run3` had ended (`conditions.txt`).

## Metrics of every run

The `STAT` lines of `python3 -I scripts/compose-latch-metrics.py --refresh-us 16666 <log>`, unchanged, first frame
included. `blend_us` is observed 2026-12-31; the other three are subtractions of observed values (inferred).

| log | metric | n | of | median | p95 | max |
| --- | --- | --- | --- | --- | --- | --- |
| master-run1 | blend_us | 300 | 300 | 117277 | 117765 | 118328 |
| master-run1 | commit_minus_blend_us | 300 | 300 | 177 | 240 | 7124 |
| master-run1 | commit_to_flip_us | 300 | 300 | 128813 | 128900 | 128973 |
| master-run1 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| master-run2 | blend_us | 300 | 300 | 117281.5 | 117803 | 118244 |
| master-run2 | commit_minus_blend_us | 300 | 300 | 178 | 239 | 4144 |
| master-run2 | commit_to_flip_us | 300 | 300 | 128818.5 | 128903 | 129226 |
| master-run2 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| master-run3 | blend_us | 300 | 300 | 117276.5 | 117776 | 118866 |
| master-run3 | commit_minus_blend_us | 300 | 300 | 181 | 238 | 3723 |
| master-run3 | commit_to_flip_us | 300 | 300 | 128828 | 128899 | 128950 |
| master-run3 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| master-run4 | blend_us | 300 | 300 | 117285.5 | 117782 | 118563 |
| master-run4 | commit_minus_blend_us | 300 | 300 | 187.5 | 245 | 407 |
| master-run4 | commit_to_flip_us | 300 | 300 | 128821 | 128891 | 128995 |
| master-run4 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| master-run5 | blend_us | 300 | 300 | 117277.5 | 117765 | 118475 |
| master-run5 | commit_minus_blend_us | 300 | 300 | 180.5 | 239 | 1216 |
| master-run5 | commit_to_flip_us | 300 | 300 | 128812.5 | 128899 | 129014 |
| master-run5 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run1 | blend_us | 300 | 300 | 117282 | 117781 | 118267 |
| lease-run1 | commit_minus_blend_us | 300 | 300 | 183 | 238 | 2967 |
| lease-run1 | commit_to_flip_us | 300 | 300 | 128823 | 128903 | 129522 |
| lease-run1 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run2 | blend_us | 300 | 300 | 117276.5 | 117778 | 118170 |
| lease-run2 | commit_minus_blend_us | 300 | 300 | 181 | 240 | 5770 |
| lease-run2 | commit_to_flip_us | 300 | 300 | 128835 | 128908 | 128979 |
| lease-run2 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run3 | blend_us | 300 | 300 | 117270 | 117763 | 117926 |
| lease-run3 | commit_minus_blend_us | 300 | 300 | 180 | 238 | 5550 |
| lease-run3 | commit_to_flip_us | 300 | 300 | 128841 | 128907 | 128936 |
| lease-run3 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run4 | blend_us | 300 | 300 | 117265.5 | 117771 | 117956 |
| lease-run4 | commit_minus_blend_us | 300 | 300 | 184 | 246 | 5072 |
| lease-run4 | commit_to_flip_us | 300 | 300 | 128833 | 128905 | 129378 |
| lease-run4 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| lease-run5 | blend_us | 300 | 300 | 117275 | 117759 | 118114 |
| lease-run5 | commit_minus_blend_us | 300 | 300 | 183.5 | 240 | 5355 |
| lease-run5 | commit_to_flip_us | 300 | 300 | 128825 | 128890 | 128976 |
| lease-run5 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |

`commit_minus_blend_us` includes printing the `compose` record (read from source), so it is an upper bound of the
commit without the blend. `flip_seq_diff` has no value for a run's first submission.

## Steady state, without submission 1

Per-run medians over submissions 2 to 300 (299 frames each; inferred from the `FRAME` lines), in us and periods, as in
[`summary-master.md`](presented-compose-sl1680-2026-12-31/summary-master.md) and
[`summary-lease.md`](presented-compose-sl1680-2026-12-31/summary-lease.md):

| log | blend_us | commit_minus_blend_us | commit_to_flip_us | flip_seq_diff |
| --- | --- | --- | --- | --- |
| master-run1 | 117277 | 177 | 128813 | 8 |
| master-run2 | 117281 | 178 | 128819 | 8 |
| master-run3 | 117276 | 181 | 128828 | 8 |
| master-run4 | 117285 | 187 | 128821 | 8 |
| master-run5 | 117277 | 180 | 128813 | 8 |
| lease-run1 | 117282 | 183 | 128823 | 8 |
| lease-run2 | 117276 | 181 | 128835 | 8 |
| lease-run3 | 117270 | 180 | 128841 | 8 |
| lease-run4 | 117265 | 184 | 128833 | 8 |
| lease-run5 | 117275 | 183 | 128825 | 8 |

Median, smallest and largest of those per-run medians (inferred):

| set | runs | metric | median of medians | min | max |
| --- | --- | --- | --- | --- | --- |
| master | 5 | blend_us | 117277 | 117276 | 117285 |
| master | 5 | commit_minus_blend_us | 180 | 177 | 187 |
| master | 5 | commit_to_flip_us | 128819 | 128813 | 128828 |
| master | 5 | flip_seq_diff | 8 | 8 | 8 |
| lease | 5 | blend_us | 117275 | 117265 | 117282 |
| lease | 5 | commit_minus_blend_us | 183 | 180 | 184 |
| lease | 5 | commit_to_flip_us | 128833 | 128823 | 128841 |
| lease | 5 | flip_seq_diff | 8 | 8 | 8 |
| both | 10 | blend_us | 117276.5 | 117265 | 117285 |
| both | 10 | commit_minus_blend_us | 181 | 177 | 187 |
| both | 10 | commit_to_flip_us | 128824 | 128813 | 128841 |
| both | 10 | flip_seq_diff | 8 | 8 | 8 |

## First frame

Submission 1 sets the mode. It is in the `STAT` table above and in none of the steady-state figures (`blend_us` and
`commit_us` observed 2026-12-31, the rest inferred):

| log | blend_us | commit_minus_blend_us | commit_us | commit_to_flip_us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| master-run1 | 117613 | 7124 | 124737 | 124594 | 8 |
| master-run2 | 117518 | 4144 | 121662 | 121520 | 8 |
| master-run3 | 117681 | 3723 | 121404 | 121259 | 8 |
| master-run4 | 117740 | 407 | 118147 | 117997 | 8 |
| master-run5 | 117524 | 1216 | 118740 | 118603 | 8 |
| lease-run1 | 118267 | 2967 | 121234 | 121135 | 8 |
| lease-run2 | 117662 | 5770 | 123432 | 123332 | 8 |
| lease-run3 | 117418 | 5550 | 122968 | 122873 | 8 |
| lease-run4 | 117561 | 5072 | 122633 | 122535 | 8 |
| lease-run5 | 117496 | 5355 | 122851 | 122763 | 8 |

First frame (modeset): the commit call without the blend takes 0.41 to 7.12 ms, against 0.18 ms later (inferred). It
holds the `max` of `commit_minus_blend_us` in every run. Its flip timestamp lies before the return of the commit call,
so `commit_to_flip_us` is smaller than `commit_us`.

## Periods, dropped and late frames

| Item | Value | Tag |
| --- | --- | --- |
| `flip_seq_diff` = 8 | 299 of 299 frames in each of the 10 runs (2990 of 2990); no other value | inferred |
| `ceil(commit_to_flip_us / R)` = 8 | 300 of 300 frames in each of the 10 runs, the first frame included | inferred |
| Dropped frames, latch timeouts (`rotate_result`) | 0 and 0 in every run | observed 2026-12-31 |
| `missed_vblanks` (`rotate_result`) | 2086 in every run, which is 298 x 7: seven periods without a new frame in each of the 298 intervals after the warm-up frame | observed 2026-12-31; the product inferred |
| Late frames | against 60 Hz, every frame is late by 7 periods; against the run's own 8-period rhythm, none | inferred |

Where the 8 periods (133.33 ms) go, as medians (inferred): about 4.5 ms from one flip to the start of the next commit
(the harness's own loop, which draws the next frame), 117.3 ms blend, 0.2 ms rest of the commit call, and about 11.3 ms
from the return of the commit call to the flip. The blend alone is 7.04 periods, so with this in-place blend no frame
of this scene can take fewer than 8 periods from commit start to flip.

## Presented blend against the bench

Bench reference of the same session, 3 runs of 100 iterations on cpu3, 960x540 opaque, 518400 covered pixels. Per-run
medians observed 2026-12-31; the median over the runs and the ratios are inferred:

| bench path | run 1 ms | run 2 ms | run 3 ms | median ms | presented blend 117.277 ms : bench |
| --- | --- | --- | --- | --- | --- |
| `blend` | 116.008 | 115.992 | 116.003 | 116.003 | 1.011 |
| `blend+sync` | 116.008 | 116.005 | 115.998 | 116.005 | 1.011 |
| `shadow-frame` (refresh, blend, copy) | 75.577 | 75.521 | 75.449 | 75.521 | 1.553 |

- The presented blend is 1.27 ms (1.1 %) longer than the bench's (inferred). `blend_us` includes mapping and unmapping
  the dumb buffers in every frame, while the bench maps once outside the timing (both read from source). That this
  explains the difference is not measured.
- `shadow-frame` is a bench figure only. `DrmBlender` has no shadow buffer, so a presented frame through a shadow is
  **not measured**. The logs also hold the premul100 and premul25 cases, which this scene does not use.

## Control without `--precompose`

An uncomposed control of this scene is not possible on this output. `control-run1.log`, observed 2026-12-31:

```
VERDICT rotate FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: OUTPUT | FORMAT | IN_USE }); 0 of 300 frames presented
```

The only overlay plane of the output takes YUV formats, and the top layer is RGB (inferred from the `plane` records).
So the commit-to-flip time of an uncomposed frame of this scene is not measured.

## VERDICT lines

observed 2026-12-31:

```
master-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
master-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
master-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
master-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
master-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
lease-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-run1: VERDICT rotate FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: OUTPUT | FORMAT | IN_USE }); 0 of 300 frames presented
```

## Not measured

- The picture: no KVM was leased, so no still shows the composed frame.
- A governor other than `schedutil`, other cores, other sizes, a presented blend with alpha, and a presented frame
  through a shadow buffer.
- The split of `blend_us` into mapping and blending, and the commit time without the `compose` record.

## End state

All observed 2026-12-31, after the runs:

- Display clients: none found before, none after; nothing stopped. The containers were as before: two running, four
  exited. The fan control script was not touched.
- Governor read back as `schedutil`; its file permissions were not changed.
- The temporary directory was removed and no `drm-harness` process was left.
- Nothing installed, no module loaded (47 lines of `lsmod` before and after), no reboot, no boot, udev or seat setting
  changed. HDMI-A-1 connected and enabled as before.

Raw files: [`presented-compose-sl1680-2026-12-31/`](presented-compose-sl1680-2026-12-31/), with the composed logs and
their `-metrics.txt`, `control-run1.log`, `bench-ref-run1.log` to `bench-ref-run3.log` (named `bench-run1` to `bench-run3` in
`conditions.txt`), `summary-master.md`, `summary-lease.md` and `conditions.txt`.
