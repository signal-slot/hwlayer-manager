# Luna SL1680: does the in-place blend time move with temperature? Observed 2027-01-01

The [Raspberry Pi 4 page](rpi4-blend-drift-2027-01-01.md) found two levels of the CPU blend, 3 % apart, that follow the
board's temperature. This page looks for the same on the Toradex Luna SL1680, on the in-place path only (the harness
default), with the harness command, one-plane lease, core and governor of
[the SL1680 page under `performance`](presented-extra-sl1680-2026-12-31.md). Plan #506, item `warmup-sl1680`. No code
change.

**This is CPU-blend timing, not hardware composition. It is non-milestone evidence and never counts toward M1, M2 or M3.**

Tags: **observed 2027-01-01** (printed on the board that day, or a statistic of those values), **inferred**, **read from
source**, **not measured**. Every figure in the run tables and the bench table is observed 2027-01-01. Times are the
board's UTC.

## Result in short

- **No effect in the range reached.** From 34 to 36 °C the median blend of all 25 runs of the session was between 117327
  and 117375 us (observed 2027-01-01), 0.041 % apart (inferred). There is one level.
- **No step**: the largest difference between the medians of the 15 frames before and the 15 frames from any submission on
  was 192 us, 0.16 % (inferred). The Pi 4's step is about 3 %.
- **No slope that can be told from scatter**: before cooling, the 12 runs that started at 35 °C had a median of 117351 us
  and the 8 that started at 36 °C one of 117361 us (inferred).
- **Periods per frame do not change**: `flip_seq_diff` was 8 in all 11362 steady frames of the 38 complete runs of both
  attempts (inferred from observed sequence numbers).
- The bench agrees: its opaque 960x540 blend was 116.001 to 116.018 ms in all five references (observed 2027-01-01).
- **The board does not get warm.** 20 runs back to back took it from 35 to 36 °C at most, with the fan at a constant 30 %
  duty (observed 2027-01-01). **Nothing above 36 °C is measured**, so this is not evidence that the SL1680 has no second
  level at higher temperatures.

## Set-up

| Item | Value | Tag |
| --- | --- | --- |
| Source | `01d734e7`, no change to harness or scripts. `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 `cb53e313f9825cb03277cdf3a6e60b2899bdf8212807ccb1548083ffdd430126`, equal on host and board. Not the binary of the 2026-12-31 pages | observed 2027-01-01 |
| Board | Toradex Luna SL1680, 4x Cortex-A73, Common Torizon OS, up since 2026-12-25 before and after | observed 2027-01-01 |
| Scene | `rotate`: opaque 960x540 overlay blended into a 1920x1080 base, on HDMI-A-1 at 60 Hz (R = 16666 us), one-plane kernel lease | read from source; output as on the earlier page |
| Cores | harness and bench on cpu3 (`taskset -c 3`), driver script and sampler on cpu0 | observed 2027-01-01 |
| Governor | `schedutil` as found and during both idles; `performance` for all runs and benches, written from a throwaway container (`torizon/debian-sl1680:4`, already on the board, `--pull never --network none`, only the cpufreq directory mounted) and restored the same way | observed 2027-01-01 |
| Fan | the board's own `fanctl.sh`, running before and untouched; it steps the duty at 50, 60 and 70 °C | read from the script on the board |
| Sampler | every 2 s: uptime, clock, temperature, fan duty, governor. It ran during the timed runs | observed 2027-01-01 |

```sh
taskset -c 3 ./drm-harness --device /dev/dri/card0 --source kernel-lease --planes= --precompose --frame-records --frames 300 rotate
taskset -c 3 ./drm-harness precompose-bench --device /dev/dri/card0 --sizes 960x540 --paths blend
```

The driver is [`warmup.sh`](blend-warmup-sl1680-2027-01-01/warmup.sh). No heat was applied by other means.

Order of the session (attempt 2): idle 10 min under `schedutil` (20:20:34 to 20:30:34), pin, bench `a1`, runs `a01` to
`a20`, bench `a2`, restore, idle 10 min (20:45:01 to 20:55:01), pin, bench `b1`, runs `b01` to `b05`, bench `b2`, restore
(observed 2027-01-01).

**Attempt 1** (19:34:15 to 19:54:05) is not the session's result. The host wrapper that held its ssh session reached its
time limit during run `a14`, and the board ended the driver with that session (cause inferred). The driver's trap restored
the governor (`setgov schedutil exit=0 readback=schedutil`, observed 2027-01-01). Its 13 complete runs are shown below;
run `a14` presented 266 frames, ends in `VERDICT rotate FAIL stopped by SIGTERM or SIGINT`, and is not tabulated. The
whole session was then run again from the start, with the ssh session held for the full time.

## Clock and throttling

- Every reading before and after every run and bench, and every sample taken under `performance`, was 2100000 kHz
  (observed 2027-01-01). Readings of 800000 to 1800000 kHz occur only under `schedutil`.
- cpufreq `total_trans` did not change during any pinned block (observed 2027-01-01).
- The board reports no throttling state: no thermal cooling device, no trip points, and no kernel log line matching
  `thermal` or `thrott` before or after (observed 2027-01-01). Throttling below cpufreq, and the clock of the memory, are
  **not measured**.

## Temperature around the idles

| Point | °C |
| --- | --- |
| first idle, start and end | 34 and 34 |
| after bench `a1` | 35 |
| end of run `a20` | 36 |
| second idle, start and end | 35 and 34 |

The sensor (`bsm_thermal`) gives whole degrees. The second idle cooled the board by at most 2 °C from its working
temperature (inferred).

## Every run

Submission 1 (the modeset) is left out: each figure is over submissions 2 to 300, 299 frames. Every run had
`flip_seq_diff` = 8 in 299 of 299 frames, 300 composed frames and 0 dropped (observed 2027-01-01). "Largest step" is the
largest absolute difference between the medians of 15 frames before a submission and 15 from it on. Made from the logs
with [`rows.py`](blend-warmup-sl1680-2027-01-01/rows.py) (`python3 -I rows.py DIR ""`).

### The session (attempt 2)

| attempt | run | start UTC | block | °C before | °C after | °C sampled during | median blend_us | p95 | min | max | median commit_to_flip_us | 25-frame medians, lowest to highest | largest step, us @ submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | run-a01 | 20:31:07 | before cooling | 35 | 35 | 34 to 35 | 117340 | 118123 | 117240 | 120317 | 128830 | 117300 to 117392 | 107 @ 151 |
| 2 | run-a02 | 20:31:47 | before cooling | 35 | 35 | 35 to 35 | 117341 | 118063 | 117241 | 118644 | 128821 | 117312 to 117398 | 153 @ 150 |
| 2 | run-a03 | 20:32:27 | before cooling | 35 | 35 | 35 to 35 | 117341 | 118029 | 117246 | 118198 | 128817 | 117316 to 117374 | 71 @ 150 |
| 2 | run-a04 | 20:33:07 | before cooling | 35 | 35 | 35 to 35 | 117350 | 118117 | 117256 | 119333 | 128830 | 117317 to 117397 | 86 @ 156 |
| 2 | run-a05 | 20:33:47 | before cooling | 35 | 35 | 35 to 35 | 117349 | 118081 | 117246 | 118931 | 128826 | 117308 to 117379 | 79 @ 151 |
| 2 | run-a06 | 20:34:27 | before cooling | 35 | 35 | 35 to 35 | 117355 | 118097 | 117254 | 118688 | 128814 | 117320 to 117414 | 108 @ 149 |
| 2 | run-a07 | 20:35:07 | before cooling | 35 | 35 | 35 to 35 | 117373 | 118140 | 117260 | 119175 | 128817 | 117328 to 117458 | 146 @ 148 |
| 2 | run-a08 | 20:35:47 | before cooling | 35 | 35 | 35 to 36 | 117352 | 118056 | 117253 | 118622 | 128815 | 117323 to 117401 | 123 @ 38 |
| 2 | run-a09 | 20:36:28 | before cooling | 35 | 36 | 35 to 36 | 117334 | 118047 | 117223 | 118237 | 128815 | 117292 to 117423 | 98 @ 155 |
| 2 | run-a10 | 20:37:08 | before cooling | 36 | 36 | 35 to 36 | 117353 | 118085 | 117252 | 118994 | 128826 | 117316 to 117412 | 77 @ 133 |
| 2 | run-a11 | 20:37:48 | before cooling | 36 | 35 | 35 to 36 | 117375 | 118058 | 117247 | 118774 | 128815 | 117335 to 117463 | 149 @ 149 |
| 2 | run-a12 | 20:38:28 | before cooling | 35 | 36 | 35 to 36 | 117362 | 118044 | 117257 | 118327 | 128824 | 117334 to 117410 | 113 @ 133 |
| 2 | run-a13 | 20:39:08 | before cooling | 36 | 35 | 35 to 36 | 117357 | 118135 | 117259 | 119253 | 128821 | 117317 to 117404 | 152 @ 164 |
| 2 | run-a14 | 20:39:48 | before cooling | 35 | 36 | 36 to 36 | 117366 | 118108 | 117259 | 118667 | 128836 | 117327 to 117400 | 81 @ 151 |
| 2 | run-a15 | 20:40:28 | before cooling | 36 | 35 | 35 to 36 | 117362 | 118079 | 117256 | 119168 | 128822 | 117324 to 117409 | 134 @ 149 |
| 2 | run-a16 | 20:41:08 | before cooling | 35 | 36 | 35 to 36 | 117358 | 118123 | 117257 | 121888 | 128823 | 117330 to 117509 | 192 @ 173 |
| 2 | run-a17 | 20:41:48 | before cooling | 36 | 36 | 36 to 36 | 117363 | 118074 | 117269 | 118269 | 128819 | 117337 to 117413 | 78 @ 149 |
| 2 | run-a18 | 20:42:28 | before cooling | 36 | 36 | 36 to 36 | 117365 | 118081 | 117250 | 118245 | 128825 | 117329 to 117420 | 139 @ 150 |
| 2 | run-a19 | 20:43:09 | before cooling | 36 | 36 | 35 to 36 | 117360 | 118131 | 117256 | 119181 | 128809 | 117312 to 117437 | 96 @ 150 |
| 2 | run-a20 | 20:43:49 | before cooling | 36 | 36 | 35 to 36 | 117360 | 118118 | 117266 | 119600 | 128821 | 117324 to 117458 | 123 @ 154 |
| 2 | run-b01 | 20:55:33 | after cooling | 35 | 35 | 35 to 35 | 117327 | 118029 | 117232 | 119008 | 128838 | 117282 to 117441 | 156 @ 223 |
| 2 | run-b02 | 20:56:13 | after cooling | 35 | 35 | 35 to 35 | 117353 | 118056 | 117249 | 118852 | 128836 | 117307 to 117372 | 80 @ 155 |
| 2 | run-b03 | 20:56:53 | after cooling | 35 | 35 | 35 to 35 | 117343 | 118038 | 117257 | 118557 | 128843 | 117310 to 117421 | 113 @ 151 |
| 2 | run-b04 | 20:57:33 | after cooling | 35 | 35 | 35 to 35 | 117348 | 118088 | 117248 | 118746 | 128827 | 117325 to 117375 | 64 @ 154 |
| 2 | run-b05 | 20:58:14 | after cooling | 35 | 36 | 35 to 36 | 117347 | 118106 | 117246 | 118719 | 128830 | 117318 to 117394 | 114 @ 151 |

| Set | Runs | Median of run medians | Lowest and highest run median | Spread |
| --- | --- | --- | --- | --- |
| before cooling | `a01` to `a20` | 117357.5 | 117334 to 117375 | 0.035 % |
| after cooling | `b01` to `b05` | 117347 | 117327 to 117353 | 0.022 % |

The two blocks differ by 10.5 us, 0.009 %, less than the scatter inside either (inferred).

### Attempt 1, complete runs

| attempt | run | start UTC | block | °C before | °C after | °C sampled during | median blend_us | p95 | min | max | median commit_to_flip_us | 25-frame medians, lowest to highest | largest step, us @ submission |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | run-a01 | 19:44:47 | first attempt | 34 | 35 | 34 to 35 | 117340 | 118037 | 117253 | 118488 | 128835 | 117312 to 117393 | 89 @ 225 |
| 1 | run-a02 | 19:45:28 | first attempt | 35 | 35 | 35 to 35 | 117350 | 118010 | 117247 | 118259 | 128815 | 117305 to 117391 | 60 @ 149 |
| 1 | run-a03 | 19:46:08 | first attempt | 35 | 35 | 35 to 35 | 117365 | 118130 | 117271 | 119326 | 128811 | 117321 to 117481 | 140 @ 31 |
| 1 | run-a04 | 19:46:48 | first attempt | 35 | 35 | 35 to 35 | 117365 | 118104 | 117263 | 118323 | 128805 | 117330 to 117421 | 80 @ 133 |
| 1 | run-a05 | 19:47:28 | first attempt | 35 | 35 | 35 to 35 | 117356 | 118047 | 117254 | 118264 | 128827 | 117326 to 117398 | 73 @ 149 |
| 1 | run-a06 | 19:48:08 | first attempt | 35 | 35 | 35 to 36 | 117377 | 118124 | 117271 | 120409 | 128793 | 117350 to 117427 | 73 @ 152 |
| 1 | run-a07 | 19:48:48 | first attempt | 35 | 35 | 35 to 35 | 117365 | 118090 | 117251 | 118526 | 128819 | 117333 to 117440 | 111 @ 168 |
| 1 | run-a08 | 19:49:28 | first attempt | 35 | 36 | 35 to 36 | 117376 | 118121 | 117258 | 119637 | 128792 | 117336 to 117425 | 78 @ 65 |
| 1 | run-a09 | 19:50:08 | first attempt | 36 | 35 | 35 to 36 | 117366 | 118098 | 117248 | 119445 | 128839 | 117327 to 117410 | 101 @ 132 |
| 1 | run-a10 | 19:50:48 | first attempt | 35 | 36 | 35 to 36 | 117369 | 118091 | 117245 | 119143 | 128842 | 117313 to 117406 | 98 @ 149 |
| 1 | run-a11 | 19:51:29 | first attempt | 36 | 36 | 35 to 36 | 117361 | 118098 | 117258 | 118941 | 128824 | 117318 to 117394 | 92 @ 149 |
| 1 | run-a12 | 19:52:09 | first attempt | 36 | 36 | 35 to 36 | 117373 | 118150 | 117271 | 119234 | 128798 | 117332 to 117423 | 94 @ 149 |
| 1 | run-a13 | 19:52:49 | first attempt | 36 | 36 | 35 to 36 | 117368 | 118057 | 117246 | 119023 | 128829 | 117325 to 117412 | 95 @ 151 |

13 runs, run medians 117340 to 117377 us, on the same level as the session (inferred).

## Bench reference

960x540, path `blend`, 100 iterations, cpu3, `performance`. `ns_median` in ms, observed 2027-01-01:

| Bench | Start UTC | °C before / after | opaque | premul100 | premul25 |
| --- | --- | --- | --- | --- | --- |
| attempt 1, `a1` | 19:44:16 | 34 / 34 | 116.005 | 121.920 | 77.874 |
| `a1` | 20:30:35 | 34 / 35 | 116.015 | 121.927 | 77.886 |
| `a2`, after 20 runs | 20:44:29 | 36 / 35 | 116.018 | 121.950 | 77.885 |
| `b1`, after cooling | 20:55:02 | 34 / 35 | 116.016 | 121.926 | 77.880 |
| `b2` | 20:58:54 | 36 / 36 | 116.001 | 121.924 | 77.869 |

The presented blend of the session, 117.353 ms, is 1.012 times the bench's opaque blend (inferred). On 2026-12-31 it read
117.266 ms under `performance`, 0.07 % less. That was another binary and another session; the cause of the difference is
not measured.

## Causes the data excludes

| Candidate | Finding within 34 to 36 °C | Tag |
| --- | --- | --- |
| A temperature level as on the Pi 4 | none: one level | inferred |
| Continuous work (20 runs, about 13 min) or a 10 min idle | no change of level | inferred |
| A CPU clock change through cpufreq | none happened under `performance` | inferred |
| Presenting or the lease | no separate effect to explain: presented and bench are both flat | inferred |

A possible reason that the Pi 4's step does not show here is that the fan holds this SoC about 30 °C below the
temperatures at which the Pi 4 changed level (65 to 70 °C there). That is **inferred**. Whether this board's memory
controller changes its refresh with temperature, and at what temperature, is **not measured**.

## VERDICT lines

All 25 runs of the session and the 13 complete runs of attempt 1 printed this line (observed 2027-01-01);
[`verdicts.txt`](blend-warmup-sl1680-2027-01-01/verdicts.txt) lists every run, the incomplete one included:

```text
VERDICT rotate PASS 300 frames, 3 buffers per plane, 599 releases in order, 0 dropped, 2086 missed vblanks; composed 300 (layer 1 into layer 0, 155520000 pixels)
```

## Advice for a later session

All inferred from the figures above.

1. **No warm-up is needed** on this board as it is set up (fan running, idle at 34 °C): no run count and no temperature to
   reach. The first run after a 10 minute idle was on the same level as the twentieth.
2. Record the temperature before and after every run. The claim covers 34 to 36 °C; a session that reads above that is
   outside it.
3. In one session, run medians of the in-place blend were within 0.04 % of each other. Interleave the modes in rounds and
   keep an in-place run in each round; that also catches a level this session did not see.
4. Do not read a difference of about 0.1 % between sessions or binaries as an effect of a mode.
5. The direct and shadow modes were not run; their behaviour with temperature is not measured.

## Not measured

Any temperature above 36 °C or below 34 °C; a cold start (the board had been up for 7 days); the memory clock and refresh
rate; other cores, sizes, formats, governors and blender modes; the picture (no still was taken).

## End state

All observed 2027-01-01, after attempt 2:

- Governor read back `schedutil`, as found; clock 2100000 kHz, 35 °C; `scaling_governor` still `-rw-r--r-- root`.
- Display clients: `display-guard.sh detect` listed none before or after, so none was stopped. It knows a fixed list of
  units, so this is not exhaustive. HDMI-A-1 connected and enabled, DSI-1 disconnected, as before.
- Containers as before: `usbmuxd` and `tailscale` running, four exited. The throwaway containers removed themselves.
  `fanctl.sh` still running.
- The temporary directories of both attempts were removed; no harness or driver process left.
- Nothing installed or pulled, no module loaded (46 modules, same name hash), no reboot, no boot, udev or seat setting
  changed.

## Raw files

In [`blend-warmup-sl1680-2027-01-01/`](blend-warmup-sl1680-2027-01-01/): the session's `run-*.log`, `bench-*.log`,
`driver.log` (state around every run: uptime, time, governor, clock, temperature, fan duty, cpufreq counters),
`sample.txt`, `conditions.txt`, `verdicts.txt`, `warmup.sh`, `rows.py`, and [`attempt1/`](blend-warmup-sl1680-2027-01-01/attempt1/).
All runs and benches of both attempts wrote nothing to stderr.
