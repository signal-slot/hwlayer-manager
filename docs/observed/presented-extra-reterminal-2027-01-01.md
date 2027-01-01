# reTerminal CM4 (vc4): presented composed frames under `performance`, 2027-01-01

The frames of [the 2026-12-31 page](presented-compose-reterminal-2026-12-31.md), which ran under the governor as found
(`ondemand`), measured again under `performance`: 5 composed runs of 300 frames, 2 uncomposed control runs, 3 runs of
the blend bench, and 1 composed run under `ondemand` before them as a same-session reference. Plan #505, item
`extra-reterminal`. No code change.

**A CPU blend is not hardware composition.** This is non-milestone timing evidence and never counts toward M1, M2 or M3.

Tags: **observed 2027-01-01** (printed on the board in this session, or a statistic of those values), **inferred** (a
subtraction between records, a ratio, a difference or a conclusion), **not measured**. Figures quoted from the earlier
page are **observed 2026-12-31** there. Host names, addresses, serial numbers, UART paths and credentials are left out.

## Result in short

- Under `performance` the board composes 300 of 300 frames in each of the 5 runs, 518400 pixels per frame, 0 dropped
  (observed 2027-01-01).
- Blend, without the first frame: 114.966 ms (median of the five run medians; 113.325 to 114.969 ms, observed
  2027-01-01). From commit start to flip: 127.797 ms (inferred).
- `flip_seq_diff` is 8 in all 1495 steady frames, as under `ondemand` (inferred from observed sequence numbers).
- No effect of the governor is visible (inferred): the same-session `ondemand` run has a blend median of 113.225 ms,
  below that of `performance`, and the 2026-12-31 `ondemand` median was 115.817 ms. Run-to-run differences of the same
  size occur under one governor.

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | commit `80303e08`, unchanged; `crates/` and `tools/` do not differ from the earlier page's `2a5b5238` | observed 2027-01-01 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64 musl. Its sha256 equals the earlier page's binary; the copied files' sha256 were equal on host and board | observed 2027-01-01 |
| Board | Raspberry Pi OS arm64, kernel `6.12.47+rpt-rpi-v8`, not rebooted in this session | observed 2027-01-01 |
| Output | harness output 0: `HDMI-A-1`, 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`. `DSI-1` not used | observed 2027-01-01 |
| Active mode | pixel clock 148500 kHz, htotal 2200, vtotal 1125, from `/sys/kernel/debug/dri/0/state` before and after the session (not during a run); `kmsprint -m` lists the same timing | observed 2027-01-01 |
| Refresh period | R = 1000000000 // 60000 = 16666 us. From the mode: 2200 x 1125 / 148.5 MHz = 16666.7 us | inferred |
| Lease | `lease_check leased_planes=91 engine_planes=91`: the primary plane only. Control: `planes=91,127` over `--source master` | observed 2027-01-01 |
| Core | `taskset -c 2` for every harness and bench run; the driver script and the 1 s sampler unpinned | observed 2027-01-01 |
| Display clients | `display-guard.sh detect` empty before and after every run; nothing stopped, nothing to restore | observed 2027-01-01 |

The sampler and driver were on cpu0 on 2026-12-31 and were not pinned here. The order was: `asfound-run1`, pin
`performance` (`precompose-board-conditions.sh pin`), `control-run1`, `performance-run1` to `5`, `control-run2`,
`bench-ref-run1` to `3`, restore. The commands are those of the earlier page:

```sh
taskset -c 2 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness --device /dev/dri/card0 --source master --frame-records --frames 300 rotate
taskset -c 2 ./drm-harness precompose-bench --device /dev/dri/card0 --sizes 960x540 --paths blend,blend+sync,shadow-frame
```

All 11 exited 0 with an empty stderr (observed 2027-01-01).

## Governor, clock, temperature, throttling

| Item | Value | Tag |
| --- | --- | --- |
| Governor | `ondemand` before and during `asfound-run1`; `performance` in every later snapshot until the restore; `ondemand` after it | observed 2027-01-01 |
| Clock | 1500000 kHz (the maximum) in every 1 s sample of all 11 runs, `ondemand` run included | observed 2027-01-01 |
| Temperature (`cpu-thermal`) | 41.9 °C before the first run; 41.4 to 46.3 °C in the samples; 45.3 °C after the last run | observed 2027-01-01 |
| Throttling (`vcgencmd get_throttled`) | `throttled=0x0` before and after every run and after the session | observed 2027-01-01 |

A sample every 1 s can miss short clock changes.

## Composed runs under `performance`, without submission 1

Medians over submissions 2 to 300 of each run, from
[`summary-performance.md`](presented-extra-reterminal-2027-01-01/summary-performance.md). `blend_us` and `commit_us`
are observed 2027-01-01; the other rows are inferred.

| metric | per-run medians, run 1 first | median | min | max |
| --- | --- | --- | --- | --- |
| blend_us | 113325 / 114966 / 114969 / 114966 / 114957 | 114966 | 113325 | 114969 |
| commit_us | 113558 / 115199 / 115214 / 115209 / 115208 | 115208 | 113558 | 115214 |
| commit_minus_blend_us | 223 / 237 / 238 / 240 / 243 | 238 | 223 | 243 |
| commit_to_flip_us | 127833 / 127797 / 127802 / 127790 / 127793 | 127797 | 127790 | 127833 |
| flip_seq_diff | 8 / 8 / 8 / 8 / 8 | 8 | 8 | 8 |
| ceil(commit_to_flip_us / R) | 8 / 8 / 8 / 8 / 8 | 8 | 8 | 8 |

`commit_minus_blend_us` includes printing the `compose` record. All 1495 steady frames have `flip_seq_diff` 8 and
ceil 8; `dropped` is 0 and `latch_timeouts` 0 in every run; `missed_vblanks` is 2086 per run, 10430 in all.

## First frame (modeset), submission 1

| log | blend_us | commit_us | commit_to_flip_us | commit return to flip, us |
| --- | --- | --- | --- | --- |
| performance-run1 | 111028 | 130046 | 128553 | -1493 |
| performance-run2 | 110866 | 124474 | 122996 | -1478 |
| performance-run3 | 110833 | 124789 | 123330 | -1459 |
| performance-run4 | 110950 | 126859 | 125377 | -1482 |
| performance-run5 | 111092 | 116826 | 115356 | -1470 |
| asfound-run1 | 110786 | 125091 | 123628 | -1463 |
| control-run1 | - | 4587 | 3164 | -1423 |
| control-run2 | - | 7197 | 5782 | -1415 |

`blend_us` and `commit_us` are observed 2027-01-01, the rest inferred. The first frame has no `flip_seq_diff`.

## Flip time against the harness seeing the flip

`latency_us - commit_to_flip_us`, steady frames, is negative with a median of -619 to -628 us per run (inferred). It is
negative in every steady frame of every composed run and of `control-run1`, and in 298 of 299 of `control-run2` (the
other is +650 us). This is expected on vc4, see [the flip-time page](../presented-frame-flip-time-source.md).

## Control runs under `performance`

From [`summary-control.md`](presented-extra-reterminal-2027-01-01/summary-control.md), submissions 2 to 300:
`commit_us` 106 and 105 (observed 2027-01-01), `commit_to_flip_us` 15140 and 15099, `flip_seq_diff` 1 in all 598
frames, 0 `missed_vblanks` (inferred; the last is the harness's count).

## The two governors

Steady state. "Same session" is `asfound-run1`, one run of 299 frames
([`summary-asfound.md`](presented-extra-reterminal-2027-01-01/summary-asfound.md)); "earlier" is the median of the 5
`ondemand` runs of the 2026-12-31 page (2 for the control). Differences and ratios are inferred.

| metric | `performance` | `ondemand`, same session | `ondemand`, earlier | `performance` minus same session | `performance` / earlier |
| --- | --- | --- | --- | --- | --- |
| blend_us | 114966 | 113225 | 115817 | +1741 | 0.993 |
| commit_us | 115208 | 113444 | 116018 | +1764 | 0.993 |
| commit_minus_blend_us | 238 | 216 | 199 | +22 | 1.196 |
| commit_to_flip_us | 127797 | 127819 | 127822 | -22 | 1.000 |
| commit return to flip, us | 12585 | 14369 | 11798 | -1784 | 1.067 |
| previous flip to commit start, us | 5534 | 5512 | 5508 | +22 | 1.005 |
| flip to flip, us | 133331 | 133332 | 133332 | -1 | 1.000 |
| flip_seq_diff | 8 | 8 | 8 | 0 | 1.000 |
| control commit_us | 105.5 | not measured | 109.5 | - | 0.963 |
| control commit_to_flip_us | 15119.5 | not measured | 15135 | - | 0.999 |

- The `performance` blend is not below the `ondemand` one in this session (inferred). The clock samples read
  1500000 kHz under both, so `ondemand` had already raised the clock in these runs (observed 2027-01-01; that this is
  why the two agree is inferred).
- The blend takes one of two levels, about 113.3 ms or 115.0 ms per run median. Here the two first composed runs
  (`asfound-run1`, `performance-run1`) are at the lower one; on 2026-12-31 the first composed run was 1.7 ms below the
  other four (inferred). The cause: not measured.
- `flip_seq_diff`: 8 in 1495 of 1495 steady frames under `performance` and 299 of 299 in the same-session run; on
  2026-12-31, 8 in 1494 and 9 in 1 of 1495 (inferred). A frame stays at 8 periods, 7.5 frames per second.

## Against the bench under `performance`

`960x540`, `opaque`, `covered=518400`, 100 iterations per run, observed 2027-01-01. The bench commits nothing.

| bench path | ns_median, runs 1 / 2 / 3, in ms | median ms | smallest ns_min ms | largest ns_max ms |
| --- | --- | --- | --- | --- |
| blend | 111.168 / 111.185 / 111.203 | 111.185 | 109.553 | 114.407 |
| blend+sync | 111.168 / 111.168 / 111.165 | 111.168 | 111.101 | 112.261 |
| shadow-frame (refresh, blend and copy) | 86.121 / 86.213 / 86.205 | 86.205 | 85.973 | 87.459 |

| Comparison | Value | Tag |
| --- | --- | --- |
| Presented blend / bench `blend` | 114.966 / 111.185 = 1.034 (run medians 1.019 to 1.034) | inferred |
| Presented blend minus bench `blend` | 3.8 ms | inferred |
| Same ratio on 2026-12-31 (`ondemand`) | 1.042 | inferred |
| Bench `shadow-frame` / bench `blend` | 0.775 | inferred |
| Bench `blend` median, 2027-01-01 / 2026-12-31 | 111.185 / 111.185 = 1.000 | inferred |

## Verdict lines, observed 2027-01-01

```text
asfound-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
performance-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
performance-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
performance-run3: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
performance-run4: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
performance-run5: VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
control-run1: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
control-run2: VERDICT rotate PASS 300 frames, 3 buffers per plane, 598 releases in order, 0 dropped, 0 missed vblanks
```

## End state, observed 2027-01-01

- Governor read back `ondemand` (`RESTORE ondemand ok`), `throttled=0x0`, system state `running`.
- Display units as before: `getty@tty1` active, `slint-launcher` inactive as it was found; no display client was stopped.
  `HDMI-A-1` and `DSI-1` read `connected` and `enabled`. The picture itself: not measured.
- Temporary directory removed; no harness process left.
- Nothing installed, no module loaded, no reboot; no boot, udev or seat setting changed.
- Kernel log: 680 lines before the first run and after the last, identical.

## Raw files

In [`presented-extra-reterminal-2027-01-01/`](presented-extra-reterminal-2027-01-01/): `performance-run<1..5>.log` and
`asfound-run1.log` with `-metrics.txt`, `control-run<1..2>.log`, `bench-ref-run<1..3>.log`,
`summary-performance.md`, `summary-asfound.md`, `summary-control.md`, `conditions.txt` (snapshots around every run,
1 s samples, sha256, mode, kernel log comparison).

## Not measured

The picture on the screen; a control under `ondemand` in this session; other cores, sizes and formats; the panel
`DSI-1`; a presented frame through a shadow buffer; why the blend median takes two levels.
