# Board metrics: STM32MP257F-DK (stm32mp257), 2026-12-29

> **Non-milestone figures.** These figures sit outside the milestones. They
> say nothing about M1, M2 or M3. They are a board-side look at the
> performance metrics of [docs/board-metrics.md](../board-metrics.md) on one
> idle board and prove no milestone criterion.

**Result (observed 2026-12-29):** second X-04 round on the STM32MP257F-DK
(LTDC), at 1920x1080@60 as on 2026-12-14. Three guarded runs of 300 frames
all exited 0 with `VERDICT m2scene: DONE`, late 0, dropped 0, timeouts 0. The
display units were restored and active again. See
[Comparison with 2026-12-14](#comparison-with-2026-12-14).

Raw files: [stm32mp257-stm32mp257f-dk-metrics-2026-12-29/](stm32mp257-stm32mp257f-dk-metrics-2026-12-29/).
Board address, host name, serial and UART path are left out. The earlier page is
[stm32mp257-metrics-2026-12-14](stm32mp257-metrics-2026-12-14.md).

## Setup

| Item | Value | Tag |
|---|---|---|
| Date | 2026-12-29 (build host UTC date). The board clock was behind the host by 18 h 24 min 45 s (host 2026-12-29T14:33:36Z, board 2026-12-28T20:08:51Z), so board-written `# date:`, `RUN date=` and `time=` fields read 2026-12-28 | observed 2026-12-29 |
| Board, SoC | STM32MP257F-DK, STM32MP257F (2x Cortex-A35), ST OpenSTLinux Starter Package v26.06.10, Weston image | observed 2026-12-29 |
| Kernel | `6.6.129` (`drm-info.txt`, log `KERNEL` line) | observed 2026-12-29 |
| DRM driver | `stm` (log `DRIVER` line); platform driver `stm32-display` (`drm-info.txt`); `/dev/dri/card0` | observed 2026-12-29 |
| Connector | `HDMI-A-1`, `status=connected enabled=enabled` (`drm-info.txt`) | observed 2026-12-29 |
| Mode | `MODE 1920x1080@60.000Hz output 0 (crtc 41)` (log `MODE` line); `drm-info.txt`: `active_mode=1920x1080 vrefresh=60` | observed 2026-12-29 |
| Refresh period used | `--refresh-us 16667`, `--refresh-hz 60`: 1e6 / 60.000 Hz from the `MODE` line, the same N as 2026-12-14 | inferred 2026-12-29 |
| Display before the run | `display-manager.service`, `weston-graphical-session.service` and `seatd-weston.service` active (`detect.txt`, `initial-is-active.txt`); DRM holders `seatd` (master `y`) and `weston` on card0 (`holders-before.txt`, `before.txt`); ST's demo launcher on the screen (KVM) | observed 2026-12-29 |
| Load before | load average 0.38, 0.22, 0.15, up 26 min | observed 2026-12-29 |
| CPU context | `schedutil` on both cores, cpu0 and cpu1 1500000 kHz (min 1200000, max 1500000), soc-thermal 49.3 °C, cpu-thermal 49.9 °C (`context.txt`); context, not figures | observed 2026-12-29 |

## Commands

Build at commit `576f55ea341e2d032e4b40d0708fdd3392954b71`:

    cargo run -p composition-drm --example m2scene -- --dry-run   # rehearsal, VERDICT m2scene: DONE dry run
    scripts/cross-aarch64.sh --locked -p composition-drm --example m2scene

`toolchain: rustup, target: aarch64-unknown-linux-musl, rustc 1.100.1
(20ddd0171 2026-11-25)`; `file` said `ELF 64-bit LSB executable, ARM aarch64,
statically linked`; sha256
`858c8ab938925612d80c41fb0d7eb3f5fdf9b0825c6333b17c7cab3f6d3890bb`, the same on
the board (observed 2026-12-29).

On the board, in one `mktemp -d` directory under `/tmp` (written `SESSION`
here) holding the board-side scripts, `m2scene` and the unchanged 2026-12-14
sampler adapter `sampler.sh`:

    sh display-state.sh snapshot > before.txt
    sh drm-holders.sh > holders-before.txt
    sh drm-info.sh > drm-info.txt
    sh display-guard.sh detect > detect.txt
    sh cpu-clock-context.sh > context.txt
    sh board-metrics-run.sh -b ./m2scene -o runs -s ./sampler.sh \
        -g /tmp/SESSION/guard.state -d ./display-guard.sh -- --device /dev/dri/card0
    echo "exit=$?" >> runs/summary.txt

Each measured run was `timeout 120 ./m2scene --profile generic --frames 300
--device /dev/dri/card0`.

The picture run came after the measured runs. The sampler adapter writes its
`.hwm` file into `runs/` next to itself, whatever `-o` says, so the picture run
used a copy of the adapter and of `proc-sample.sh` in a directory of its own:

    sha256sum runs/* > measured.sha256
    mkdir -p pic/runs && cp sampler.sh proc-sample.sh pic/
    sh board-metrics-run.sh -r 1 -f 6000 -t 150 -b ./m2scene -o pic/picture -s ./pic/sampler.sh \
        -g /tmp/SESSION/guard-picture.state -d ./display-guard.sh -- --device /dev/dri/card0
    echo "exit=$?" >> pic/picture/summary.txt
    sha256sum -c measured.sha256

Both runner calls were started under `nohup`. The checksum check said `OK` for
every file in `runs/`, on the board after the picture run and again on the host
copies (observed 2026-12-29).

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
`top`; no `plan.no_plane`, so no variant was run. Layer 0 (`0,0,1920x1080`) on
plane 34 zpos 0, layer 1 (`640x360` at `750,405`) on plane 42 zpos 1
(observed 2026-12-29). `summary.txt`, as written (observed 2026-12-29):

```text
display-guard: stopped 3 unit(s)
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
| run-1 | 16.665 / 16.692 | 0 | 0 | 16.423 / 16.960 / 16.985 | 16.723 / 17.513 / 19.139 | 99.9 / 116.0 / 1916.5 | 128.3 / 189.3 / 305.3 | 67.852 | 15 (3+12) | 0.500 | 732 kB | observed 2026-12-29 |
| run-2 | 16.666 / 16.693 | 0 | 0 | 16.399 / 16.964 / 16.997 | 16.688 / 18.010 / 21.896 | 99.7 / 116.5 / 170.7 | 126.6 / 168.4 / 1089.1 | 13.697 | 14 (3+11) | 0.467 | 728 kB | observed 2026-12-29 |
| run-3 | 16.668 / 16.694 | 0 | 0 | 16.398 / 16.966 / 17.011 | 16.695 / 17.781 / 19.821 | 100.0 / 117.1 / 390.6 | 126.8 / 165.0 / 403.6 | 5.910 | 14 (3+11) | 0.467 | 728 kB | observed 2026-12-29 |

Every run: `M-1.outliers` 0, `M-3.pending` 0, `M-3.released` 600,
`X-1.unreleased` 1, `M-6.violations` 1 (the first frame's `latched` line comes
before its `commit` line, as on 2026-12-14). `cpu_total_ms` of the sampler is
130, 120, 130; its `rss_max_kib` is 732, 728, 728; `clk_tck_source=fallback`
(observed 2026-12-29).

## Median and spread

Median of the three per-run figures, min to max; spread = max - min
(`summary-figures.txt`, `metrics-summary.txt`).

| Figure | median (min–max) | spread | Tag |
|---|---|---|---|
| committed / latched / dropped / timeouts | 301 / 301 / 0 / 0 in every run | 0 | observed 2026-12-29 |
| M-1 frame interval median, ms | 16.666 (16.665–16.668) | 0.003 | observed 2026-12-29 |
| M-1 frame interval max, ms | 16.693 (16.692–16.694) | 0.002 | observed 2026-12-29 |
| M-3 late, FI late | 0 (0–0) | 0 | observed 2026-12-29 |
| M-2a commit to latched median, ms | 16.399 (16.398–16.423) | 0.025 | observed 2026-12-29 |
| M-2a commit to latched p95, ms | 16.964 (16.959–16.966) | 0.007 | observed 2026-12-29 |
| M-2a commit to latched max, ms | 16.997 (16.985–17.011) | 0.025 | observed 2026-12-29 |
| X-1 latched to released median, ms | 16.695 (16.688–16.723) | 0.036 | observed 2026-12-29 |
| X-1 latched to released p95, ms | 17.781 (17.513–18.010) | 0.497 | observed 2026-12-29 |
| X-1 latched to released max, ms | 19.821 (19.139–21.896) | 2.757 | observed 2026-12-29 |
| validate dur median, µs | 99.9 (99.7–100.0) | 0.2 | observed 2026-12-29 |
| commit dur median, µs | 126.8 (126.6–128.3) | 1.7 | observed 2026-12-29 |
| commit dur max, µs | 403.6 (305.3–1089.1) | 783.7 | observed 2026-12-29 |
| frame-0 commit, ms | 13.697 (5.910–67.852) | 61.942 | observed 2026-12-29 |
| CPU ticks utime+stime | 14 (14–15) | 1 | observed 2026-12-29 |
| CPU time, ms (ticks x 10 ms) | 140 (140–150) | 10 | observed 2026-12-29 |
| CPU ms/frame | 0.467 (0.467–0.500) | 0.033 | observed 2026-12-29 |
| peak RSS (VmHWM), kB | 728 (728–732) | 4 | observed 2026-12-29 |

Runs as they are (observed 2026-12-29): run 1's first commit (`sub=1`) took
67.9 ms against 13.7 and 5.9 ms in runs 2 and 3. Run 2 has one commit of
1089 µs (`sub` 293).

140 ms of CPU over about 5.0 s (301 frames at 16.667 ms) is about 2.8 % of one
core (inferred 2026-12-29).

## Comparison with 2026-12-14

Same: board, image, kernel `6.6.129`, driver `stm`, connector `HDMI-A-1`, mode
1920x1080@60.000 and N, scene size, planes (34 at zpos 0, 42 at zpos 1), plane
alpha, governor, sampler adapter, the three units stopped by the guard, run
count and frame count (observed 2026-12-29).

Differs (observed 2026-12-29):

- **Binary:** sha256 `858c8ab9...` against `5d78326d...`. Built at `576f55ea`
  against `3b08b3f4`, with `--locked`; `m2scene.rs` changed only by new error
  and trace match arms, and the linked crates changed too (read from source
  2026-12-29).
- **State before:** up 26 min against 15 min; load average 0.38 against 0.17
  (1 min); cpu0 at 1500000 kHz at the context snapshot against 1200000 kHz.

"Outside" below means the two min-max ranges do not overlap and the medians
differ by more than either spread; otherwise the difference is not counted as a
change. The logs show the cause of none of the differences, so none is named.

| Figure | 2026-12-14 median (spread) | 2026-12-29 median (spread) | difference | Against the spreads | Tag |
|---|---|---|---|---|---|
| Commit to latched median, ms | 16.447 (0.077) | 16.399 (0.025) | -0.048 | inside | observed 2026-12-29 |
| Commit to latched p95, ms | 16.980 (0.004) | 16.964 (0.007) | -0.016 | outside | observed 2026-12-29 |
| Commit to latched max, ms | 16.998 (0.011) | 16.997 (0.025) | -0.001 | inside | observed 2026-12-29 |
| Latched to released median, ms | 16.691 (0.032) | 16.695 (0.036) | +0.004 | inside | observed 2026-12-29 |
| Latched to released p95, ms | 17.621 (0.162) | 17.781 (0.497) | +0.160 | inside | observed 2026-12-29 |
| Latched to released max, ms | 21.397 (1.573) | 19.821 (2.757) | -1.576 | inside | observed 2026-12-29 |
| M-1 frame interval max, ms | 16.695 (0.005) | 16.693 (0.002) | -0.002 | inside | observed 2026-12-29 |
| Late frames | 0 (0) | 0 (0) | 0 | same | observed 2026-12-29 |
| Dropped frames | 0 (0) | 0 (0) | 0 | same | observed 2026-12-29 |
| Timeouts | 0 (0) | 0 (0) | 0 | same | observed 2026-12-29 |
| validate dur median, µs | 97.8 (1.4) | 99.9 (0.2) | +2.1 | outside | observed 2026-12-29 |
| commit dur median, µs | 123.7 (1.0) | 126.8 (1.7) | +3.1 | outside | observed 2026-12-29 |
| frame-0 commit, ms | 6.074 (63.153) | 13.697 (61.942) | +7.623 | inside | observed 2026-12-29 |
| CPU time, ms | 140 (10) | 140 (10) | 0 | inside | observed 2026-12-29 |
| RSS max (VmHWM), kB | 644 (4) | 728 (4) | +84 | outside | observed 2026-12-29 |

## Variant

none: the scene was not refused (observed 2026-12-29).

## Picture

One KVM capture, taken during the separate unmeasured run (`RESULT frames=6000
committed=6001 latched=6001 dropped=0 timeouts=0`, `VERDICT m2scene: DONE`):
[frame.jpg](stm32mp257-stm32mp257f-dk-metrics-2026-12-29/picture/frame.jpg),
judged with `camera-check.py --panel full --rotation 0` against
`m2scene-expect.py --width 1920 --height 1080` (observed 2026-12-29):

```text
PASS  base_tl          measured ( 44.0, 44.0, 44.0) expected ( 32.0, 32.0, 32.0) distance   20.8 tol  40.0
PASS  base_br          measured ( 44.0, 44.0, 44.0) expected ( 32.0, 32.0, 32.0) distance   20.8 tol  40.0
PASS  top_over_base    measured ( 34.0,119.0,139.0) expected ( 16.0,112.0,144.0) distance   19.9 tol  40.0
VERDICT: PASS
```

The picture says the scene was on the output; it adds no timing. The KVM lagged
the output: an earlier capture in the same run still showed the launcher
(observed 2026-12-29). The run's records are in `picture/`; the 6000-frame
trace body is not kept.

## Display guard

`board-metrics-run.sh -g` stopped three units once for the three measured runs
and once more for the picture run, and restored them each time.
[restore.log](stm32mp257-stm32mp257f-dk-metrics-2026-12-29/restore.log), as
written (observed 2026-12-29):

```text
DISPLAY-GUARD stopped display-manager.service
DISPLAY-GUARD stopped weston-graphical-session.service
DISPLAY-GUARD stopped seatd-weston.service
DISPLAY-GUARD restored seatd-weston.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored display-manager.service active
is-active display-manager.service: active
is-active weston-graphical-session.service: active
is-active seatd-weston.service: active
```

`picture/picture-restore.log` holds the same nine lines.

| Unit | State after | Tag |
|------|-------------|-----|
| `display-manager.service` | active again, also by a separate `systemctl is-active` over ssh | observed 2026-12-29 |
| `weston-graphical-session.service` | active again, also by a separate `systemctl is-active` over ssh | observed 2026-12-29 |
| `seatd-weston.service` | active again, also by a separate `systemctl is-active` over ssh | observed 2026-12-29 |

Restore failure and recovery: none. The console and the reset were not used
(observed 2026-12-29).

## Restore check (runbook step 10)

- `pgrep m2scene` found nothing (observed 2026-12-29).
- `display-state.sh compare before.txt after.txt` exited 0; `seatd` holds the
  master again and `weston` the card, with new PIDs (`holders-after.txt`)
  (observed 2026-12-29).
- `final-is-active.txt`: `active`, `active`, `active` (observed 2026-12-29).
- `drm-info-after.txt`: `active_mode=1920x1080`, as before (observed
  2026-12-29).
- The session directory under `/tmp` was removed, and `systemctl is-active`
  said `active` for all three units again after that (observed 2026-12-29).
- The KVM showed ST's demo launcher again. A capture taken shortly after the
  restore still showed the scene; one taken later showed the launcher (observed
  2026-12-29).

## Not measured

- End-to-end latency to light: not measured.
- Bandwidth: not available (no instrument on the farm).
- Power: not available (no instrument on the farm).
- The `--plane-alpha 0xffff` variant: not run, as the scene was not refused.
