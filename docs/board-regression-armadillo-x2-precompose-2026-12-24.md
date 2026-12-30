# Board regression run: Armadillo-X2 (i.MX8M Plus, LCDIFv3) with CPU pre-composition, rows A1-A6 and the first §9 blend timing, observed 2026-12-24

This run repeats rows A1-A6 of [`board-regression-armadillo-x2-2026-12-20.md`](board-regression-armadillo-x2-2026-12-20.md)
with the same options plus `--precompose` (the one-plane variants of [`board-scenarios.md`](board-scenarios.md) §6,
design: [`precomposition-design.md`](precomposition-design.md)). It also makes the first §9 measurement of that design:
blend time per covered pixel and per frame on the i.MX8M Plus Cortex-A53, with `drm-harness precompose-bench`.
Method and pass rule: [`board-regression.md`](board-regression.md); preflight: [`armadillo-x2-precompose-preflight-2026-12-24.md`](armadillo-x2-precompose-preflight-2026-12-24.md).

**All six rows PASS (log, picture and trace), and every row meets the two composed-evidence checks of
board-scenarios.md §6.5.** On 2026-12-20 the same rows stopped at `Plan(NoPlane { layer: 1, .. })` before their
first commit. **A full-screen 1920x1080 blend takes about 491 ms on the A53, about 237 ns per covered pixel.** The
half-size overlay of the rows takes about 124 ms per frame, so A2 ran at about 7.5 frames per second, not 60.

## What this page is, and is not

**A composed frame is a CPU-flattened framebuffer, not hardware composition.** The LCDIFv3 scanned out one plane
(primary 35). The engine had already blended the upper layer into that plane's buffer on the CPU. SoW §9 M1
criterion 3 says a flattened or composited single framebuffer does not count (read from source: board-scenarios.md §6.1).
This page is SoW §5.3 / §10 portability evidence: it never counts toward M1, M2 or M3. Nothing here shows that the
LCDIF composes two planes. The KVM picture of a flattened frame looks the same as a two-plane picture. Only the
log and trace evidence below tells them apart (inferred, board-scenarios.md §6.2).

Tags: **observed 2026-12-24** (seen in this session, board `date -u`), **read from source** (file named),
**inferred** (reasoned from observed values), **not measured**.

## Sink recheck (read-only, before the run)

| Item | Value | Tag |
| --- | --- | --- |
| Board time, uptime | 14:48:09 UTC, 571 s; a new boot since the preflight (boot id changed, this session did not reboot the board) | observed 2026-12-24 |
| `card1-HDMI-A-1` | `connected`, `enabled`, 15 modes (first `1920x1080`), EDID 256 bytes | observed 2026-12-24 |
| `card1-LVDS-1` | `disconnected`, `disabled`, 0 modes | observed 2026-12-24 |
| interrupt 209 (`32fd8000.hdmi`), CPU0 | 772 | observed 2026-12-24 |
| `dmesg` | 425 lines, no `Cannot find any crtc or sizes` | observed 2026-12-24 |
| `/dev/fb0`, `/dev/dri` | present; `card0`, `card1`, `renderD128`, `by-path/` | observed 2026-12-24 |
| `x2-display-state.sh snapshot` (run with `sh -s`) | `unit systemctl unavailable`, no `dri` holder line, kernel `6.12.105-0-at` (`before.txt`) | observed 2026-12-24 |
| NanoKVM screenshot | 1920x1080 frame of the board's OpenRC boot console (not committed, sha256 in `omitted-files.sha256.txt`) | observed 2026-12-24 |
| serial console | connected, 0 bytes buffered; read only, nothing typed | observed 2026-12-24 |
| cpufreq | governor `ondemand`, current 1600000 kHz at 14:47 UTC | observed 2026-12-24 |

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `59d4a58176a4` (tip of `main` this item started from) | observed 2026-12-24 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (exit 0, 30 s), static aarch64-musl, 2465736 bytes, sha256 `23c9584f...d93`; the board copy had the same sha256 | observed 2026-12-24 |
| Board / kernel | Armadillo Base OS, kernel `6.12.105-0-at` | observed 2026-12-24 |
| DRM device | `/dev/dri/card1` (imx-drm); `HDMI-A-1` connector 41, CRTC 37, primary 35, no overlay (`overlays=- objects=3` in the A1 lease) | observed 2026-12-24 |
| Command | `board-scenarios.sh --out <W>/scen --trace --precompose --hold 80 --seconds 80 --pause 10 --modeset-compare drawing --device /dev/dri/card1 --profile imx8mp --hook <W>/mark-hook.sh <W>/drm-harness`, started with `setsid` from a small run script; `<W>` is one `mktemp -d /tmp/pc.XXXXXX` | observed 2026-12-24 |
| Run | board time 14:48:49 to 15:13:27 UTC; `runner exit status: 0` | observed 2026-12-24 |
| Marker hook | not committed; it appended `MARK <utc> ROW PHASE [LABEL]` to `marks.log` and, at `hold-start` and `restart-start`, a `SHOOT` line 50 s later (`marks.log`) | observed 2026-12-24 |
| Capture | the NanoKVM, `cube_screenshot`, two shots back to back at each `SHOOT`, the second kept (`pictures/pictures.log`, 11 pictures). The first shot was always the previous screen: the boot console for A1, then the last hold's picture. The second was always the new scene | observed 2026-12-24 |
| Display client | none before or after (no `dri` holder line); no display service to stop | observed 2026-12-24 |

The commands, with the ssh destination written `<board>` and the board directory `<W>`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/pc.XXXXXX'                              # -> <W>
ssh <board> -- "sh -s snapshot <W>/before.txt" < scripts/x2-display-state.sh
scp drm-harness scripts/board-scenarios.sh mark-hook.sh run.sh <board>:<W>/
ssh <board> -- "setsid sh <W>/run.sh </dev/null >/dev/null 2>&1 &"
# host, at each SHOOT marker: two KVM screenshots, the second kept as pictures/ROW-PHASE-K.jpg
ssh <board> -- "<W>/drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp > <W>/bench.log"
scp -r <board>:<W>/scen RUNDIR/scenarios
ssh <board> -- "sh -s snapshot <W>/after.txt" < scripts/x2-display-state.sh
ssh <board> -- "sh -s compare <W>/before.txt <W>/after.txt" < scripts/x2-display-state.sh
X2_SSH='ssh <board> --' sh scripts/x2-board-cleanup.sh -f manifest.txt
sh scripts/board-regression.sh judge RUNDIR --board armadillo-x2 --commit 59d4a58176a4 --date 2026-12-24 \
    --source board --capture kvm --width 1920 --height 1080 --evidence EV --out summary.txt
sh scripts/board-regression.sh compare summary.txt docs/board-regression/armadillo-x2-2026-12-20.baseline
python3 -I scripts/precompose-bench-summary.py bench.log
```

No package installed, no module loaded, no reboot, no U-Boot, boot-chain or command-line change, no connector forced,
no cpufreq governor change, no DRM, udev or seat configuration touched. Nothing was typed into the serial console. — observed 2026-12-24.

## Results

The wrapper's per-row verdicts, verbatim (stdout of `judge`, `judge.txt`), observed 2026-12-24:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=PASS picture=PASS trace=PASS row=PASS
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 0
```

The runner summary, verbatim (`runner.txt`), observed 2026-12-24:

```
A1 startup PASS host_start=2026-12-24T14:48:49Z host_end=2026-12-24T14:51:30Z host_seconds=161
A2 steady-state PASS host_start=2026-12-24T14:51:30Z host_end=2026-12-24T15:02:11Z host_seconds=641
A3 stop-restart PASS host_start=2026-12-24T15:02:11Z host_end=2026-12-24T15:07:52Z host_seconds=341
A4 lease-loss PASS host_start=2026-12-24T15:07:53Z host_end=2026-12-24T15:09:24Z host_seconds=91
A5 modeset PASS host_start=2026-12-24T15:09:24Z host_end=2026-12-24T15:10:45Z host_seconds=81
A6 display-recovery PASS host_start=2026-12-24T15:10:45Z host_end=2026-12-24T15:13:27Z host_seconds=162
runner exit status: 0
```

### Per row, with the §6.5 composed evidence

The VERDICT lines are quoted from the row's `result.txt`. `precompose: composed=N` and `trace: compose=N` are the
runner's §6.5 checks. Every committed frame named one plane, `assign=0:35` (6670 successful `validate` lines, all
`n=1`). The three `validate` lines without an assignment are the expected loss lines of A4 and A6. All observed 2026-12-24.

| Row | log (VERDICT) | §6.5 evidence | picture (KVM, distance / tolerance) | trace (trace-check) |
| --- | --- | --- | --- | --- |
| A1 startup | master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 35 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels)`; the lease held connector 41, CRTC 37, primary 35, `overlays=-`, observed 2026-12-24 | composed=1 and compose=1 for each run | 2 pictures; blue 21.1, red 32.0 / 40, observed 2026-12-24 | 2 files, 7 lines each: commit 1, compose 1, latched 1, released 1, observed 2026-12-24 |
| A2 steady-state | `VERDICT rotate PASS 4800 frames, 3 buffers per plane, 9599 releases in order, 0 dropped, 33591 missed vblanks; composed 4800 (layer 1 into layer 0, 2488320000 pixels)`, observed 2026-12-24 | composed=4800 = presented 4800; `composed=4800 blend_releases=4800`; trace compose=4800 | 1 picture, rotate scene with two bars (layer 0's and layer 1's own); blue 21.1, red 32.0 / 48, median, observed 2026-12-24 | 33600 lines: commit 4800, compose 4800, latched 4800, released 9599, observed 2026-12-24 |
| A3 stop-restart | TERM exit 0 `stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (...)`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS ...; composed 1 (...)`, observed 2026-12-24 | composed=1 on TERM and both restarts; compose=1 in all four traces, the KILL one included | 4 pictures; blue 21.1, red 32.0 / 40 each, observed 2026-12-24 | 4 files, 7 lines each, observed 2026-12-24 |
| A4 lease-loss | `VERDICT revoke PASS 60 frames on planes 35, then revoked: DeviceLost once, buffers 2 released; composed 83 (...)`; `first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0`, no commit after `before_revoke`, observed 2026-12-24 | composed=83 = commits 83 (60 frames plus the frames of the `--pre-revoke-ms 3000` hold, inferred); compose=83 | 1 picture after the revoke; blue 21.1, red 32.0, "no white frame" 39.1, "no yellow frame" 30.8 / 48, observed 2026-12-24 | 586 lines: commit 83, compose 83, latched 83, released 166, device_lost 1, observed 2026-12-24 |
| A5 modeset | `VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 8 commits latched before, 572 after the switch; 1920x1080@60 restored; composed 580 (...)`, 15 modes, observed 2026-12-24 | composed=580 = commits 580; compose=580 | 1 picture (two-planes, `drawing`); blue 21.1, red 32.0 / 40, observed 2026-12-24 | 4059 lines: commit 580, compose 580, latched 580, released 1158, observed 2026-12-24 |
| A6 display-recovery | `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (7); a new run latched 600 commits; composed 1200 (...)`; `second=error:commit:Backend(Rejected)`, `relatched=600 crtc_active_end=true`, observed 2026-12-24 | composed=1200 (600 before and 600 after, counted together); compose=1200 | 2 pictures: before (blue 21.1, red 32.0) and after the recovery (`RECOVERED`: green 31.8, yellow 29.3) / 40, observed 2026-12-24 | 8405 lines: commit 1201 (1 `commit_err`), compose 1200, latched 1200, released 2399, observed 2026-12-24 |

- **A6, the commit that failed after its blend (board-scenarios.md §6.4).** The harness log has 1201 `compose` records.
  One of them is `compose submission=- destination=0 destination_buffer=3 blended=1 pixels=518400 blend_us=126342 result=Backend(Rejected)`:
  the blend ran, then the commit was refused while the display was lost. The trace has 1200 `compose` lines and one
  `commit_err`, so the engine wrote no CETRACE `compose` line for that frame. §6.4 allows either. The runner compares
  the trace count with the VERDICT's `composed 1200`, which also leaves this blend out. — observed 2026-12-24.
- **No `AlreadyBlended`, no blended destination reused.** No row printed `AlreadyBlended`. A2 releases are 9599 = 4799 + 4800
  `blend_releases`, as the runner's `--precompose` count expects. — observed 2026-12-24.
- **Pictures.** All 11 judged pictures show the expected scene. A1, A3, A5 and A6-before measure the same distances
  (blue 21.1, red 32.0). A KVM frame of the two-planes scene shows a light grey border about 8 px wide and no white
  frame, as on the NanoPC-T6 on 2026-12-19. The picture leg cannot tell a flattened frame from two planes (inferred, §6.2). — observed 2026-12-24.
- **Frame rate.** A2's 4800 frames took 641 s, about 134 ms per frame, with 33591 missed vblanks. A5 latched 8 commits
  before the switch where the NanoPC-T6 latched 61 on 2026-12-19. This is the blend cost below, not a display fault
  (inferred from the `blend_us` values).

### Per-frame blend time inside the rows

`blend_us` from the harness's `compose` records. It times the whole `DrmBlender` call around `commit_with_blender`,
on dumb buffers, so a CPU map per blend is included. The overlay is 960x540 = 518400 pixels, XRGB8888, `Opaque`. The
CETRACE `compose` lines carry `blend_dur=0`, because the engine has no clock (read from source: the core-commit handoff
notes). — observed 2026-12-24.

| Row run | compose records | blend_us min | blend_us median | blend_us max | median per covered pixel |
| --- | --- | --- | --- | --- | --- |
| row A1 master | 1 | 124813 | 124813 | 124813 | 240.8 ns |
| row A2 rotate | 4800 | 123269 | 123737 | 128288 | 238.7 ns |
| row A4 revoke | 83 | 123753 | 124267 | 126881 | 239.7 ns |
| row A5 modeset | 580 | 123252 | 123813 | 133383 | 238.8 ns |
| row A6 recovery | 1201 | 123327 | 124022 | 133999 | 239.2 ns |

### Compare against the 2026-12-20 baseline

```
$ sh scripts/board-regression.sh compare docs/board-regression/armadillo-x2-precompose-2026-12-24/summary.txt docs/board-regression/armadillo-x2-2026-12-20.baseline
CHANGED CAPTURE: baseline=none run=kvm
CHANGED A1 log: baseline=FAIL run=PASS
CHANGED A1 picture: baseline=NOT-RUN run=PASS
CHANGED A1 trace: baseline=FAIL run=PASS
CHANGED A1 row: baseline=FAIL run=PASS
CHANGED A2 log: baseline=FAIL run=PASS
CHANGED A2 picture: baseline=NOT-RUN run=PASS
CHANGED A2 trace: baseline=FAIL run=PASS
CHANGED A2 row: baseline=FAIL run=PASS
CHANGED A3 log: baseline=FAIL run=PASS
CHANGED A3 picture: baseline=NOT-RUN run=PASS
CHANGED A3 trace: baseline=FAIL run=PASS
CHANGED A3 row: baseline=FAIL run=PASS
CHANGED A4 log: baseline=FAIL run=PASS
CHANGED A4 picture: baseline=NOT-RUN run=PASS
CHANGED A4 trace: baseline=FAIL run=PASS
CHANGED A4 row: baseline=FAIL run=PASS
CHANGED A5 log: baseline=FAIL run=PASS
CHANGED A5 picture: baseline=NOT-RUN run=PASS
CHANGED A5 trace: baseline=FAIL run=PASS
CHANGED A5 row: baseline=FAIL run=PASS
CHANGED A6 log: baseline=FAIL run=PASS
CHANGED A6 picture: baseline=NOT-RUN run=PASS
CHANGED A6 trace: baseline=FAIL run=PASS
CHANGED A6 row: baseline=FAIL run=PASS
DIFFERENT: 25 change(s) against the baseline
compare exit 1
```

Observed 2026-12-24 (`compare.txt`). All 25 changes are the expected effect of `--precompose` plus the KVM picture leg:
the rows now commit, so the log, trace and picture legs run. No leg got worse. The 2026-12-20 baseline stays as it is,
because a run without `--precompose` on this board still stops at NoPlane (inferred: the plain rows are unchanged, see
board-scenarios.md §6.1). The new baseline is [`armadillo-x2-precompose-2026-12-24.baseline`](board-regression/armadillo-x2-precompose-2026-12-24.baseline),
which is this run's summary under a header of notes. `compare` against it prints `SAME: the summary matches the baseline` (exit 0). — observed 2026-12-24.

### Trace checks with `check-cetrace-log.sh`

`sh scripts/check-cetrace-log.sh <trace> 1` FAILs all ten harness traces with the same two reasons:
`no "# date: YYYY-MM-DD" line` and `no RESULT line` (exit 1, `check-cetrace.txt`). That checker is written for raw
`m2scene` logs, and the harness `--trace` files carry neither line (read from source: `scripts/check-cetrace-log-README.md`).
No other problem was reported. With a `# date:` line and a dummy `RESULT` line wrapped around each file (host-side
copies, not the run's files), all ten print `OK`, and the frame and compose counts equal the trace-check counts
(`check-cetrace-wrapped.txt`, e.g. `OK ... rotate.trace frames=4800 compose=4800`). So every `compose` line passes the
§3.4 form check. — observed 2026-12-24. The traces' own strict check is the harness's `trace-check`, which passed in every row.

## §9: blend time on the i.MX8M Plus A53

`drm-harness precompose-bench --device /dev/dri/card1 --soc fsl,imx8mp` (defaults: output from the connected connector,
1920x1080; 100 timed iterations per case; overlay sizes 64x64, 256x256, 1920x120, 1920x1080; kinds opaque XRGB8888,
premultiplied ARGB8888 covering every row (`premul100`), and covering the top quarter (`premul25`); paths `blend` on dumb
buffers mapped once, and `blend+sync`, which is `DrmBlender` over the same buffers exported as DMA-BUFs, with the sync
brackets). It commits nothing. Run at board time 15:13:35 to 15:18:32 UTC, after the rows, exit 0 (`bench.log`). — observed 2026-12-24.

| Item | Value | Tag |
| --- | --- | --- |
| cpufreq governor | `ondemand` (one policy for CPUs 0-3; not changed) | observed 2026-12-24 |
| frequency before / after the bench (idle) | 1200000 kHz / 1200000 kHz (`scaling_cur_freq`, `cpuinfo_cur_freq` the same before) | observed 2026-12-24 |
| frequency during the bench | sampled every 0.5 s: 588 samples at 1600000 kHz, 1 at 1200000 kHz (`freq-samples-count.txt`) | observed 2026-12-24 |
| temperatures before / after | 51 / 53 C before, 52 / 54 C after (two thermal zones) | observed 2026-12-24 |
| load average before | 0.91 0.81 0.63 (just after the rows) | observed 2026-12-24 |

Table 1: blend time on the i.MX8M Plus A53, observed 2026-12-24. The `blend+sync` path is the one to quote for the LCDIF, which is not DMA-coherent (read from source: [`imx8mp-dumb-buffer-cpu-access-source.md`](imx8mp-dumb-buffer-cpu-access-source.md)). Median of 100 blends, from `bench.log` via `precompose-bench-summary.py`.

| overlay | kind | covered pixels | blend time per frame, blend+sync (median, ms) | blend time per covered pixel, blend+sync (ns) | blend time per frame, blend only (median, ms) |
| --- | --- | --- | --- | --- | --- |
| 64x64 | opaque | 4096 | 0.969 | 236.6 | 0.966 |
| 64x64 | premul100 | 4096 | 1.007 | 246.0 | 1.004 |
| 64x64 | premul25 | 1024 | 0.582 | 568.5 | 0.579 |
| 256x256 | opaque | 65536 | 15.44 | 235.7 | 15.44 |
| 256x256 | premul100 | 65536 | 16.03 | 244.5 | 16.02 |
| 256x256 | premul25 | 16384 | 9.26 | 565.2 | 9.25 |
| 1920x120 | opaque | 230400 | 54.20 | 235.2 | 54.19 |
| 1920x120 | premul100 | 230400 | 56.28 | 244.3 | 56.27 |
| 1920x120 | premul25 | 57600 | 32.51 | 564.3 | 32.50 |
| 1920x1080 | opaque | 2073600 | 491.47 | 237.0 | 491.43 |
| 1920x1080 | premul100 | 2073600 | 510.31 | 246.1 | 510.36 |
| 1920x1080 | premul25 | 518400 | 293.91 | 567.0 | 293.72 |

The full output of `python3 -I scripts/precompose-bench-summary.py bench.log` (exit 0, `Verdict: OK, 24 cases parsed`) is
[`bench-summary.md`](board-regression/armadillo-x2-precompose-2026-12-24/bench-summary.md), with min-max per case.

What the numbers say:

- **About 236 ns per covered pixel for an opaque copy, 245 ns for a translucent blend**, from 64x64 up to the full
  screen. The cost grows linearly with the covered pixels, and the min-max spread is within 1-2 % except for the 64x64 cases. — observed 2026-12-24.
- **The sync brackets cost nothing measurable:** `blend` and `blend+sync` differ by under 0.1 % in every size. — observed 2026-12-24.
- **`premul25` costs about 2.4 times more per covered pixel.** Its time per frame is about 60 % of `premul100`, while it
  covers 25 % of the pixels. The coverage map is rebuilt over the whole source on every blend (harness-precompose
  handoff notes, read from source), and that cost is paid for the uncovered rows too. — observed 2026-12-24 (numbers); inferred (cause).
- **Why so slow, and why the sync is free.** A53 at 1.6 GHz: 236 ns is about 380 cycles per pixel. The CPU mapping
  of an LCDIF dumb buffer, and of a DMA-BUF exported from it, is Normal non-cacheable (read from source:
  imx8mp-dumb-buffer-cpu-access-source.md, the `drm_gem_dma` and DMA-BUF mmap rows). So each read of a source pixel (and of the coverage scan)
  goes to DRAM uncached, and there is no cache line for the sync brackets to clean. *Inferred*, not measured: no
  cached-buffer comparison and no perf counters were run.
- **The rows match the bench.** The rows' 960x540 opaque blend took a median 123.7-124.3 ms (238.7-240.8 ns per
  pixel), against 236-237 ns for the bench's opaque cases. The per-blend map of the dumb path adds little (inferred
  from the 1-2 % difference). — observed 2026-12-24.
- **Not measured:** cache-maintenance cost on a cached buffer, a SIMD or multi-threaded blend, blending into a cached
  shadow buffer followed by a copy, and the governor pinned at `performance` (that would be a board configuration change).

On 1920x1080 at 60 Hz, one frame period is 16.7 ms. Under the bench conditions, a blend fits in that period only for
overlays of up to about 70000 covered pixels: 256x256 takes 15.4 ms. The half-screen overlay of the rows does not fit
(inferred from Table 1; the §9 question with the board-scenarios.md scenes stays open for its own item).

## State after

`x2-display-state.sh compare before.txt after.txt` printed `SAME` (rc 0; `compare-state.txt`, `before.txt`, `after.txt`).
At 15:18:57 UTC (`board-after.txt`): `HDMI-A-1` `connected enabled`, `LVDS-1` `disconnected disabled`, `dmesg` still
425 lines, no `drm-harness` or runner process, same boot id and kernel. `scripts/x2-board-cleanup.sh` (with `X2_SSH`, a
manifest of the 61 files under `<W>`) printed `removed 61, missing 0` (exit 0); the empty directories were removed with
`rmdir`. `ls -a /tmp` afterwards shows `.ICE-unix`, `.X11-unix` and `yakogl-kexec`, as in the preflight (`tmp-after.txt`). The KVM showed the
board's console again after the run. The devices were given back after that. — observed 2026-12-24.

## Files

[`board-regression/armadillo-x2-precompose-2026-12-24/`](board-regression/armadillo-x2-precompose-2026-12-24/):
`summary.txt`, `judge.txt`, `compare.txt`, `runner.txt`, `marks.log`, per row `result.txt` and `*.trace-check`,
`pictures/pictures.log` and the camera-check output of each picture (`*.check.txt`), `check-cetrace.txt`,
`check-cetrace-wrapped.txt`, `bench.log`, `bench-summary.md`, `cpufreq.txt`, `freq-samples-count.txt`, `before.txt`,
`after.txt`, `compare-state.txt`, `board-after.txt`, `tmp-after.txt`, and the bundle
`scenarios-2026-12-24-precompose-imx8mp.txt` (`board-regression.sh bundle --soc imx8mp`, exit 0). Baseline:
[`armadillo-x2-precompose-2026-12-24.baseline`](board-regression/armadillo-x2-precompose-2026-12-24.baseline).

Not committed, under the 2026-12-21 rule that keeps raw board evidence out of `docs/`: the harness logs and traces
of every row and the 13 KVM JPEGs (11 judged, plus one before and one after the run). Their sha256, sizes and line
counts are in `omitted-files.sha256.txt`.

## Open

- A board-scenarios run without `--precompose` would still stop at NoPlane on this board. This page does not change
  the plain rows (inferred).
- The blend at about 236 ns per pixel on non-cacheable mappings is the limiting cost on this SoC (inferred). Whether a
  cached shadow buffer, SIMD or another destination type changes it is not measured, and it is for the §9 follow-ups.
