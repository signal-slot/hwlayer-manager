# NanoPC-T6: A55 control, composed runs under `ondemand`, and KVM stills, 2027-01-01

Three items that the [presented-compose page](presented-compose-nanopc-t6-2026-12-31.md) of this board lists as not
measured: an uncomposed control on a Cortex-A55 core, composed runs with the governor left at `ondemand`, and the
picture. That page is called "the earlier page" below; it is not changed. Plan #505, item `extra-t6`.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2027-01-01** (printed or captured in this session, or computed by the named script from such a log),
**inferred** (a subtraction, ratio or statistic over observed values), **read from source**, **not measured**.
Host names, addresses and serial numbers are left out.

## Result

Steady state: submission 1 (the modeset) is left out, medians of the run medians. The `ondemand` and A55 control columns
are from this session. The other two columns are copied from the earlier page, where `performance` was set.

| | Composed A76, `ondemand` (3 runs of 300) | Composed A76, `performance` (earlier, 5 runs of 300) | Control A55, `performance` (2 runs) | Control A76, `performance` (earlier, 2 runs) | Tag |
| --- | --- | --- | --- | --- | --- |
| Blend | 138.3 ms | 138.4 ms | none | none | inferred from observed 2027-01-01 |
| Commit call without the blend | 0.100 ms | 0.094 ms | 0.054 ms (whole commit call) | 0.031 ms (whole commit call) | inferred |
| Commit start to flip | 147.2 ms | 147.4 ms | 12.0 ms | 15.7 ms | inferred |
| Refresh periods between flips | 9 (5 to 11) | 9 (6 to 11) | 1 (every frame) | 1 (every frame) | inferred |
| Dropped frames | 0 | 0 | 0 | 0 | observed 2027-01-01 |

- The three `ondemand` medians are 0.9995 times (blend) and 0.999 times (commit start to flip) the `performance` medians
  (inferred). The `ondemand` run medians of the blend spread from 135.6 to 145.6 ms, wider than that difference.
- Two more composed `ondemand` runs of 1200 frames, one undisturbed and one with captures taken during it, had median
  blends of 137.1 and 138.9 ms (inferred). They are not in the column above.
- Blends far below the median, under 100 ms, occur under both governors: in 3 of the 5 `ondemand` runs and 2 of the
  5 `performance` runs (inferred, [table below](#the-blend-time-spread)). Why a run has them or not is not measured.
- The control on the A55 core shows the uncomposed scene at one refresh period per frame (inferred). Its commit starts a
  median 4.7 ms after the previous flip, against 1.0 ms on the earlier page's A76 control, so its commit-to-flip time is
  shorter (inferred). That time says where the commit fell in the period, not that the A55 core is faster.
- The picture is not measured: the KVM capture did not show the scene ([below](#the-picture-not-measured)).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Source | `e78e4ba577e2`, no code changed; `crates`, `tools/drm-harness` and `Cargo.lock` do not differ from `253a3b308a20` | observed 2027-01-01 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1` on host and board, the same binary as the earlier page's | observed 2027-01-01 |
| Scripts on the board | `display-guard.sh`, `precompose-board-conditions.sh`; sha256 equal on host and board. They, the harness and a driver script were in one `mktemp -d` directory on the board's disk | observed 2027-01-01 |
| Board, kernel | the same NanoPC-T6, `6.18.55-current-rockchip64` | observed 2027-01-01 |
| Output | `HDMI-A-1`, connector 84, CRTC 81, 1920x1080, `refresh_mhz=60000`, so R = floor(1000000000 / 60000) = 16666 us | observed 2027-01-01 (R inferred) |
| Display clients | none: `display-guard.sh detect` printed nothing, `display-manager` inactive, no process held `card0`, `card1` or `renderD128`. Nothing was stopped. Plane 33 was the only plane in use (the earlier page also found plane 75; why it differs is not measured) | observed 2027-01-01 |
| Governor | found `ondemand` on all three policies. `performance` was set on the A55 policy for the control runs only, and restored. All composed runs ran with all policies at `ondemand` | observed 2027-01-01 |
| Clock | before: cpu0 1800000 kHz, cpu4 408000 kHz. Sampled about once a second from cpu6: control, cpu0 1800000 kHz in all 11 samples; 300-frame composed runs, cpu4 2400000 kHz in 135 of 136 samples and 408000 kHz in 1; 1200-frame run, 2400000 kHz in all 184. End state: cpu4 600000 kHz. Not sampled during the still run; one reading in it gave cpu4 2400000 kHz | observed 2027-01-01 |
| Temperature (7 SoC zones) | before 48.1 to 49.0 °C; control runs 47.2 to 49.0 °C; 300-frame composed runs 48.1 to 51.8 °C; 1200-frame run 50.8 to 53.6 °C; end state 50.8 to 51.8 °C | observed 2027-01-01 |
| Order (UTC) | A55 control 02:07:49 to 02:07:59; three composed runs to 02:10:17; 1200-frame run 02:10:18 to 02:13:25; still run 02:13:29 to 02:16:38. Nothing of this session overlapped | observed 2027-01-01 |

Commands:

```sh
# control, 2 runs, performance on the A55 policy
taskset -c 0 drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
# composed, 3 runs, ondemand
taskset -c 4 drm-harness --device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --frame-records --frames 300 rotate
# composed, ondemand: long-run (undisturbed), then still-run (DRM state read and KVM captures during it)
taskset -c 4 drm-harness --device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --frame-records --frames 1200 rotate
# per composed log, then per set
python3 -I scripts/compose-latch-metrics.py --refresh-us 16666 <run>.log
python3 -I scripts/presented-compose-summary.py --refresh-us 16666 <run>.log ...
python3 -I scripts/presented-compose-summary.py --control --refresh-us 16666 a55-control-run?.log
```

All composed runs took the earlier page's lease, primary plane 33 and Esmart plane 57, with
`plan step=rotate layers=2 assigned=1 planes=57` (observed 2027-01-01).

Raw files: [`presented-extra-nanopc-t6-2027-01-01/`](presented-extra-nanopc-t6-2027-01-01/). `*.log` is the harness's
complete output, `-metrics.txt` and `-summary.txt` the two scripts' outputs, `conditions.txt` the run times, exit codes,
snapshots and sampler counts of the control, 300-frame and 1200-frame runs, `still-driver.txt` those of the still run,
`end-state.txt` the end state, `state-during.txt` and the `still-*.jpg` files the state read and captures.

## Steady state, without submission 1

From the summary outputs (inferred from the observed records), in us except `flip_seq_diff`:

| run | frames | blend_us | commit_minus_blend_us | commit_us | commit_to_flip_us | flip_seq_diff |
| --- | --- | --- | --- | --- | --- | --- |
| a76-ondemand-run1 | 299 | 145599 | 100 | 145727 | 147377 | 9 |
| a76-ondemand-run2 | 299 | 135588 | 98 | 135698 | 146209 | 9 |
| a76-ondemand-run3 | 299 | 138339 | 100 | 138436 | 147176 | 9 |
| long-run | 1199 | 137115 | 98 | 137231 | 147277 | 9 |
| still-run | 1199 | 138881 | 97 | 138984 | 147274 | 9 |
| a55-control-run1 | 299 | n/a | n/a | 53 | 11988 | 1 |
| a55-control-run2 | 299 | n/a | n/a | 54 | 11963 | 1 |

## The blend time spread

Steady frames of every composed run of this session and of the earlier page's A76 set. Blend times in us; the counts
and quartiles are computed from the `FRAME` lines of `compose-latch-metrics.py` on the committed logs (inferred). The
`performance` logs are in [`presented-compose-nanopc-t6-2026-12-31/`](presented-compose-nanopc-t6-2026-12-31/).

| run | governor | frames | blends under 100 ms | min | first quartile | median | third quartile | max |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a76-ondemand-run1 | `ondemand` | 299 | 0 | 129501 | 129836 | 145599 | 159057 | 170449 |
| a76-ondemand-run2 | `ondemand` | 299 | 22 | 80846 | 129722 | 135588 | 155423 | 168689 |
| a76-ondemand-run3 | `ondemand` | 299 | 0 | 129685 | 130075 | 138339 | 156450 | 168380 |
| long-run | `ondemand` | 1199 | 57 | 81602 | 130326 | 137115 | 158750 | 168764 |
| still-run | `ondemand` | 1199 | 35 | 81827 | 130369 | 138881 | 158553 | 171322 |
| all five above | `ondemand` | 3295 | 114 | 80846 | 130301 | 138453 | 158299 | 171322 |
| earlier a76-run1 to run5 | `performance` | 1495 | 44 | 81921 | 130509 | 138335 | 158981 | 170197 |

In the earlier set the frames under 100 ms are all in run1 and run2 (inferred). The sets differ in their number of runs,
their run lengths and their day, so the counts do not compare the governors.

Refresh periods between flips, number of steady frames (inferred). `flip_seq_diff` equals
`ceil(commit_to_flip_us / 16666)` for every frame counted.

| flip_seq_diff | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ondemand`, three 300-frame runs, 897 frames | 19 | 3 | 1 | 305 | 179 | 216 | 174 |
| `ondemand`, long-run, 1199 frames | 12 | 45 | 0 | 170 | 458 | 271 | 243 |
| `ondemand`, still-run, 1199 frames | 0 | 34 | 2 | 121 | 525 | 289 | 228 |
| `performance`, 1495 frames (earlier logs) | 0 | 44 | 2 | 151 | 665 | 323 | 310 |

## First frame (modeset)

Submission 1, one value per run, in us (observed 2027-01-01, subtractions inferred):

| run | blend_us | commit_minus_blend_us | commit_us | commit_to_flip_us |
| --- | --- | --- | --- | --- |
| a76-ondemand-run1 | 100201 | 5716 | 105917 | 105781 |
| a76-ondemand-run2 | 129894 | 13061 | 142955 | 142818 |
| a76-ondemand-run3 | 129877 | 2431 | 132308 | 132183 |
| long-run | 82163 | 4755 | 86918 | 86827 |
| still-run | 104113 | 10613 | 114726 | 114574 |
| a55-control-run1 | n/a | n/a | 8674 | 8605 |
| a55-control-run2 | n/a | n/a | 13553 | 13487 |

## The picture: not measured

The harness draws, on this output (read from source: `tools/drm-harness/src/scenarios.rs`, `rotate`), a dark blue
1920x1080 background, a red 960x540 rectangle in the middle, and a 32-pixel white vertical bar sweeping across each.

All stills are 1024x768 (observed 2027-01-01):

| file | taken (UTC) | harness running | what it shows |
| --- | --- | --- | --- |
| [`still-before.jpg`](presented-extra-nanopc-t6-2027-01-01/still-before.jpg) | 02:07:47 | no | fine vertical stripes over the whole frame, olive with small blue marks |
| [`still-during-1.jpg`](presented-extra-nanopc-t6-2027-01-01/still-during-1.jpg) | 02:13:50 | yes | stripes, olive above and grey below |
| [`still-during-2.jpg`](presented-extra-nanopc-t6-2027-01-01/still-during-2.jpg) | 02:14:11 | yes | stripes with four columns of short horizontal lines |
| [`still-during-3.jpg`](presented-extra-nanopc-t6-2027-01-01/still-during-3.jpg) | 02:14:12 | yes | the same, with red and blue bands at the bottom |
| [`still-after-idle.jpg`](presented-extra-nanopc-t6-2027-01-01/still-after-idle.jpg) | 02:16:57 | no | stripes with four columns of short horizontal lines |

No still shows a blue background, a red rectangle or a white bar, and the stills taken with no harness running look like
those taken during the run. So the capture does not show the harness's scene, and it says nothing about the composed
frame, right or wrong. The output is 1920x1080 and the KVM returns 1024x768; whether that is the cause is not measured.
No KVM setting was changed and no keyboard or mouse input was sent.

The DRM state read during the still run shows plane 57 on CRTC 81 with a linear XR24 1920x1080 framebuffer of
`drm-harness` at mode 1920x1080@60 ([`state-during.txt`](presented-extra-nanopc-t6-2027-01-01/state-during.txt),
observed 2027-01-01). That does not stand in for a picture.

## VERDICT lines

Observed 2027-01-01:

```
a55-control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
a55-control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
a76-ondemand-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2507 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a76-ondemand-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2364 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
a76-ondemand-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2454 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
long-run: VERDICT rotate PASS 1200 frames, 3 buffers per plane, 2399 releases in order, 0 dropped, 9992 missed vblanks; composed 1200 (layer 1 into layer 0, 622080000 pixels)
still-run: VERDICT rotate PASS 1200 frames, 3 buffers per plane, 2399 releases in order, 0 dropped, 10105 missed vblanks; composed 1200 (layer 1 into layer 0, 622080000 pixels)
```

## End state

Read back after the scratch directory was removed (observed 2027-01-01,
[`end-state.txt`](presented-extra-nanopc-t6-2027-01-01/end-state.txt)):

- Display clients as found: none. Plane 33 is the only plane in use, as found; `HDMI-A-1` connected and enabled.
- Governor `ondemand` on all three policies.
- Temporary directory removed; no harness or sampler process left.
- Nothing installed, no module loaded (same module list before and after), no reboot, and no boot, udev or seat setting
  changed. The kernel log had 902 lines before the runs and at the end.

## Not measured

- The picture.
- Composed runs on the A55 core under `ondemand`, and any run under `schedutil`, `conservative`, `userspace` or
  `powersave`.
- The memory clock, and the cause of the A76 spread.
