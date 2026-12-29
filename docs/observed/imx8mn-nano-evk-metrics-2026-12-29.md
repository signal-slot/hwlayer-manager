# Board metrics: NXP i.MX 8M Nano EVK (imx8mn-nano-evk), 2026-12-29: not run

> **Not a measurement, and outside the milestones.** This page holds no
> figures. Board metrics ([docs/board-metrics.md](../board-metrics.md), open
> issue X-04) are non-milestone figures; they say nothing about M1, M2 or M3.

Session: not run (board in use by another program)

**Result (observed 2026-12-29):** the board was not idle. Its serial console
printed the lines of a program called `jog` at both looks of the day, about
13:02 to 13:06 UTC and 14:35 to 14:37 UTC. Step 2 of the
[runbook](../board-metrics-runbook.md) says to stop and report in that case, so
`m2scene` was not started. The scene was therefore **neither accepted nor
refused** on this board, and there is no `VERDICT` line and no `summary.txt`.

Evidence: [console-observation.txt](imx8mn-nano-evk-metrics-2026-12-29/console-observation.txt)
in [imx8mn-nano-evk-metrics-2026-12-29/](imx8mn-nano-evk-metrics-2026-12-29/).
Board address, host name, serial number and UART path are left out.

**Scope:** the runbook's scope text excludes every NXP board. The goal of this
round of X-04 names the i.MX 8M Nano EVK explicitly, so this page exists.

## What was seen

| Time (UTC) | What | Tag |
|---|---|---|
| about 13:02 to 13:06 | No Linux login; `jog` lines about every 17 s, among them `jog: frames=366300 ms_per_frame=56.81 (draw 0, gpu 51, screen 2)` and `jog: sound: 64 frames without data, 1 late`. KVM: `screenshot capture is temporarily unavailable`. From the report of the first look | observed 2026-12-29 |
| 14:35:48 to 14:37:54 | Seven more pairs of `jog` lines, from `frames=463800` to `frames=465600`, 300 frames apart, 56.76 or 56.81 ms per frame. No login prompt, no other output. KVM: the same message, twice | observed 2026-12-29 |
| between the looks | The same `jog` process kept running: 99300 frames at about 56.8 ms are about 94 minutes, which is the time between the looks | inferred 2026-12-29 |
| about 07:15 to 07:20 | `jog` started: 465600 frames at about 56.8 ms are about 7 h 21 min | inferred 2026-12-29 |

Who started `jog`, and what it is, is not known. The first look found no farm
task that had started it. Its `ms_per_frame` is that program's own number, not a
metric of this project.

## Setup

Nothing was read from the board's system on 2026-12-29. The values of
2026-12-24 are cited for orientation only; whether they still hold while `jog`
runs is not known.

| Item | 2026-12-29 | Last known value | Tag |
|---|---|---|---|
| Kernel | not measured | `6.18.20-2.0.0-gb096ce610e95`, NXP vendor kernel ([board facts](imx8mn-board-facts-2026-12-24.md)) | observed 2026-12-24 |
| DRM driver | not measured | `imx-drm` on `/dev/dri/card1`, LCDIF driver `imx8mm-lcdif` ([board facts](imx8mn-board-facts-2026-12-24.md)) | observed 2026-12-24 |
| Connector, mode and refresh | not measured | `HDMI-A-1`, 1920x1080@60 ([probe](imx8mn-probe-2026-12-24.md)) | observed 2026-12-24 |
| Planes | not measured | one: primary 33, zpos fixed 0, no `alpha` property ([probe](imx8mn-probe-2026-12-24.md)) | observed 2026-12-24 |
| Display holder | not measured | `weston.service` held DRM master ([regression run](../board-regression-imx8m-nano-evk-2026-12-24.md)) | observed 2026-12-24 |

How the number of runs was chosen: none, because the board was not idle. The
planned session was three guarded runs of 300 frames.

## Median and spread

| Metric | Median | Spread | Tag |
|---|---|---|---|
| Commit to latched | not measured | not measured | not measured 2026-12-29 |
| Latched to released | not measured | not measured | not measured 2026-12-29 |
| Late frames | not measured | not measured | not measured 2026-12-29 |
| Dropped frames | not measured | not measured | not measured 2026-12-29 |
| Timeouts | not measured | not measured | not measured 2026-12-29 |
| CPU time and share | not measured | not measured | not measured 2026-12-29 |
| RSS | not measured | not measured | not measured 2026-12-29 |
| End-to-end latency | not measured | not measured | not measured 2026-12-29 |
| Bandwidth | not available | not available | not measured 2026-12-29 (no instrument) |
| Power | not available | not available | not measured 2026-12-29 (no instrument) |

## How the board was left

Nothing on the board was changed (observed 2026-12-29):

- The look at 14:35 to 14:37 UTC only read the console. It sent no key, no
  break and no line pulse, gave the KVM no keyboard or mouse input, and did not
  switch the power of the board or the KVM. `jog` was still printing at the last
  read.
- The first look had sent two or three Enter presses and one Ctrl-C before it
  saw any output; `jog` kept running.
- No file was copied to the board and no display unit was stopped, so there is
  no session directory to remove and no `restore.log`. The state of
  `weston.service` was not read.

## What a later session needs

1. `jog` ended by its owner, and the Linux login back on the console. A session
   must not stop `jog` or power-cycle the board to get there.
2. A fresh reading of kernel, card, plane list, mode and DRM master holder.
3. Guarded mode (`-g`) if `weston.service` holds DRM master again. Access is by
   the serial console only, so files go over as an xz/base64 stream checked by
   sha256, as on 2026-12-24.
4. A KVM that delivers screenshots again, for the picture step. Without it the
   picture is recorded as not available.

With one plane, as on 2026-12-24, a refusal of the two-layer scene with
`plan.no_plane` is likely (inferred 2026-12-29). It has not been tested with
`m2scene` on this board.
