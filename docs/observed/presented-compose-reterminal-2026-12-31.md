# reTerminal CM4 (vc4): presented composed frames, `rotate --precompose --frame-records`, 2026-12-31

What a frame costs on the Seeed reTerminal (Raspberry Pi CM4, BCM2711, Cortex-A72, vc4) when the engine's CPU blend is
really presented: 5 runs of 300 composed frames through a one-plane kernel lease, 2 uncomposed control runs, and 3
runs of the blend bench for the same pixels in the same session. Plan #505, item `present-reterminal`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2026-12-31** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction between records, a ratio or a conclusion), **read from source**, **not measured**. Host names, addresses,
serial numbers, UART paths and credentials are left out.

## Result in short

- The board composes: 300 of 300 frames in each of the 5 runs, 518400 pixels per frame, 0 dropped (observed 2026-12-31).
- Without the first frame, the blend takes 115.8 ms (median of the five run medians; run medians 114.2 to 115.8 ms).
  The rest of the commit call takes 0.2 ms, which includes printing the `compose` record (observed 2026-12-31; the rest is inferred).
- From commit start to flip: 127.8 ms, within 8 refresh periods (inferred). Two flips are 8 periods apart in 1494 of
  1495 frames and 9 in one (inferred from observed sequence numbers): 133.3 ms per frame, 7.5 frames per second (inferred).
- Uncomposed on two planes, the same scene flips every period (inferred), with a 0.11 ms commit (observed 2026-12-31).
- The presented blend is 1.042 times the bench's 960x540 opaque blend, 111.2 ms (inferred).

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `main` at `2a5b5238`, unchanged. A fetch from the remote failed, so a newer tip is not ruled out | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl. The sha256 values of the binary and the copied scripts were equal on host and board, see [`conditions.txt`](presented-compose-reterminal-2026-12-31/conditions.txt) | observed 2026-12-31 |
| Board | Raspberry Pi OS arm64, kernel `6.12.47+rpt-rpi-v8`, not rebooted | observed 2026-12-31 |
| Output | harness output 0: `HDMI-A-1` (connector 33, CRTC 102), 1920x1080, `refresh_mhz=60000`. The built-in panel `DSI-1` is output 1 and was not used | observed 2026-12-31 |
| Refresh period R | floor(1000000000 / 60000) = 16666 us | inferred |
| Lease | `lease_check leased_planes=91 engine_planes=91`: the primary plane only | observed 2026-12-31 |
| Control planes | `planes=91,127` over `--source master` | observed 2026-12-31 |
| Scene | `rotate`: a 960x540 opaque overlay in a 1920x1080 base | read from source |
| Core | `taskset -c 2` for every harness and bench run; the driver script and the 1 s sampler on cpu0 | observed 2026-12-31 |
| Display clients | none before or after any run, `display-guard.sh detect` empty; nothing was stopped, so nothing had to be restored | observed 2026-12-31 |

Commands, one after another (control 1, composed 1 to 5, control 2, bench 1 to 3), 02:34 to 02:42 UTC:

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card0 --sizes 960x540 --paths blend,blend+sync,shadow-frame
```

All 10 exited 0 with an empty stderr (observed 2026-12-31).

## Governor, clock, temperature, throttling

The set is named `asfound`: the governor was `ondemand`, was not changed, and read `ondemand` before and after every run.

| Item | Value | Tag |
| --- | --- | --- |
| Clock, composed runs | 1500000 kHz (the maximum) in all 200 samples | observed 2026-12-31 |
| Clock, control runs | 1500000 kHz in 11 samples, 800000 kHz in 1 | observed 2026-12-31 |
| Clock, bench runs | 1500000 kHz in all 228 samples | observed 2026-12-31 |
| Temperature (`cpu-thermal`) | 41.4 °C before the first run; 41.4 to 45.8 °C in the samples during the runs; 45.3 °C after the last run | observed 2026-12-31 |
| Throttling flags | `throttled=0x0` before and after every run | observed 2026-12-31 |

A sample every 1 s can miss short clock changes. The `performance` governor: not measured.

## Composed runs: `STAT` lines, first frame included

Copied from the `-metrics.txt` files (`compose-latch-metrics.py --refresh-us 16666`). `blend_us` is observed
2026-12-31; `commit_minus_blend_us`, `commit_to_flip_us` and `flip_seq_diff` are subtractions, inferred. `commit_minus_blend_us` includes printing the `compose` record.

| log | metric | n | of | median | p95 | max |
|---|---|---|---|---|---|---|
| asfound-run1 | blend_us | 300 | 300 | 114157 | 116145 | 124668 |
| asfound-run1 | commit_minus_blend_us | 300 | 300 | 203.5 | 315 | 2739 |
| asfound-run1 | commit_to_flip_us | 300 | 300 | 127822 | 127918 | 127970 |
| asfound-run1 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| asfound-run2 | blend_us | 300 | 300 | 115824.5 | 116600 | 133701 |
| asfound-run2 | commit_minus_blend_us | 300 | 300 | 199.5 | 327 | 13475 |
| asfound-run2 | commit_to_flip_us | 300 | 300 | 127830 | 127916 | 142772 |
| asfound-run2 | flip_seq_diff | 299 | 300 | 8 | 8 | 9 |
| asfound-run3 | blend_us | 300 | 300 | 115811 | 116542 | 119207 |
| asfound-run3 | commit_minus_blend_us | 300 | 300 | 195 | 311 | 11946 |
| asfound-run3 | commit_to_flip_us | 300 | 300 | 127813.5 | 127906 | 127967 |
| asfound-run3 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| asfound-run4 | blend_us | 300 | 300 | 115816.5 | 116490 | 118025 |
| asfound-run4 | commit_minus_blend_us | 300 | 300 | 196 | 327 | 10039 |
| asfound-run4 | commit_to_flip_us | 300 | 300 | 127834.5 | 127909 | 127945 |
| asfound-run4 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |
| asfound-run5 | blend_us | 300 | 300 | 115838 | 116593 | 120575 |
| asfound-run5 | commit_minus_blend_us | 300 | 300 | 208.5 | 329 | 10021 |
| asfound-run5 | commit_to_flip_us | 300 | 300 | 127818.5 | 127910 | 127937 |
| asfound-run5 | flip_seq_diff | 299 | 300 | 8 | 8 | 8 |

## Steady state, without submission 1

Medians over submissions 2 to 300 of each run, then the median, lowest and highest of the run medians. `blend_us` and
`commit_us` are observed 2026-12-31; the other rows are inferred (subtractions, a rounding up). The figures of
`blend_us`, `commit_us`, `commit_minus_blend_us`, `commit_to_flip_us` and `flip_seq_diff` are those of
[`summary-asfound.md`](presented-compose-reterminal-2026-12-31/summary-asfound.md) and
[`summary-control.md`](presented-compose-reterminal-2026-12-31/summary-control.md).

| set | metric | per-run medians, run 1 first | median | min | max |
| --- | --- | --- | --- | --- | --- |
| asfound | blend_us | 114158 / 115826 / 115812 / 115817 / 115839 | 115817 | 114158 | 115839 |
| asfound | commit_us | 114396 / 116021 / 116016 / 116018 / 116048 | 116018 | 114396 | 116048 |
| asfound | commit_minus_blend_us | 203 / 199 / 195 / 196 / 208 | 199 | 195 | 208 |
| asfound | commit_to_flip_us | 127822 / 127830 / 127814 / 127835 / 127819 | 127822 | 127814 | 127835 |
| asfound | commit return to flip, us | 13410 / 11799 / 11778 / 11798 / 11770 | 11798 | 11770 | 13410 |
| asfound | previous flip to commit start, us | 5508 / 5501 / 5517 / 5495 / 5513 | 5508 | 5495 | 5517 |
| asfound | flip to flip, us | 133332 / 133332 / 133332 / 133332 / 133332 | 133332 | 133332 | 133332 |
| asfound | flip_seq_diff | 8 / 8 / 8 / 8 / 8 | 8 | 8 | 8 |
| asfound | ceil(commit_to_flip_us / R) | 8 / 8 / 8 / 8 / 8 | 8 | 8 | 8 |
| control | commit_us | 111 / 108 | 109.5 | 108 | 111 |
| control | commit_to_flip_us | 15135 / 15135 | 15135 | 15135 | 15135 |
| control | commit return to flip, us | 15034 / 15031 | 15032.5 | 15031 | 15034 |
| control | previous flip to commit start, us | 1531 / 1531 | 1531 | 1531 | 1531 |
| control | flip to flip, us | 16666 / 16666 | 16666 | 16666 | 16666 |
| control | flip_seq_diff | 1 / 1 | 1 | 1 | 1 |
| control | ceil(commit_to_flip_us / R) | 1 / 1 | 1 | 1 | 1 |

The control has no blend, so it has no `blend_us` or `commit_minus_blend_us`.

Where the 8 periods come from (inferred): a frame starts its commit 5.5 ms after the previous flip, because the harness
first redraws the buffers. 5.5 ms plus the 116.0 ms commit call is 121.5 ms, past the 7th vertical blank (116.7 ms), so the
frame waits for the 8th. The commit has returned about 11.8 ms before the flip.

## First frame (modeset), submission 1

| log | blend_us | commit_us | commit_to_flip_us | commit return to flip, us | ceil(commit_to_flip_us / R) |
| --- | --- | --- | --- | --- | --- |
| asfound-run1 | 111613 | 114352 | 112915 | -1437 | 7 |
| asfound-run2 | 113324 | 126799 | 125335 | -1464 | 8 |
| asfound-run3 | 113425 | 125371 | 123910 | -1461 | 8 |
| asfound-run4 | 113264 | 123303 | 121847 | -1456 | 8 |
| asfound-run5 | 113460 | 123481 | 122010 | -1471 | 8 |
| control-run1 | - | 3388 | 1966 | -1422 | 1 |
| control-run2 | - | 16046 | 14629 | -1417 | 1 |

`blend_us` and `commit_us` are observed 2026-12-31, the rest inferred. On this frame the flip timestamp is about 1.4 ms
before the commit call returned. The first frame has no `flip_seq_diff`.

## Periods, dropped and late frames

| log | frames with flip_seq_diff 8 | 9 | 1 | frames with ceil(commit_to_flip_us / R) 8 | 9 | 1 | dropped | missed_vblanks | latch_timeouts |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| asfound-run1 | 299 | 0 | 0 | 299 | 0 | 0 | 0 | 2086 | 0 |
| asfound-run2 | 298 | 1 | 0 | 298 | 1 | 0 | 0 | 2087 | 0 |
| asfound-run3 | 299 | 0 | 0 | 299 | 0 | 0 | 0 | 2086 | 0 |
| asfound-run4 | 299 | 0 | 0 | 299 | 0 | 0 | 0 | 2086 | 0 |
| asfound-run5 | 299 | 0 | 0 | 299 | 0 | 0 | 0 | 2086 | 0 |
| control-run1 | 0 | 0 | 299 | 0 | 0 | 299 | 0 | 0 | 0 |
| control-run2 | 0 | 0 | 299 | 0 | 0 | 299 | 0 | 0 | 0 |

The last three columns (from `rotate_result`) are observed 2026-12-31; the `flip_seq_diff` and ceil columns are inferred.
Submission 1 is not in the frame counts. `missed_vblanks` leaves out the interval after the first frame: 298 x 7 = 2086 (inferred).

The one late frame is submission 143 of run 2: `blend_us` 133701, against a median of 115826, and `flip_seq_diff` 9
(observed 2026-12-31). Its cause: not measured.

## Against the bench, same pixels, same core

`960x540`, `opaque`, `covered=518400`, 100 iterations per run, observed 2026-12-31. The bench commits nothing.

| bench path | ns_median, runs 1 / 2 / 3, in ms | median ms | smallest ns_min ms | largest ns_max ms |
| --- | --- | --- | --- | --- |
| blend | 111.188 / 111.185 / 111.178 | 111.185 | 111.081 | 131.693 |
| blend+sync | 111.181 / 111.188 / 111.187 | 111.187 | 111.101 | 112.301 |
| shadow-frame (refresh, blend and copy) | 86.336 / 86.574 / 86.570 | 86.570 | 86.187 | 93.669 |

| Comparison | Value | Tag |
| --- | --- | --- |
| Presented blend / bench `blend` | 115.817 / 111.185 = 1.042 (run medians 1.027 to 1.042) | inferred |
| Presented blend minus bench `blend` | 4.6 ms | inferred |
| Bench `shadow-frame` / bench `blend` | 0.779 | inferred |

Why the presented blend is slower, and why run 1 is 1.7 ms faster than the others: not measured. A presented frame through a
shadow buffer: not measured, `DrmBlender` has none. The logs also hold the bench's two premultiplied kinds, not used here.

## Picture

[`asfound-run2-still.jpg`](presented-compose-reterminal-2026-12-31/asfound-run2-still.jpg), one KVM still saved at 02:35:30 UTC during composed run 2 (observed
2026-12-31): the red 960x540 rectangle centred on blue, a white bar in each, the background's bar hidden behind the rectangle.

- It shows the expected blend result. The bars stand at x = 1096 and x = 480 + 167, both of which belong to
  frame index 137 (submission 138) of `rotate`, so the still is one whole frame; that submission's flip in run 2 was
  about 0.13 s before the file was saved (inferred).
- It does not prove which run drew it by itself: the control draws the same picture, and KVM pictures can lag. Two
  stills taken earlier, during run 1, still showed the text console (observed 2026-12-31; not kept, they show identifiers).
- It says nothing about timing or about the other frames. Tearing and colour accuracy: not measured.

## Verdict lines, observed 2026-12-31

```text
asfound-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2087 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
asfound-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## End state, observed 2026-12-31

- Display clients as before (none). The text console is back on `HDMI-A-1` and `DSI-1`, both `connected` and `enabled`.
- Governor read back `ondemand`, `throttled=0x0`, system state `running`.
- Temporary directory removed; no harness, sampler or driver process left.
- Nothing installed, no module loaded, no reboot; no boot, udev or seat setting changed.
- Kernel log: 675 lines before the first run and after the last, identical. The `vc4_hvs` warning of the
  [2026-12-27 session](reterminal-cm4-precompose-fill-multi-2026-12-27.md) did not appear.

## Raw files

In [`presented-compose-reterminal-2026-12-31/`](presented-compose-reterminal-2026-12-31/): `asfound-run<1..5>.log` with `-metrics.txt`, `control-run<1..2>.log`, `bench-ref-run<1..3>.log`,
`summary-asfound.md`, `summary-control.md`, `conditions.txt` (snapshots around every run, samples, sha256, kernel log comparison) and the still.

## Not measured

The `performance` governor; other cores, sizes and formats; the panel `DSI-1`; a presented frame through a shadow
buffer; the split of `blend_us` into mapping and blending; the commit's own time without printing the record.
