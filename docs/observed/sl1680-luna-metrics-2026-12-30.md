# Board metrics: Toradex Luna SL1680 (sl1680-luna), YUV variant (top layer NV12), 2026-12-30

> **Non-milestone figures.** These figures sit outside the milestones. They
> say nothing about M1, M2 or M3. They are a board-side look at the
> performance metrics of [docs/board-metrics.md](../board-metrics.md) (open
> issue X-04) on one idle board and prove no milestone criterion.

> **YUV variant (top layer NV12), not like-for-like with the RGB boards.** Every
> figure on this page is from `m2scene --top-format NV12`. The default scene has
> no figure on this board: it is refused, as on
> [2026-12-29](sl1680-luna-metrics-2026-12-29.md).

**Result (observed 2026-12-30):** the planner and the driver accept the variant.
Three runs of 300 frames each committed 301 and latched 301, with no dropped
frame, no timeout and no late frame. Commit to latched is 16.366 ms (median of
three runs, spread 0.009). Two findings go with it:

1. **The top layer is opaque on screen, not half transparent.** The picture
   check is a **FAIL** on that region. The commits succeed all the same.
2. **`m2scene` leaves plane 32 with `zpos` 1 instead of 2.** The session put it
   back.

Raw files: [sl1680-luna-metrics-2026-12-30/](sl1680-luna-metrics-2026-12-30/).
Board address, host name, serial and UART path are left out.

## Setup

| Item | Value | Tag |
|---|---|---|
| Date | 2026-12-30, 09:24 to 09:28 UTC (`session-times.txt`) | observed 2026-12-30 |
| Board, SoC | Toradex Luna SL1680, Synaptics SL1680 (4x Cortex-A73), Common Torizon OS | observed 2026-12-29 (previous page) |
| Kernel | `6.12.11` (`drm-info.txt`, `KERNEL` line of the logs) | observed 2026-12-30 |
| DRM driver | `synaptics` 1.0.0 on `/dev/dri/card0` | observed 2026-12-30 |
| Connector | `HDMI-A-1` connected and enabled; `DSI-1` disconnected | observed 2026-12-30 |
| Mode | `MODE 1920x1080@60.000Hz output 0 (crtc 45)` | observed 2026-12-30 |
| Refresh period used | 16667 µs (`--refresh-us 16667`, `--refresh-hz 60`), 1e6 / 60.000 Hz from the `MODE` line | inferred 2026-12-30 (from the observed MODE line) |
| Display before the run | no DRM holder found (`holders-before.txt`; root processes are not readable), no active display unit (`detect.txt` is empty), panel black | observed 2026-12-30 |
| `keyhole` | container `Exited (1)`, `keyhole-app.service` inactive; not touched | observed 2026-12-30 |
| Load before | load average 0.24, 0.08, 0.05, up 5 days | observed 2026-12-30 |
| CPU context | `schedutil`, each core at 2100000 kHz when read, `bsm_thermal` 37.0 °C before and after (`context.txt`, `context-after.txt`); context, not figures | observed 2026-12-30 |

Guarded mode (`-g`) was not used: `display-guard.sh detect` listed no unit
(observed 2026-12-30). Nothing was stopped, so there is no `restore.log`.

## Commands

Build at commit `ae636f0ea6d7bc72e4d5ae1c64265d5ba88b462f`:

    scripts/cross-aarch64.sh --locked -p composition-drm --example m2scene
    scripts/cross-aarch64.sh --locked -p composition-drm --example props

`toolchain: active, target: aarch64-unknown-linux-musl, rustc 1.100.1 (20ddd0171 2026-11-25)`.
sha256, the same on the host and on the board (observed 2026-12-30):

    3d8c71a5e2378ccfa8298ecfa362660f61c250fe0e541be41697b716e01ab4fd  m2scene
    a9a6b034b950e5b4038b5f77bb6b2b487b59bbfff964396bcfb5095a16e2d7cb  props

On the board, in one `mktemp -d` directory under `/tmp`, in this order:

    sh display-state.sh snapshot > before.txt
    sh drm-holders.sh > holders-before.txt
    sh drm-info.sh > drm-info.txt
    sh display-guard.sh detect > detect.txt
    sh cpu-clock-context.sh > context.txt
    ./props /dev/dri/card0 > props-before.txt
    M2SCENE_SAMPLER_OUT=default sh board-metrics-run.sh -b ./m2scene -o default -r 1 -f 30 -s ./m2scene-sampler.sh -- --device /dev/dri/card0
    M2SCENE_SAMPLER_OUT=variant sh board-metrics-run.sh -b ./m2scene -o variant -s ./m2scene-sampler.sh -- --device /dev/dri/card0 --top-format NV12
    ./m2scene --device /dev/dri/card0 --profile generic --frames 3000 --top-format NV12 > picture-run.log
    M2SCENE_SAMPLER_OUT=variant-cpu sh board-metrics-run.sh -b ./m2scene -o variant-cpu -s ./sampler-ppid.sh -- --device /dev/dri/card0 --top-format NV12
    ./props /dev/dri/card0 > props-after-runs.txt
    python3 -I restore-zpos.py > restore-zpos.txt
    ./props /dev/dri/card0 > props-after.txt
    sh display-state.sh snapshot > after.txt
    sh display-state.sh compare before.txt after.txt > compare.txt

On the host, per variant log: `check-cetrace-log.sh LOG 300`,
`trace-extra-metrics.py --variant yuv-top`, `frame-interval-metrics.py
--refresh-hz 60`, then `m2scene-run-summary.py` per directory and
[commit-to-latched.py](sl1680-luna-metrics-2026-12-30/commit-to-latched.py),
because `trace-to-metrics.py` prints no figure for a variant. On an RGB scene log
(`rk3588-nanopc-t6-metrics-2026-12-29/run-1.log`) that script gives the same
median, p95 and maximum as `trace-to-metrics.py` to the last digit.

How N was chosen: the number of runs was chosen as three runs of 300 frames,
the minimum the runbook sets. No run was dropped.

### Why there are two sets of three runs

`variant/` is the measured set. Its CPU and RSS samples are unusable: this kernel
has `CONFIG_PROC_CHILDREN` off (`proc-children-config.txt`), so neither
`board-metrics-run.sh` nor `m2scene-sampler.sh` could find the `m2scene` child, and
they sampled its `timeout` wrapper (`comm=timeout` in `variant/run-K.proc`;
observed 2026-12-30). The `0` ticks and `1212` kB in
`variant/summary-figures.txt` are the wrapper's, not `m2scene`'s.

`variant-cpu/` is a second full set, the same command with a session adapter
([sampler-ppid.sh](sl1680-luna-metrics-2026-12-30/sampler-ppid.sh)) that finds
the child by its parent PID; its `.proc` files say `comm=m2scene`. CPU and RSS come
from this set only. Before it ran, it was decided that timing comes from
`variant/`; the second set's timing is shown beside it.

## Default scene, refusal confirmed

One run of 30 frames, kept in `default/` and in no figure (observed 2026-12-30):

```text
RESULT frames=30 committed=0 latched=0 dropped=0 timeouts=0
VERDICT m2scene: FAIL frame 0: plan.no_plane layer=1 reasons=0x413
```

This is the answer of 2026-12-29 and correct planner behaviour: the only overlay
on the HDMI CRTC takes no RGB.

## Variant result

`variant/summary.txt` reads `run 1: exit 0`, `run 2: exit 0`, `run 3: exit 0`,
`exit=0`. `RESULT` and `VERDICT` are the same in all six variant logs of 300 frames
(observed 2026-12-30):

```text
RESULT frames=300 committed=301 latched=301 dropped=0 timeouts=0
VERDICT m2scene: DONE
```

NV12 was accepted at the default plane alpha, so `YUYV` and `--plane-alpha 0xffff`
were not run.

Planes, from `assign=` of the `validate` lines, identical in every non-empty frame:
`0:40:0:0:0,0,1920,1080:0,0,1920,1080;1:32:1:1:0,0,640,360:750,405,640,360`.

| Layer | Plane | zpos | Source and destination | Tag |
|---|---|---|---|---|
| `base`, AR24 | 40, Primary | 0 | 1920x1080 at 0,0, unscaled | observed 2026-12-30 |
| `top`, NV12, plane alpha `0x8000` | 32, Overlay | 1 | 640x360 at 750,405, unscaled | observed 2026-12-30 |

## Per-run figures (YUV variant, top layer NV12)

Timing set `variant/`. Times in ms unless stated. `validate` leaves out frame 0
and the final empty frame, `commit` leaves out frame 0.

| Figure | run-1 | run-2 | run-3 | Tag |
|---|---|---|---|---|
| committed / latched | 301 / 301 | 301 / 301 | 301 / 301 | observed 2026-12-30 |
| dropped / timeouts | 0 / 0 | 0 / 0 | 0 / 0 | observed 2026-12-30 |
| late frames (above 1.5 periods) | 0 | 0 | 0 | observed 2026-12-30 |
| commit to latched, median | 16.366 | 16.375 | 16.366 | observed 2026-12-30 |
| commit to latched, p95 | 16.586 | 16.541 | 16.542 | observed 2026-12-30 |
| commit to latched, max | 17.631 | 16.877 | 16.810 | observed 2026-12-30 |
| latched to released, median | 16.678 | 16.678 | 16.677 | observed 2026-12-30 |
| latched to released, p95 | 16.861 | 16.824 | 16.822 | observed 2026-12-30 |
| latched to released, max | 17.852 | 17.538 | 17.331 | observed 2026-12-30 |
| frame interval, median | 16.666 | 16.666 | 16.666 | observed 2026-12-30 |
| frame interval, p95 | 16.795 | 16.765 | 16.770 | observed 2026-12-30 |
| frame interval, max | 17.779 | 17.195 | 17.139 | observed 2026-12-30 |
| `validate` duration, median, µs | 65.999 | 64.798 | 65.518 | observed 2026-12-30 |
| `commit` duration, median, µs | 90.598 | 89.758 | 80.518 | observed 2026-12-30 |
| frame-0 `commit` duration | 16.672 | 11.505 | 15.580 | observed 2026-12-30 |

CPU and RSS of the `m2scene` process, set `variant-cpu/`:

| Figure | run-1 | run-2 | run-3 | Tag |
|---|---|---|---|---|
| CPU time, user + system ticks of 10 ms since process start | 9 (90 ms) | 8 (80 ms) | 9 (90 ms) | observed 2026-12-30 |
| `cpu_total_ms` (last minus first sample) | 80 | 70 | 80 | observed 2026-12-30 |
| RSS max, `VmHWM`, kB | 624 | 624 | 624 | observed 2026-12-30 |

The 10 ms tick is assumed by `proc-sample.sh` (`getconf` is missing on the board;
`clk_tck_source=fallback`). The split into user and system time moves between runs
(0/9, 0/8, 6/3 ticks), so only the sum is used.

## Median and spread

Median of the three runs, min to max, spread = max - min. Times in ms unless
stated. The last column is the second set, for comparison only.

| Figure (YUV variant, top layer NV12) | `variant/`: median (min–max) | spread | `variant-cpu/`: median (spread) | Tag |
|---|---|---|---|---|
| committed / latched | 301 / 301 | 0 | 301 / 301 (0) | observed 2026-12-30 |
| dropped / timeouts | 0 / 0 | 0 | 0 / 0 (0) | observed 2026-12-30 |
| late frames | 0 | 0 | 0 (0) | observed 2026-12-30 |
| commit to latched, median | 16.366 (16.366–16.375) | 0.009 | 16.477 (0.034) | observed 2026-12-30 |
| commit to latched, p95 | 16.542 (16.541–16.586) | 0.044 | 16.639 (0.003) | observed 2026-12-30 |
| commit to latched, max | 16.877 (16.810–17.631) | 0.821 | 16.846 (0.444) | observed 2026-12-30 |
| latched to released, median | 16.678 (16.677–16.678) | 0.001 | 16.668 (0.002) | observed 2026-12-30 |
| latched to released, max | 17.538 (17.331–17.852) | 0.521 | 17.430 (0.378) | observed 2026-12-30 |
| frame interval, median | 16.666 (16.666–16.666) | 0.000 | 16.664 (0.001) | observed 2026-12-30 |
| frame interval, max | 17.195 (17.139–17.779) | 0.640 | 17.013 (0.354) | observed 2026-12-30 |
| `validate` duration, median, µs | 65.518 (64.798–65.999) | 1.201 | 41.159 (17.520) | observed 2026-12-30 |
| `validate` duration, max, µs | 240.355 (123.597–282.954) | 159.357 | 286.674 (27.000) | observed 2026-12-30 |
| `commit` duration, median, µs | 89.758 (80.518–90.598) | 10.080 | 70.199 (1.920) | observed 2026-12-30 |
| `commit` duration, max, µs | 525.709 (403.792–526.909) | 123.117 | 499.070 (81.838) | observed 2026-12-30 |
| frame-0 `commit` duration | 15.580 (11.505–16.672) | 5.167 | 13.984 (10.101) | observed 2026-12-30 |
| CPU time, ms | not measured (wrapper sampled) | - | 90 (10) | observed 2026-12-30 |
| RSS max, `VmHWM`, kB | not measured (wrapper sampled) | - | 624 (0) | observed 2026-12-30 |

### Reading them

- Commit to latched is close to one refresh period because `m2scene` commits
  right after the previous flip event. It is not a hardware latency (inferred
  2026-12-30, from [docs/board-metrics.md](../board-metrics.md)).
- The two sets differ by more than their own spreads: commit to latched by
  0.111 ms, `validate` and `commit` medians by about 20 µs (computed from the
  table). The samplers differ and the sets ran under two minutes apart; the cause was not
  investigated. Treat a difference of that size between sessions as noise
  (inferred 2026-12-30).
- The first commit of each run returned after its own flip event, so its commit
  to latched is slightly negative (-0.117 to -0.121 ms in `variant/`, observed
  2026-12-30). It is included, as `trace-to-metrics.py` does; without it the medians
  change by less than 0.001 ms (`variant/commit-to-latched.txt`).
- The flip event is sent by a software thread of this driver and is no report that
  either plane's frame latched (read from source:
  [sl1680-yuv-overlay-source.md](../sl1680-yuv-overlay-source.md) §7, on a related
  source tree). The figures time events, not light.

## Picture

A separate run of 3000 frames, not one of the measured runs (`picture-run.log.gz`:
`RESULT frames=3000 committed=3001 latched=3001 dropped=0 timeouts=0`,
`VERDICT m2scene: DONE`, observed 2026-12-30). KVM capture 43 s into it:
[kvm-picture-run.jpg](sl1680-luna-metrics-2026-12-30/kvm-picture-run.jpg). Two
earlier captures of the run were still black, and the KVM showed the scene for more
than 80 s after the last run, so it lags (`kvm-captures.txt`).

`camera-check.py` against `m2scene-expect.py --width 1920 --height 1080
--top-format NV12` (observed 2026-12-30):

```text
PASS  base_tl          measured ( 30.0, 30.0, 30.0) expected ( 32.0, 32.0, 32.0) distance    3.5 tol  40.0
PASS  base_br          measured ( 30.0, 30.0, 30.0) expected ( 32.0, 32.0, 32.0) distance    3.5 tol  40.0
FAIL  top_over_base    measured ( 13.0,210.0,252.0) expected ( 16.0,112.0,144.0) distance  145.9 tol  40.0
VERDICT: FAIL
```

- **What is right:** both layers are on screen, the NV12 layer above the base, at the
  expected place and unsheared; the odd destination line 405 did no visible harm
  (observed 2026-12-30, by eye in the capture).
- **What is wrong:** the top layer is a solid light blue. Against the opaque
  expectation (`--plane-alpha 0xffff`) the same picture passes, distance 22.4
  (`kvm-picture-run.camera-check-opaque.txt`, a diagnostic, not the verdict).
- **Likely cause (inferred 2026-12-30):** the backend scales `0x8000` to property
  value 4095, and the driver source reads that value as "global alpha off"
  ([sl1680-yuv-overlay-source.md](../sl1680-yuv-overlay-source.md) §5). That page
  predicted an opaque layer; the `props` dumps show 4095 on plane 32 before and after
  the runs. A labelled `--plane-alpha 0xC000` run would test it; it was not run.

So the timing holds for two planes scanned out together, but **not** for a working
half-transparent blend. The KVM capture is no colour instrument, so the difference
between (13, 210, 252) and the nominal (0, 192, 255) is not explained here.

## Restore check (runbook step 10)

| Check | Result | Tag |
|---|---|---|
| `display-state.sh compare before.txt after.txt` | `compare-exit=0`, match (`compare.txt`) | observed 2026-12-30 |
| DRM holders after | `HOLDER none`, as before (`holders-after.txt`) | observed 2026-12-30 |
| Plane 32 after the runs | **`zpos` 1, was 2**; the only difference in the whole `props` dump (`props-after-runs.txt`) | observed 2026-12-30 |
| Plane 32 put back | `zpos` set to 2 with `restore-zpos.py`: `RESTORED plane=32 prop=34 (zpos) value=2` (`restore-zpos.txt`) | observed 2026-12-30 |
| Whole `props` dump after that | `diff props-before.txt props-after.txt` is empty, `diff-exit=0` (`props-diff.txt`) | observed 2026-12-30 |
| `m2scene` left | none: `pgrep -x m2scene` found nothing (`pgrep-m2scene.txt`) | observed 2026-12-30 |
| Session directory under `/tmp` | removed (`session-removed.txt`) | observed 2026-12-30 |
| `keyhole` | still `Exited (1)`, unit inactive, not touched (`keyhole-after.txt`) | observed 2026-12-30 |
| Panel | black again, as before the runs (`kvm-captures.txt`) | observed 2026-12-30 |

The driver keeps `zpos` after the client exits, as its source suggests
([sl1680-yuv-overlay-source.md](../sl1680-yuv-overlay-source.md) §6). No package or
module was installed, no unit was stopped and the board was not rebooted.

## Not measured

- The default scene and `YUYV`: no figure (refused, and not run).
- A half-transparent NV12 layer on this board: not measured.
- End-to-end latency to light: not measured.
- Bandwidth: not available (no instrument on the farm;
  [docs/board-power-bandwidth-options.md](../board-power-bandwidth-options.md)).
- Power: not available (no instrument on the farm; same page).

## Raw logs

In [sl1680-luna-metrics-2026-12-30/](sl1680-luna-metrics-2026-12-30/): `default/`,
`variant/` and `variant-cpu/` hold per run the `.log`, `.proc` and `.hwm` files and
the converter outputs (`.check.txt`, `.metrics.txt`, `.extra.txt`, `.interval.txt`,
and `.err` files with stderr and exit status; an empty `.metrics.txt` is what a
variant gives). The two variant directories also hold `summary.txt`,
`summary-figures.txt` and `commit-to-latched.txt`. The other files are named above.
