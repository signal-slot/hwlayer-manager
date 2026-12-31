# Raspberry Pi 5 (vc4): picture of the composed frame and the control under `performance`, 2026-12-31

Follow-up to [`presented-compose-rpi5-2026-12-31.md`](presented-compose-rpi5-2026-12-31.md), which lists both as not
measured. Same board, binary (equal sha256), one-plane kernel lease, scene and 300 frames. 3 uncomposed control runs and
2 composed runs under `performance`, KVM stills during a further composed run, and the active mode. Plan #505, item
`extra-rpi5`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2026-12-31** (printed on the board or seen in a KVM still in this session, or a statistic of those
values), **inferred** (a subtraction, a ratio or a conclusion), **read from source**, **not measured**. Host names,
addresses, serial numbers, UART paths and credentials are left out.

## Result in short

- **Picture:** the composed output shows the scene the harness draws: blue background, red rectangle in the middle, one
  white vertical bar in each, positions as computed for the frame (observed 2026-12-31).
- **Control under `performance`:** 1 refresh period between flips in all 897 steady frames, 0 missed vblanks, commit
  call 16 us (observed 2026-12-31). The earlier control under `ondemand` had 26 us.
- **Composed reference:** blend 99.730 ms, 7 periods between flips in all 598 steady frames (observed 2026-12-31). The
  earlier `performance` set had 99.747 ms and 7 periods.
- **Method caveat:** in a first pass the harness's output went straight to a file on the SD card, and the runs showed
  gaps of up to 102 periods between flips. With the output held in memory until the run ended they were gone. Keep
  harness logs off this board's card while it runs.

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Harness | built from `82791bdd`, unchanged, with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 `712503b5…18e1`, the same as the earlier page's binary | observed 2026-12-31 |
| Board | Raspberry Pi 5 Model B, kernel `6.18.50+rpt-rpi-2712`, not rebooted | observed 2026-12-31 |
| Output | `/dev/dri/card1`, `HDMI-A-1`, 1920x1080, `refresh_mhz=60000` | observed 2026-12-31 |
| Refresh period R | 1000000000 // 60000 = 16666 us | inferred |
| Planes | composed: `leased_planes=83 engine_planes=83`; control: `planes=83,107` | observed 2026-12-31 |
| Core | `taskset -c 2` for the harness; driver and 1 s sampler on other cores | observed 2026-12-31 |
| Display clients | `display-guard.sh detect` empty before and after every run; nothing stopped or restored | observed 2026-12-31 |

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source master --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
```

Order: control 1, composed 1, control 2, composed 2, control 3, all under `performance`. All exited 0 with an empty
stderr (observed 2026-12-31). The driver is `drive2.sh`, printed in `conditions.txt`: the harness writes into a pipe,
the reader keeps the text in memory and writes it to the card after the run, then `sync` runs before the next one.

## Active mode

| Item | Value | Tag |
| --- | --- | --- |
| Mode line, `/sys/kernel/debug/dri/1/state`, during the still run | `"1920x1080": 60 148500 1920 2008 2052 2200 1080 1084 1089 1125 0x68 0x5` | observed 2026-12-31 |
| Pixel clock, htotal, vtotal | 148500 kHz, 2200, 1125 (the `output` record also prints `clock_khz=148500`) | observed 2026-12-31 |
| Nominal period | 2200 x 1125 / 148500 kHz = 16.6667 ms | inferred |

## Governor, clock, temperature, throttling

The governor was `ondemand` as found, pinned with `precompose-board-conditions.sh` (`PIN performance`) and put back
(`RESTORE ondemand ok`).

| Item | Value | Tag |
| --- | --- | --- |
| Before the pin | `ondemand`, 1500000 kHz, 47.40 °C | observed 2026-12-31 |
| Clock during the timing runs | 2400000 kHz in all 90 samples (18 control, 72 composed) | observed 2026-12-31 |
| Temperature during the timing runs | 45.75 to 49.60 °C in the samples | observed 2026-12-31 |
| After the restore | `ondemand`, 2400000 kHz, 48.50 °C | observed 2026-12-31 |
| Throttling flags | `throttled=0x0` in every snapshot | observed 2026-12-31 |

A sample every 1 s can miss short clock changes.

## Steady frames (without submission 1)

Full tables: [`summary-perf.md`](presented-extra-rpi5-2026-12-31/summary-perf.md) and
[`summary-control.md`](presented-extra-rpi5-2026-12-31/summary-control.md) (`presented-compose-summary.py`,
`--refresh-us 16666`). "Median" is the median of the per-run medians.

| metric | composed: run 1 / 2 | composed median | control: run 1 / 2 / 3 | control median | tag |
| --- | --- | --- | --- | --- | --- |
| blend_us | 99727 / 99733 | 99730 | - | - | observed 2026-12-31 |
| commit_us | 99755 / 99762 | 99758.5 | 16 / 16 / 17 | 16 | observed 2026-12-31 |
| commit_minus_blend_us | 28 / 30 | 29 | - | - | inferred |
| commit_to_flip_us | 116371 / 116361 | 116366 | 16908 / 16907 / 16906 | 16907 | inferred |
| flip_seq_diff | 7 / 7 | 7 | 1 / 1 / 1 | 1 | observed 2026-12-31 |

| Frames of all runs | composed (598) | control (897) | tag |
| --- | --- | --- | --- |
| flip_seq_diff | 7 in 598 | 1 in 897 | observed 2026-12-31 |
| ceil(commit_to_flip_us / R) | 7 in 598 | 2 in 892, 1 in 5 | inferred |
| dropped / missed_vblanks (whole runs) | 0 / 3576 (= 2 x 298 x 6) | 0 / 0 | observed 2026-12-31 |

The control's ceil of 2 is the effect the earlier page describes: the flip timestamp is about 0.66 ms later than the
latch the harness sees (median of every run here), so a commit starts about 0.24 ms before the previous flip's timestamp
and the flip is just over one period away (inferred). Use `flip_seq_diff` for the control.

| From the `frame_times` records, medians | composed run 1 / 2 | control run 1 / 2 / 3 | tag |
| --- | --- | --- | --- |
| commit return to flip, us | 16596 / 16583 | 16892 / 16891 / 16889 | inferred |
| previous flip to commit start, us | 293 / 303 | -243 / -241 / -240 | inferred |
| previous flip to commit return, us | 100065 / 100078 | -226 / -225 / -223 | inferred |
| flip to flip, us | 116666 / 116666 | 16667 / 16667 / 16667 | inferred |

## First frame (modeset), submission 1

| run | blend_us | commit_us | commit_to_flip_us | tag |
| --- | --- | --- | --- | --- |
| perf-run1 | 98252 | 107434 | 108066 | observed 2026-12-31 (commit_to_flip_us inferred) |
| perf-run2 | 98239 | 101677 | 102310 | observed 2026-12-31 (commit_to_flip_us inferred) |
| control-perf1 | - | 2781 | 3418 | observed 2026-12-31 (commit_to_flip_us inferred) |
| control-perf2 | - | 10143 | 10781 | observed 2026-12-31 (commit_to_flip_us inferred) |
| control-perf3 | - | 4927 | 5565 | observed 2026-12-31 (commit_to_flip_us inferred) |

## Against the earlier page

All inferred. The earlier figures are its "Steady state" table.

| comparison | here | earlier | difference or ratio |
| --- | --- | --- | --- |
| composed `blend_us`, `performance` | 99730 | 99747 | -17 us, ratio 0.9998 |
| composed `blend_us`, here `performance`, earlier `ondemand` | 99730 | 101276 | ratio 0.985 |
| composed `commit_to_flip_us`, `performance` | 116366 | 116367 | -1 us |
| composed previous flip to commit return, `performance`, median ms | 100.07 (run medians 100.065, 100.078) | 100.09 | about -0.02 ms |
| composed periods between flips | 7 | 7 | none |
| control `commit_us`, here `performance`, earlier `ondemand` | 16 | 26 | -10 us, ratio 0.62 |
| control `commit_to_flip_us`, same pair of governors | 16907 | 16833 | +74 us |
| control periods between flips, same pair | 1 | 1 | none |

- 103 of the 598 steady composed frames here returned less than 100.00 ms after the previous flip and still took 7
  periods (the earlier `performance` set: 167 of 1495) (inferred).
- Against the earlier page's `performance` bench `blend` (98.109 ms, another session; no bench ran here) the presented
  blend is 1.017 times as long (inferred).

## Picture

One further composed run of 1200 frames (`still-run.log`, governor `ondemand`, 0 dropped), not used for timing. The KVM
(1920x1080 JPEG) returned the picture **two captures late**: the first two captures during the run still showed the text
console, and after the run two captures still showed the scene before the third showed the console again (observed
2026-12-31). The two captures after the run draw frames 451 and 592 (by their bar positions), about the times the fourth and fifth
captures were taken (inferred). The console pictures are not kept: they show identifiers.

The three stills kept are the third to fifth captures of the run:

| still | saved (UTC) | base bar, screen x | rectangle's bar, screen x | frame index that draws this (submission) | that frame's flip after the run's first flip |
| --- | --- | --- | --- | --- | --- |
| [`still-1.jpg`](presented-extra-rpi5-2026-12-31/still-1.jpg) | 19:40:30 | 1048 to 1079 | 599 to 630 | 131 (132) | 15.4 s |
| [`still-2.jpg`](presented-extra-rpi5-2026-12-31/still-2.jpg) | 19:40:37 | 1760 to 1791 | 1311 to 1342 | 220 (221) | 25.8 s |
| [`still-3.jpg`](presented-extra-rpi5-2026-12-31/still-3.jpg) | 19:40:54 | 1255 to 1286 | 837 to 868 | 393 (394) | 46.1 s |

Saved times and bar positions (read by eye at full size) are observed 2026-12-31; frame indexes and times are inferred
from the positions and the log. The run started at 19:39:44, so each still's frame is from about the time of the capture
two calls earlier (inferred).

What [`still-3.jpg`](presented-extra-rpi5-2026-12-31/still-3.jpg) shows, against the scene (read from source,
`rotate` in `tools/drm-harness/src/scenarios.rs`):

| scene | still |
| --- | --- |
| 1920x1080 blue base | blue fills the screen around the rectangle |
| 960x540 opaque red overlay at (480, 270) | red rectangle from x 480 to 1439, y 270 to 809, nothing showing through it |
| 32-pixel white bar over the base's full height, at x = (8n) mod 1889 | one white bar at x 1255 to 1286, above and below the rectangle, hidden where the rectangle covers it |
| 32-pixel white bar over the overlay's full height, at x = (8n) mod 929 inside it | one white bar at x 837 to 868, over the rectangle's full height (480 + 357) |

Both bar positions agree with one frame index, and no split bar, leftover bar or text is visible (observed 2026-12-31).
White looks light grey in the JPEG; colour values were not compared (not measured). A still is one captured frame: tearing
in other frames is not measured. A still of the uncomposed control was not taken.

## First pass: output written straight to the card

The same five runs, under `performance`, were first made with the harness's stdout redirected to a file on the SD card
(`drive.sh`; logs `card-stdout-*.log`). The board's card sits behind a slow bridge.

| log | longest gap, periods between flips | frames with more than the usual (1 or 7) | missed_vblanks | tag |
| --- | --- | --- | --- | --- |
| card-stdout-control-perf1 / 2 / 3 | 6 / 4 / 5 | 1 / 1 / 1 | 5 / 3 / 4 | observed 2026-12-31 |
| card-stdout-perf-run1 / 2 | 102 / 11 | 6 / 6 | 1891 / 1800 | observed 2026-12-31 |

In every such frame the time was lost between the previous flip and the commit start, that is outside the commit; the
`commit_us` of the composed ones was the usual 99.7 to 99.8 ms. In the composed runs most are 43 frames (about 5 s)
apart: run 1 has intervals of 43, 43, 43, 43 and 30, run 2 of 86, 43, 43, 43 and 43 (inferred). Writeback of the card stalling the harness's own writes fits this and
the clean second pass; the kernel side was not traced (not measured). These logs are in no figure above. The earlier page
does not say where its logs were written; its runs show no such gap. The still run also wrote to the card and has 27
such frames (8 to 10 periods, observed 2026-12-31).

## Verdict lines, observed 2026-12-31

```text
control-perf1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
perf-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-perf2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
perf-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 1788 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-perf3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
still-run: VERDICT rotate PASS 1200 frames, 3 buffers per plane, 2399 releases in order, 0 dropped, 7235 missed vblanks; composed 1200 (layer 1 into layer 0, 622080000 pixels)
```

## End state, observed 2026-12-31

- Display: the text console is back on `HDMI-A-1` (seen through the KVM), `connected` and `enabled`; `getty@tty1`
  active; no display client before or after, so none was stopped.
- Governor read back `ondemand`, `throttled=0x0`, system state `running`.
- Temporary directory removed; no harness or driver process left.
- Nothing installed, no module loaded (81 `lsmod` lines, same list), no reboot; no boot, udev or seat setting changed.
- Kernel log: 590 lines before and after each pass, identical.

## Raw files

In [`presented-extra-rpi5-2026-12-31/`](presented-extra-rpi5-2026-12-31/): `control-perf<1..3>.log`, `perf-run<1..2>.log`
with `-metrics.txt`, `summary-perf.md`, `summary-control.md`, `still-run.log`, `still-<1..3>.jpg`,
`card-stdout-*.log` (first pass) and `conditions.txt` (snapshots, samples, sha256, kernel log and module comparison, mode
line, end state, the driver scripts).

## Not measured

The control's picture; a bench reference in this session; the composed frame under `ondemand` in this session; the
still's colour values; other scenes, sizes, formats and cores; a presented frame through a shadow buffer.
