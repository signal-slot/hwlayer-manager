# Board metrics: Toradex Luna SL1680 (sl1680-luna), 2026-12-29

> **Non-milestone figures.** These figures sit outside the milestones. They
> say nothing about M1, M2 or M3. They are a board-side look at the
> performance metrics of [docs/board-metrics.md](../board-metrics.md) (open
> issue X-04) on one idle board and prove no milestone criterion.

**Result (observed 2026-12-29):** the board refuses the scene. In all three
runs `m2scene --profile generic` became DRM master, and the planner refused
frame 0 before any commit:

```text
VERDICT m2scene: FAIL frame 0: plan.no_plane layer=1 reasons=0x413
```

The `--plane-alpha 0xffff` variant was run because `reasons` contains `0x10`.
It was refused too, with `reasons=0x403`. Only one plane on the HDMI CRTC takes
RGB, and the scene needs two (see "Why the scene is refused"). No frame was
committed, so there is no latency, late-frame, CPU or RSS figure for this
board: each is not measured (2026-12-29).

Raw files: [sl1680-luna-metrics-2026-12-29/](sl1680-luna-metrics-2026-12-29/).
Board address, host name, serial and UART path are left out.

## Setup

| Item | Value | Tag |
|---|---|---|
| Date | 2026-12-29, 13:04 to 13:06 UTC; the board clock agreed with the build host to within a few seconds | observed 2026-12-29 |
| Board, SoC | Toradex Luna SL1680, Synaptics SL1680 (4x Cortex-A73), Common Torizon OS | observed 2026-12-29 (OS name and SoC as in [platform-capabilities.md](../platform-capabilities.md#synaptics-sl1680-luna)) |
| Kernel | `6.12.11` (`uname -r`, `drm-info.txt` and the log's `KERNEL` line) | observed 2026-12-29 |
| DRM driver | `synaptics` 1.0.0 on `/dev/dri/card0`; `card1` is the GPU (`pvrsrvkm`), no connector listed | observed 2026-12-29 |
| Connector | `HDMI-A-1` connected and enabled; `DSI-1` disconnected (`drm-info.txt`) | observed 2026-12-29 |
| Mode | `MODE 1920x1080@60.000Hz output 0 (crtc 45)` (log `MODE` line) | observed 2026-12-29 |
| Refresh period used | 16667 µs (`--refresh-us 16667`, `--refresh-hz 60`): 1e6 / 60.000 Hz from the `MODE` line. It was passed to the converters, but no figure depends on it because no frame latched | inferred 2026-12-29 (from the MODE line observed 2026-12-29) |
| Display before the run | no DRM holder found (`holders-before.txt`; root processes are not readable), no active display unit (`detect.txt` is empty), panel black, plane 40 on CRTC 45 with fb 51 | observed 2026-12-29 |
| `keyhole` | container `Exited (1)` since three days, `keyhole-app.service` inactive and disabled; it held nothing and was not touched | observed 2026-12-29 |
| Load before | load average 0.13, 0.06, 0.06, up 4 days | observed 2026-12-29 |
| CPU context | `schedutil` on four cores, each at 2100000 kHz when read (min 800000, max 2100000), `bsm_thermal` 37.0 °C (`context.txt`); context, not figures | observed 2026-12-29 |

Guarded mode (`-g`) was not used: `display-guard.sh detect` listed no unit
(observed 2026-12-29). Nothing was stopped, so there is no `restore.log`.

## Commands

Build at commit `f6f13bdd01a47f9b8a805e8bf26f56a9fba01aa5`:

    cargo run --locked -p composition-drm --example m2scene -- --dry-run   # rehearsal only, VERDICT m2scene: DONE dry run
    scripts/cross-aarch64.sh --locked -p composition-drm --example m2scene
    scripts/cross-aarch64.sh --locked -p composition-drm --example props

`toolchain: rustup, target: aarch64-unknown-linux-musl, rustc 1.100.1 (20ddd0171 2026-11-25)`;
`file` said `ELF 64-bit LSB executable, ARM aarch64, statically linked`.
sha256, the same on the host and on the board (observed 2026-12-29):

    858c8ab938925612d80c41fb0d7eb3f5fdf9b0825c6333b17c7cab3f6d3890bb  m2scene
    a9a6b034b950e5b4038b5f77bb6b2b487b59bbfff964396bcfb5095a16e2d7cb  props

On the board, in one `mktemp -d` directory under `/tmp`. `sampler.sh` is the
unchanged adapter of
`3ec4792b:docs/observed/rk3588-metrics-2026-12-13/sampler.sh`; `props` only
reads.

    sh display-state.sh snapshot > before.txt
    sh drm-holders.sh > holders-before.txt
    sh drm-info.sh > drm-info.txt
    sh display-guard.sh detect > detect.txt
    sh cpu-clock-context.sh > context.txt
    ./props /dev/dri/card0 > props-before.txt
    sh board-metrics-run.sh -b ./m2scene -o runs -s ./sampler.sh -- --device /dev/dri/card0
    sh board-metrics-run.sh -b ./m2scene -o variant -s ./sampler.sh -- --device /dev/dri/card0 --plane-alpha 0xffff
    ./props /dev/dri/card0 > props-after.txt
    sh display-state.sh snapshot > after.txt
    sh drm-holders.sh > holders-after.txt
    sh display-state.sh compare before.txt after.txt > compare.txt

Both runner calls were detached with `nohup setsid`, and their exit status was
appended to `summary.txt`.

How N was chosen: the number of runs was chosen as three runs of 300 frames,
the minimum the runbook sets (read from source); no run was dropped or added.

## Scene result

`summary.txt`, as written (observed 2026-12-29):

```text
run 1: exit 1
run 2: exit 1
run 3: exit 1
exit=1
```

`RESULT` and `VERDICT` were the same in each of the three logs
(observed 2026-12-29):

```text
RESULT frames=300 committed=0 latched=0 dropped=0 timeouts=0
VERDICT m2scene: FAIL frame 0: plan.no_plane layer=1 reasons=0x413
```

### Why the scene is refused

Both layers are linear AR24 at 1:1 scale: `base` is 1920x1080, `top` (layer 1)
is 640x360 with plane alpha `0x8000`. `reasons` is the union of what each plane
says against layer 1 (read from source: `RejectReasons` and
`later_layers_have_a_plane` in
[planner.rs](../../crates/composition-core/src/planner.rs)).
`0x413` = `OUTPUT` 0x1 + `FORMAT` 0x2 + `ALPHA` 0x10 + `IN_USE` 0x400.
Plane facts are from `props-before.txt`; the split per plane is inferred, as the
log prints only the union.

| Plane | What it offers | Bits against `top` | Tag |
|---|---|---|---|
| 40, Primary | CRTC 45 (HDMI); XR24 AR24 XB24 AB24; `alpha` 0..=8191 | `IN_USE` 0x400: it is the only plane that can take `base` | observed 2026-12-29 (plane), inferred 2026-12-29 (bits) |
| 32, Overlay | CRTC 45 (HDMI); NV12 NV21 UYVY VYUY YUYV YVYU, no RGB; `alpha` 0..=8191 | `FORMAT` 0x2 | observed 2026-12-29 (plane), inferred 2026-12-29 (bits) |
| 37, Primary | CRTC 46 (DSI, disconnected) only; RGB, NV12 and NV21; no `alpha` property | `OUTPUT` 0x1, `ALPHA` 0x10 | observed 2026-12-29 (plane), inferred 2026-12-29 (bits) |

The `0x10` bit therefore comes from plane 37, which cannot reach HDMI anyway.
The 13-bit `alpha` range of planes 32 and 40 is not a cause: the backend
accepts any range and scales to its maximum (read from source:
[lib.rs](../../crates/composition-drm/src/lib.rs)). The refusal is the
planner's; no atomic commit was sent (inferred 2026-12-29, from `committed=0`
and the single `validate` event in each log).

## Per-run figures

| Run | exit | committed | latched | dropped | timeouts | refused `validate` dur (µs) | M-2a, X-1, late frames | CPU, RSS | Tag |
|---|---|---|---|---|---|---|---|---|---|
| run-1 | 1 | 0 | 0 | 0 | 0 | 11.639 | not measured | not measured | observed 2026-12-29 |
| run-2 | 1 | 0 | 0 | 0 | 0 | 12.119 | not measured | not measured | observed 2026-12-29 |
| run-3 | 1 | 0 | 0 | 0 | 0 | 12.959 | not measured | not measured | observed 2026-12-29 |

`dropped=0` and `timeouts=0` mean only that nothing was committed; they are not
a result about dropped frames. The same holds for `M-6.violations` 0, the one
`METRIC` line `trace-to-metrics.py` printed per run.

The other converters had no input (observed 2026-12-29):
`check-cetrace-log.sh` printed `only 0 latched events, need at least 300`,
`trace-extra-metrics.py` `no latched event in the log` and
`frame-interval-metrics.py` `fewer than 2 latched events on one output`; their
outputs are kept. The RK3588 `summarise.py` stopped with `no median for empty
data`, so there is no `summary-figures.txt`. The `M-5.plane` line that
`metrics-summary.py` rejects did not occur, so no edited copies were needed.

CPU and RSS: `m2scene` had already exited when the sampler looked for it. Each
`.proc` file holds only the adapter's header with an empty `comm=`, and the
`.hwm` files are empty.

## Median and spread

Median of the three runs, min to max, spread = max - min.

| Figure | median (min–max) | spread | Tag |
|---|---|---|---|
| committed / latched | 0 / 0 in every run | 0 | observed 2026-12-29 |
| refused `validate` dur, µs (one call per run; not an X-04 metric) | 12.119 (11.639–12.959) | 1.320 | observed 2026-12-29 |
| M-2a commit to latched | not measured: the scene was refused | - | not measured 2026-12-29 |
| X-1 latched to released | not measured: the scene was refused | - | not measured 2026-12-29 |
| M-3 late frames | not measured: the scene was refused | - | not measured 2026-12-29 |
| dropped / timeouts | not measured: nothing was committed | - | not measured 2026-12-29 |
| M-4 CPU time and share | not measured: the process ended before the first sample | - | not measured 2026-12-29 |
| M-7 RSS | not measured: the process ended before the first sample | - | not measured 2026-12-29 |

## Variant

VARIANT: plane-alpha `0xffff` (runbook step 6), three runs into `variant/`.
This is not the scene. `variant/summary.txt` reads `run 1: exit 1`,
`run 2: exit 1`, `run 3: exit 1`, `exit=1`, and each log ends with
(observed 2026-12-29):

```text
RESULT frames=300 committed=0 latched=0 dropped=0 timeouts=0
VERDICT m2scene: FAIL frame 0: plan.no_plane layer=1 reasons=0x403
```

With an opaque plane alpha the `ALPHA` bit is gone; `OUTPUT`, `FORMAT` and
`IN_USE` remain, which fits the table above (inferred 2026-12-29). There are no
variant figures.

The adapter always writes its `.hwm` files into `runs/`, so the variant runs
rewrote `runs/run-K.hwm`. No data was lost: a listing between the two sets shows
them at 0 bytes already (observed 2026-12-29).

## Picture

No picture of the scene: it was never on the panel, so no longer run was made
and `camera-check.py` was not run. One KVM screenshot before the runs and one
after the session directory was removed were both black at 1920x1080, as on
2026-12-26 (observed 2026-12-29). They are not kept in the raw files.

## Restore check (runbook step 10)

| Check | Result | Tag |
|---|---|---|
| `display-state.sh compare before.txt after.txt` | exit 0, match (`compare.txt`) | observed 2026-12-29 |
| DRM holders after | `HOLDER none`, as before (`holders-after.txt`) | observed 2026-12-29 |
| Plane 32 | zpos 2, alpha 4095 before and after | observed 2026-12-29 |
| Plane 37 | zpos 1, no `alpha` property, before and after | observed 2026-12-29 |
| Plane 40 | zpos 0, alpha 8191, CRTC 45, fb 51 before and after | observed 2026-12-29 |
| Whole `props` dump | `diff props-before.txt props-after.txt` is empty (`props-diff.txt`); nothing had to be put back | observed 2026-12-29 |
| `m2scene` left | none: `pgrep -x m2scene` found nothing (`pgrep-m2scene.txt`) | observed 2026-12-29 |
| Session directory under `/tmp` | removed after the copy back, confirmed with `ls` | observed 2026-12-29 |
| `keyhole` | still `Exited (1)`, not started, stopped or changed | observed 2026-12-29 |

## Not measured

- Commit to latched, latched to released, late frames, dropped frames,
  timeouts, CPU and RSS: not measured, the scene was refused.
- End-to-end latency to light: not measured.
- Bandwidth: not available (no instrument on the farm;
  [docs/board-power-bandwidth-options.md](../board-power-bandwidth-options.md)).
- Power: not available (no instrument on the farm; same page).

## Raw logs

In [sl1680-luna-metrics-2026-12-29/](sl1680-luna-metrics-2026-12-29/):
`runs/` and `variant/` hold per run `run-K.log`, `run-K.proc`, `run-K.check.txt`,
`run-K.metrics.txt`, `run-K.extra.txt` and `run-K.interval.txt` (the last line
`exit=N` of the check, extra and interval files was added on the host), and
`runs/` also `run-K.hwm`. At the top: `summary.txt` (from `runs/`),
`metrics-table.txt`, `metrics-summary.txt`, `before.txt`, `after.txt`,
`compare.txt`, `holders-before.txt`, `holders-after.txt`, `detect.txt`,
`drm-info.txt`, `context.txt`, `props-before.txt`, `props-after.txt`,
`props-diff.txt`, `pgrep-m2scene.txt` and `sampler.sh`.
