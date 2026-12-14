# Board metrics: Toradex Verdin AM62P, A53 Linux `tidss` (am62p-tidss), 2026-12-14

> **Non-milestone figures.** These figures sit outside the milestones. They
> say nothing about M1, M2 or M3. Nothing on this page counts toward M3 or
> any other milestone. They are a board-side look at the performance metrics
> of [docs/board-metrics.md](../board-metrics.md) (open issue X-04) on one
> idle board and prove no milestone criterion. M3 is the AM62P R5F path; this
> session used only the A53 Linux side, and the R5F stayed `offline`
> throughout.

**Result (observed 2026-12-14):** first X-04 figures on the Verdin AM62P, A53
Linux path (`tidss` on `card0`, panel `LVDS-1` 1024x600). The session ran the
guarded mode of `scripts/board-metrics-run.sh` (`-g`), as the plan asked. The
DRM master was freed the way the
[2026-12-14 capabilities session](../am62p-tidss-capabilities-2026-12-14.md)
§2 did it, by stopping the `slint-fx-demo` Docker container and starting it
again afterwards. All three runs of 300 frames exited 0 with
`VERDICT m2scene: DONE`, `slint-fx-demo` was running again and rendering, and
the board kept the same boot (same boot id before and after, `TORIZON UP`
both times).

**The one exception to runbook hard rule 1 (inferred 2026-12-14, from the
plan).** Hard rule 1 of
[docs/board-metrics-runbook.md](../board-metrics-runbook.md) allows freeing
DRM master only through the display units that `display-guard.sh` lists
(systemd units, plus `S49weston` on init-script images). On this board the
holder is a Docker container, not a unit: `display-guard.sh detect` printed
nothing and the guard's `stop` printed `DISPLAY-GUARD none` (observed
2026-12-14, [`detect.txt`](am62p-tidss-metrics-2026-12-14/detect.txt),
[`restore.log`](am62p-tidss-metrics-2026-12-14/restore.log)), so `-g` alone
stops nothing here
([docs/board-metrics-guarded-reruns.md](../board-metrics-guarded-reruns.md),
Verdin AM62P row). The plan of this session explicitly allowed one more step,
the same one the 2026-12-14 capabilities session took: `docker stop
slint-fx-demo` before the guarded runner and `docker start slint-fx-demo`
after it. Nothing else was stopped, signalled, restarted or reconfigured:
`weston` and `display-manager` were `inactive` before, during and after;
`tailscale` kept running (observed 2026-12-14). The boot chain was not
touched and the R5F was not loaded (observed 2026-12-14, `REMOTEPROC ... state
offline` before and after in
[`torizon-check.txt`](am62p-tidss-metrics-2026-12-14/torizon-check.txt)).

`scripts/am62p-torizon-check.sh` printed, before the session (07:35:07Z) and
after it (07:40:29Z), both with `BOOT_ID <boot-id-1>` (the same id; written
`<boot-id-1>` in the raw file) and `REMOTEPROC remoteproc0 name 79000000.r5f
state offline`:

```text
TORIZON UP
```

```text
TORIZON UP
```

(observed 2026-12-14; `PROC_UPTIME` 30298.49 before and 30620.76 after, so
no reboot happened in between. The plain form was used after the session;
`--boot-id-before` with an equal id prints `NOT-UP` by design, see the
capabilities page §2 step 5.)

Raw files: [`am62p-tidss-metrics-2026-12-14/`](am62p-tidss-metrics-2026-12-14/)
(run logs and sampler output under `runs/`, `summary.txt`, `restore.log`,
snapshots, `drm-info.txt`, `context.txt`, the container stop and restore
records, `torizon-check.txt`, metric outputs). Board address, host name,
serial and UART path are left out.

## Setup

| Item | Value | Tag |
|---|---|---|
| Date | 2026-12-14; board clock 07:35:07Z (first check) to 07:40:29Z (last check), UTC, the same date as the build host | observed 2026-12-14 |
| Board, SoC | Toradex Verdin AM62P (TI AM62P, 4 Cortex-A53 seen by Linux), Torizon OS 7.6.1+build.38 (scarthgap), variant Docker (`torizon-check.txt`) | observed 2026-12-14 |
| Kernel | `6.6.138-7.6.1` (`drm-info.txt`, the log's `KERNEL` line and `torizon-check.txt`) | observed 2026-12-14 |
| DRM driver | `tidss` on `card0`; `card1` is `pvrsrvkm` (GPU, not used) (`drm-info.txt`); log `DRIVER tidss profile Generic` | observed 2026-12-14 |
| Connector | `LVDS-1` connected, enabled, 1024x600 (`drm-info.txt`); sysfs `connected enabled On` before and after the container stop (`stop.txt`) | observed 2026-12-14 |
| Mode | `MODE 1024x600@58.843Hz output 0 (crtc 38)` (log `MODE` line, every run). `drm-info.txt`: `refresh=not available (no debugfs)` | observed 2026-12-14 |
| Refresh period used | `--refresh-us 16994` for `trace-to-metrics.py` and `--refresh-hz 58.843` for `frame-interval-metrics.py`: N = 1e6 / 58.843 Hz from the `MODE` line, rounded to the microsecond | inferred 2026-12-14 (from the MODE line observed 2026-12-14) |
| Display before the run | `slint-fx-demo` container running (`restart=unless-stopped`, started 05:54:51Z by the capabilities session), `tailscale` running; `weston` and `display-manager` `inactive` (`docker-before.txt`). `drm-holders.sh` printed `HOLDER none` because the container's processes are not readable by the lease user (`holders-before.txt`, 158 fd directories unreadable); `display-guard.sh detect` printed nothing (`detect.txt`) | observed 2026-12-14 |
| Panel picture before the run | not measured: no camera or KVM in this session's lease | not measured 2026-12-14 |
| CPU context | `schedutil` on all 4 CPUs; cur 1400000 kHz, min 200000, max 1400000 kHz; thermal zones main0..2 88.2 to 88.5 °C (`context.txt`); context, not figures | observed 2026-12-14 |
| Serial console watch | The AM62P console was leased as a watch for an unexpected reboot, but the console adapter could not be reached (connection timed out, at the start and after the runs), so nothing was read from it and nothing was sent. The unchanged boot id and `PROC_UPTIME` stand in for the watch | observed 2026-12-14 |

## Commands

Build (runbook step 1) at commit `9acbae0a` (tip of main when this item
started; it contains `144b96d0`, the commit the plan names). The rehearsal
`cargo run -p composition-drm --example m2scene -- --dry-run` printed
`VERDICT m2scene: DONE dry run` on its modelled topology (not a figure, not
quoted further). Then:

    scripts/cross-aarch64.sh -p composition-drm --example m2scene

`toolchain: rustup, target: aarch64-unknown-linux-musl, rustc 1.100.1
(20ddd0171 2026-11-25)`; `file` said `ELF 64-bit LSB executable, ARM
aarch64, version 1 (SYSV), statically linked, not stripped`; sha256
`5d78326dd2ed973dfe1b2d78053602d88499ebcc86e6e642732dc13d83bcf4cb`, the same
bytes as the RK3572 2026-12-14 page's build (observed 2026-12-14).

On the board, as the lease user (group `video`, no root), in one
`mktemp -d /tmp/am62p-metrics.XXXXXX` session directory (copied there:
`display-state.sh`, `drm-holders.sh`, `drm-info.sh`, `cpu-clock-context.sh`,
`proc-sample.sh`, `display-guard.sh`, `board-metrics-run.sh`, `m2scene` and
the sampler adapter [`sampler.sh`](am62p-tidss-metrics-2026-12-14/sampler.sh),
an unchanged copy of `docs/observed/rk3588-metrics-2026-12-13/sampler.sh`):

    sh display-state.sh snapshot > before.txt
    sh drm-holders.sh > holders-before.txt
    sh drm-info.sh > drm-info.txt
    sh display-guard.sh detect > detect.txt     # printed nothing, exit 0
    docker ps ...; docker inspect ... slint-fx-demo > docker-before.txt
    sh cpu-clock-context.sh > context.txt
    { date; docker stop slint-fx-demo; echo "docker stop exit $?"; ... } > stop.txt
    sh drm-holders.sh > holders-stopped.txt
    setsid sh -c 'sh board-metrics-run.sh -g /tmp/SESSION/guard.state -d ./display-guard.sh \
        -b ./m2scene -o runs -s ./sampler.sh -- --device /dev/dri/card0;
        echo exit=$? >> runs/summary.txt' </dev/null >/dev/null 2>&1 &

Each run was `timeout 120 ./m2scene --profile generic --frames 300 --device
/dev/dri/card0` (the `# cmd:` line of each log, which confirms `--profile
generic`; observed 2026-12-14). The runner was detached with `setsid` so that
a lost ssh session could not cut it short. The polling loop in that same ssh
call did not see the result files and gave up after its 240 s; a second ssh
call found the runs finished at 07:36Z (cause of the missed poll not found;
it changed nothing on the board). Restore and checks:

    pgrep m2scene                                  # exit 1, nothing left
    { date; docker start slint-fx-demo; echo "docker start exit $?"; docker inspect ...; docker ps ...;
      systemctl is-active weston display-manager; } > restore.txt
    { date; docker ps ...; docker inspect ...; docker logs --since ... slint-fx-demo | tail -5; } > restore-check.txt
    sh display-state.sh snapshot > after.txt
    sh display-state.sh compare before.txt after.txt > compare.txt
    sh drm-holders.sh > holders-after.txt
    dmesg | (lines from uptime 30290 s on) > kernel-messages.log
    rm -rf /tmp/SESSION; ls -d /tmp/am62p-metrics.*   # no such file

On the host (runbook steps 8 and 11), for K = 1, 2, 3:

    sh scripts/check-cetrace-log.sh runs/run-K.log 300 > runs/run-K.check.txt
    python3 -I scripts/trace-to-metrics.py --refresh-us 16994 runs/run-K.log > runs/run-K.metrics.txt
    python3 -I scripts/trace-extra-metrics.py runs/run-K.log > runs/run-K.extra.txt
    python3 -I scripts/frame-interval-metrics.py --refresh-hz 58.843 runs/run-K.log > runs/run-K.interval.txt
    python3 -I scripts/metrics-table.py runs/run-1.metrics.txt runs/run-2.metrics.txt runs/run-3.metrics.txt > metrics-table.txt
    python3 -I scripts/metrics-summary.py run-1.metrics.txt run-2.metrics.txt run-3.metrics.txt > metrics-summary.txt   # copies without the M-5.plane line, see finding A1
    python3 -I docs/observed/rk3588-metrics-2026-12-13/summarise.py docs/observed/am62p-tidss-metrics-2026-12-14/runs > summary-figures.txt

Every board file went through `scripts/redact-board-log.sh`, which changed
none of them; the boot id in `torizon-check.txt` was replaced by
`<boot-id-1>` (observed 2026-12-14).

How N was chosen: the number of runs was chosen as three runs of 300 frames
(observed 2026-12-14), the minimum the runbook sets and the plan asked for
(read from source: `board-metrics-run.sh` defaults `-r 3 -f 300`); no run was
dropped or added.

**Finding A1 (observed 2026-12-14).** `metrics-summary.py` given the
`trace-to-metrics.py` outputs exits 2 with `malformed line: METRIC
id=M-5.plane ... value=layer 0 plane 31 zpos 0, layer 1 plane 41 zpos 1` (the
value holds spaces), the same as finding R1 of the
[RK3572 2026-12-14 page](rk3572-ok3572-c-metrics-2026-12-14.md). The summary
was made from copies with that one line removed; nothing else differs.

## Container stop and restore

[`stop.txt`](am62p-tidss-metrics-2026-12-14/stop.txt), verbatim (observed
2026-12-14):

```text
Mon Dec 14 07:35:29 UTC 2026
slint-fx-demo
docker stop exit 0
running after stop: false
/sys/class/drm/card0-LVDS-1 connected enabled On
```

[`restore.txt`](am62p-tidss-metrics-2026-12-14/restore.txt), verbatim; the
two `inactive` lines are `weston` and `display-manager` (observed
2026-12-14):

```text
Mon Dec 14 07:40:01 UTC 2026
slint-fx-demo
docker start exit 0
/slint-fx-demo running=true started=2026-12-14T07:40:02.800648271Z
slint-fx-demo Up Less than a second
tailscale Up 8 hours
inactive
inactive
```

[`restore-check.txt`](am62p-tidss-metrics-2026-12-14/restore-check.txt),
verbatim, 8 s after the start (observed 2026-12-14):

```text
Mon Dec 14 07:40:10 UTC 2026
slint-fx-demo Up 7 seconds
tailscale Up 8 hours
/slint-fx-demo running=true started=2026-12-14T07:40:02.800648271Z restart=unless-stopped
Scanning out linear buffers, which can be slower to render into: gbm chose them for the display
Using FemtoVG wgpu renderer, presenting dma-bufs on a DRM plane
Rendering at 1024x600
```

At 07:40:29Z, after the `/tmp` removal, `docker ps` still showed
`slint-fx-demo Up 26 seconds` ([`cleanup.txt`](am62p-tidss-metrics-2026-12-14/cleanup.txt)).
The panel had no `slint-fx-demo` picture for about 4.5 min (07:35:29Z to
07:40:02Z); the three runs themselves took 07:35:46Z to 07:36:01Z (observed
2026-12-14).

## Scene result

The scene was accepted with `--profile generic` and the default plane alpha
`0x8000` on `top`: no `plan.no_plane` refusal, so runbook step 6 (the
`--plane-alpha 0xffff` variant) was not run (observed 2026-12-14). Plane
assignment: layer 0 (`base`, AR24 1024x600) on plane 31 (primary) at zpos 0,
layer 1 (`top`, AR24 341x200 at 400,225) on plane 41 (overlay) at zpos 1
(`M-5.plane` and the `SCENE` lines, observed 2026-12-14).
[`summary.txt`](am62p-tidss-metrics-2026-12-14/summary.txt), as written:

```text
display-guard: none
run 1: exit 0
run 2: exit 0
run 3: exit 0
display-guard: restore ok
exit=0
```

`VERDICT` lines (observed 2026-12-14):

```text
run-1.log: VERDICT m2scene: DONE
run-2.log: VERDICT m2scene: DONE
run-3.log: VERDICT m2scene: DONE
```

`check-cetrace-log.sh ... 300` printed `OK ... frames=301` and exited 0 for
each log. `RESULT` in each run: `frames=300 committed=301 latched=301
dropped=0 timeouts=0`, so latched + dropped = committed (observed
2026-12-14).

## Per-run figures

All rows observed 2026-12-14. M-1 and M-2a (commit to latched, the
commit-to-flip latency) from `trace-to-metrics.py --refresh-us 16994`; X-1
(latched to released) from `trace-extra-metrics.py`; FI late from
`frame-interval-metrics.py --refresh-hz 58.843` (late-factor 1.5, read from
source); `validate`/`commit` `dur`, frame-0 commit and CPU ticks from the
RK3588 2026-12-13 `summarise.py`; RSS from `proc-sample.sh` (VmRSS) and the
adapter's VmHWM lines.

| Run | committed / latched / dropped / timeouts | M-1 median / max (ms) | M-3 late, FI late | M-2a median / p95 / max (ms) | X-1 median / p95 / max (ms) | validate median / p95 / max (µs) | commit median / p95 / max (µs) | frame-0 commit (ms) | CPU ticks (user+sys), ms/frame | `cpu_total_ms` | VmRSS max (kB) | VmHWM (kB) | Tag |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| run-1 | 301 / 301 / 0 / 0 | 16.960 / 16.980 | 0, 0 | 16.375 / 16.556 / 16.641 | 16.982 / 17.086 / 19.022 | 141.5 / 233.2 / 364.7 | 170.4 / 334.4 / 518.8 | 17.158 | 20 (11+9), 0.667 | 190 | 644 | 644 | observed 2026-12-14 |
| run-2 | 301 / 301 / 0 / 0 | 16.960 / 16.990 | 0, 0 | 16.385 / 16.571 / 16.648 | 16.980 / 17.103 / 17.306 | 141.9 / 243.6 / 632.1 | 167.1 / 393.9 / 608.3 | 3.723 | 20 (8+12), 0.667 | 190 | 644 | 644 | observed 2026-12-14 |
| run-3 | 301 / 301 / 0 / 0 | 16.960 / 16.983 | 0, 0 | 16.392 / 16.552 / 16.624 | 16.978 / 17.094 / 18.846 | 141.2 / 209.7 / 414.7 | 165.4 / 258.3 / 734.8 | 11.946 | 20 (12+8), 0.667 | 190 | 644 | 644 | observed 2026-12-14 |

`M-1.outliers` 0, `M-3.pending` 0, `M-3.released` 600, `X-1.unreleased` 1
and `M-6.violations` 1 in every run. The violation is the first frame's
`latched` line (seq 2) coming before its `commit` line (seq 3), as on the
RK3588, RK3572 and STM32 pages (observed 2026-12-14).

Frame interval against the mode (observed 2026-12-14): the latched-to-latched
interval median is 16.960 ms in every run (FI-1 p95 16.971 ms in run 1),
while the `MODE` line's 58.843 Hz gives 16.994 ms. 16.960 ms is 58.96 Hz. The
logs do not say why the flip timestamps run 0.2 % faster than the mode's
nominal rate; a pixel clock that differs from the mode's nominal clock is a
possible cause, not shown (inferred 2026-12-14). With N = 16994 µs no
interval counts as late either way.

RSS as it is (observed 2026-12-14): every VmRSS sample (42 per run) and every
VmHWM sample read 644 kB in all three runs. Unlike the RK3572 page, no larger
first sample was seen. The scene's dumb buffers (1024x600 and 341x200 AR24,
two of each) are not in that figure; that mapped DRM buffers are not counted
in VmRSS here is inferred 2026-12-14, not shown.

CPU share of `m2scene` (inferred 2026-12-14, from figures observed
2026-12-14): 20 ticks = 200 ms by `/proc/PID/stat` at the last sample, or
190 ms by `proc-sample.sh` (`cpu_total_ms` counts from the first sample, which
already read 1 tick), over a run of about 5.1 s (first to last `CETRACE` `t`:
5.105, 5.092 and 5.100 s), about 3.7 to 3.9 % of one A53 core at 1.4 GHz.

## Median and spread

From [`summary-figures.txt`](am62p-tidss-metrics-2026-12-14/summary-figures.txt)
and [`metrics-summary.txt`](am62p-tidss-metrics-2026-12-14/metrics-summary.txt):
median of the three per-run figures, min–max, and spread = max − min, no
confidence interval (`docs/board-metrics-statistics.md`, read from source).

| Figure | median (min–max) | spread | Tag |
|---|---|---|---|
| committed / latched / dropped / timeouts | 301 / 301 / 0 / 0 in every run | 0 | observed 2026-12-14 |
| M-1 frame interval median, ms | 16.960 (16.960–16.960) | 0.000 | observed 2026-12-14 |
| M-1 frame interval max, ms | 16.983 (16.980–16.990) | 0.010 | observed 2026-12-14 |
| M-3 late (N = 16994 µs), FI late (1.5 periods) | 0 (0–0) | 0 | observed 2026-12-14 |
| M-2a commit to latched median, ms | 16.385 (16.375–16.392) | 0.017 | observed 2026-12-14 |
| M-2a commit to latched p95, ms | 16.556 (16.552–16.571) | 0.019 | observed 2026-12-14 |
| M-2a commit to latched max, ms | 16.641 (16.624–16.648) | 0.024 | observed 2026-12-14 |
| X-1 latched to released median, ms | 16.980 (16.978–16.982) | 0.004 | observed 2026-12-14 |
| X-1 latched to released p95, ms | 17.094 (17.086–17.103) | 0.017 | observed 2026-12-14 |
| X-1 latched to released max, ms | 18.846 (17.306–19.022) | 1.716 | observed 2026-12-14 |
| validate dur median, µs | 141.459 (141.219–141.919) | 0.700 | observed 2026-12-14 |
| validate dur max, µs | 414.682 (364.727–632.051) | 267.324 | observed 2026-12-14 |
| commit dur median, µs | 167.079 (165.379–170.389) | 5.010 | observed 2026-12-14 |
| commit dur max, µs | 608.285 (518.841–734.789) | 215.948 | observed 2026-12-14 |
| frame-0 commit, ms | 11.946 (3.723–17.158) | 13.435 | observed 2026-12-14 |
| CPU ticks utime+stime | 20 (20–20) | 0 | observed 2026-12-14 |
| CPU ms/frame | 0.667 (0.667–0.667) | 0.000 | observed 2026-12-14 |
| `proc-sample.sh` `cpu_total_ms` | 190 (190–190) | 0 | observed 2026-12-14 |
| VmRSS max (`rss_max_kib`), kB | 644 (644–644) | 0 | observed 2026-12-14 |
| VmHWM, kB | 644 (644–644) | 0 | observed 2026-12-14 |

Run 1 has the largest frame-0 commit (17.2 ms) and the largest X-1 maximum
(19.0 ms); run 1 is the first `m2scene` start after the container stopped,
which is a possible cause, not shown by the logs (inferred 2026-12-14).

## Variant

none: the scene was not refused, so no `--plane-alpha 0xffff` run was made
(observed 2026-12-14).

## Picture

Picture: not available. No camera or KVM was part of this session's lease
(the camera belongs to the separate picture session of the same plan), so no
capture was taken and no picture verdict is given (not measured 2026-12-14).

## Display guard

This session ran under the display guard (`scripts/display-guard.sh`, called
by `board-metrics-run.sh -g`). On this board the guard found no listed unit
active, so it stopped nothing; the DRM master was freed by the container stop
above, which is the plan's one exception to hard rule 1.

Units stopped (from the `DISPLAY-GUARD stopped <unit>` lines): none; the
guard printed `DISPLAY-GUARD none` (observed 2026-12-14).

Restore log: [`am62p-tidss-metrics-2026-12-14/restore.log`](am62p-tidss-metrics-2026-12-14/restore.log),
as written:

```text
DISPLAY-GUARD none
DISPLAY-GUARD none
```

The first line is the guard's `stop`, the second its `restore`; with an empty
STATEFILE the runner adds no `is-active <unit>: <state>` line (read from
source: `guard_restore` in `scripts/board-metrics-run.sh`).

| Unit | Restore result | Tag |
|------|----------------|-----|
| (no unit stopped by the guard) | `DISPLAY-GUARD none` on stop and restore; `summary.txt` `display-guard: restore ok` | observed 2026-12-14 |
| `slint-fx-demo` container (stopped by hand, the plan's exception) | `docker start exit 0`, `running=true`, log `Rendering at 1024x600` ([`restore.txt`](am62p-tidss-metrics-2026-12-14/restore.txt), [`restore-check.txt`](am62p-tidss-metrics-2026-12-14/restore-check.txt)) | observed 2026-12-14 |
| Weston active again, confirmed over ssh (systemctl is-active) | not applicable: `weston` and `display-manager` were `inactive` before and after (`systemctl is-active`, `docker-before.txt`, `restore.txt`); the display client is the container | observed 2026-12-14 |

The display holder, the `slint-fx-demo` container, was active again after the session, confirmed over ssh with `docker inspect` and `docker ps` (observed 2026-12-14).

Restore failure and recovery (console or power): none. The console was not
used (its adapter could not be reached) and no power switch was used
(observed 2026-12-14).

## Restore check (runbook step 10)

- `pgrep m2scene` found nothing after the runs (exit 1,
  [`pgrep.txt`](am62p-tidss-metrics-2026-12-14/pgrep.txt); observed 2026-12-14).
- `display-state.sh compare before.txt after.txt` exited 0 (match):
  [`compare.txt`](am62p-tidss-metrics-2026-12-14/compare.txt),
  [`before.txt`](am62p-tidss-metrics-2026-12-14/before.txt),
  [`after.txt`](am62p-tidss-metrics-2026-12-14/after.txt) (observed
  2026-12-14). It compares the display units only; the container is not in
  its list, so its state is taken from `restore.txt` and `restore-check.txt`.
- `drm-holders.sh` printed `HOLDER none` before, with the container stopped
  and after (the container's processes are not readable by the lease user),
  so it cannot show the holder on this board
  ([`holders-before.txt`](am62p-tidss-metrics-2026-12-14/holders-before.txt),
  [`holders-stopped.txt`](am62p-tidss-metrics-2026-12-14/holders-stopped.txt),
  [`holders-after.txt`](am62p-tidss-metrics-2026-12-14/holders-after.txt);
  observed 2026-12-14).
- Kernel messages from uptime 30290 s (just before the session) to the end:
  57 lines, all Wi-Fi scan lines and the Docker bridge lines of the container
  stop (30331 s) and start (30593 s); no `tidss`, DRM, remoteproc warning or
  error ([`kernel-messages.log`](am62p-tidss-metrics-2026-12-14/kernel-messages.log);
  observed 2026-12-14).
- The session directory under `/tmp` was removed after the files were copied
  back; `ls -d /tmp/am62p-metrics.*` then printed `No such file or directory`
  (exit 2) ([`cleanup.txt`](am62p-tidss-metrics-2026-12-14/cleanup.txt);
  observed 2026-12-14).
- `scripts/am62p-torizon-check.sh` after the session: `TORIZON UP`, same boot
  id, `SYSTEMD running`, R5F `offline`
  ([`torizon-check.txt`](am62p-tidss-metrics-2026-12-14/torizon-check.txt);
  observed 2026-12-14).
- The panel was not looked at: no camera or KVM in this lease (not measured
  2026-12-14).

## Not measured

- End-to-end latency to light: not measured (no light sensor or camera
  timing in this session).
- Bandwidth: not available (no instrument on the farm;
  [docs/board-power-bandwidth-options.md](../board-power-bandwidth-options.md)).
- Power: not available (no instrument on the farm; same page).
- Picture: not available (no camera or KVM in this session's lease).
- The `--plane-alpha 0xffff` variant: not run, as the scene was not refused.
- The DRM holder by process: not available to the lease user (`HOLDER none`
  with 155 to 160 unreadable fd directories).
- The panel refresh from debugfs: not available (`refresh=not available (no
  debugfs)`); the `MODE` line was used.

## Raw logs

Raw logs are in
[`docs/observed/am62p-tidss-metrics-2026-12-14/`](am62p-tidss-metrics-2026-12-14/):
`runs/run-K.log` (m2scene output), `runs/run-K.proc` and `runs/run-K.hwm`
(sampler), `runs/run-K.check.txt`, `runs/run-K.metrics.txt`,
`runs/run-K.extra.txt`, `runs/run-K.interval.txt`, and at the top
`summary.txt` and `restore.log` (written by the runner into `runs/` on the
board, moved up so that `scripts/check-metrics-page.sh` finds `restore.log`),
`detect.txt`, `before.txt`, `after.txt`, `compare.txt`, `holders-before.txt`,
`holders-stopped.txt`, `holders-after.txt`, `drm-info.txt`, `context.txt`,
`docker-before.txt`, `stop.txt`, `restore.txt`, `restore-check.txt`,
`pgrep.txt`, `cleanup.txt`, `kernel-messages.log`, `torizon-check.txt`,
`metrics-table.txt`, `metrics-summary.txt`, `summary-figures.txt` and
`sampler.sh`. Scrubbed as runbook step 9 asks: no prompt, address, host name,
serial or UART path is in them (observed 2026-12-14).

## Ready-to-copy text (not edits)

The plan's open items may be touching the files below, so this page does not
edit them. Each block is text for the planner to copy. Nothing here counts
toward M3 or any other milestone.

**`docs/board-metrics-guarded-reruns.md`, Verdin AM62P row:**

```text
| Verdin AM62P | run on 2026-12-14, not blocked | `slint-fx-demo` Docker container holds `card0`; no display unit, guard printed `DISPLAY-GUARD none`; the container was stopped with `docker stop` and started again (the plan's one exception to hard rule 1) | [2026-12-14](observed/am62p-tidss-metrics-2026-12-14.md), observed 2026-12-14: three guarded runs of 300 frames, exit 0, `VERDICT m2scene: DONE`; container running again, same boot id, `TORIZON UP` |
```

**`docs/open-issues.md`, X-04 row, sentence to add to the "board-side
figures" list:**

```text
The first board-side figures for the Verdin AM62P A53 Linux path (`tidss`, LVDS-1 1024x600@58.843) are in [observed/am62p-tidss-metrics-2026-12-14.md](observed/am62p-tidss-metrics-2026-12-14.md) (observed 2026-12-14: commit to latched median 16.385 ms, 0 dropped, 0 late, about 3.8 % of one A53 core, RSS 644 kB); outside M1-M3, not the AM62P M3 regression.
```

**`docs/platform-capabilities.md`, TI AM62P section, rows:**

```text
| `m2scene` runs, A53 Linux `tidss`, 2026-12-14 | Three guarded runs of 300 frames, `--profile generic`, LVDS-1 1024x600@58.843 on CRTC 38: base on plane 31 (primary) zpos 0, top (341x200 at 400,225, alpha `0x8000`) on plane 41 (overlay) zpos 1, scene accepted. DRM master freed by stopping the `slint-fx-demo` container and starting it again. Each run `RESULT frames=300 committed=301 latched=301 dropped=0 timeouts=0`, `VERDICT m2scene: DONE`, exit 0, 0 late. Commit to latched median 16.385 ms (16.375 to 16.392), p95 16.556, max 16.641; latch interval median 16.960 ms (the MODE line gives 16.994 ms), max 16.990; latched to released median 16.980 ms, max 19.022; CPU 190 to 200 ms in 5.1 s (about 3.8 % of one A53 core); VmRSS and VmHWM 644 kB. Bandwidth and power not available. Outside the milestones, not M3 | observed 2026-12-14 (`docs/observed/am62p-tidss-metrics-2026-12-14.md`) |
| Board state after the A53 metrics run | `slint-fx-demo` running again and rendering at 1024x600, same boot id, `TORIZON UP`, R5F `offline`, `/tmp` session directory removed, no `tidss` kernel message | observed 2026-12-14 (`docs/observed/am62p-tidss-metrics-2026-12-14.md`) |
```

**`docs/am62p-imx95-matrix.md`, AM62P cell of the "Commit / latch model"
row, sentence to add:**

```text
Linux `tidss` on the A53, outside M3: commit to latched median 16.385 ms over three `m2scene` runs of 300 frames, latched = committed, 0 dropped (observed (2026-12-14), [`observed/am62p-tidss-metrics-2026-12-14.md`](observed/am62p-tidss-metrics-2026-12-14.md)). The R5F-side commit-to-latch latency stays not observed.
```
