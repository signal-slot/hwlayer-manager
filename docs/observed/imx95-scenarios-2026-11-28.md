# i.MX95 Path A scenarios A1-A6: first board run, observed 2026-11-29

These runs are X-02/X-03 evidence for the i.MX95 Linux path and never count toward M1, M2 or M3 (plan #453 owns [`m1-imx95-report.md`](../m1-imx95-report.md); M2 is the i.MX95 Zephyr comparison, M3 the AM62P run).

This is the first run of the SoW §10 hardware integration scenarios A1-A6 on
the i.MX95 Linux path, the primary Path A of
[`board-scenarios.md`](../board-scenarios.md) §1. The runs used the
repository's runner [`scripts/board-scenarios.sh`](../../scripts/board-scenarios.sh)
over `tools/drm-harness`, on a Verdin iMX95 with its 10.1" LVDS panel, Weston
stopped for the runs and restored afterwards. A PASS here says that the
harness and the DRM backend behaved as the row asks on this board, once. It
satisfies no acceptance condition of M1, M2 or M3.

The file name carries 2026-11-28, the date the plan gave the page. The runs
took place on **2026-11-29** between 02:32 and 02:49 UTC (board clock), so
every *observed* tag on this page carries 2026-11-29.

Tags, as in [`platform-capabilities.md`](../platform-capabilities.md):
**observed** (from this board run, with the date), **read from source** (the
file is named), **inferred** (a conclusion, not seen). The A55 interrupt reads
of the same session are on a separate page:
[`imx95-irq-2026-11-28.md`](imx95-irq-2026-11-28.md).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Date | 2026-11-29, 02:32-02:49 UTC (board `date -u`) | observed 2026-11-29 |
| Kernel | `6.6.157-7.8.0` (`uname -r`) | observed 2026-11-29 |
| Image | Toradex Reference Multimedia Image 7.8.0: `/etc/os-release` `VERSION_ID=7.8.0-build.17`, `PRETTY_NAME="TDX Wayland with XWayland 7.8.0+build.17 (scarthgap)"` | observed 2026-11-29 |
| DRM | `/dev/dri/card0`, driver `imx95-dpu`; one connector `LVDS-1` (connector 41), CRTC 39; planes 31 (primary), 51, 59, 67, 75, 83 (overlay) on output 0, plane 42 (primary, not on output 0); `KEPT output=0 crtc=39 primary=31 overlay=51,59,67,75,83` (probe) | observed 2026-11-29 |
| Harness and runner | built from commit `c04d07387ebd94f455cfbc5b4c9af79f8f40ef35` with `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness` and `-p composition-drm --example probe` (static aarch64 musl) | observed 2026-11-29 |
| Weston before | `systemctl is-active weston` → `active` (02:32:53 UTC); the display-owner stop recorded `unit=weston.service was=active`, then `after stop: inactive` | observed 2026-11-29 |
| Weston after | the display-owner start printed `weston.service is active again`. `systemctl is-active weston` printed `active` at 02:42:42 and again at 02:42:48 UTC. After the extra A6 run (below) it printed `weston.service is active again`, then `active` at 02:49:17 and 02:49:22 UTC | observed 2026-11-29 |
| Board `/tmp` | everything copied or written there was removed at the end. `/tmp` then held only the image's own entries (`.X11-unix`, `.X0-lock`, `systemd-private-*`, ...), and no display stop record was left | observed 2026-11-29 |

Raw files: [`weston-stop.txt`](imx95-scenarios-2026-11-28/weston-stop.txt),
[`weston-start.txt`](imx95-scenarios-2026-11-28/weston-start.txt),
[`weston-start-after-a6-90s.txt`](imx95-scenarios-2026-11-28/weston-start-after-a6-90s.txt).

## Method

Read from source: [`scripts/board-scenarios.sh`](../../scripts/board-scenarios.sh) (rows and
pass rules), [`scripts/board-run-bundle.sh`](../../scripts/board-run-bundle.sh),
[`scripts/scenario-expect.py`](../../scripts/scenario-expect.py),
[`scripts/camera-check.py`](../../scripts/camera-check.py). The command lines
were as follows, with the ssh destination written as `<board>`:

```
# host: build
scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness
scripts/cross-aarch64.sh -p composition-drm --example probe
# host -> board /tmp: probe, drm-harness, scripts/board-scenarios.sh, a marker hook,
# and the display-owner stop/start remote scripts of scripts/imx95-session.sh
# (copied from its --dry-run output, see Deviations)
scp ... <board>:/tmp/
# probe and mode list (Weston still running)
scripts/board-run-bundle.sh --soc imx95 --kind caps --name probe --hostname <host> \
    --out docs/observed/imx95-scenarios-2026-11-28 -- ssh <board> -- /tmp/probe
scripts/board-run-bundle.sh --soc imx95 --kind caps --name modes --hostname <host> \
    --out docs/observed/imx95-scenarios-2026-11-28 -- ssh <board> -- \
    'for f in /sys/class/drm/card0-*/modes; do echo "== $f"; cat $f; done; cat /sys/class/drm/card0-LVDS-1/status'
# take the display
ssh <board> -- 'systemctl is-active weston; sh /tmp/do-stop.sh; systemctl is-active weston'
# A1-A6 (A6 with the harness default --loss master)
scripts/board-run-bundle.sh --soc imx95 --kind scenarios --name a1-a6 --hostname <host> \
    --out docs/observed/imx95-scenarios-2026-11-28 -- ssh <board> -- \
    'sh /tmp/board-scenarios.sh --out /tmp/board-scenarios --trace --hold 60 --seconds 30 --hook "sh /tmp/bscen-hook.sh" /tmp/drm-harness; echo "runner exit status: $?"'
# A6 with --loss disable
scripts/board-run-bundle.sh --soc imx95 --kind scenarios --name a6-disable --hostname <host> \
    --out docs/observed/imx95-scenarios-2026-11-28 -- ssh <board> -- \
    'sh /tmp/board-scenarios.sh --out /tmp/board-scenarios-disable --rows A6 --loss disable --trace --hold 60 --seconds 30 --hook "sh /tmp/bscen-hook.sh" /tmp/drm-harness; echo "runner exit status: $?"'
# give the display back, check twice
ssh <board> -- 'sh /tmp/do-start.sh; date -u; systemctl is-active weston; sleep 5; date -u; systemctl is-active weston'
# extra A6 run for the picture (see "Pictures"), with its own stop/start
scripts/board-run-bundle.sh --soc imx95 --kind scenarios --name a6-master-long --hostname <host> \
    --out docs/observed/imx95-scenarios-2026-11-28 -- ssh <board> -- \
    'sh /tmp/board-scenarios.sh --out /tmp/board-scenarios-long --rows A6 --loss master --trace --seconds 90 --hook "sh /tmp/bscen-hook.sh" /tmp/drm-harness; echo "runner exit status: $?"'
# cleanup: remove the listed /tmp files and the three result directories
```

The runner itself chooses `--source master` (A1, A2, A3, A5, A6) and
`--source kernel-lease` (A1 second run, A4) as each row says; no other source
was used. `/tmp/bscen-hook.sh` printed `HOOK <UTC time> ROW PHASE [LABEL]` and
appended the same line to a file in `/tmp` that the host followed, so the host
could take the camera pictures (below). It took no picture itself.

**A2 hold: 60 s**, `--hold 60` with the runner's assumed 60 fps, i.e.
`rotate --frames 3600 --buffers 3`. The harness reports
`wall_ms=60012`; the panel runs at 59.993 Hz (probe). 60 s is the length
proposed by the item; nothing argued for longer on a first run, and the
design's 10-minute figure is still "to be set once a first run shows the
cost" (`board-scenarios.md` A2). — *observed 2026-11-29* (frames, wall time).

Each hold of A1, A3, A4, A5 and A6 was 30 s (`--seconds 30`).

### Runner summary and exit status, verbatim

First invocation (rows A1-A6, A6 with `--loss master`), from
[`scenarios-2026-11-29-a1-a6.txt`](imx95-scenarios-2026-11-28/scenarios-2026-11-29-a1-a6.txt), *observed 2026-11-29*:

```
A1 startup PASS
A2 steady-state PASS
A3 stop-restart PASS
A4 lease-loss PASS
A5 modeset BLOCKED
A6 display-recovery FAIL
runner exit status: 1
```

Second invocation (`--rows A6 --loss disable`), from
[`scenarios-2026-11-29-a6-disable.txt`](imx95-scenarios-2026-11-28/scenarios-2026-11-29-a6-disable.txt), *observed 2026-11-29*:

```
A1 startup NOT-RUN
A2 steady-state NOT-RUN
A3 stop-restart NOT-RUN
A4 lease-loss NOT-RUN
A5 modeset NOT-RUN
A6 display-recovery FAIL
runner exit status: 1
```

Third invocation (`--rows A6 --loss master --seconds 90`, for the picture
only), from [`scenarios-2026-11-29-a6-master-long.txt`](imx95-scenarios-2026-11-28/scenarios-2026-11-29-a6-master-long.txt):
the same NOT-RUN lines, `A6 display-recovery FAIL`, `runner exit status: 1`.
— *observed 2026-11-29*.

### A5 mode list

From the probe (`output 0: crtc 39 1280x800 @ 59.993 Hz`), from sysfs
(`/sys/class/drm/card0-LVDS-1/modes` holds the single line `1280x800`,
`status` `connected`), and from the harness
(`connector_modes connector=LVDS-1 current=1280x800@60 count=1 modes=1280x800@60`).
**The LVDS panel offers one mode, 1280x800.** — *observed 2026-11-29*
([`caps-2026-11-29-probe.txt`](imx95-scenarios-2026-11-28/caps-2026-11-29-probe.txt),
[`caps-2026-11-29-modes.txt`](imx95-scenarios-2026-11-28/caps-2026-11-29-modes.txt),
[`A5/modeset.log`](imx95-scenarios-2026-11-28/A5/modeset.log)).

## Board: verdin-imx95

Host time is the time the row's verdict was decided: the end of its last hold,
from the runner's `HOOK` lines (board clock, UTC). Detail quotes `result.txt`
verbatim (evidence lines between backticks). The camera verdicts come after
the log evidence. A picture never passes a row; see "Pictures".

| Row | Verdict | Host time | Tag | Detail |
| --- | --- | --- | --- | --- |
| A1 | PASS | 2026-11-29T02:34:00Z | observed | `SCENARIO startup PASS`; master: `exit=0`, `VERDICT two-planes PASS 2 buffers on planes 31,51 (bottom,top)`, `commits=1 latched=1`, `trace: commit=1 latched=1 released=0 dropped=0 device_lost=0 lines=5`; kernel-lease: the same four lines (log: `lease route=kernel ... connector_name=LVDS-1 crtc=39 primary=31 overlays=51,59,67,75,83`, `lease_check ... not_leased=- leased_not_seen=-`). Camera: one picture in the A1 holds, camera-check **PASS** (`A1-hold`) |
| A2 | PASS | 2026-11-29T02:35:00Z | observed | `SCENARIO steady-state PASS`; `hold=60s fps=60 (assumed) frames=3600 buffers=3 allow_drops=0`; `exit=0`; `VERDICT rotate PASS 3600 frames, 3 buffers per plane, 7198 releases in order, 0 dropped, 0 missed vblanks`; `trace: commit=3600 latched=3600 released=7198 dropped=0 device_lost=0 lines=21599`; `frames=3600 presented=3600 dropped=0 releases=7198 order_violations=0`. Log: `resources scenario=rotate wall_ms=60012 cpu_user_ms=3150 cpu_sys_ms=18220 cpu_pct=35.6 rss_kib=1756 peak_rss_kib=2072`. Camera: two pictures, camera-check **FAIL** (`A2-hold-1`, blue at distance 66.4 > 60, the camera was refocusing) and **PASS** (`A2-hold-2`) |
| A3 | PASS | 2026-11-29T02:38:01Z | observed | `SCENARIO stop-restart PASS`; `TERM: exit=0 after commits=1`, `trace: commit=1 latched=1 ...`, restart: `exit=0`, `VERDICT two-planes PASS 2 buffers on planes 31,51 (bottom,top)`, `commits=1 latched=1`; `KILL: exit=137 after commits=1`, `trace: commit=0 latched=0 released=0 dropped=0 device_lost=0 lines=1`, restart: `exit=0`, `VERDICT two-planes PASS 2 buffers on planes 31,51 (bottom,top)`, `commits=1 latched=1`. Camera: four pictures, each in a window across two phases (hold / post-stop / restart), all camera-check **PASS** on the two-planes colours; which phase each shows is not settled (see Pictures) |
| A4 | PASS | 2026-11-29T02:38:33Z | observed | `SCENARIO lease-loss PASS`; `exit=0`; `VERDICT revoke PASS 60 frames on planes 31,51, then revoked: DeviceLost once, buffers 3,6 released`; `trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=365`; `lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0`; `commit-like records after before_revoke=0`. Camera: frozen frame after the revoke, camera-check **PASS** (`A4-hold`) |
| A5 | BLOCKED | 2026-11-29T02:38:33Z | observed | `SCENARIO modeset BLOCKED`; `exit=3`; `connector=LVDS-1 current=1280x800@60 modes listed=1`; `VERDICT modeset BLOCKED the connector offers only one mode (1280x800@60, 1 listed)`. Reason: the LVDS panel offers one mode, 1280x800 (mode list above). No hold, no picture (the hook's `hold-start`/`hold-end` came at once) |
| A6 | FAIL | 2026-11-29T02:39:33Z | observed | `--loss master`: `SCENARIO display-recovery FAIL`; `exit=0`; `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 1800 commits`; `trace: commit=3601 latched=3601 released=7198 dropped=0 device_lost=0 lines=21608`; `loss=master made=ok crtc_active_after_loss=false`; `first=error:validate:Backend(Platform(13)) first_ms=0 second=error:commit:Backend(Rejected) master_back=ok`; `reported=true still_busy=5,6 relatched=1800 crtc_active_end=true`; `recovery-before: commits=1801 latched=1801`; `recovery-after: commits=1800 latched=1800`; `failed: buffers still held after the loss: 5,6`. `--loss disable` (2026-11-29T02:41:19Z): `SCENARIO display-recovery FAIL`; `exit=0`; `VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 0 ms; no buffer held beyond the last latched frame (7,8); a new run latched 1801 commits`; `trace: commit=3601 latched=3601 released=7198 dropped=0 device_lost=0 lines=21606`; `loss=disable made=ok crtc_active_after_loss=false`; `first=error:commit:Backend(Rejected) first_ms=0 second=- master_back=-`; `reported=true still_busy=7,8 relatched=1801 crtc_active_end=true`; `recovery-before: commits=1800 latched=1800`; `recovery-after: commits=1801 latched=1801`; `failed: buffers still held after the loss: 7,8`. Both fail only on the runner's `still_busy=-` rule; the harness judges PASS (Defects, D1). Camera: before the loss **PASS** in both variants; the recovered picture (GREEN with YELLOW rectangle) seen and camera-check **PASS** in the extra `--loss master --seconds 90` run (`A6-master-long-after`); the two 30 s variants' "after" pictures were taken mostly after the run had ended (dark panel, camera-check FAIL, not counted) |

The harness's own `recovery_result` line of the `--loss master` run also
records `last_shown=5,6 not_released=-`:
`recovery_result loss=master made=ok first=error:validate:Backend(Platform(13)) first_ms=0 reported=true second=error:commit:Backend(Rejected) still_busy=5,6 last_shown=5,6 not_released=- master_back=ok relatched=1800 crtc_active_end=true`.
— *observed 2026-11-29* ([`A6/recovery.log`](imx95-scenarios-2026-11-28/A6/recovery.log)).

The extra A6 run (`--loss master --seconds 90`) gave the same verdict shape:
`reported=true still_busy=5,6 relatched=5401 crtc_active_end=true`,
`failed: buffers still held after the loss: 5,6`
([`A6/result-loss-master-90s.txt`](imx95-scenarios-2026-11-28/A6/result-loss-master-90s.txt)).
Its trace and log are not committed (6.5 MB and 1 MB); only its `result.txt`
and `trace-check` output are. — *observed 2026-11-29*.

No kernel message was logged during the runs: the dmesg tail read after
them ended with a boot-time line (`[ 22.238232] platform sound: deferred
probe pending`). — *observed 2026-11-29*.

## X-03 trace events

Every harness run wrote a trace (`--trace`), and the runner checked each one
with the harness's `trace-check` against the harness records. No row failed a
trace comparison. When the logs were collected, two comment lines were
prepended to each `.trace` file: `# date: 2026-11-29` and a `# hardware
evidence: ...` line, as
[`trace-format.md`](../trace-format.md) §5.1 asks of whoever collects a log.
The harness writes neither. The `CETRACE` lines are unchanged.

`sh scripts/check-trace-log.sh docs/observed/imx95-scenarios-2026-11-28/*/*.trace`
(11 files, in glob order A1/kernel-lease, A1/master, A2/rotate, A3/KILL,
A3/TERM, A3/restart-after-KILL, A3/restart-after-TERM, A4/revoke, A5/modeset,
A6/recovery-loss-disable, A6/recovery), output verbatim:

```
ok
ok
ok
ok
ok
ok
ok
ok
ok
ok
ok
```

Exit status 0. Without the added date line, the same check failed on every
file with `no "# date: YYYY-MM-DD" comment line` (see Deviations). — *observed
2026-11-29*.

Event kinds per trace (`ev=` of the `CETRACE` lines, counted on the host):

| Trace | validate | commit | latched | released | dropped | other |
| --- | --- | --- | --- | --- | --- | --- |
| A1/master | 1 | 1 | 1 | 0 | 0 | hdr 1, check 1 |
| A1/kernel-lease | 1 | 1 | 1 | 0 | 0 | hdr 1, check 1 |
| A2/rotate | 3600 | 3600 | 3600 | 7198 | 0 | hdr 1, check 3600 |
| A3/TERM | 1 | 1 | 1 | 0 | 0 | hdr 1, check 1 |
| A3/restart-after-TERM | 1 | 1 | 1 | 0 | 0 | hdr 1, check 1 |
| A3/KILL | 0 | 0 | 0 | 0 | 0 | hdr 1 (the rest was lost with the process) |
| A3/restart-after-KILL | 1 | 1 | 1 | 0 | 0 | hdr 1, check 1 |
| A4/revoke | 62 | 60 | 60 | 120 | 0 | hdr 1, check 61, device_lost 1 |
| A5/modeset | 0 | 0 | 0 | 0 | 0 | hdr 1 (BLOCKED before any commit) |
| A6/recovery (master) | 3603 | 3602 | 3601 | 7198 | 0 | hdr 1, check 3603 |
| A6/recovery-loss-disable | 3602 | 3602 | 3601 | 7198 | 0 | hdr 1, check 3602 |
| **total** | **10872** | **10869** | **10867** | **21714** | **0** | hdr 11, check 10871, device_lost 1 |

X-03 event types confirmed in board traces: **validate** (10872), **commit**
(10869), **latched** (10867), **released** (21714), plus `check` (the plane
assignment, with `assign=` per layer) and `device_lost` (1, A4). **dropped:
none.** No run dropped a frame (`dropped=0` everywhere), so the `dropped`
event was never emitted and stays **unconfirmed on hardware**. The runner's
strict `trace-check` parse passed on all 11 traces: the counts are in each
`*.trace-check` file. Every log except `A3/KILL.log` (the process was
killed) ends with the harness's own `trace lines=N failed=0` record. —
*observed 2026-11-29*.

## Pictures

Camera: the tailvision unit over the panel, through its MCP server
(`capture_debug`, raw 4608x2592 frame). The camera is upside down
(rotation 180) and sees only part of the panel: the panel's upright top
band is outside the frame, so camera-check's `auto` and `full` panel modes
cannot be used. — *observed 2026-11-29*.

How each picture was judged:

1. The harness's top plane is always at (w/4, h/4) with size (w/2, h/2)
   (`tools/drm-harness/src/scenarios.rs` `two_planes`, `rotate`, `revoke`,
   `recovery`; *read from source*). Its four corners were found in the
   upright picture: the largest red-or-yellow region (R > 140, B < 120,
   R - B > 80), extreme points along the diagonals. The panel corners came
   from extrapolating the homography that maps the unit square
   0.25..0.75 onto those four corners. They were passed to camera-check as
   explicit pixel corners, some outside the picture. A dark picture took the
   corners of the picture before it. The helper that did this is a session
   script and is not committed; each `*.check.txt` records the corners it
   found and derived.
2. The EXPECT files come from
   `scripts/scenario-expect.py --scenario <two-planes|rotate|revoke|recovery --phase before|after> --width 1280 --height 800 --rotation 180`,
   with three changes. The panel is set to those corners. The bottom-plane
   region (top band, out of frame) moves to `[0.06, 0.40, 0.20, 0.60]`, the
   left middle. And the expected colours change as follows.
3. Colours: with the harness colours (blue `0,32,128`, red `224,16,16`),
   every picture failed even at tolerance 100. The camera sees blue as about
   `20,118,196` and red as about `218,107,65`
   ([`camera/first-pass-harness-colours/`](imx95-scenarios-2026-11-28/camera/first-pass-harness-colours)).
   Following the camera-check README ("use colours measured from a
   calibration picture of the same camera"), BLUE and RED were set to the
   colours measured in the A6 long run's pre-loss picture
   (`A6-master-long-before`, which therefore passes by construction), at
   tolerance 60. No calibration picture exists for GREEN and YELLOW, so the
   recovery "after" checks use the harness colours at tolerance 100.
4. Each capture took about 30 to 60 s from request to file. The time stamps
   below are request and return times on the host. The phase a picture
   shows is the hold that covers that whole window; where a window spans
   two phases, both are named.

| Picture | Window (UTC) | Phase | camera-check | Measured (bottom / top) |
| --- | --- | --- | --- | --- |
| `A1-hold` | 02:32:55-02:33:45 | A1 hold (master or kernel-lease) | PASS | 20,116,195 / 215,107,66 |
| `A2-hold-1` | 02:33:46-02:34:26 | A2 rotate hold (bar visible) | FAIL (blue distance 66.4, tol 60) | 0,155,246 / 242,143,58 |
| `A2-hold-2` | 02:34:27-02:34:55 | A2 rotate hold | PASS | 2,130,230 / 235,105,45 |
| `A3-TERM-window` | 02:35:01-02:35:57 | A3 TERM hold or post-stop TERM | PASS | 20,117,195 / 215,107,65 |
| `A3-TERM-window-2` | 02:35:58-02:36:49 | A3 post-stop TERM or restart TERM | PASS | 21,121,197 / 215,106,65 |
| `A3-KILL-window` | 02:36:50-02:37:31 | A3 KILL hold or post-stop KILL | PASS | 20,120,196 / 216,104,64 |
| `A3-KILL-window-2` | 02:37:32-02:38:14 | A3 post-stop KILL or restart KILL | PASS | 21,120,198 / 221,105,64 |
| `A4-hold` | 02:38:15-02:38:44 | A4 frozen frame after the revoke | PASS | 2,135,235 / 231,123,63 |
| `A6-master-before` | 02:38:45-02:39:25 | A6 master, before the loss | PASS | 21,121,198 / 221,106,64 |
| `A6-master-after` | 02:39:26-02:40:02 | recovery hold ended 02:39:33: mostly after the run | FAIL, not counted (dark: 17,22,17 / 24,30,25) | |
| `A6-disable-before` | 02:40:05-02:41:03 | A6 disable, before the loss | PASS | 22,123,199 / 220,105,63 |
| `A6-disable-after` | 02:41:04-02:41:51 | recovery hold ended 02:41:19: mostly after the run | FAIL, not counted (dark, room reflection: 118,130,119 / 152,162,147) | |
| `A6-master-long-before` | 02:46:18-02:46:55 | A6 master 90 s, before the loss (02:46:02-02:47:32) | PASS (calibration picture) | 20,117,196 / 220,112,65 |
| `A6-master-long-after` | 02:47:36-02:48:10 | A6 master 90 s, recovery hold (02:47:32-02:49:02) | PASS (green 74.8, yellow 96.7, tol 100) | 65,188,73 / 199,210,86 |

— *observed 2026-11-29* (pictures and measurements). The EXPECT files, the
camera-check output and a 640-pixel upright thumbnail of each picture are in
[`camera/`](imx95-scenarios-2026-11-28/camera). The full camera frames
(0.3 to 0.9 MB each) are not committed.

What the pictures add:

- The two-plane picture (blue full screen, red rectangle with yellow edge in
  the middle) was on the panel in A1, A3 and A6 before the loss. The rotate
  bar was visible in A2, and A4 showed the rotate frame frozen after the
  revoke. — *observed 2026-11-29*.
- After the recovery, the panel showed the new run's picture (GREEN, YELLOW
  rectangle with a BLUE edge) while the new run held it. — *observed
  2026-11-29* (90 s run).
- After an A6 run had ended (master and disable), the panel was dark with
  the backlight on (`bl_power=0 brightness=4 actual=4` of
  `backlight-lvds-native`; `card0-LVDS-1` `enabled`, `dpms` `On`). After
  Weston was started again the panel showed Weston's desktop. — *observed
  2026-11-29*. Why the panel goes dark at exit (the harness's restore at
  exit, or the DRM core's restore on last close) was not looked into. —
  *inferred*: not a row failure, since the design asks for the picture
  during the new run, not after it.
- Whether the panel keeps the last frame after a SIGTERM or SIGKILL (A3
  post-stop) cannot be told from these pictures: every window that covers a
  post-stop phase also covers a hold. — *not measured*.

## Deviations from the design in `board-scenarios.md` §1

- **Session script.** `scripts/imx95-session.sh` was not run: on this host the
  agent could not run it (it needs `IMX95_SSH` exported, and this
  environment refused both forms of setting it). Its remote steps were run
  instead, copied word for word from its `--dry-run` output into
  `/tmp/do-stop.sh` and `/tmp/do-start.sh`. These are the display-owner stop
  (records `unit=`/`was=` in `/tmp/imx95-session.display`, stops the unit)
  and the display-owner start (starts it only if it was active, waits up to
  30 s, removes the record). The deploy and cleanup steps were done by
  hand, with the same `/tmp/imx95-session.files` list. The BusyBox `fuser`
  on the image rejects `-v`, so the stop's holder listing printed a usage
  message. — *observed 2026-11-29*.
- **Runner instead of `run`.** The design's per-row steps
  (`imx95-session.sh run ...`) were replaced by `board-scenarios.sh`, which
  runs all rows in one process on the board. — as planned by the item.
- **Picture hook.** `scripts/picture-hook.sh` was not used. The runner
  executes its hook on the board, and the camera is reachable only from the
  host's MCP client. The board hook only marked the holds, and the pictures
  were requested by hand on those markers. With about 30 s per capture,
  several pictures span two phases. EXPECT files and verdicts were made
  after the session (Pictures).
- **camera-check inputs.** Panel corners extrapolated from the top plane,
  the bottom-plane region moved into the frame, colours calibrated on one
  picture (tolerance 60) or the harness colours at tolerance 100 for
  GREEN/YELLOW. The design assumed an `EXPECT.json` with measured panel
  corners. The panel cannot be fully seen with the camera where it is.
- **A2** used `rotate --frames 3600 --buffers 3` (60 s), not `move` and not
  10 minutes. No memory-growth bound was applied. The harness printed
  `rss_kib=1756 peak_rss_kib=2072`.
- **A3** recorded no per-row `dmesg` tail. One dmesg read after all rows
  showed no new kernel lines.
- **A4**: only the kernel-lease route. `--source dlm` was not built or run,
  and the optional restart-after-revoke was not run.
- **A5** is BLOCKED (one mode). The design's fallback, "else a disable/enable
  of the CRTC", is not what the runner's A5 does. A CRTC off/on is covered
  only by A6 `--loss disable`.
- **A6**: the loss was made by the harness (`--loss master`: a second
  descriptor takes master and turns the CRTC off; `--loss disable`: the CRTC
  turned off), not by `display-owner start` while the harness runs. Weston
  was not involved in the recovery. An extra `--loss master --seconds 90`
  run was added for the picture.
- **Date.** The runs took place on 2026-11-29; the files keep the
  2026-11-28 names the plan gave them. The `board-run-bundle.sh` output files
  are named with the real date (`*-2026-11-29-*.txt`).
- **Bundle headers.** `board-run-bundle.sh` ran on the host (the command
  being `ssh <board> -- ...`), so it wrote the host's `uname -r` in the
  `# kernel:` header. That line was corrected by hand to the board's
  `6.6.157-7.8.0` in all five files, with a note in the line.
- **Trace date line** prepended on collection (X-03 trace events).
- **Weston's client.** Before the session, the panel showed a Weston client
  (a cover-flow media screen). After Weston was restarted, the panel showed
  the plain desktop. The client is not a systemd service (none listed,
  none failed), so it was not restarted. Only `systemctl is-active weston`
  was the restore criterion. — *observed 2026-11-29*.

## Defects

- **D1 (runner, A6 rule): `scripts/board-scenarios.sh` still requires
  `still_busy=-` after a recovery.** Since commit `21cd12a` ("drm-harness:
  recovery: hold only the last latched frame against the engine"), the
  harness accepts busy buffers that are exactly the last latched frame. A
  failed validate or commit changes no buffer state, and the frame stays on
  the planes while the CRTC is off. The harness prints them as `last_shown`,
  and the real failure set as `not_released`. The runner was not updated:
  line 542, `[ "$busy" = - ] || fail "buffers still held after the loss:
  $busy"`, reads `still_busy`. On this board every A6 run ends with
  `VERDICT recovery PASS ...` and `still_busy=5,6 last_shown=5,6
  not_released=-` (master) or `still_busy=7,8` (disable), and the row FAILs
  only on that rule. Failing evidence:
  [`A6/result.txt`](imx95-scenarios-2026-11-28/A6/result.txt),
  [`A6/result-loss-disable.txt`](imx95-scenarios-2026-11-28/A6/result-loss-disable.txt),
  [`A6/recovery.log`](imx95-scenarios-2026-11-28/A6/recovery.log) (the
  `recovery_result` line). The fix belongs in a separate item: the runner
  should judge `not_released` (`-` required) instead of `still_busy`, with a
  host test in `scripts/board-scenarios.test.sh` using a mocked
  `recovery_result` with `still_busy=5,6 last_shown=5,6 not_released=-`, and
  then a board re-run of A6, both `--loss` variants. The A6 header comment
  of the runner (`still_busy=-`) needs the same change. — *observed
  2026-11-29* (verdict lines); the mismatch is *read from source*
  (`scripts/board-scenarios.sh:542`, `git show 21cd12a`).
- No defect was seen in the DRM backend or the harness. Pictures, trace
  checks and harness verdicts agree on A1-A4 and on the A6 harness verdict.
  — *inferred*.

## Rows to change elsewhere

Not edited here. For the open-issues refresh:

- **`open-issues.md` X-02.** The i.MX95 Linux path now has a repeatable
  runner with result files, run once on hardware (2026-11-29, kernel
  6.6.157-7.8.0, this page). A1 startup, A2 steady state (60 s), A3
  stop/restart (TERM and KILL) and A4 lease loss (kernel lease) PASS. A5 modeset
  BLOCKED (the LVDS panel offers one mode). A6 display recovery FAIL on the
  runner's stale `still_busy` rule only (D1): the harness verdict was PASS for
  `--loss master` and `--loss disable`, and the recovered picture was seen.
  Still open: not in CI; A6 needs D1 fixed and a re-run; A5 needs a sink with
  two modes, or another definition of the modeset row on a one-mode panel.
- **`open-issues.md` X-03.** Confirmed in board traces (2026-11-29, i.MX95,
  `CETRACE v=1`, the runner's strict `trace-check` passed on all 11 traces):
  `validate`, `commit`, `latched` and `released`, plus `check` (resource
  assignments, `assign=`) and `device_lost`. **`dropped` was not emitted**: no
  drops happened, so it is still not shown on hardware and needs a run that
  forces a drop. The harness does not write the `# date:` line that
  `trace-format.md` §5.1 requires; the collector added it.
- **`open-issues.md` M2-09.** On the A55 the DPU node's interrupt parent is
  the display-mix IRQSTEER (`0x4b0b0000`, GIC SPI 214-218, 303, 303, 219), as
  read from source. `/proc/interrupts` lists the DPU lines in the DPU driver's
  own domains (`DPU DISP IRQ0/IRQ2`, `DPU COMCTRL IRQ`), not in the `irqsteer`
  domain. The only `irqsteer` line is the pixel interleaver (hwirq 62). By
  the grouping, stream 0 rides on SPI 215, the number of the M7's
  `DISP_IRQSTEER1`. TRDC/DID and the M7 side stay open
  ([`imx95-irq-2026-11-28.md`](imx95-irq-2026-11-28.md)).
- **`board-scenarios.md` §1, Path A rows** (each "not verified on hardware"
  today):
  - A1: observed PASS 2026-11-29 (both sources, camera-check PASS).
  - A2: observed PASS with a 60 s `rotate` hold. "The bounds" remain open.
    One run gave `0 dropped, 0 missed vblanks`, peak RSS 2072 KiB.
  - A3: observed PASS (TERM exit 0, KILL exit 137, both restarts latched on
    planes 31,51).
  - A4: observed PASS on the kernel-lease route; DLM still not run.
  - A5: BLOCKED. Record the mode list: `LVDS-1` offers only `1280x800@60`.
    The "whether the LVDS panel offers more than one mode is not recorded"
    gap is closed.
  - A6: FAIL on runner rule D1; harness PASS for both loss kinds; recovered
    picture observed. The pass wording "releases buffers" should say "holds
    no buffer beyond the last latched frame", as the harness now judges.
  - Common gaps: "`EXPECT.json` for the panel corners" stays open, because
    the camera does not see the whole panel. "Fixed trace format (X-03)" is
    met for `CETRACE v=1` except `dropped`.
