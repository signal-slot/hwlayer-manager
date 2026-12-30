# Board metrics: method

**These board figures are non-milestone: they sit outside the milestones and say nothing about M1, M2 or M3.**
They are not pass or fail criteria of any milestone, they do
not replace or pre-fill a cell of `docs/m2-comparison-plan.md` §3, and they
are not the M3 AM62P regression. M1 figures belong in
`docs/m1-imx95-report.md`; the M2 same-scene Linux and Zephyr comparison has
its own plan (`docs/m2-comparison-plan.md`).

This page is the **method**, plus one comparison section ("Board figures
(non-milestone)") that copies dated figures from the observed pages. Every claim is tagged **read from source** (code, scripts or docs of
this repository) or **inferred**, as in `docs/platform-capabilities.md`. The
per-board pages under `docs/platform-capabilities.md` carry the figures, each with its date.
The step-by-step session procedure is `docs/board-metrics-runbook.md`; what
median and spread over three runs can say is in
`docs/board-metrics-statistics.md`.

## Why this page exists

SoW §10 asks for performance metrics; `docs/open-issues.md` X-04 records that
only the host plane assignment time exists (`docs/host-metrics.md`) and that
time to latch, latency, dropped and late frames, CPU, memory, bandwidth and
power are not measured in any committed doc (read from source). This page
fixes how the first board-side figures are taken on idle non-NXP Linux DRM
boards (Raspberry Pi 5 BCM2712, reTerminal CM4 BCM2711, Raspberry Pi 4
BCM2711, STM32MP257F-DK), so that every board page uses the same definitions.

## The scene and the log (read from source)

`crates/composition-drm/examples/m2scene.rs` runs a fixed two-layer scene
(`docs/m2-linux-scene.md`) on any DRM device with `--profile generic`
(options and exit codes: `docs/m2scene-options.md`). Per frame it does
`validate`, a `NONBLOCK | PAGE_FLIP_EVENT` commit, and a wait of at most 1 s
for that submission's page-flip event. At the end it commits an empty frame
so the last buffers come back. It prints:

- `RUN`, `DEVICE`, `KERNEL`, `DRIVER`, `MODE` and `SCENE` lines;
- `CETRACE v=1` lines (`docs/trace-format.md`): `validate`, `commit`,
  `latched`, `released`. `t` and `at` are `CLOCK_MONOTONIC` nanoseconds;
  `latched` also carries `tev`, the page-flip event's vblank time
  (`docs/drm-flip-event-timestamp-source.md`), and `vseq`; `validate` and
  `commit` carry `dur`;
- `RESULT frames=N committed=C latched=L dropped=D timeouts=T`, where
  `committed` counts every commit, the final empty one included, so a
  300-frame run can show 301.

What `m2scene` does not provide for a metric is listed as findings in
`docs/m2scene-metric-gaps.md`; this page does not change `m2scene`.

## Metrics

Ids are those of `docs/m2-comparison-plan.md` §3 where one exists, or of
the script that prints them. A metric that cannot be derived is reported as
"not measured" or "not available", never estimated.

### (a) Commit to latched, M-2a (read from source)

`scripts/trace-to-metrics.py` takes the time `t` of a `commit result=ok`
line and the latch time of the `latched` line with the same `(out, sub)`.
The latch time is `tev` when the line has it, otherwise `t`. It prints
`M-2a.median`, `M-2a.p95` (nearest rank) and `M-2a.max`, in ms
(`scripts/trace-to-metrics-README.md`). `t` of the commit line is taken when
the sink records the entry, after the commit call returned, so the figure is
"commit call returned to vblank time of the flip event"
(`docs/drm-nonblock-commit-path-source.md`). It is not the commit call's own
duration (that is the `dur` field of the line).

### (b) Latched to released (read from source)

`scripts/trace-extra-metrics.py` pairs each `released` line with the
`latched` line of the same `sub=` (`docs/trace-format.md` §3.4) and takes the
`released` time `t` minus the latch time of that frame (`tev` when present,
else `t`). It prints `X-1.count`, `X-1.unreleased`, `X-1.median`, `X-1.p95`
and `X-1.max` in ms (`scripts/trace-extra-metrics-README.md`). A `released`
with `sub=-` (device loss) is ignored. Because the scene gives the previous
buffer back when the next frame latches, this figure is roughly one latch
interval plus the delay from the event time to the release bookkeeping
(inferred from that README). It is not a time read from the hardware, and
the last frame of a run normally has no release.

### (c) Late frames, M-3.late (read from source)

A frame is late when the interval between its latch time and the previous
latch time of the same output (M-1) is above **1.5 refresh periods**.
`trace-to-metrics.py --refresh-us N` prints `M-3.late` with that threshold
(and `M-1.outliers`, intervals more than half a period from `N`).
`scripts/frame-interval-metrics.py --refresh-hz HZ` counts the same with
`--late-factor` defaulting to 1.5; a page that uses another factor says so.
The period comes from the connector mode (the log's `MODE` line or
`scripts/drm-info.sh`), derived as in `docs/drm-refresh-period-source.md`.
Whether it is the panel's real refresh is the caller's claim; neither script
checks it. A board page states the period it used.

### (d) Dropped frames and timeouts, M-3 (read from source)

From the `RESULT` line, and in agreement `M-3.dropped` and `M-3.timeouts` of
`trace-to-metrics.py`. `latched + dropped` should equal `committed`.
`m2scene` waits for each flip, so a drop is not expected in this scene, and a
timeout means a submission was not latched within 1 s (`m2scene` then exits
1). A non-zero value is reported as it is.

### (e) CPU time (read from source, inferred)

`scripts/proc-sample.sh -p PID [-i INTERVAL_S] [-n MAX_SAMPLES] [-l LABEL]`
samples the `m2scene` PID from `/proc` (`scripts/proc-sample-README.md`).
Per sample it prints `cpu_utime_ticks`, `cpu_stime_ticks` (fields 14 and 15
of `/proc/PID/stat`) and `rss_kib`; at the end `cpu_total_ms`, the user plus
system CPU of the sampled window, after a `# date:` and a `RUN` line with
`clk_tck`. The figure covers the `m2scene` process only, not the display
controller, the kernel's work for other tasks or child processes. Its
resolution is one clock tick and one sample interval
(`docs/proc-cpu-rss-resolution-source.md`). CPU over wall time, if a page
quotes it, includes start-up, planning and buffer fill, not only the submit
path (inferred). `scripts/cpu-clock-context.sh` records governor, frequency
and temperature as context; it is not a CPU figure.

### (f) Memory, RSS (read from source, inferred)

`rss_kib` is `VmRSS` of `/proc/PID/status`; `rss_max_kib` is the largest
sample, so a peak between two samples is missed. It is the resident memory
of the process, counted in full for shared pages (RSS, not PSS). It does
**not** include scanout buffers in CMA or GEM memory outside the process's
resident set (read from source, `scripts/proc-sample-README.md`). A page that
wants the buffers' size computes it from the `SCENE` lines and labels it as
computed (inferred).

### (g) End-to-end latency, ready buffer to light: not measured

There is no instrument for it. The KVM capture lags the HDMI output by
seconds (`docs/linux-board-scenarios.md`, `docs/camera-check-boards.md`) and
is a picture check, not a latency instrument (read from source). M-2b is
likewise not available from software (`docs/m2-comparison-plan.md` §4.3).

### (h) Bandwidth and power: not available

Bandwidth and power are "not available": the farm has no instrument for
memory bandwidth or power. Every board page reports both as "not available",
not as zero and not as an estimate. What a future figure would need is in
`docs/board-power-bandwidth-options.md` (read from source).

## Run protocol (read from source)

Each board session runs with the board idle and leaves its display stack as
it found it. The commands and their order are in
`docs/board-metrics-runbook.md`; the rules are:

1. **Build** on the host with `scripts/cross-aarch64.sh`
   (`scripts/cross-aarch64-README.md`) and record the commit.
2. **Record the setup** before the run: kernel, DRM driver, connector, mode
   and refresh (`scripts/drm-info.sh`), what held the display
   (`scripts/drm-holders.sh`) and a display-stack snapshot
   (`scripts/display-state.sh`).
3. **Run** `m2scene --profile generic` with **at least 300 frames**, **three (read from source)
   repeats**, each with `proc-sample.sh` on its PID.
   `scripts/board-metrics-run.sh` does this with a bound per run (defaults: 3
   repeats, 300 frames, 120 s) and writes `run-k.log` (with `# date:`) and (read from source)
   `run-k.proc` per run (`scripts/board-metrics-run-README.md`). Every log
   needs a `# date:` line; `trace-to-metrics.py` refuses a log without one.
   `scripts/check-cetrace-log.sh` checks a log is complete enough.
4. **Convert** on the host: `trace-to-metrics.py --refresh-us N`,
   `trace-extra-metrics.py` and, if used, `frame-interval-metrics.py`, per
   run.
5. **Summarise**: give every run's figures, then the **median** and the
   **spread** (min to max) over the runs, with `scripts/metrics-summary.py`.
   A single bad run is listed, not averaged away.
6. **Picture**: take **one KVM picture** while the scene is held and judge it
   with `scripts/camera-check.py --panel full --rotation 0`, with the
   expectation from `scripts/m2scene-expect.py` (`docs/kvm-picture-check.md`).
   The picture says only that the scene is on the panel; it adds no timing. A
   board with no KVM records the picture as "not available".
7. **Restore** the display stack to how it was found, compare with the
   snapshot from step 2, and say so on the page.

### The board refuses the scene

If validation fails, for example `plan.no_plane` with `reasons=0x10` (the
plane has no plane alpha property), the page reports that as the result of
the scene. It may then re-run with `--plane-alpha 0xffff`
(`docs/m2scene-plane-alpha-variant.md`). That run is a **variant**, not the
scene: `m2scene` adds `alpha=0xffff` to its `RUN` line,
`trace-to-metrics.py` prints nothing for such a log,
`trace-extra-metrics.py --variant plane-alpha` and `metrics-summary.py`
label it as a variant. Its figures are marked as variant wherever they
appear and are never mixed with scene figures.

### Not DRM master (exit 2) (read from source)

`m2scene` exits 2 when it cannot become DRM master (exit 2 also covers usage
errors and an unopenable device; the `VERDICT` line says which). Without the
guarded mode, not being master is the result: the page reports it with the
log line and the holder if known, and the session never stops, signals or
restarts another process to become master.

The guarded mode is opt-in and off by default (flag `-g STATEFILE` of
`scripts/board-metrics-run.sh`, read from source of the plan's interface;
`docs/board-metrics-runbook.md` hard rule 1 allows it and nothing else).
With it, the session stops only the display units listed in `CANDIDATES` of
`scripts/display-guard.sh` (`scripts/display-guard-README.md`), runs `m2scene`
for all repeats, restores the units and checks them with `systemctl
is-active`. The result of each unit goes to `OUTDIR/restore.log`. A failed
restore makes the runner exit 70. A failed restore is a finding, not a
detail: the page records it, and records the recovery of the board over its
console or reset.

Even guarded, the session never kills or signals another process, never
loads `vkms`, and never touches udev or seat configuration. Guarded sessions have
since been observed (observed 2026-12-14 and 2026-12-29, pages in the Board
figures table below); this section itself describes script behaviour read from
source.

## What an observed page holds (read from source)

One page per board and session, `docs/observed/<soc>-metrics-<date>.md`
(the real date of the session), with the raw logs in the directory
`docs/observed/<soc>-metrics-<date>/` next to it.
`scripts/metrics-page-skeleton.sh` writes a dated skeleton;
`scripts/check-metrics-page.sh`, `scripts/check-observed-metrics-layout.sh`
and `scripts/check-non-milestone.sh` check it mechanically. The page holds:

- the non-milestone statement (one line naming M1, M2 and M3);
- the session date, carried by the evidence tag of every figure;
- board and SoC, kernel, DRM driver, connector, mode and refresh period used;
- what held the display before the run, and how the stack was restored;
- for a guarded session (exit 2 section above): `restore.log` in the log
  directory, and the ssh confirmation, dated, that the display server is
  active again after the session;
- the commit of the build and the exact run and conversion commands;
- per run: (a) to (f) above and the `RESULT` counts;
- the median and spread over the runs for each figure;
- the camera-check result of the KVM picture, or "not available";
- a refused scene, a variant run (marked variant) or an exit 2, if any;
- what was not measured: at least (g), and (h) as "not available".

Raw logs are scrubbed of board addresses, host names, serials and UART paths
before commit (`docs/board-raw-log-hygiene.md`).

## Board figures (non-milestone)

**These figures sit outside the milestones and say nothing about M1, M2 or
M3.** They are idle-board figures of the fixed two-layer `m2scene` scene with
`--profile generic`, copied from the observed pages below (median and spread
over three runs of each page; spread is max minus min). Nothing is recomputed
here except where a line says so. Each cell carries its page's date.
Bandwidth and power: **not available** (no instrument on the farm).
End-to-end latency: not measured.

| Board | Page | Date | Scene |
| --- | --- | --- | --- |
| Raspberry Pi 5, BCM2712, vc4 | [bcm2712-metrics-2026-11-29](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5) | observed 2026-11-29 | default scene (accepted; no `--plane-alpha` variant run) |
| reTerminal, CM4 BCM2711, vc4 | [bcm2711-cm4-metrics-2026-11-28](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal) | observed 2026-11-28 | default scene (accepted; no `--plane-alpha` variant run), HDMI and DSI |
| STM32MP257F-DK, LTDC | [stm32mp257-metrics-2026-11-30](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-30 | none: `m2scene` exited 2 before the first frame |
| Raspberry Pi 4 "elegance", BCM2711, vc4 | [bcm2711-rpi4-metrics-2026-11-29](platform-capabilities.md#bcm2711-raspberry-pi-4-observed-2026-11-28-2026-11-29-and-2026-12-03) | observed 2026-11-29 | default scene (accepted; no `--plane-alpha` variant run); no picture (no KVM on this board) |
| NanoPC-T6, RK3588, rockchip VOP2 | [rk3588-metrics-2026-12-13](observed/rk3588-metrics-2026-12-13.md) | observed 2026-12-13 | default scene (accepted; no `--plane-alpha` variant run); KVM stills of an unmeasured run camera-check PASS; re-run of 2026-11-29 with a comparison; portability evidence only |
| reTerminal, CM4 BCM2711, vc4 | [bcm2711-cm4-metrics-2026-12-21](observed/bcm2711-cm4-metrics-2026-12-21.md) | observed 2026-12-21 | default scene (accepted; no `--plane-alpha` variant run), HDMI and DSI, 3 x 600 frames each; ssh only, no picture; second round after 2026-11-28 |
| Raspberry Pi 4 "elegance", BCM2711, vc4 | [bcm2711-rpi4-metrics-2026-12-21](observed/bcm2711-rpi4-metrics-2026-12-21.md) | observed 2026-12-21 | default scene (accepted; no `--plane-alpha` variant run), 3 x 300 frames; no picture (no KVM on this board); second round after 2026-11-29 |
| Raspberry Pi 5, BCM2712, vc4 | [bcm2712-metrics-2026-12-21](observed/bcm2712-metrics-2026-12-21.md) | observed 2026-12-21 | default scene (accepted; no `--plane-alpha` variant run), 3 x 300 frames; ssh only, no picture (KVM not available for the session); second round after 2026-11-29 |
| STM32MP257F-DK, LTDC | [stm32mp257-metrics-2026-12-14](observed/stm32mp257-metrics-2026-12-14.md) | observed 2026-12-14 | default scene (accepted; no `--plane-alpha` variant run), guarded, 3 x 300 frames; no picture: not available (no KVM in the lease) |
| OK3572-C, RK3572, rockchip | [rk3572-ok3572-c-metrics-2026-12-14](observed/rk3572-ok3572-c-metrics-2026-12-14.md) | observed 2026-12-14 | default scene (accepted; no `--plane-alpha` variant run), guarded, 3 x 300 frames; no picture: not available (no KVM picture in the lease) |
| STM32MP257F-DK, LTDC | [stm32mp257-stm32mp257f-dk-metrics-2026-12-29](observed/stm32mp257-stm32mp257f-dk-metrics-2026-12-29.md) | observed 2026-12-29 | default scene (accepted; no `--plane-alpha` variant run), guarded, 3 x 300 frames; KVM capture of an unmeasured run camera-check PASS; second round after 2026-12-14 |
| OK3572-C, RK3572, rockchip | [rk3572-ok3572-c-metrics-2026-12-29](observed/rk3572-ok3572-c-metrics-2026-12-29.md) | observed 2026-12-29 | default scene (accepted; no `--plane-alpha` variant run), guarded, 3 x 300 frames; KVM capture of an unmeasured run camera-check PASS; second round after 2026-12-14 |
| NanoPC-T6, RK3588, rockchip VOP2 | [rk3588-nanopc-t6-metrics-2026-12-29](observed/rk3588-nanopc-t6-metrics-2026-12-29.md) | observed 2026-12-29 | default scene (accepted; no `--plane-alpha` variant run), unguarded, 3 x 300 frames; KVM still of an unmeasured run camera-check PASS; next round after 2026-12-13; portability evidence only |
| Luna SL1680, synaptics | [sl1680-luna-metrics-2026-12-29](observed/sl1680-luna-metrics-2026-12-29.md) | observed 2026-12-29 | default scene refused, `plan.no_plane layer=1 reasons=0x413`, unguarded; the `--plane-alpha 0xffff` variant was refused too (`reasons=0x403`); picture: not available |
| Luna SL1680, synaptics: YUV variant (top layer NV12) | [sl1680-luna-metrics-2026-12-30](observed/sl1680-luna-metrics-2026-12-30.md) | observed 2026-12-30 | **YUV variant (top layer NV12), not like-for-like with the RGB boards**: accepted, unguarded, 3 x 300 frames; default scene refused again (`reasons=0x413`); KVM capture of an unmeasured run camera-check **FAIL**: the top layer is opaque instead of half transparent |
| i.MX 8M Nano EVK | [imx8mn-nano-evk-metrics-2026-12-29](observed/imx8mn-nano-evk-metrics-2026-12-29.md) | observed 2026-12-29 | not run (board in use by another program): neither accepted nor refused; picture: not available |
| NanoPC-T6-2, RK3588 | [rk3588-nanopc-t6-metrics-2026-12-29](observed/rk3588-nanopc-t6-metrics-2026-12-29.md), section 9 | observed 2026-12-29 | not run: no connected output (`HDMI-A-1` and `HDMI-A-2` disconnected); picture: not available |

### Setup per board

| Board | Kernel | Driver | Mode and refresh | Tag |
| --- | --- | --- | --- | --- |
| Raspberry Pi 5 | `6.18.50+rpt-rpi-2712` | `vc4` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us | observed 2026-11-29 |
| reTerminal HDMI | `6.12.47+rpt-rpi-v8` | `vc4` | HDMI-A-1 640x480@75.000 Hz, period 13333 us | observed 2026-11-28 |
| reTerminal DSI | `6.12.47+rpt-rpi-v8` | `vc4` | DSI-1 720x1280@60.000 Hz, 16667 us used (measured latch interval 16.734 ms) | observed 2026-11-28 |
| STM32MP257F-DK | `6.6.129` | `stm` | HDMI-A-1 1920x1080@60.000 Hz (period 16666.7 us) read from the kernel state; used by no run | observed 2026-11-30 |
| Raspberry Pi 4 | `6.12.62+rpt-rpi-v8` | `vc4` | HDMI-A-1 1080x1080@60.069 Hz, period 16647 us (the fbcon mode of the attached sink, not a 1920x1080 or 640x480 mode) | observed 2026-11-29 |
| NanoPC-T6 | `6.18.55-current-rockchip64` (build of 2026-10-03) | `rockchip-drm` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us | observed 2026-12-13 |
| reTerminal HDMI (second round) | `6.12.47+rpt-rpi-v8` (same as 2026-11-28) | `vc4` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us (2026-11-28: 640x480@75; the mode changed, cause not known) | observed 2026-12-21 |
| reTerminal DSI (second round) | `6.12.47+rpt-rpi-v8` | `vc4` | DSI-1 720x1280@60.000 Hz, 16667 us used (measured latch interval 16.734 ms, as 2026-11-28) | observed 2026-12-21 |
| Raspberry Pi 4 (second round) | `6.12.62+rpt-rpi-v8` (same as 2026-11-29) | `vc4` | HDMI-A-1 1080x1080@60.069 Hz, period 16647 us (same mode as 2026-11-29) | observed 2026-12-21 |
| Raspberry Pi 5 (second round) | `6.18.50+rpt-rpi-2712` (same as 2026-11-29) | `vc4` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us | observed 2026-12-21 |
| STM32MP257F-DK (2026-12-14) | `6.6.129` | `stm` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us used | observed 2026-12-14 |
| OK3572-C (2026-12-14) | `6.12.58` | `rockchip-drm` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us used | observed 2026-12-14 |
| STM32MP257F-DK (second round) | `6.6.129` (same as 2026-12-14) | `stm` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us used | observed 2026-12-29 |
| OK3572-C (second round) | `6.12.58` (same as 2026-12-14) | `rockchip-drm` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us used | observed 2026-12-29 |
| NanoPC-T6 (next round) | `6.18.55-current-rockchip64` (same as 2026-12-13) | `rockchip-drm` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us used | observed 2026-12-29 |
| Luna SL1680 | `6.12.11` | `synaptics` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us passed to the converters (no figure depends on it) | observed 2026-12-29 |
| Luna SL1680, YUV variant (top layer NV12) | `6.12.11` (same as 2026-12-29) | `synaptics` | HDMI-A-1 1920x1080@60.000 Hz, period 16667 us used | observed 2026-12-30 |
| i.MX 8M Nano EVK | not measured (nothing read from the board's system) | not measured | not measured | not measured 2026-12-29 |

### Figures, median (spread)

Times in ms. CPU time is `utime + stime` at 10 ms clock ticks, RSS is the (inferred)
`VmHWM` high-water mark. Raspberry Pi 5 is runs 1 to 3 of 300 frames (observed 2026-11-29)
([page](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)); reTerminal is three runs of
600 frames per output ([page](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)); Raspberry Pi 4 is three runs of 300 frames at 1080x1080@60.069, so it does not compare directly with the 1920x1080 and 640x480 columns ([page](platform-capabilities.md#bcm2711-raspberry-pi-4-observed-2026-11-28-2026-11-29-and-2026-12-03)).

| Metric | Raspberry Pi 5 (observed 2026-11-29) | reTerminal HDMI (observed 2026-11-28) | reTerminal DSI (observed 2026-11-28) | Raspberry Pi 4 (observed 2026-11-29) | STM32MP257F-DK (observed 2026-11-30) |
| --- | --- | --- | --- | --- | --- |
| Scene | default | default | default | default | not run (exit 2) |
| Commit to latched, M-2a median | 17.171 (0.004) | 13.511 (0.012) | 17.108 (0.047) | 16.801 (0.174) | not measured |
| Latched to released, X-1 | 16.668 (0.001), release `t` minus latched `t`, recomputed 2026-11-30 | 13.347 (0.001), release `t` minus latched `t`, observed 2026-11-28, recomputed 2026-12-08 | 16.747 (0.007), release `t` minus latched `t`, observed 2026-11-28, recomputed 2026-12-08 | 16.256 (0.039), tev-based, not comparable with the other boards, observed 2026-11-29 | not measured |
| Late frames | 0 (0) | 0 (0) | 0 (0) | 0 (0) | not measured |
| Dropped / timeouts | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) | not measured: DRM master held by seatd (for Weston) |
| CPU time, ms | 40 (10) | 270 (10) | 280 (50) | 110 (60) | not measured |
| RSS max, kB | 8944 (16) | 736 (4) | 736 (0) | 732 (4) | not measured |
| Bandwidth | not available | not available | not available | not available | not available |
| Power | not available | not available | not available | not available | not available |

Note on the Latched to released row: two definitions occur, and each cell says which it uses. The current definition is the release line's CLOCK_MONOTONIC `t` minus the `t` of the `latched` line of the same `sub` (see (b) above and `trace-format.md`). The Raspberry Pi 5 (BCM2712 `m2scene` runs, observed 2026-11-29, recomputed 2026-11-30) and the reTerminal HDMI and DSI cells (observed 2026-11-28, recomputed 2026-12-08, medians and ranges as `platform-capabilities.md` states them: 13.346 to 13.347 and 16.741 to 16.748 ms) use it. The earlier Pi 5 figure 16.046 ms and the earlier reTerminal figures -0.445 and -0.655 ms were different, superseded definitions. The Raspberry Pi 4 cell (16.256 ms, observed 2026-11-29) is still the older flip-event (`tev`) based figure and is not comparable with the other boards; the current-definition figure for the Raspberry Pi 4 is 16.653 ms (0.003) in the 2026-12-21 table below ([page](observed/bcm2711-rpi4-metrics-2026-12-21.md)). These figures say nothing about M1, M2 or M3.

The DSI spreads are max minus min of the page's per-run table (M-2a 17.092 to
17.139, X-rel -0.661 to -0.650, CPU 240 to 290 ms), computed here from (observed 2026-11-28)
figures observed 2026-11-28.

NanoPC-T6 (RK3588, VOP2), three runs of 300 frames at 1920x1080@60.000, in its own table so the (observed 2026-12-13)
columns above stay as they are ([page](observed/rk3588-metrics-2026-12-13.md)). These figures say nothing about M1, M2 or M3.

| Metric | NanoPC-T6 (observed 2026-12-13) |
| --- | --- |
| Scene | default |
| Commit to latched, M-2a median | 16.161 (0.281) |
| Latched to released, X-1 | 16.681 (0.009), release `t` minus latched `t` |
| Late frames | 0 (0) |
| Dropped / timeouts | 0 / 0 (0) |
| CPU time, ms | 150 (40) |
| RSS max, kB | 8604 (0) |
| Bandwidth | not available |
| Power | not available |

Second round on the three BCM2711/BCM2712 boards (observed 2026-12-21), in
its own table so the 2026-11 columns above stay as they are. Idle-board checks
were made over ssh before each run (no other session on the boards). Each is
three runs of `m2scene --profile generic`, median (spread), copied from the
pages: reTerminal [page](observed/bcm2711-cm4-metrics-2026-12-21.md) (600
frames per output), Raspberry Pi 4 [page](observed/bcm2711-rpi4-metrics-2026-12-21.md)
(300 frames), Raspberry Pi 5 [page](observed/bcm2712-metrics-2026-12-21.md)
(300 frames). No picture on any of the three. These figures say nothing about
M1, M2 or M3.

| Metric | Raspberry Pi 5 (observed 2026-12-21) | reTerminal HDMI (observed 2026-12-21) | reTerminal DSI (observed 2026-12-21) | Raspberry Pi 4 (observed 2026-12-21) |
| --- | --- | --- | --- | --- |
| Scene | default | default | default | default |
| Commit to latched, M-2a median | 17.236 (0.012) | 16.963 (0.052) | 17.121 (0.002) | 16.747 (0.124) |
| Latched to released, X-1 | 16.668 (0.000), release `t` minus latched `t` | 16.672 (0.004), release `t` minus latched `t` | 16.739 (0.000), release `t` minus latched `t` | 16.653 (0.003), release `t` minus latched `t` (current definition) |
| Late frames | 0 (0) | 0 (0) | 0 (0) | 0 (0) |
| Dropped / timeouts | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) |
| CPU time, ms | 40 (10) | 250 (80) | 230 (10) | 130 (30) |
| RSS max, kB | 8240 (0), `VmHWM` | 696 (0) | 692 (0) | 692 (0) |
| Bandwidth | not available | not available | not available | not available |
| Power | not available | not available | not available | not available |

What changed between the rounds, from each page's own comparison (the
statements are inferred, with three runs and no confidence interval; none is
a finding about M1, M2 or M3):

- **Raspberry Pi 5:** kernel, driver, mode, planes, frame counts, late,
  dropped and timeouts are the same. Commit to latched moved from 17.171 to
  17.236 ms (a shift larger than either round's spread, small against the
  16.667 ms period; no cause investigated). Latch interval and latched to
  released are unchanged. RSS (`VmHWM`) is 8240 against 8944 kB; the build and
  sampler differ, so the cause is not established (inferred 2026-12-21).
- **reTerminal DSI:** same mode and kernel; commit to latched moved by +0.013
  ms, inside the 2026-11-28 spread, so the page does not read it as a change.
  The panel still refreshes at about 59.76 Hz (latch interval 16.734 ms).
- **reTerminal HDMI:** the mode changed from 640x480@75 to 1920x1080@60, so
  the HDMI figures are not like for like and are not a regression. CPU (250
  against 270 ms) and RSS (696 against 736 kB) are lower on a later build and
  another sampler (cause not checked).
- **Raspberry Pi 4:** same kernel and mode; commit to latched 16.747 against
  16.801 ms, inside the spreads. The latched-to-released figure changed
  definition (16.256 ms was tev-based; the page's recomputation of the
  2026-11-29 logs with the current definition is 16.651 ms (0.012), against
  16.653 ms (0.003) now). CPU and RSS use different samplers on the two dates
  and are not strictly comparable. The first latched line precedes its commit
  line in every run (M-6 violations 1, as 2026-11-29).

The Raspberry Pi 4 current-definition latched-to-released figure is therefore
16.653 ms (observed 2026-12-21); the 16.256 ms cell above stays labelled
tev-based. Bandwidth and power remain not available (no instrument on the
farm) and end-to-end latency remains not measured.

The 2026-12-29 round, with the 2026-12-14 first figures of the STM32MP257F-DK
and OK3572-C beside it, in its own table so the columns above stay as they are.
Median (spread) over three runs, copied from the pages: STM32MP257F-DK
[2026-12-14](observed/stm32mp257-metrics-2026-12-14.md) and [2026-12-29](observed/stm32mp257-stm32mp257f-dk-metrics-2026-12-29.md), OK3572-C
[2026-12-14](observed/rk3572-ok3572-c-metrics-2026-12-14.md) and [2026-12-29](observed/rk3572-ok3572-c-metrics-2026-12-29.md), NanoPC-T6
[2026-12-29](observed/rk3588-nanopc-t6-metrics-2026-12-29.md), Luna SL1680 [2026-12-29](observed/sl1680-luna-metrics-2026-12-29.md),
i.MX 8M Nano EVK [2026-12-29](observed/imx8mn-nano-evk-metrics-2026-12-29.md). On the OK3572-C the first
`VmRSS` sample of a run is larger than the later ones; its pages give the
`VmRSS` figures. A board that refused the scene started it and committed no
frame; a board that was not run never started it. These figures say nothing
about M1, M2 or M3.

| Metric | STM32MP257F-DK (observed 2026-12-14) | STM32MP257F-DK (observed 2026-12-29) | OK3572-C (observed 2026-12-14) | OK3572-C (observed 2026-12-29) | NanoPC-T6 (observed 2026-12-29) | Luna SL1680 (observed 2026-12-29) | i.MX 8M Nano EVK (observed 2026-12-29) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Scene | default | default | default | default | default | refused (`plan.no_plane`, `reasons=0x413`) | not run (board in use) |
| Commit to latched, M-2a median | 16.447 (0.077) | 16.399 (0.025) | 16.287 (0.043) | 16.297 (0.047) | 16.166 (0.029) | not measured: scene refused (`plan.no_plane`, `reasons=0x413`) | not measured: not run (board in use) |
| Latched to released, X-1 | 16.691 (0.032), release `t` minus latched `t` | 16.695 (0.036), release `t` minus latched `t` | 16.673 (0.002), release `t` minus latched `t` | 16.672 (0.002), release `t` minus latched `t` | 16.682 (0.001), release `t` minus latched `t` | not measured: scene refused (`plan.no_plane`, `reasons=0x413`) | not measured: not run (board in use) |
| Late frames | 0 (0) | 0 (0) | 0 (0) | 0 (0) | 0 (0) | not measured: scene refused (`plan.no_plane`, `reasons=0x413`) | not measured: not run (board in use) |
| Dropped / timeouts | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) | not measured: scene refused (`plan.no_plane`, `reasons=0x413`) | not measured: not run (board in use) |
| CPU time, ms | 140 (10) | 140 (10) | 120 (10), `cpu_total_ms` | 120 (10), `cpu_total_ms` | 19 (7) ticks of 10 ms; per-run `cpu_total_ms` 130, 190, 170 | not measured: scene refused (`plan.no_plane`, `reasons=0x413`) | not measured: not run (board in use) |
| RSS max, kB | 644 (4), `VmHWM` | 728 (4), `VmHWM` | 8604 (0), `VmHWM` from the second sample on | 8684 (0), `VmHWM` from the second sample on | 8684 (0), `VmHWM` | not measured: scene refused (`plan.no_plane`, `reasons=0x413`) | not measured: not run (board in use) |
| Bandwidth | not available | not available | not available | not available | not available | not available | not available |
| Power | not available | not available | not available | not available | not available | not available | not available |

What changed between the rounds, from each page's own comparison (the
statements are inferred, with three runs and no confidence interval; none is
a finding about M1, M2 or M3):

- **STM32MP257F-DK:** same kernel, mode, planes and frame counts; late, dropped
  and timeouts are 0 in both. Commit to latched median, latched to released and
  CPU time are inside the spreads. Outside them: commit to latched p95 (16.980
  to 16.964 ms), `validate` median (97.8 to 99.9 us), `commit` median (123.7 to
  126.8 us) and RSS (644 to 728 kB). The binary and the state before the run
  differ; the logs show no cause (inferred 2026-12-29).
- **OK3572-C:** same kernel, mode and planes; late, dropped and timeouts are 0
  in both. Commit to latched, latched to released and CPU time overlap. Apart:
  frame interval median (16.667 to 16.666 ms) and maximum (16.676 to 16.683
  ms), `validate` maximum (higher), `commit` p95 (lower), `VmRSS` in the later
  samples (648 to 732 kB) and `VmHWM` (8604 to 8684 kB). The binary differs;
  the logs show no cause (inferred 2026-12-29).
- **NanoPC-T6** (against 2026-12-13): same kernel, mode and planes; late,
  dropped and timeouts are 0 in both. Commit to latched, latched to released
  and CPU ticks show no change, and the 2026-12-13 run-3 outlier did not show
  up again. Peak RSS differs (8604 to 8684 kB). Frame-0 commit ranges do not
  overlap, but the difference is smaller than either spread. The binary
  differs; no difference is attributed to it (inferred 2026-12-29).

Luna SL1680, **YUV variant (top layer NV12), not like-for-like with the RGB
boards**, in its own table so it does not mix with scene figures: the top layer is
NV12 instead of ARGB, and on screen it was opaque instead of half transparent.
Median (spread) over three runs of 300 frames at 1920x1080@60.000 (observed 2026-12-30),
copied from the [page](observed/sl1680-luna-metrics-2026-12-30.md). The default
scene has no figure on this board. These figures say nothing about M1, M2 or M3.

| Metric | Luna SL1680, YUV variant (top layer NV12), not like-for-like with the RGB boards (observed 2026-12-30) |
| --- | --- |
| Scene | variant, `--top-format NV12`; base on plane 40, top on plane 32 |
| Commit to latched, median, derived from the `CETRACE` lines | 16.366 (0.009) |
| Latched to released, X-1 | 16.678 (0.001), release `t` minus latched `t` |
| Late frames | 0 (0) |
| Dropped / timeouts | 0 / 0 (0) |
| CPU time, ms | 90 (10), from a second set of three runs (the first sampled the `timeout` wrapper) |
| RSS max, kB | 624 (0), `VmHWM`, from the same second set |
| Bandwidth | not available |
| Power | not available |

### Raspberry Pi 4 "elegance" (BCM2711)

Measured, observed 2026-11-29 ([page](platform-capabilities.md#bcm2711-raspberry-pi-4-observed-2026-11-28-2026-11-29-and-2026-12-03)):
three runs of 300 frames, each `committed=301 latched=301 dropped=0 (observed 2026-11-29)
timeouts=0`, no late frame. Commit to latched 16.801 ms against a 16.647 ms (observed 2026-11-29)
period (the vc4 pattern described below). The page has no picture (no KVM on
this board), so no claim is made that the scene was visible. It records one
event-order violation per run (the first frame's `latched` line precedes its
`commit` line), as the other vc4 pages do (observed 2026-11-29). The spreads
in the table are the page's own.

### How to read the table (inferred)

- **Latched to released is not comparable across the vc4 pages.** Both use
  the `tev`-based figure of `trace-extra-metrics.py`, yet it reads 16 ms on (inferred)
  the Raspberry Pi 5 and is negative on the reTerminal. The reTerminal page
  also gives 0.014 to 0.019 ms by the logging-time definition of (b), (observed 2026-11-28)
  observed 2026-11-28. Do not rank boards by this row.
- **vc4 commit to latched includes vertical blanking.** The event time `tev`
  lies about 0.5 to 0.7 ms after the event is read, which fits the end of (observed 2026-11-28)
  vertical blanking (reTerminal page, finding 2, observed 2026-11-28), so
  M-2a is above one refresh period there. The LTDC figures are in the
  2026-12-29 round's table above.
- M-2a is about one refresh period because `m2scene` commits right after the
  previous flip event; it is not a hardware latency.
- CPU and RSS cover the `m2scene` process only, at tick resolution. The
  Raspberry Pi 5 RSS peak is short and seen only in `VmHWM`, per its page.
- The first STM32MP257F-DK session had no figure: the stock image keeps DRM
  master with seatd for Weston, and `m2scene` exited 2 without the guarded mode
  (observed 2026-11-30). The guarded mode (`board-metrics-run.sh -g`) gave
  figures on 2026-12-14 (observed 2026-12-14), with the display units restored
  and active again: [stm32mp257-metrics-2026-12-14](observed/stm32mp257-metrics-2026-12-14.md).
  The first Figures table above keeps the 2026-11-30 not-run column; the
  2026-12-14 figures are beside the 2026-12-29 ones in the later table.

### Proposed X-04 row text

These are proposals to apply by hand: this plan deliberately does not edit
`docs/open-issues.md` or `docs/sow-traceability.md`, because many open plans
edit them. The two current rows are copied verbatim from those files as of
2026-12-29. Every board figure and date in the two proposed rows is copied from
the tables under "Board figures (non-milestone)" above, the newest round of
each board; CPU time, RSS, latched to released and older rounds are left to
those tables.

Current X-04 row of `docs/open-issues.md`:

```text
| X-04 | Performance metrics are host-only: plane assignment time is measured by `plan_time` on a development host. Time from ready buffer to latch, end-to-end latency, dropped/late frames, CPU, memory, bandwidth and power are not measured anywhere in the committed docs; M1 produces the first board figures. The first board-side figures for BCM2712 ([page](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), runs) and BCM2711 CM4 ([page](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal), runs) are outside M1-M3. A second dated round exists for BCM2712, BCM2711 CM4 and the Raspberry Pi 4 (observed 2026-12-21, ssh only, no picture; non-milestone, counts toward no milestone): BCM2712 ([runs](observed/bcm2712-metrics-2026-12-21.md)), BCM2711 CM4 ([runs](observed/bcm2711-cm4-metrics-2026-12-21.md)) and BCM2711 Raspberry Pi 4 ([runs](observed/bcm2711-rpi4-metrics-2026-12-21.md)), with figures in `docs/board-metrics.md#board-figures-non-milestone`; bandwidth and power remain not available and end-to-end latency not measured; the rest of X-04 is unchanged (i.MX95 M1 figures, M2 comparison, AM62P M3 regression) | `docs/host-metrics.md` ("Nothing here is a hardware result"); SoW §10 | Board measurements in `docs/m1-imx95-report.md`; bandwidth and power only if an instrument exists (record "not available" otherwise) |
```

Proposed replacement:

```text
| X-04 | Performance metrics: plane assignment time is measured by `plan_time` on a development host (`docs/host-metrics.md`, host only). Board-side figures of the fixed `m2scene` scene, `--profile generic`, are outside the milestones and say nothing about M1, M2 or M3. Newest round per board, commit to latched as the median over three runs: Raspberry Pi 5 (BCM2712) 17.236 ms, reTerminal (BCM2711 CM4) HDMI 16.963 ms and DSI 17.121 ms, Raspberry Pi 4 16.747 ms (all observed 2026-12-21); STM32MP257F-DK 16.399 ms, OK3572-C 16.297 ms and NanoPC-T6 16.166 ms (portability evidence only) (all observed 2026-12-29); on each of these late frames 0, dropped 0 and timeouts 0. Luna SL1680: the scene is refused (`plan.no_plane`, `reasons=0x413`; the `--plane-alpha 0xffff` variant `reasons=0x403`) (observed 2026-12-29); its YUV variant (top layer NV12), not like-for-like with the RGB boards, gives 16.366 ms with late frames, dropped and timeouts 0, but the top layer is opaque on screen (picture check FAIL) (observed 2026-12-30, [page](observed/sl1680-luna-metrics-2026-12-30.md)). Without figures, both 2026-12-29: the i.MX 8M Nano EVK was not run (board in use by another program; not measured 2026-12-29); the NanoPC-T6-2 was not run (no connected output, observed 2026-12-29). CPU, RSS and older rounds: [Board figures](board-metrics.md#board-figures-non-milestone). First rounds: BCM2712 ([page](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)) and BCM2711 CM4 ([page](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)). Runs of 2026-12-21: BCM2712 ([runs](observed/bcm2712-metrics-2026-12-21.md)), BCM2711 CM4 ([runs](observed/bcm2711-cm4-metrics-2026-12-21.md)), BCM2711 Raspberry Pi 4 ([runs](observed/bcm2711-rpi4-metrics-2026-12-21.md)). Pages of 2026-12-29: [sl1680-luna](observed/sl1680-luna-metrics-2026-12-29.md), [imx8mn-nano-evk](observed/imx8mn-nano-evk-metrics-2026-12-29.md), [stm32mp257-stm32mp257f-dk](observed/stm32mp257-stm32mp257f-dk-metrics-2026-12-29.md), [rk3572-ok3572-c](observed/rk3572-ok3572-c-metrics-2026-12-29.md), [rk3588-nanopc-t6](observed/rk3588-nanopc-t6-metrics-2026-12-29.md). End-to-end latency (ready buffer to light) is not measured; bandwidth and power are not available (no instrument on the farm). X-04 still needs the i.MX95 M1 figures, the M2 comparison and the AM62P M3 regression | `docs/host-metrics.md` ("Nothing here is a hardware result"); SoW §10 | Board measurements in `docs/m1-imx95-report.md`; bandwidth and power only if an instrument exists (record "not available" otherwise) |
```

Current WP5 Benchmark evidence row of `docs/sow-traceability.md`:

```text
| WP5 | Benchmark evidence | `docs/host-metrics.md`, `crates/composition-fake/examples/plan_time.rs`, `plan_bench.rs` (host plane-assignment time, 2026-11-28); board figures of the Linux harness runs are in `docs/m1-imx95-report.md` (condition 7 fields, 2026-11-27); `docs/wp5-evidence-plan.md` (plan only); `docs/wp5-evidence.md` (checklist of what each milestone still needs); `scripts/trace-to-metrics.py` and `scripts/m2-compare-report.py` (METRIC lines and a comparison table from trace logs; host-tested, no board run recorded yet); no benchmark package from a clean checkout exists (`docs/open-issues.md` X-04, WP5-06) | host only (host metrics); observed 2026-11-27 (harness figures in the M1 report, not a benchmark package) |
```

Proposed replacement:

```text
| WP5 | Benchmark evidence | `docs/host-metrics.md`, `crates/composition-fake/examples/plan_time.rs`, `plan_bench.rs` (host plane-assignment time, 2026-11-28); board figures of the Linux harness runs are in `docs/m1-imx95-report.md` (condition 7 fields, 2026-11-27); `docs/wp5-evidence-plan.md` (plan only); `docs/wp5-evidence.md` (checklist of what each milestone still needs); `scripts/trace-to-metrics.py` and `scripts/m2-compare-report.py` (METRIC lines and a comparison table from trace logs; host-tested, no board run recorded yet); no benchmark package from a clean checkout exists (`docs/open-issues.md` X-04, WP5-06); non-milestone board figures of `m2scene --profile generic` are in `docs/board-metrics.md#board-figures-non-milestone` (with CPU, RSS and older rounds): commit to latched, median of three runs, newest round per board: Raspberry Pi 5 17.236 ms, reTerminal HDMI 16.963 ms and DSI 17.121 ms, Raspberry Pi 4 16.747 ms (observed 2026-12-21, `docs/observed/bcm2712-metrics-2026-12-21.md`, `docs/observed/bcm2711-cm4-metrics-2026-12-21.md`, `docs/observed/bcm2711-rpi4-metrics-2026-12-21.md`); STM32MP257F-DK 16.399 ms, OK3572-C 16.297 ms, NanoPC-T6 16.166 ms (portability evidence only) (observed 2026-12-29, `docs/observed/stm32mp257-stm32mp257f-dk-metrics-2026-12-29.md`, `docs/observed/rk3572-ok3572-c-metrics-2026-12-29.md`, `docs/observed/rk3588-nanopc-t6-metrics-2026-12-29.md`); late frames, dropped and timeouts 0 on each; Luna SL1680 refused the scene (observed 2026-12-29, `docs/observed/sl1680-luna-metrics-2026-12-29.md`); i.MX 8M Nano EVK not run, board in use by another program (not measured 2026-12-29, `docs/observed/imx8mn-nano-evk-metrics-2026-12-29.md`); NanoPC-T6-2 not run, no connected output (observed 2026-12-29); end-to-end latency is not measured, bandwidth and power are not available; these figures are outside the milestones and say nothing about M1, M2 or M3; X-04 still needs the i.MX95 M1 figures, the M2 comparison and the AM62P M3 regression | host only (host metrics); observed 2026-11-27 (harness figures in the M1 report, not a benchmark package); observed 2026-12-21 and 2026-12-29 (board figures, non-milestone) |
```

## Not covered

Latency to light, bandwidth, power, any figure for an NXP board (the i.MX 8M
Nano EVK page of 2026-12-29 records a session that was not run; the i.MX95 has
no X-04 session), any Zephyr side, any statement about a milestone. The figures are for the idle boards
on the dates of their pages.
