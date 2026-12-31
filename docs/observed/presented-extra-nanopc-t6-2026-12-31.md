# NanoPC-T6: A55 control, composed runs under `ondemand`, and KVM stills, 2026-12-31

Three items that the [presented-compose page](presented-compose-nanopc-t6-2026-12-31.md) of this board lists as not
measured: an uncomposed control on a Cortex-A55 core, composed runs with the governor left at `ondemand`, and the
picture. The earlier page is called "the earlier page" below; it is not changed. Plan #505, item `extra-t6`.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2026-12-31** (printed or captured in this session, or computed by the named script from such a log),
**inferred** (a subtraction, ratio or statistic over observed values), **not measured**.
Host names, addresses and serial numbers are left out.

## Result

Steady state: submission 1 (the modeset) is left out, medians of the run medians. The `ondemand` and A55 control columns
are from this session. The other two columns are copied from the earlier page, where `performance` was set.

| | Composed A76, `ondemand` (3 runs) | Composed A76, `performance` (earlier, 5 runs) | Control A55, `performance` (2 runs) | Control A76, `performance` (earlier, 2 runs) | Tag |
| --- | --- | --- | --- | --- | --- |
| Blend | 140.7 ms | 138.4 ms | none | none | inferred from observed 2026-12-31 |
| Commit call without the blend | 0.093 ms | 0.094 ms | 0.053 ms (whole commit call) | 0.031 ms (whole commit call) | inferred |
| Commit start to flip | 147.4 ms | 147.4 ms | 12.1 ms | 15.7 ms | inferred |
| Refresh periods between flips | 9 (8 to 11) | 9 (6 to 11) | 1 (every frame) | 1 (every frame) | inferred |
| Dropped frames | 0 | 0 | 0 | 0 | observed 2026-12-31 |

- Under `ondemand` the medians are close to those under `performance`: blend 1.017 times, commit start to flip 1.000
  times (inferred). The run medians of the blend are 137.6 to 143.4 ms, those under `performance` 137.3 to 141.2 ms.
- The control on the A55 core shows the uncomposed scene at one refresh period per frame (inferred). Its commit starts a
  median 4.6 ms after the previous flip, against 1.0 ms on the A76 core, so its commit-to-flip time is shorter (inferred).
  That time says where the commit fell in the period, not that the A55 core is faster.
- The picture is not measured: the KVM capture did not show the scene (below).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Source | `253a3b308a20`, no code changed; `crates`, `tools/drm-harness` and `Cargo.lock` do not differ from the earlier page's `2a5b52387041` | observed 2026-12-31 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1` on host and board, the same binary as the earlier page | observed 2026-12-31 |
| Scripts on the board | `display-guard.sh`, `precompose-board-conditions.sh`; sha256 equal on host and board. They, the harness and a driver script were in one `mktemp -d` directory on the board's disk | observed 2026-12-31 |
| Board, kernel | the same NanoPC-T6, `6.18.55-current-rockchip64` | observed 2026-12-31 |
| Output | `HDMI-A-1`, connector 84, CRTC 81, 1920x1080, `refresh_mhz=60000`, so R = 1000000000 // 60000 = 16666 us | observed 2026-12-31 (R inferred) |
| Display clients | none: `display-guard.sh detect` printed nothing, `display-manager` inactive, no process held `card0`, `card1` or `renderD128`. Nothing was stopped. Plane 33 was the only plane in use (the earlier page also found plane 75; why it differs is not measured) | observed 2026-12-31 |
| Governor | found `ondemand` on all three policies. `performance` was set on the A55 policy for the control runs only, and restored. The composed runs ran with all policies at `ondemand` | observed 2026-12-31 |
| Clock | before: cpu0 1800000 kHz, cpu4 408000 kHz. Control runs, sampled about once a second from cpu6: cpu0 1800000 kHz in all 11 samples. Composed runs: cpu4 2400000 kHz in 138 of 139 samples, 408000 kHz in 1. After them cpu4 2400000 kHz; at the end state 600000 kHz | observed 2026-12-31 |
| Temperature (7 SoC zones) | before 49.0 to 49.9 °C; control runs 49.0 to 49.9 °C; composed runs 49.0 to 53.6 °C; right after them 52.7 to 54.5 °C; end state 51.8 to 52.7 °C | observed 2026-12-31 |
| Order (UTC) | A55 control 19:42:42 to 19:42:52; composed 19:42:53 to 19:45:14; run for the stills 19:45:19 to 19:47:53. Nothing overlapped | observed 2026-12-31 |

Commands:

```sh
# control, 2 runs, performance on the A55 policy
taskset -c 0 drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
# composed, 3 runs, ondemand
taskset -c 4 drm-harness --device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --frame-records --frames 300 rotate
# run for the stills, not used for timing
taskset -c 4 drm-harness --device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --frame-records --frames 1200 rotate
# per composed log, then per set
python3 -I scripts/compose-latch-metrics.py --refresh-us 16666 a76-ondemand-runN.log
python3 -I scripts/presented-compose-summary.py --refresh-us 16666 a76-ondemand-run?.log
python3 -I scripts/presented-compose-summary.py --control --refresh-us 16666 a55-control-run?.log
```

All composed runs took the earlier page's lease, primary plane 33 and Esmart plane 57, with
`plan step=rotate layers=2 assigned=1 planes=57` (observed 2026-12-31).

Raw files: [`presented-extra-nanopc-t6-2026-12-31/`](presented-extra-nanopc-t6-2026-12-31/). `<set>-run<N>.log` is the
harness's complete output, `-metrics.txt` and `-summary.txt` the two scripts' outputs, `conditions.txt` the run times,
exit codes, snapshots and sampler counts, `end-state.txt` the end state, `still-run.log`, `state-during.txt` and the
`still-*.jpg` files the run for the stills.

## Steady state, without submission 1

From the two summary outputs (inferred from the observed records), in us except `flip_seq_diff`:

| run | frames | blend_us | commit_minus_blend_us | commit_us | commit_to_flip_us | flip_seq_diff |
| --- | --- | --- | --- | --- | --- | --- |
| a76-ondemand-run1 | 299 | 137629 | 92 | 137737 | 147346 | 9 |
| a76-ondemand-run2 | 299 | 143439 | 94 | 143512 | 147350 | 9 |
| a76-ondemand-run3 | 299 | 140714 | 93 | 140824 | 147381 | 9 |
| a55-control-run1 | 299 | n/a | n/a | 53 | 12056 | 1 |
| a55-control-run2 | 299 | n/a | n/a | 53 | 12064 | 1 |

Over the 897 steady composed frames (inferred):

- `blend_us`: min 129518, first quartile 130364, median 140714, third quartile 159090, max 168721. Under `performance`
  the earlier logs give min 81921 over 1495 frames. No frame under `ondemand` was that fast; the cause is not measured.
- `flip_seq_diff`, equal to `ceil(commit_to_flip_us / 16666)` in every count:

| flip_seq_diff | 6 | 7 | 8 | 9 | 10 | 11 |
| --- | --- | --- | --- | --- | --- | --- |
| `ondemand`, 897 frames | 0 | 0 | 230 | 278 | 208 | 181 |
| `performance`, 1495 frames (earlier logs) | 44 | 2 | 151 | 665 | 323 | 310 |

## First frame (modeset)

Submission 1, one value per run, in us (observed 2026-12-31, subtractions inferred):

| run | blend_us | commit_minus_blend_us | commit_us | commit_to_flip_us |
| --- | --- | --- | --- | --- |
| a76-ondemand-run1 | 112255 | 13945 | 126200 | 126038 |
| a76-ondemand-run2 | 130135 | 14328 | 144463 | 144340 |
| a76-ondemand-run3 | 140891 | 13396 | 154287 | 154154 |
| a55-control-run1 | n/a | n/a | 15762 | 15694 |
| a55-control-run2 | n/a | n/a | 15881 | 15816 |

Without the blend, the first commit call takes 13.4 to 14.3 ms here, against 5.0 to 11.7 ms on the earlier page's A76
runs (inferred). The cause is not measured.

## The picture: not measured

The harness draws, on this output (read from `tools/drm-harness/src/scenarios.rs`, `rotate`): a dark blue 1920x1080
background, a red 960x540 rectangle in the middle, and a 32-pixel white vertical bar sweeping across each of the two.

Three stills are kept, all 1024x768 (observed 2026-12-31):

| file | taken (UTC) | what it shows |
| --- | --- | --- |
| [`still-during-1.jpg`](presented-extra-nanopc-t6-2026-12-31/still-during-1.jpg) | 19:45:43, during the composed run | fine vertical stripes over the whole frame, olive above and grey below, with columns of short horizontal lines |
| [`still-during-2.jpg`](presented-extra-nanopc-t6-2026-12-31/still-during-2.jpg) | 19:46:04, during the composed run | the same kind of stripes, in other colours and with the columns elsewhere |
| [`still-after-idle.jpg`](presented-extra-nanopc-t6-2026-12-31/still-after-idle.jpg) | 19:48:11, after the run had ended | the same kind of stripes, with slanted red and blue bands at the bottom |

No still shows a blue background, a red rectangle or a white bar. Stills taken with no harness process running (this
third one, and one before the first run that is not kept) look like the ones taken during the run. So the capture does
not show what the board scans out, and it says nothing about the composed frame, right or wrong. The KVM returns
1024x768 while the output is 1920x1080; whether that is the cause is not measured. The KVM's settings were not changed.

On the board's side, the DRM state read during the run shows plane 57 on CRTC 81 scanning out a linear XR24 1920x1080
framebuffer of `drm-harness` at mode 1920x1080@60 ([`state-during.txt`](presented-extra-nanopc-t6-2026-12-31/state-during.txt),
observed 2026-12-31). That does not stand in for a picture.

## VERDICT lines

Observed 2026-12-31:

```
a55-control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
a55-control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
a76-ondemand-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2447 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a76-ondemand-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2513 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a76-ondemand-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2531 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
still-run: VERDICT rotate PASS 1200 frames, 3 buffers per plane, 2399 releases in order, 0 dropped, 7986 missed vblanks; composed 1200 (layer 1 into layer 0, 622080000 pixels)
```

## End state

Read back after the scratch directory was removed (observed 2026-12-31, [`end-state.txt`](presented-extra-nanopc-t6-2026-12-31/end-state.txt)):

- Display clients as found: none. Plane 33 is the only plane in use, as found; `HDMI-A-1` connected and enabled.
- Governor `ondemand` on all three policies.
- Temporary directory removed; no harness or sampler process left.
- Nothing installed, no module loaded (same module list before and after), no reboot, and no boot, udev or seat setting
  changed. The kernel log had 892 lines before the runs and at the end.

## Not measured

- The picture.
- Composed runs on the A55 core under `ondemand`, and any run under another governor.
- The memory clock, and the cause of the A76 spread.
