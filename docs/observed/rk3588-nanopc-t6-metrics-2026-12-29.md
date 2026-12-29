# Board metrics: NanoPC-T6 (rk3588, rockchip VOP2), 2026-12-29 (non-milestone)

These figures sit outside the milestones. They say nothing about M1, M2 or M3.

> **Non-milestone figures, portability evidence only.** One board (FriendlyElec NanoPC-T6,
> RK3588, rockchip VOP2), one kernel, one date. This page does not pass or fail a milestone, fills
> no cell of `docs/m2-comparison-plan.md` §3 and is not the M3 AM62P regression. It is the next
> X-04 round after [2026-12-13](rk3588-metrics-2026-12-13.md), with the fixed `m2scene` scene,
> `--profile generic`, three runs of 300 frames.

Date: 2026-12-29 (UTC). Everything tagged **observed 2026-12-29** was read over ssh and through
the board's NanoKVM HDMI capture between 13:05 and 13:10 UTC, following
[`docs/board-metrics-runbook.md`](../board-metrics-runbook.md) steps 1 to 13. Raw files are in
[`rk3588-nanopc-t6-metrics-2026-12-29/`](rk3588-nanopc-t6-metrics-2026-12-29/). The serial console
and the power switch were not used; no board was rebooted.

## 1. Setup

| Item | Value | Tag |
|---|---|---|
| Board, SoC | FriendlyElec NanoPC-T6, Rockchip RK3588, Armbian on the eMMC | observed 2026-12-29 |
| Kernel | `uname -r` = `6.18.55-current-rockchip64`, `uname -v` = `#1 SMP PREEMPT Sat Oct 3 10:39:03 UTC 2026`; package `linux-image-current-rockchip64` 26.8.10 (`session-context.txt`) | observed 2026-12-29 |
| Boot | up since 2026-12-28 03:27 UTC; `verbosity=7` (`loglevel=7`) | observed 2026-12-29 |
| DRM driver | `card0` = `rockchip-drm` (m2scene `DRIVER rockchip profile Generic`); `card1` = `panthor`, not used | observed 2026-12-29 |
| Connector | HDMI-A-1 `connected` (the NanoKVM), HDMI-A-2 `disconnected` | observed 2026-12-29 |
| Mode, refresh | `MODE 1920x1080@60.000Hz output 0 (crtc 81)`; refresh 60 Hz | observed 2026-12-29 |
| Refresh period used | `--refresh-us 16667`, `--refresh-hz 60`: 1e6 / 60.000 Hz from the `MODE` line, rounded to the microsecond, as 2026-12-13 | inferred 2026-12-29 |
| Planes used | base on plane 57 (zpos 0), top on plane 63 (zpos 1) | observed 2026-12-29 |
| Display holders before | no holder: units all `inactive` (`before.txt`), `drm-holders.sh` no client, `fuser -v` on `card0`, `card1`, `renderD128` no process, `display-guard.sh detect` listed nothing (`detect.txt`). So the runs were **unguarded** (no `-g`) | observed 2026-12-29 |
| Panel before | fbcon text console; the still is not committed (its text shows board identifiers); `kvm-before.camera-check.txt`: `VERDICT: FAIL`, as expected for a console | observed 2026-12-29 |
| Context | governor `ondemand` on all eight cores; thermal zones 50.8 to 51.8 °C (`context.txt`); load average 0.34; `getconf CLK_TCK` = 100 | observed 2026-12-29 |

## 2. Build and commands

| Item | Value | Tag |
|---|---|---|
| Commit | `f6f13bdd01a47f9b8a805e8bf26f56a9fba01aa5` | observed 2026-12-29 |
| Toolchain | `rustc 1.100.1 (20ddd0171 2026-11-25)`, target `aarch64-unknown-linux-musl` | observed 2026-12-29 |
| Binary | `m2scene`, static aarch64; sha256 `858c8ab938925612d80c41fb0d7eb3f5fdf9b0825c6333b17c7cab3f6d3890bb` on the host and on the board | observed 2026-12-29 |

On the host:

```sh
scripts/cross-aarch64.sh --locked -p composition-drm --example m2scene
```

On the board, in one `mktemp -d /tmp/m2s.XXXXXX` directory holding `m2scene`, the board-side
scripts of runbook step 2 to 5 and `sampler.sh` (the 2026-12-13 adapter, unchanged: 0.1 s
samples and `VmHWM`):

```sh
sh display-state.sh snapshot > before.txt
sh drm-holders.sh > holders-before.txt
sh drm-info.sh > drm-info.txt
sh cpu-clock-context.sh > context.txt
sh display-guard.sh detect > detect.txt
sh board-metrics-run.sh -b ./m2scene -o runs -s ./sampler.sh -- --device /dev/dri/card0
echo "exit=$?" >> runs/summary.txt
./m2scene --device /dev/dri/card0 --profile generic --frames 6000 > pic/run-long.log   # picture, not measured
sh display-state.sh snapshot > after.txt
sh display-state.sh compare before.txt after.txt
```

On the host, per run `K` in `D=docs/observed/rk3588-nanopc-t6-metrics-2026-12-29`:
`check-cetrace-log.sh $D/run-K.log 300`, `trace-to-metrics.py --refresh-us 16667`,
`trace-extra-metrics.py`, `frame-interval-metrics.py --refresh-hz 60`, then `metrics-table.py`,
`metrics-summary.py` (on copies without the `M-5.plane` line, which it rejects) and
`summarise.py` (the 2026-12-13 file, unchanged).

How N was chosen: the number of runs was chosen as three runs of 300 frames, the runbook's
minimum and the same as 2026-12-13 (read from source); no run was dropped or added.

## 3. Scene result

The scene was accepted with the default plane alpha; runbook step 6 was not run and no figure here
is a variant (observed 2026-12-29). `summary.txt`:

```text
run 1: exit 0
run 2: exit 0
run 3: exit 0
exit=0
```

```text
run-1.log: VERDICT m2scene: DONE
run-2.log: VERDICT m2scene: DONE
run-3.log: VERDICT m2scene: DONE
run-K.log: RESULT frames=300 committed=301 latched=301 dropped=0 timeouts=0   (K = 1, 2, 3)
```

`check-cetrace-log.sh ... 300` printed `OK ... frames=301` for each log (observed 2026-12-29).

## 4. Per-run figures

M-1 and M-2a (commit to latched) from `trace-to-metrics.py`, X-1 (latched to released) from
`trace-extra-metrics.py`, late frames from `frame-interval-metrics.py` at 1.5 periods (25.0 ms);
`validate`/`commit` `dur`, CPU ticks (`utime + stime`) and peak RSS (`VmHWM`) from `summarise.py`.

| Run | latched / committed | dropped | timeouts | M-1 median / max (ms) | late | M-2a median / p95 / max (ms) | X-1 median / p95 / max (ms) | validate median / p95 / max (µs) | commit median / p95 / max (µs) | frame-0 commit (ms) | CPU ticks (user+sys) | CPU ms/frame | peak RSS (kB) | Tag |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| run-1 | 301 / 301 | 0 | 0 | 16.666 / 16.752 | 0 | 16.159 / 16.298 / 16.381 | 16.682 / 16.749 / 16.849 | 93.6 / 101.2 / 104.7 | 115.2 / 122.2 / 131.5 | 1.175 | 14 (3+11) | 0.467 | 8684 | observed 2026-12-29 |
| run-2 | 301 / 301 | 0 | 0 | 16.666 / 16.774 | 0 | 16.166 / 16.299 / 16.344 | 16.681 / 16.757 / 16.837 | 90.4 / 100.0 / 145.5 | 113.2 / 121.6 / 128.9 | 3.649 | 21 (7+14) | 0.700 | 8684 | observed 2026-12-29 |
| run-3 | 301 / 301 | 0 | 0 | 16.666 / 16.751 | 0 | 16.187 / 16.260 / 16.369 | 16.682 / 16.719 / 16.800 | 89.8 / 98.0 / 141.5 | 112.3 / 152.8 / 205.9 | 4.469 | 19 (5+14) | 0.633 | 8684 | observed 2026-12-29 |

`M-3.released` 600, `M-3.pending` 0, `M-1.outliers` 0 and `M-6.violations` 1 (the first frame's
`latched` line precedes its `commit` line, as in earlier rounds) in every run. `proc-sample.sh`'s
`cpu_total_ms` was 130, 190, 170; its `VmRSS` maximum (7220, 732, 732 kB) misses the short peak,
so `VmHWM` is the RSS figure. The late count is 0 in every run at factors 1.1, 1.25, 1.5 and 1.9
(`late-factor-recount.txt`) (observed 2026-12-29).

**The 2026-12-13 run-3 outlier did not show up again** (observed 2026-12-29). Then, run 3 was
about 0.28 ms higher in commit to latched, with about half the `validate` and `commit` medians.
Now the three M-2a medians lie within 0.029 ms, and run 3's `validate` and `commit` medians are
close to those of runs 1 and 2. Three runs cannot say how often such a run occurs (inferred).

## 5. Median and spread, compared with 2026-12-13

Median of the three per-run figures, spread = max − min, no confidence interval
(`docs/board-metrics-statistics.md`). A difference inside the spreads is not a change.

| Figure | 2026-12-29 median (min–max), spread | 2026-12-13 median (min–max), spread | Reading | Tag |
|---|---|---|---|---|
| dropped / timeouts | 0 / 0, spread 0 | 0 / 0, spread 0 | equal | observed 2026-12-29 |
| late frames (1.5 periods) | 0 (0–0), 0 | 0 (0–0), 0 | equal | observed 2026-12-29 |
| M-1 frame interval median (ms) | 16.666 (16.666–16.666), 0.000 | 16.666 (16.666–16.666), 0.000 | equal | observed 2026-12-29 |
| M-1 frame interval max (ms) | 16.752 (16.751–16.774), 0.023 | 16.758 (16.757–16.772), 0.015 | no change | observed 2026-12-29 |
| commit to latched median (ms) | 16.166 (16.159–16.187), 0.029 | 16.161 (16.160–16.441), 0.281 | no change | observed 2026-12-29 |
| commit to latched p95 (ms) | 16.298 (16.260–16.299), 0.038 | 16.273 (16.237–16.496), 0.259 | no change | observed 2026-12-29 |
| commit to latched max (ms) | 16.369 (16.344–16.381), 0.037 | 16.382 (16.374–16.563), 0.189 | no change: 0.013 ms, smaller than both spreads, and the ranges overlap (but neither median is inside the other range, by 0.005 and 0.001 ms) | observed 2026-12-29 |
| latched to released median (ms) | 16.682 (16.681–16.682), 0.001 | 16.681 (16.673–16.682), 0.009 | no change | observed 2026-12-29 |
| validate `dur` median (µs) | 90.4 (89.8–93.6), 3.8 | 91.6 (43.5–91.9), 48.4 | no change | observed 2026-12-29 |
| validate `dur` p95 (µs) | 100.0 (98.0–101.2), 3.2 | 101.2 (97.7–171.8), 74.1 | no change | observed 2026-12-29 |
| commit `dur` median (µs) | 113.2 (112.3–115.2), 2.9 | 114.9 (57.2–116.1), 58.9 | no change | observed 2026-12-29 |
| commit `dur` p95 (µs) | 122.2 (121.6–152.8), 31.2 | 122.5 (122.2–242.1), 119.9 | no change | observed 2026-12-29 |
| frame-0 commit `dur` (ms) | 3.649 (1.175–4.469), 3.294 | 5.357 (5.077–13.848), 8.771 | ranges do not overlap, difference 1.7 ms is smaller than either spread; one sample per run; unexplained | observed 2026-12-29 |
| CPU ticks, utime + stime | 19 (14–21), 7 | 15 (15–19), 4 | no change | observed 2026-12-29 |
| CPU time per frame (ms) | 0.633 (0.467–0.700), 0.233; about 3.8 % of one core | 0.500 (0.500–0.633), 0.133 | no change | observed 2026-12-29 |
| peak RSS, VmHWM (kB) | 8684 (8684–8684), 0 | 8604 (8604–8604), 0 | **different**, +80 kB; the binary differs, the logs name no cause | observed 2026-12-29 |

The 2026-12-13 column is that page's section 5 (observed 2026-12-13).

**The same** (observed 2026-12-29 against the 2026-12-13 page): kernel release, `uname -v` and
package version, DRM driver, connector, mode and refresh, plane assignment (57 / 63), governor,
`loglevel=7`, toolchain version, sampler, run commands, unguarded mode, frame and run counts.

**Different** (observed 2026-12-29):

- the `m2scene` build: commit `f6f13bdd` against `08046ea7`, and the binary hash is **not** the
  same (`858c8ab9…` against `5d78326d…`). `m2scene.rs` and the crates it uses changed in between
  (read from source: `git log`);
- the boot: up since 2026-12-28 03:27 UTC, against a boot on 2026-12-13;
- the KVM lag was longer (section 6).

No difference in the figures is attributed to any of these.

## 6. Picture: KVM still

From the unmeasured 6000-frame run (13:06:22 to 13:08:02 UTC, `exit=0`,
`RESULT frames=6000 committed=6001 latched=6001 dropped=0 timeouts=0`, `VERDICT m2scene: DONE`,
`check-cetrace-log.sh ... 6000`: `OK`, `frames=6001`; `picture-run.txt.gz`, `picture-run.err` empty).

| Still | Taken (UTC) | camera-check (`--panel full --rotation 0`) | Tag |
|---|---|---|---|
| before (not committed) | 13:05:59, before any run | `VERDICT: FAIL` (console) | observed 2026-12-29 |
| at about 71 s and 76 s (not committed) | 13:07:33, 13:07:38 | `VERDICT: FAIL`: still the console, the KVM had not caught up | observed 2026-12-29 |
| `kvm-long-1.jpg` | 13:07:53, about 91 s into the run, run alive | `base_tl` and `base_br` distance 0.0, `top_over_base measured ( 24.0,123.0,142.0) expected ( 16.0,112.0,144.0) distance 13.7`, **`VERDICT: PASS`** | observed 2026-12-29 |
| after (not committed) | 13:09:51, about 109 s after exit | `VERDICT: FAIL`: the console again (`kvm-after.camera-check.txt`) | observed 2026-12-29 |

The lag for the scene to appear was more than about 76 s and at most about 91 s, against 45 to 70 s
on 2026-12-13. Stills 37 s and 58 s after `m2scene` had exited still showed the scene
(observed 2026-12-29). The committed still was stripped with `strip-photo-meta.py`. It only says
that the scene reached HDMI-A-1 while the log shows the run latching; it adds no timing
(inferred 2026-12-29). Per-run stills are not available: a measured run lasts about 5 s.

## 7. Not measured

| Figure | Status | Tag |
|---|---|---|
| End-to-end latency (ready buffer to light) | not measured: needs a light sensor | not measured 2026-12-29 |
| Memory bandwidth | not available (no instrument on the farm) | not measured 2026-12-29 |
| Power | not available (no instrument on the farm) | not measured 2026-12-29 |
| Kernel commit work outside the process, system-wide load | not measured | not measured 2026-12-29 |
| `drm-harness trace-check` (section 8 of the 2026-12-13 page) | not run: not part of runbook steps 1 to 13 | not measured 2026-12-29 |
| `--plane-alpha` variant | not run: the scene was accepted | not measured 2026-12-29 |

## 8. Restore

| Item | State | Tag |
|---|---|---|
| m2scene | `pgrep -a m2scene` after the session: no output, exit 1 (`holders-after.txt`) | observed 2026-12-29 |
| Display state compare | `sh display-state.sh compare before.txt after.txt`: no difference, exit 0 (`compare.txt`) | observed 2026-12-29 |
| DRM holders, connectors | no holder or client; HDMI-A-1 `connected` as before (`holders-after.txt`) | observed 2026-12-29 |
| Session directory | the `mktemp` directory removed | observed 2026-12-29 |
| Panel | the KVM shows the fbcon console again | observed 2026-12-29 |
| Changes | no process stopped or started except `m2scene` and the session scripts; no display unit stopped; no install, module, governor, udev, seat or boot change; no reboot | observed 2026-12-29 |

## 9. NanoPC-T6-2: not run, no connected output

The second board (NanoPC-T6-2, `6.18.65-current-rockchip64`) was only read, with
`scripts/drm-info.sh` and its sysfs connector files (`nanopc-t6-2-connectors.txt`), observed
2026-12-29 at 13:08:57 UTC:

```text
INFO card=card0 driver=rockchip-drm
INFO connector=HDMI-A-1 status=disconnected enabled=disabled
INFO connector=HDMI-A-2 status=disconnected enabled=disabled
INFO card=card1 driver=panthor
card0-HDMI-A-1 status=disconnected enabled=disabled modes=0 edid_bytes=0
card0-HDMI-A-2 status=disconnected enabled=disabled modes=0 edid_bytes=0
```

No sink is connected, so the scene was **not run** there and no connector was forced (observed
2026-12-29). The state matches
[the 2026-12-13 diagnosis](../nanopc-t6-2-hdmi-no-sink-2026-12-13.md) (inferred). The session's
own `/tmp` directory was removed; a `dmesg-before.txt` already in `/tmp` is not from this session
and was left there (observed 2026-12-29).

## Files

In [`rk3588-nanopc-t6-metrics-2026-12-29/`](rk3588-nanopc-t6-metrics-2026-12-29/): `run-K.log`,
`run-K.proc`, `run-K.hwm`, `summary.txt`, `sampler.sh`; `run-K.check.txt`, `run-K.metrics.txt`,
`run-K.extra.txt`, `run-K.interval.txt`, `metrics-table.txt`, `metrics-summary.txt`,
`late-factor-recount.txt`, `summarise.py`, `summary-figures.txt`; `picture-run.txt.gz`,
`picture-run.err`, `picture-run.check.txt`, `picture-run.times.txt`, `kvm-long-1.jpg` and its
`.camera-check.txt`, `kvm-before.camera-check.txt`, `kvm-after.camera-check.txt`,
`m2scene-expect.json`; `before.txt`, `after.txt`, `compare.txt`, `detect.txt`, `fuser-before.txt`,
`holders-before.txt`, `holders-after.txt`, `drm-info.txt`, `context.txt`, `session-context.txt`,
`nanopc-t6-2-connectors.txt`.

---

These figures sit outside the milestones and say nothing about M1, M2 or M3.
