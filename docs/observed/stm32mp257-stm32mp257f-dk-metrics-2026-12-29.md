# Board metrics: STM32MP257F-DK (stm32mp257), 2026-12-29

> **Non-milestone figures.** These figures sit outside the milestones. They
> say nothing about M1, M2 or M3. They are a board-side look at the
> performance metrics of [docs/board-metrics.md](../board-metrics.md) on one
> idle board and prove no milestone criterion.

**Result (observed 2026-12-29):** second X-04 round on the STM32MP257F-DK
(LTDC). Three guarded runs of 300 frames all exited 0 with
`VERDICT m2scene: DONE`, late 0, dropped 0, timeouts 0. **The output was at
1280x720@60, not the 1920x1080@60 of 2026-12-14**: the board was found with
that mode set and with Weston stopped, and was measured as found. The two
rounds therefore differ in scene size; see
[Comparison with 2026-12-14](#comparison-with-2026-12-14).

Raw files: [stm32mp257-stm32mp257f-dk-metrics-2026-12-29/](stm32mp257-stm32mp257f-dk-metrics-2026-12-29/).
Board address, host name, serial and UART path are left out. The earlier page is
[stm32mp257-metrics-2026-12-14](stm32mp257-metrics-2026-12-14.md).

## Setup

| Item | Value | Tag |
|---|---|---|
| Date | 2026-12-29 (build host UTC date). The board clock was behind by 18 h 21 min 28 s (host 2026-12-29T12:59:09Z, board 2026-12-28T18:37:41Z), so board-written `# date:`, `RUN date=` and `time=` fields read 2026-12-28 | observed 2026-12-29 |
| Board, SoC | STM32MP257F-DK, STM32MP257F (2x Cortex-A35), ST OpenSTLinux Starter Package v26.06.10, Weston image | observed 2026-12-29 |
| Kernel | `6.6.129` (`drm-info.txt`, log `KERNEL` line) | observed 2026-12-29 |
| DRM driver | `stm` (log `DRIVER` line); platform driver `stm32-display` (`drm-info.txt`); `/dev/dri/card0` | observed 2026-12-29 |
| Connector | `HDMI-A-1`, `status=connected enabled=enabled` (`drm-info.txt`) | observed 2026-12-29 |
| Mode | `MODE 1280x720@60.000Hz output 0 (crtc 41)` (log `MODE` line); `drm-info.txt` before the runs: `active_mode=1280x720 vrefresh=60` | observed 2026-12-29 |
| Why 720p | `m2scene` takes the mode the CRTC already has, else the connector's first (read from source: `discover()` in [lib.rs](../../crates/composition-drm/src/lib.rs)). Start scripts of an earlier session found on the board set `SLINT_DRM_MODE=1280x720`; that they left the mode is the likely cause, not shown by a log | inferred 2026-12-29 |
| Refresh period used | `--refresh-us 16667`, `--refresh-hz 60`: 1e6 / 60.000 Hz from the `MODE` line, the same N as 2026-12-14 | inferred 2026-12-29 |
| Display before the run | `display-manager.service` and `weston-graphical-session.service` **inactive** (stopped before this session; the journal shows Weston stopped at board time 2026-12-28T17:56), `seatd-weston.service` active (`initial-is-active.txt`, `detect.txt`); no DRM holder (`holders-before.txt`) | observed 2026-12-29 |
| Other processes | two idle input-injection daemons of earlier sessions (holding `/dev/uinput`, not the card) and `netdata` were running; none was touched | observed 2026-12-29 |
| Load before | load average 0.04, 0.04, 0.25, up about 18 h 22 min | observed 2026-12-29 |
| CPU context | `schedutil` on both cores, cpu0 and cpu1 1500000 kHz (min 1200000, max 1500000), soc-thermal 48.7 °C, cpu-thermal 49.4 °C (`context.txt`); context, not figures | observed 2026-12-29 |

## Commands

Build at commit `f6f13bdd01a47f9b8a805e8bf26f56a9fba01aa5`:

    cargo run -p composition-drm --example m2scene -- --dry-run   # rehearsal, VERDICT m2scene: DONE dry run
    scripts/cross-aarch64.sh --locked -p composition-drm --example m2scene

`toolchain: active, target: aarch64-unknown-linux-musl, rustc 1.100.1
(20ddd0171 2026-11-25)`; `file` said `ELF 64-bit LSB executable, ARM aarch64,
statically linked`; sha256
`858c8ab938925612d80c41fb0d7eb3f5fdf9b0825c6333b17c7cab3f6d3890bb`, the same on
the board (observed 2026-12-29).

On the board, in one `mktemp -d` directory under `/tmp` holding the board-side
scripts, `m2scene` and the unchanged 2026-12-14 sampler adapter (`sampler.sh`):

    sh display-state.sh snapshot > before.txt
    sh drm-holders.sh > holders-before.txt
    sh drm-info.sh > drm-info.txt
    sh display-guard.sh detect > detect.txt
    sh cpu-clock-context.sh > context.txt
    sh board-metrics-run.sh -b ./m2scene -o runs -s ./sampler.sh \
        -g /tmp/SESSION/guard.state -d ./display-guard.sh -- --device /dev/dri/card0
    echo "exit=$?" >> runs/summary.txt

The runner was started under `nohup`. Each run was `timeout 120 ./m2scene
--profile generic --frames 300 --device /dev/dri/card0`. The `-g` mode was used
as on 2026-12-14, although here the one active display unit held no DRM master.
On the host, per run K = 1, 2, 3: `check-cetrace-log.sh runs/run-K.log 300`,
`trace-to-metrics.py --refresh-us 16667`, `trace-extra-metrics.py`,
`frame-interval-metrics.py --refresh-hz 60`; then `metrics-table.py`,
`metrics-summary.py` (on copies without the `M-5.plane` line, which it rejects,
finding S1 of 2026-12-14) and `summarise.py` of
`3ec4792b:docs/observed/rk3588-metrics-2026-12-13/`.

How N was chosen: the number of runs was chosen as three runs of 300 frames,
the same as on 2026-12-14; no run was dropped or added.

## Scene result

The scene was accepted with `--profile generic` and plane alpha `0x8000` on
`top`; no `plan.no_plane`, so no variant was run. Layer 0 (`0,0,1280x720`) on
plane 34 zpos 0, layer 1 (`426x240` at `500,270`) on plane 42 zpos 1
(observed 2026-12-29). `summary.txt`, as written (observed 2026-12-29):

```text
display-guard: stopped 1 unit(s)
run 1: exit 0
run 2: exit 0
run 3: exit 0
display-guard: restore ok
exit=0
```

`VERDICT` and `RESULT` lines (observed 2026-12-29):

```text
run-1.log: RESULT frames=300 committed=301 latched=301 dropped=0 timeouts=0
run-1.log: VERDICT m2scene: DONE
run-2.log: RESULT frames=300 committed=301 latched=301 dropped=0 timeouts=0
run-2.log: VERDICT m2scene: DONE
run-3.log: RESULT frames=300 committed=301 latched=301 dropped=0 timeouts=0
run-3.log: VERDICT m2scene: DONE
```

`check-cetrace-log.sh ... 300` said `OK ... frames=301` for each log.

## Per-run figures

| Run | M-1 median / max (ms) | M-3 late | FI late | M-2a median / p95 / max (ms) | X-1 median / p95 / max (ms) | validate median / p95 / max (µs) | commit median / p95 / max (µs) | frame-0 commit (ms) | CPU ticks (user+sys) | CPU ms/frame | peak RSS (VmHWM) | Tag |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| run-1 | 16.667 / 16.711 | 0 | 0 | 16.380 / 16.966 / 16.982 | 16.657 / 17.734 / 23.673 | 91.7 / 119.9 / 381.2 | 126.8 / 160.7 / 293.3 | 10.515 | 13 (8+5) | 0.433 | 728 kB | observed 2026-12-29 |
| run-2 | 16.667 / 16.709 | 0 | 0 | 16.375 / 16.959 / 16.989 | 16.688 / 17.639 / 18.613 | 97.2 / 118.1 / 1262.1 | 125.3 / 165.1 / 1080.4 | 12.936 | 13 (7+6) | 0.433 | 728 kB | observed 2026-12-29 |
| run-3 | 16.666 / 16.709 | 0 | 0 | 16.375 / 16.957 / 16.986 | 16.718 / 17.716 / 19.211 | 96.5 / 117.8 / 217.0 | 127.2 / 158.6 / 418.9 | 12.058 | 13 (5+8) | 0.433 | 728 kB | observed 2026-12-29 |

Every run: `M-1.outliers` 0, `M-3.pending` 0, `M-3.released` 600,
`X-1.unreleased` 1, `M-6.violations` 1 (the first frame's `latched` line comes
before its `commit` line, as on 2026-12-14). `cpu_total_ms` of the sampler is
130, 130, 120; `clk_tck_source=fallback` (observed 2026-12-29).

## Median and spread

Median of the three per-run figures, min to max; spread = max - min
(`summary-figures.txt`, `metrics-summary.txt`).

| Figure | median (min–max) | spread | Tag |
|---|---|---|---|
| committed / latched / dropped / timeouts | 301 / 301 / 0 / 0 in every run | 0 | observed 2026-12-29 |
| M-1 frame interval median, ms | 16.668 (16.666–16.668) | 0.002 | observed 2026-12-29 |
| M-1 frame interval max, ms | 16.709 (16.709–16.711) | 0.002 | observed 2026-12-29 |
| M-3 late, FI late | 0 (0–0) | 0 | observed 2026-12-29 |
| M-2a commit to latched median, ms | 16.375 (16.375–16.380) | 0.005 | observed 2026-12-29 |
| M-2a commit to latched p95, ms | 16.959 (16.957–16.966) | 0.009 | observed 2026-12-29 |
| M-2a commit to latched max, ms | 16.986 (16.982–16.989) | 0.008 | observed 2026-12-29 |
| X-1 latched to released median, ms | 16.688 (16.657–16.718) | 0.062 | observed 2026-12-29 |
| X-1 latched to released p95, ms | 17.716 (17.639–17.734) | 0.095 | observed 2026-12-29 |
| X-1 latched to released max, ms | 19.211 (18.613–23.673) | 5.060 | observed 2026-12-29 |
| validate dur median, µs | 96.5 (91.7–97.2) | 5.5 | observed 2026-12-29 |
| commit dur median, µs | 126.8 (125.3–127.2) | 2.0 | observed 2026-12-29 |
| commit dur max, µs | 418.9 (293.3–1080.4) | 787.1 | observed 2026-12-29 |
| frame-0 commit, ms | 12.058 (10.515–12.936) | 2.422 | observed 2026-12-29 |
| CPU ticks utime+stime | 13 (13–13) | 0 | observed 2026-12-29 |
| CPU time, ms (ticks x 10 ms) | 130 (130–130) | 0 | observed 2026-12-29 |
| CPU ms/frame | 0.433 (0.433–0.433) | 0 | observed 2026-12-29 |
| peak RSS (VmHWM), kB | 728 (728–728) | 0 | observed 2026-12-29 |

130 ms of CPU over about 5.0 s (301 frames at 16.667 ms) is about 2.6 % of one
core (inferred 2026-12-29).

## Comparison with 2026-12-14

Same: board, image, kernel `6.6.129`, driver `stm`, connector `HDMI-A-1`,
refresh 60.000 Hz and N, planes (34 at zpos 0, 42 at zpos 1), plane alpha,
governor, sampler adapter, run count and frame count (observed 2026-12-29).

Differs (observed 2026-12-29):

- **Mode and scene size:** 1280x720 (layers 1280x720 and 426x240) against
  1920x1080 (1920x1080 and 640x360).
- **Binary:** sha256 `858c8ab9...` against `5d78326d...`. Built at `f6f13bdd`
  against `3b08b3f4`; `m2scene.rs` changed only by new error and trace match
  arms, and the linked crates changed too (read from source 2026-12-29).
- **State before:** Weston already stopped and only `seatd-weston.service` for
  the guard, against Weston running and three units stopped just before run 1;
  uptime about 18 h against 15 min; both cores at 1500000 kHz at the context
  snapshot against cpu0 at 1200000 kHz.

"Outside" below means the two min-max ranges do not overlap and the medians
differ by more than either spread; otherwise the difference is not counted as a
change. The logs show the cause of none of the differences, so none is named.

| Figure | 2026-12-14 median (spread) | 2026-12-29 median (spread) | difference | Against the spreads | Tag |
|---|---|---|---|---|---|
| Commit to latched median, ms | 16.447 (0.077) | 16.375 (0.005) | -0.072 | inside (0.072 is within the earlier spread; the ranges do not overlap) | observed 2026-12-29 |
| Commit to latched p95, ms | 16.980 (0.004) | 16.959 (0.009) | -0.022 | outside | observed 2026-12-29 |
| Commit to latched max, ms | 16.998 (0.011) | 16.986 (0.008) | -0.013 | outside | observed 2026-12-29 |
| Latched to released median, ms | 16.691 (0.032) | 16.688 (0.062) | -0.003 | inside | observed 2026-12-29 |
| Latched to released p95, ms | 17.621 (0.162) | 17.716 (0.095) | +0.096 | inside | observed 2026-12-29 |
| Latched to released max, ms | 21.397 (1.573) | 19.211 (5.060) | -2.187 | inside | observed 2026-12-29 |
| M-1 frame interval max, ms | 16.695 (0.005) | 16.709 (0.002) | +0.014 | outside | observed 2026-12-29 |
| Late frames | 0 (0) | 0 (0) | 0 | same | observed 2026-12-29 |
| Dropped frames | 0 (0) | 0 (0) | 0 | same | observed 2026-12-29 |
| Timeouts | 0 (0) | 0 (0) | 0 | same | observed 2026-12-29 |
| validate dur median, µs | 97.8 (1.4) | 96.5 (5.5) | -1.3 | inside | observed 2026-12-29 |
| commit dur median, µs | 123.7 (1.0) | 126.8 (2.0) | +3.2 | outside | observed 2026-12-29 |
| frame-0 commit, ms | 6.074 (63.153) | 12.058 (2.422) | +5.984 | inside | observed 2026-12-29 |
| CPU time, ms | 140 (10) | 130 (0) | -10 | inside (one tick) | observed 2026-12-29 |
| RSS max (VmHWM), kB | 644 (4) | 728 (0) | +84 | outside | observed 2026-12-29 |

## Variant

none: the scene was not refused (observed 2026-12-29).

## Picture

Picture: not available. A separate, unmeasured guarded run (`-r 1 -f 6000 -t
150 -o picture`, `VERDICT m2scene: DONE`, `RESULT frames=6000 committed=6001
latched=6001 dropped=0 timeouts=0`) held the scene on the output, and the board
KVM's screenshot call answered `failed to capture screenshot` each time,
during that run and before the session. No picture verdict is given; the cause
is not known (observed 2026-12-29). Its records are in `picture/`; the 6000-frame
trace body is not kept.

## Display guard

`board-metrics-run.sh -g` stopped one unit, `seatd-weston.service`, once for the
three runs and once more for the picture run, and restored it each time.
[restore.log](stm32mp257-stm32mp257f-dk-metrics-2026-12-29/restore.log), as
written (observed 2026-12-29):

```text
DISPLAY-GUARD stopped seatd-weston.service
DISPLAY-GUARD restored seatd-weston.service active
is-active seatd-weston.service: active
```

`picture/picture-restore.log` holds the same three lines.

| Unit | State after | Tag |
|------|-------------|-----|
| `seatd-weston.service` | active again, also by a separate `systemctl is-active` over ssh | observed 2026-12-29 |
| `weston-graphical-session.service` | inactive, as found; not stopped by this session | observed 2026-12-29 |
| `display-manager.service` | inactive, as found; not stopped by this session | observed 2026-12-29 |

**Finding (observed 2026-12-29):** the board was found without Weston or
`display-manager`, and is left that way, since the runbook forbids restarting
services the session did not stop. Restore failure: none; the console and the
reset were not used.

## Restore check (runbook step 10)

- `pgrep m2scene` found nothing (observed 2026-12-29).
- `display-state.sh compare before.txt after.txt` exited 0; no DRM holder before
  or after (`holders-before.txt`, `holders-after.txt`) (observed 2026-12-29).
- `final-is-active.txt`: `inactive`, `inactive`, `active` for
  `display-manager`, `weston-graphical-session`, `seatd-weston` (observed
  2026-12-29).
- The output still reported `active_mode=1280x720` afterwards
  (`drm-info-after.txt`), as before (observed 2026-12-29).
- The session directory under `/tmp` was removed (observed 2026-12-29).
- The panel was not seen: the KVM capture failed (not measured 2026-12-29).

## Not measured

- End-to-end latency to light: not measured.
- Bandwidth: not available (no instrument on the farm).
- Power: not available (no instrument on the farm).
- Picture: not available (KVM capture failed).
- Figures at 1920x1080: not measured in this round.
- The `--plane-alpha 0xffff` variant: not run, as the scene was not refused.
