# RK3588 text for X-04 and board-metrics (2026-11-29)

This is the text to add for RK3588 to the X-04 row of `docs/open-issues.md` and to the 'Board figures (non-milestone)' section of `docs/board-metrics.md`, kept here instead of edited in because other plans own those files. Figures come from [the page](../rk3588-metrics-2026-11-29.md) (observed 2026-11-29).

**Outside the milestones.** These figures are outside the milestones and say nothing about M1, M2 or M3.

The links inside the two texts below are relative to `docs/`, as they must be in those files, so they are kept in fenced blocks.

## Text (a): X-04 row of docs/open-issues.md

```text
The first board-side SoW §10 figures on the FriendlyElec NanoPC-T6 (RK3588, rockchip-drm VOP2, 1920x1080@60) were taken on 2026-11-29 with `m2scene --profile generic`: three runs of 300 frames (a run of 1800 and a run of 6000 frames were added for the KVM picture), and the default scene was accepted, so no `--plane-alpha` variant was needed ([page](observed/rk3588-metrics-2026-11-29.md)). Over runs 1-3 the median frame interval (M-1) is 16.665 ms; dropped is 0 and timeouts is 0 in every run. These figures are outside the milestones and say nothing about M1, M2 or M3; bandwidth and power are not available on the farm.
```

## Text (b): 'Board figures (non-milestone)' in docs/board-metrics.md

```text
- RK3588, FriendlyElec NanoPC-T6, observed 2026-11-29 ([page](observed/rk3588-metrics-2026-11-29.md)). Non-milestone: these figures say nothing about M1, M2 or M3.
- Kernel `6.18.55-current-rockchip64`; driver `rockchip-drm`; HDMI-A-1 1920x1080@60.000 Hz, period 16667 us.
- Scene: default `--profile generic`, accepted, no `--plane-alpha` variant. Runs 1-3: 3 x 300 frames (median, min-max); two longer runs (1800 and 6000 frames) are on the page.
- Frame interval M-1 median 16.665 ms (16.665-16.666); M-1 max 16.763 ms (16.738-16.773).
- Commit to latched, M-2a: median 16.219 ms (16.204-16.321); p95 16.490 ms (16.483-16.546); max 16.522 ms (16.517-16.572).
- Dropped 0 (0-0); timeouts 0 (0-0); M-1 outliers 0 and M-3 late 0. CPU time per frame (user+sys, 10 ms ticks): 0.433 ms (0.333-0.467); peak RSS (VmHWM): 8640 kB (8640-8640).
- Bandwidth and power: not available on the farm. Latch-to-light: not measured.
```
