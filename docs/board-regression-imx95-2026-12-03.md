# Board regression run: Verdin iMX95 Linux DRM path, board camera, observed 2026-12-03

This run is X-02/X-03/X-05 evidence for the i.MX95 Linux path (SoW §10
bullets 3, 4 and 5: hardware integration scenarios, structured traces and
camera verification in one regression run).
This run never counts toward M1, M2 or M3.
M1 is plan #453's condition-based report
([`m1-imx95-report.md`](m1-imx95-report.md)), M2 the i.MX95 Zephyr
comparison, M3 the AM62P run.

The run used [`scripts/board-regression.sh`](../scripts/board-regression.sh)
(method: [`board-regression.md`](board-regression.md), wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md))
on rows A1-A6 of [`board-scenarios.md`](board-scenarios.md), made with
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on a Verdin
iMX95 with its 10.1" LVDS panel (1280x800), Weston stopped for the run and
started again afterwards. Pictures came from the board camera (the camera
unit over the panel, mounted upside down: rotation 180, explicit corners).

Tags: **observed 2026-12-03** (seen in this run), **read from source**
(file named), **inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `ea7eb76` (`git rev-parse --short HEAD` of the workspace, the integration tip the item started from) | observed 2026-12-03 |
| Harness | `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness` (static aarch64 musl) at that commit | observed 2026-12-03 |
| Board time of the run | 18:37:05-18:50:35 UTC (A1-A6, then A1 alone); A2 alone again 20:36:07-20:38:01 UTC (board `date -u`) | observed 2026-12-03 |
| Kernel | `6.6.157-7.8.0` (`uname -r` on the board) | observed 2026-12-03 |
| Weston | `weston 12.0.4` (`weston --version`) | observed 2026-12-03 |
| Image | `VERSION_ID=7.8.0-build.17`, `PRETTY_NAME="TDX Wayland with XWayland 7.8.0+build.17 (scarthgap)"` | observed 2026-12-03 |
| Display units | `display-guard.sh detect` listed `weston.service` only | observed 2026-12-03 |
| Panel modes | one, `1280x800@60` (A5 harness record) | observed 2026-12-03 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and a marker hook copied to `/tmp` only; all removed at the end of each session, `/tmp` then held only the image's own entries ([`board-after.txt`](board-regression/imx95-2026-12-03/board-after.txt), [`board-after-a2-rerun.txt`](board-regression/imx95-2026-12-03/board-after-a2-rerun.txt)) | observed 2026-12-03 |

No package was installed on the board, the U-Boot environment and the eMMC
boot areas were not touched, and no DRM, udev or seat configuration was
changed. — observed 2026-12-03 (commands of this run).

## Display state before and after

Verbatim from [`display-stop.txt`](board-regression/imx95-2026-12-03/display-stop.txt)
and [`display-restore.txt`](board-regression/imx95-2026-12-03/display-restore.txt),
observed 2026-12-03:

```
Thu Dec  3 18:37:05 UTC 2026
before: weston active
Stopping 'weston.service', but its triggering units are still active:
weston.socket
DISPLAY-GUARD stopped weston.service
stop exit 0
after stop: weston inactive
```

```
Thu Dec  3 18:50:28 UTC 2026
DISPLAY-GUARD restored weston.service active
restore exit 0
Thu Dec  3 18:50:30 UTC 2026
weston active
weston.socket active
Thu Dec  3 18:50:35 UTC 2026
weston active
harness processes: 0
```

`systemctl is-active weston` printed `active` before the run and `active`
twice after `display-guard.sh restore`, 5 s apart; `pgrep -c drm-harness`
printed 0. `weston.socket` was not stopped (systemd's message above shows it
stayed active through the run) and was `active` afterwards. A camera picture
taken after the restore shows Weston's desktop on the panel
([`weston-restored.jpg`](board-regression/imx95-2026-12-03/camera/thumbs/weston-restored.jpg)).
— observed 2026-12-03.

The A2 rerun (see "Deviations") stopped and restored Weston the same way,
verbatim from [`display-stop-a2-rerun.txt`](board-regression/imx95-2026-12-03/display-stop-a2-rerun.txt)
and [`display-restore-a2-rerun.txt`](board-regression/imx95-2026-12-03/display-restore-a2-rerun.txt),
observed 2026-12-03:

```
Thu Dec  3 20:36:07 UTC 2026
before: weston active
Stopping 'weston.service', but its triggering units are still active:
weston.socket
DISPLAY-GUARD stopped weston.service
stop exit 0
after stop: weston inactive
```

```
Thu Dec  3 20:37:35 UTC 2026
DISPLAY-GUARD restored weston.service active
restore exit 0
Thu Dec  3 20:37:37 UTC 2026
weston active
weston.socket active
Thu Dec  3 20:37:42 UTC 2026
weston active
harness processes: 0
```

`systemctl is-active weston` printed `active` before the rerun and `active`
twice after the restore, 5 s apart; `pgrep -c drm-harness` printed 0. A
picture taken after the restore shows Weston's desktop again
([`weston-restored-a2-rerun.jpg`](board-regression/imx95-2026-12-03/camera/thumbs/weston-restored-a2-rerun.jpg)).
— observed 2026-12-03.

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios.sh`, `docs/camera-check-boards.md` §1-§2,
`scripts/display-guard-README.md`. The command lines, with the ssh
destination written as `<board>`:

```
# host
scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh rg-hook.sh <board>:/tmp/
ssh <board> -- 'systemctl is-active weston; sh /tmp/display-guard.sh stop /tmp/rg-display.state; systemctl is-active weston'
# main run, rows A1-A6
ssh <board> -- 'sh /tmp/board-scenarios.sh --out /tmp/rg-scen --trace --hold 60 --seconds 60 --pause 20 --hook "sh /tmp/rg-hook.sh" /tmp/drm-harness'
# A1 again, alone (see "Deviations")
ssh <board> -- 'sh /tmp/board-scenarios.sh --out /tmp/rg-scen-a1 --rows A1 --trace --seconds 60 --hook "sh /tmp/rg-hook.sh" /tmp/drm-harness'
ssh <board> -- 'sh /tmp/display-guard.sh restore /tmp/rg-display.state; systemctl is-active weston; sleep 5; systemctl is-active weston; pgrep -c drm-harness'
# A2 again, alone (see "Deviations"), same harness build (ea7eb76), files copied again
ssh <board> -- 'systemctl is-active weston; sh /tmp/display-guard.sh stop /tmp/rg-display.state; systemctl is-active weston'
ssh <board> -- 'sh /tmp/board-scenarios.sh --out /tmp/rg-scen-a2 --rows A2 --trace --hold 60 --hook "sh /tmp/rg-hook.sh" /tmp/drm-harness'
ssh <board> -- 'sh /tmp/display-guard.sh restore /tmp/rg-display.state; systemctl is-active weston; sleep 5; systemctl is-active weston; pgrep -c drm-harness'
# judge, on the host
sh scripts/board-regression.sh judge RUNDIR --board imx95 --commit ea7eb76 --date 2026-12-03 \
    --source board --capture camera --corners 0.1009,0.0906,0.9530,0.2342,0.9323,1.0484,0.1393,1.4613 \
    --width 1280 --height 800 --evidence EV --out summary.txt
# A2 rerun, judged alone with the same corners (rows other than A2 NOT-RUN)
sh scripts/board-regression.sh judge RUNDIR-A2 --board imx95 --commit ea7eb76 --date 2026-12-03 \
    --source board --capture camera --corners 0.1009,0.0906,0.9530,0.2342,0.9323,1.0484,0.1393,1.4613 \
    --width 1280 --height 800 --evidence EV-A2 --out summary-a2-rerun.txt
sh scripts/board-regression.sh compare summary.txt docs/board-regression/imx95-2026-12-03.baseline
BOARD_RUN_BUNDLE_UNAME=6.6.157-7.8.0 sh scripts/board-regression.sh bundle RUNDIR --soc imx95 \
    --out docs/board-regression/imx95-2026-12-03 --hostname <name> ...
```

- **Holds** (runner output, observed 2026-12-03). A2 `--hold 60` (3600
  frames); every other hold `--seconds 60`; A3 `--pause 20`.
- **Pictures.** The board hook only appended `UTC ROW PHASE [LABEL]` to a
  file in `/tmp`. A host loop followed that file over ssh and, for each
  `hold-start` and `restart-start`, asked the camera unit's MCP server for
  two raw 2304x1296 frames (`take_screenshot raw=true`), about 10-13 s each,
  and wrote `pictures.log` in `picture-hook.sh`'s format
  ([`camera/pictures.log`](board-regression/imx95-2026-12-03/camera/pictures.log);
  request and return times in
  [`marks-main-run.txt`](board-regression/imx95-2026-12-03/camera/marks-main-run.txt)
  and [`marks-a1-rerun.txt`](board-regression/imx95-2026-12-03/camera/marks-a1-rerun.txt)).
  The full frames are not committed; 480-pixel upright thumbnails are in
  [`camera/thumbs/`](board-regression/imx95-2026-12-03/camera/thumbs).
  For the A2 rerun the host called the same MCP tool (`take_screenshot
  raw=true`) from a small client; the unit returned 4608x2592 frames this
  time, about 8 s each, the first one second into the hold
  ([`marks-a2-rerun.txt`](board-regression/imx95-2026-12-03/camera/marks-a2-rerun.txt)).
  The camera's field of view is the same (the panel edges sit at the same
  fractions of the frame as in the A1 thumbnails), so the fractional corners
  below apply unchanged. This host's `python3 -I` has no Pillow, so the two
  JPEGs were converted to PNG with Pillow 13.0.0 (same decoder) before the
  wrapper judged them; `pictures.log` names the PNGs.
- **Corners, derived once.** From the first A1 picture (two-planes: blue full
  screen, red top plane with yellow edge at screen 0.25..0.75, read from
  source `tools/drm-harness/src/scenarios.rs` as cited in
  `docs/platform-capabilities.md` (i.MX95 section)): three corners of the top
  plane and the two panel corners in view, a least-squares homography from
  screen to upright picture (largest misfit 5.9 px), evaluated at the unit
  square. TL, TR, BR, BL as fractions of the upright picture:
  `0.1009,0.0906,0.9530,0.2342,0.9323,1.0484,0.1393,1.4613` (the camera
  does not see the panel's upright bottom band, so BR and BL lie outside the
  picture). Reused for every picture of the session, the A2 rerun included. Helper and its output:
  [`camera/corners-helper.py.txt`](board-regression/imx95-2026-12-03/camera/corners-helper.py.txt),
  [`camera/corners.txt`](board-regression/imx95-2026-12-03/camera/corners.txt).
  — observed 2026-12-03.
- **EXPECT.** Written by the wrapper's `expect` set (`scenario-expect.py`,
  1280x800, `--rotation 180`, panel `corners`)
  ([`camera/expect/`](board-regression/imx95-2026-12-03/camera/expect)).
  A6 took two pictures per hold, so its four `hold-start` pictures were given
  `RUNDIR/expect/A6-hold-start-K.json` files: K=1,2 the wrapper's `recovery
  --phase before`, K=3,4 its `--phase after`
  ([`camera/expect/run-override-*`](board-regression/imx95-2026-12-03/camera/expect)).
  Without them the wrapper would judge K=2 (a before picture) as "after".

## Results

Verdicts are the wrapper's `summary.txt` (strict: the harness colours of
`scenario-expect.py`). The "calibrated" column is a diagnostic second
judgement of the same pictures (below); it is not the baseline.

| Row | log | picture | trace | row | picture, calibrated colours |
| --- | --- | --- | --- | --- | --- |
| A1 startup | PASS (master and kernel-lease, 1 commit latched each), observed 2026-12-03 | FAIL: 4 pictures, colour distance 71-80 (blue) and 110-113 (red), tol 40; geometry right, observed 2026-12-03 | PASS (2 trace files ok, validate/commit/latched seen), observed 2026-12-03 | FAIL | PASS (4), observed 2026-12-03 |
| A2 steady-state | PASS (3600 frames, 7198 releases in order, 0 dropped, 0 missed vblanks; A2 rerun), observed 2026-12-03 | FAIL: 2 pictures inside the A2 hold (1 and 9 s in), colour distance 97-125 (blue) and 101-136 (red), tol 61; both EXPECT regions inside their planes ([`camera/overlay/`](board-regression/imx95-2026-12-03/camera/overlay)), observed 2026-12-03 | PASS (1 trace file, released seen), observed 2026-12-03 | FAIL | FAIL (2): distance 72-104 (blue), 79-90 (red), tol 61, observed 2026-12-03 |
| A3 stop-restart | PASS (TERM exit 0, KILL exit 137, both restarts latched), observed 2026-12-03 | FAIL: 8 pictures (hold and restart, TERM and KILL), colour only, observed 2026-12-03 | PASS (4 trace files), observed 2026-12-03 | FAIL | PASS (8), observed 2026-12-03 |
| A4 lease-loss | PASS (60 frames, DeviceLost once, buffers 3,6 released), observed 2026-12-03 | FAIL: 2 pictures, tol 61, colour only, observed 2026-12-03 | PASS (1 trace file), observed 2026-12-03 | FAIL | PASS (2), observed 2026-12-03 |
| A5 modeset | BLOCKED: the connector offers only one mode (1280x800@60, 1 listed), observed 2026-12-03 | BLOCKED (row BLOCKED), observed 2026-12-03 | BLOCKED (row BLOCKED), observed 2026-12-03 | BLOCKED | BLOCKED, observed 2026-12-03 |
| A6 display-recovery | FAIL: buffers still held after the loss: 5,6 (harness VERDICT PASS, runner rule `still_busy=-` not met), observed 2026-12-03 | FAIL: 4 pictures; before: blue/red colour only; after: green/yellow planes seen, distance 66-84, tol 40, observed 2026-12-03 | PASS (1 trace file, 43208 lines), observed 2026-12-03 | FAIL | PASS (4), observed 2026-12-03 |

Summary lines, verbatim
([`summary.txt`](board-regression/imx95-2026-12-03/summary.txt)), observed 2026-12-03:

```
ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A3 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=FAIL picture=FAIL trace=PASS row=FAIL
judge exit 1
```

`summary.txt` is the judgement of the main run (A1 from the A1 rerun) with
its `ROW A2` and `WHY A2` lines replaced by those of
[`summary-a2-rerun.txt`](board-regression/imx95-2026-12-03/summary-a2-rerun.txt),
the wrapper's own output for the A2 rerun (`judge exit 1`; every other row
`NOT-RUN` there). The raw frames of the first judgement were not kept, so
the six rows could not be judged again in one call. The A2 lines read the
same as before (`picture=FAIL`, `hold-start-1: camera-check FAIL`), but
they now come from pictures of A2. — observed 2026-12-03.

Runner summary of the main invocation and of the A1 and A2 reruns, verbatim
([`runner-main.txt`](board-regression/imx95-2026-12-03/runner-main.txt),
[`runner-a1-rerun.txt`](board-regression/imx95-2026-12-03/runner-a1-rerun.txt),
[`runner-a2-rerun.txt`](board-regression/imx95-2026-12-03/runner-a2-rerun.txt)),
observed 2026-12-03:

```
A1 startup PASS host_start=2026-12-03T18:37:12Z host_end=2026-12-03T18:39:13Z host_seconds=121
A2 steady-state PASS host_start=2026-12-03T18:39:13Z host_end=2026-12-03T18:40:13Z host_seconds=60
A3 stop-restart PASS host_start=2026-12-03T18:40:13Z host_end=2026-12-03T18:44:54Z host_seconds=281
A4 lease-loss PASS host_start=2026-12-03T18:44:54Z host_end=2026-12-03T18:45:56Z host_seconds=62
A5 modeset BLOCKED host_start=2026-12-03T18:45:56Z host_end=2026-12-03T18:45:56Z host_seconds=0
A6 display-recovery FAIL host_start=2026-12-03T18:45:56Z host_end=2026-12-03T18:47:57Z host_seconds=121
runner exit status: 1
```

```
A1 startup PASS host_start=2026-12-03T18:48:23Z host_end=2026-12-03T18:50:23Z host_seconds=120
A2 steady-state NOT-RUN ...
...
A6 display-recovery NOT-RUN ...
runner exit status: 0
```

```
A1 startup NOT-RUN ...
A2 steady-state PASS host_start=2026-12-03T20:36:13Z host_end=2026-12-03T20:37:14Z host_seconds=61
A3 stop-restart NOT-RUN ...
...
runner exit status: 0
```

The main run's output also has the shell's `Killed` line for the A3 SIGKILL
run; that kill is the row's own step.

### Compare against the baseline

[`imx95-2026-12-03.baseline`](board-regression/imx95-2026-12-03.baseline) is
this run's summary with its known FAIL and BLOCKED reasons as `#` lines. It
is the first iMX95 baseline. Verbatim, observed 2026-12-03:

```
$ sh scripts/board-regression.sh compare docs/board-regression/imx95-2026-12-03/summary.txt docs/board-regression/imx95-2026-12-03.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known FAIL and BLOCKED in the baseline:

- **Picture FAIL, A1-A4 and A6 (strict).** Every judged picture fails on
  colour only. A1, A3, A4 and A6: the camera sees the harness blue
  `0,32,128` as about `28,80,177` and red `224,16,16` as about
  `229,122,50` (distance 71-97 and 97-115 against tolerance 40, or 61 for
  A4); with the calibrated colours below they pass, so their planes are
  where the EXPECT puts them. A2 (rerun, pictures inside the hold): blue
  seen as `2-13,20-34,224-252`, red as `201-202,64-84,102-131` (distance
  97-125 and 101-136 against 61). The EXPECT regions drawn on both A2
  pictures lie inside the blue and red planes
  ([`camera/overlay/`](board-regression/imx95-2026-12-03/camera/overlay),
  helper [`camera/overlay-helper.py.txt`](board-regression/imx95-2026-12-03/camera/overlay-helper.py.txt)),
  so the A2 planes are in the expected places too; the red region also
  holds the moving white bar of the rotate scene. The same colour effect
  was recorded on 2026-11-29 (`docs/platform-capabilities.md` (i.MX95 section),
  "Pictures"). — observed 2026-12-03
  ([`camera/check/`](board-regression/imx95-2026-12-03/camera/check)).
- **A6 log FAIL.** The harness says `VERDICT recovery PASS ... no buffer held
  beyond the last latched frame (5,6)`, the runner's rule asks for
  `still_busy=-` and gets `still_busy=5,6`: `failed: buffers still held
  after the loss: 5,6`. — observed 2026-12-03
  ([`A6/result.txt`](board-regression/imx95-2026-12-03/A6/result.txt)). The
  harness and runner rules disagree about the last latched frame's buffers;
  which one is right is not decided here. — inferred.
- **A5 BLOCKED.** One panel mode. — observed 2026-12-03.

### Diagnostic: calibrated colours

Following the camera-check README ("use colours measured from a calibration
picture of the same camera"), the same pictures were judged again with the
wrapper's EXPECT files whose blue and red were replaced by the colours
measured in the A1 reference picture (`31.6,86.4,177.7` and
`228.7,120.9,53.8`; that picture therefore passes by construction). No
calibration picture exists for green and yellow, so A6's after-pictures keep
the harness colours at tolerance 100, as on 2026-11-29. Files:
[`camera/expect-calibrated/`](board-regression/imx95-2026-12-03/camera/expect-calibrated),
[`camera/check-calibrated/`](board-regression/imx95-2026-12-03/camera/check-calibrated),
[`summary-calibrated.txt`](board-regression/imx95-2026-12-03/summary-calibrated.txt),
helper [`camera/calibrate-helper.py.txt`](board-regression/imx95-2026-12-03/camera/calibrate-helper.py.txt).
Result, verbatim, observed 2026-12-03:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=FAIL picture=PASS trace=PASS row=FAIL
```

Its compare against the (strict) baseline, verbatim:

```
CHANGED A1 picture: baseline=FAIL run=PASS
CHANGED A1 row: baseline=FAIL run=PASS
CHANGED A3 picture: baseline=FAIL run=PASS
CHANGED A3 row: baseline=FAIL run=PASS
CHANGED A4 picture: baseline=FAIL run=PASS
CHANGED A4 row: baseline=FAIL run=PASS
CHANGED A6 picture: baseline=FAIL run=PASS
DIFFERENT: 7 change(s) against the baseline
compare exit 1
```

The A2 lines of `summary-calibrated.txt` come from
[`summary-a2-rerun-calibrated.txt`](board-regression/imx95-2026-12-03/summary-a2-rerun-calibrated.txt)
(the A2 rerun judged with `--expect camera/expect-calibrated`), merged the
same way as `summary.txt`. A2 fails even with the calibrated colours
(blue 72-104, red 79-90 against 61,
[`camera/check-calibrated/`](board-regression/imx95-2026-12-03/camera/check-calibrated)).
— observed 2026-12-03. The A1 reference was taken about two hours
earlier at a different frame size, and the rotate scene's moving bars fall
inside A2's larger regions, so one A1 calibration does not carry over to
A2. — inferred.

The earlier (withdrawn) A2 picture leg judged A3's TERM screen against A2's
regions and passed calibrated: A2's regions (blue `0.02-0.24 x 0.03-0.22`,
red `0.3-0.7`) fall inside the same planes in the two-planes layout, so
camera-check's region-colour test does not tell these two layouts apart;
only where the pictures were taken does. — inferred
([`camera/expect/`](board-regression/imx95-2026-12-03/camera/expect)).

That difference is the colour judgement only, which is why the strict
summary stays the baseline. — inferred.

## Comparison with the earlier iMX95 run

The 2026-11-29 run (`docs/platform-capabilities.md` (i.MX95 section), commit
`c04d073`, a different commit, so no row was left out here) had no picture
or trace verdict per row in the wrapper's sense. Log verdicts:

| Scenario | 2026-11-29 at `c04d073` | 2026-12-03 at `ea7eb76` |
| --- | --- | --- |
| row A1 | PASS | PASS, observed 2026-12-03 |
| row A2 | PASS (60 s) | PASS (60 s, A2 rerun), observed 2026-12-03 |
| row A3 | PASS | PASS, observed 2026-12-03 |
| row A4 | PASS | PASS, observed 2026-12-03 |
| row A5 | BLOCKED (one mode) | BLOCKED (one mode), observed 2026-12-03 |
| row A6 | FAIL, `still_busy=5,6` | FAIL, `still_busy=5,6`, observed 2026-12-03 |

No log verdict changed. — observed 2026-12-03.

## Deviations

- **A1 and A2 are from separate invocations.** The run is one session at
  one commit (`ea7eb76`, one harness build), but three invocations of
  `board-scenarios.sh`: the main one (A3-A6 judged from it), A1 alone and
  A2 alone. Details below.
- **A1.** In the main invocation the first three
  A1 frames were taken with `capture_debug`, which draws its detection
  outlines and numbered labels onto the frame, and the capture loop fell
  behind (about 55 s per frame then), so the fourth A1 frame landed in A2.
  The loop was switched to `take_screenshot raw=true` (no overlay) and A1
  was run once more alone, with Weston still stopped, at 18:48:23-18:50:23
  UTC. The judged A1 log, trace and pictures all come from that second
  invocation; rows A3-A6 from the main one, A2 from its own rerun. —
  observed 2026-12-03.
- **A2.** In the main invocation the same lag pushed both A2 requests
  (18:40:18 and 18:40:31 UTC) past the A2 hold (18:39:13-18:40:13), so
  those pictures showed A3's TERM hold (`marks-main-run.txt`). A2 was
  therefore run once more alone, with the same harness build, Weston
  stopped by `display-guard.sh` and restored afterwards (quoted above), at
  20:36:13-20:37:14 UTC. Both pictures were requested at 20:36:14 and
  20:36:22 and returned at 20:36:22 and 20:36:31, inside the hold
  (20:36:13-20:37:13) ([`marks-a2-rerun.txt`](board-regression/imx95-2026-12-03/camera/marks-a2-rerun.txt)).
  The judged A2 log, trace and pictures all come from this invocation; the
  main invocation's A2 pictures are no longer judged or committed (the
  thumbnails `A2-hold-start-1/2.jpg` are now the rerun's). — observed
  2026-12-03.
- **A5's two pictures** were taken during A6 (A5 BLOCKED at once); the
  wrapper does not judge them because the row is BLOCKED. — observed
  2026-12-03.
- **Evidence size.** `A2/rotate.trace`, `A6/recovery.trace` and
  `A6/recovery.log` (2.2, 4.5 and 0.6 MB) are not committed; their sha256
  and sizes are in
  [`omitted-files.sha256.txt`](board-regression/imx95-2026-12-03/omitted-files.sha256.txt),
  and an excerpt of the A6 log is committed. The bundle
  [`scenarios-2026-12-03-regression-imx95.txt`](board-regression/imx95-2026-12-03/scenarios-2026-12-03-regression-imx95.txt)
  holds every row's `result.txt`. Its `# command:` line was shortened to a
  repository-relative path; its `# kernel:` line is the board kernel, given
  through `BOARD_RUN_BUNDLE_UNAME` because the wrapper's `bundle` runs on
  the host and would otherwise record the host kernel.
