# Board regression run: Verdin AM62P (A53 Linux, tidss, Torizon OS), board camera, observed 2026-12-13

This is the first X-05 board regression run on the Toradex Verdin AM62P. It was made with
[`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass rule:
[`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows A1-A6 of
[`board-scenarios.md`](board-scenarios.md), with `scripts/board-scenarios.sh --trace` over
`tools/drm-harness` on the board's A53 cores. The display driver is Linux `tidss` on
`/dev/dri/card0` under Torizon OS, the route of
[`fences/out-fence-verdin-am62p-2026-12-13.md`](fences/out-fence-verdin-am62p-2026-12-13.md).
Pictures came from the leased camera unit over the board's LCD (target `am62p-camera`). They were
taken from the host at the board's markers, and the wrapper judged the fetched result on the host.

**Result of record (strict, harness colours):** log and trace PASS on A1, A2, A3, A4 and A6.
The picture leg FAILs on all five, on the camera's colour response only. A5 is BLOCKED (one mode).
So the rows are FAIL, FAIL, FAIL, FAIL, BLOCKED, FAIL. With colours measured in this session, the
picture leg passes on A1, A2, A3 and A6, and A4 still fails one edge region (see "Diagnostic:
measured colours"). This is the first baseline for this board, so there is no compare against an
earlier one.

## A53 Linux path only, portability evidence

This is the **A53 Linux path** (tidss, Torizon OS), **not the M3 path**. It does not use the R5F,
remoteproc, yakogl or the M3-03 scenes, and no firmware was loaded.
These runs never count toward M1, M2 or M3: M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P R5F
run. No row of this page satisfies an acceptance condition of those milestones, and none should
be cited as doing so. The AM62P path of X-05 (M3-01, `scripts/am62p-scenes.py`) is a separate
roadmap item in [`board-regression.md`](board-regression.md) §6 and is not touched here.

Tags: **observed 2026-12-13** (seen in this run; board `date -u` and host `date -u` agreed to the
second), **read from source** (file or diff named), **inferred** (a conclusion, not seen),
**not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `8b3833a` (`8b3833a18834`, the tree this item was redone on; `tools/drm-harness` and `crates/` are unchanged from `57676de`, and the harness binary has the same sha256 as one built there) | observed 2026-12-13 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, rustc 1.100.1, 1895240 bytes, sha256 `c8e9de9dfa56...` ([`build.txt`](board-regression/verdin-am62p-2026-12-13/build.txt)); the copy on the board had the same sha256 | observed 2026-12-13 |
| Board | Toradex Verdin AM62P on Dahlia Board, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker | observed 2026-12-13 |
| Kernel | `6.6.138-7.6.1` (`uname -r`, Toradex vendor kernel) | observed 2026-12-13 |
| DRM device | `/dev/dri/card0`, driver `tidss` (harness `session ... driver=tidss master=yes profile=generic`) | observed 2026-12-13 |
| Output | connector 40 `LVDS-1`, CRTC 38, 1024x600, `refresh_mhz=58843`, `clock_khz=51200`, one mode listed | observed 2026-12-13 |
| Planes | every run used planes 31 (primary, bottom) and 41 (overlay, top); the kernel lease held `primary=31 overlays=41 objects=4` | observed 2026-12-13 |
| User | the ordinary lease user over ssh, no sudo for any step of the run | observed 2026-12-13 |
| Capture | the leased camera unit's `take_screenshot`, called from the host through the unit's MCP server, with one fixed quad of the camera frame (no auto detection) rectified to 1024x600, JPEG. Exposure was locked once with `calibrate_camera` (see "Camera") | observed 2026-12-13 |
| Board time of the run of record | 15:45:36 (container stop) to 15:51:08 UTC (container started again); rows 15:45:49 to 15:51:08 | observed 2026-12-13 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh`, `am62p-state-snapshot.sh`, a marker hook and two session scripts, in one `mktemp -d` directory under `/tmp`, removed afterwards. `ls /tmp` before (taken just after the `mktemp`, so it lists that directory) and after differ only by that directory ([`board-tmp-before.txt`](board-regression/verdin-am62p-2026-12-13/board-tmp-before.txt), [`board-tmp-after.txt`](board-regression/verdin-am62p-2026-12-13/board-tmp-after.txt)) | observed 2026-12-13 |

No package was installed and no module was loaded (vkms was not loaded). No DRM, udev, seat,
U-Boot, ostree or boot configuration was changed, no driver was unbound, no remoteproc was
touched, and the board was not rebooted (one boot id throughout). The serial console was leased
but not used, because the board stayed on Torizon and reachable over ssh. — observed 2026-12-13
(the commands of this run, under "Method").

## Display state before and after

The board runs no display manager under systemd (`display-manager.service inactive` in the state
snapshot). The panel shows the `slint-fx-demo` Docker container, a Slint demo that holds `card0`,
which was running before the run. `display-guard.sh detect` printed nothing, and `stop` and
`restore` printed `DISPLAY-GUARD none`. The session script stopped the container with
`docker stop` only because it was running (`docker inspect ... .State.Running` was `true`), and
started it again with `docker start` from its EXIT trap. The `tailscale` container was not
touched. Verbatim, observed 2026-12-13
([`display-stop.txt`](board-regression/verdin-am62p-2026-12-13/display-stop.txt),
[`display-restore.txt`](board-regression/verdin-am62p-2026-12-13/display-restore.txt),
[`container-stop.txt`](board-regression/verdin-am62p-2026-12-13/container-stop.txt),
[`container-after.txt`](board-regression/verdin-am62p-2026-12-13/container-after.txt)):

```
Sun Dec 13 15:45:36 UTC 2026
DISPLAY-GUARD none
stop exit 0
```

```
Sun Dec 13 15:51:08 UTC 2026
DISPLAY-GUARD none
restore exit 0
```

```
Sun Dec 13 15:51:08 UTC 2026
container slint-fx-demo was running: true
slint-fx-demo
docker start exit 0
running after: true
slint-fx-demo Up 5 seconds
tailscale Up About an hour
```

The display-restore result is **`DISPLAY-GUARD none`, `restore exit 0`; container
`slint-fx-demo` started again, `running after: true`**. There is no `restore-failed`. A camera
picture taken right after the restore shows a dark panel while the demo starts. A second picture
about a minute later shows the Slint demo on the panel again (`camera/after-restore-2.jpg`, sha256
in `omitted-files.sha256.txt`). `docker inspect` then gave `StartedAt 15:51:08`, `RestartCount 0`.
`am62p-state-snapshot.sh compare` of the snapshots before and after printed `SAME` (container
list, units, drivers, connector, remoteproc, boot `ostree=`, firmware files). No `drm-harness`
process was left (`pgrep -c` 0). — observed 2026-12-13
([`state-snapshot-compare.txt`](board-regression/verdin-am62p-2026-12-13/state-snapshot-compare.txt)).

## Torizon boot chain: torizon-check before and after

`scripts/am62p-torizon-check.sh` ran over ssh before the session (15:27:12 UTC) and after it
(15:51:38 UTC). Both runs printed `TORIZON UP`, `rc=0`, the same boot id
`c010ec4d-4cad-4011-8651-8e4955bb9b59` (`PROC_UPTIME` 3751.98 s before, 5217.64 s after), the
same ostree deployment (`* torizon ea00696984e9...` version
`7.6.1+build.38-tcbuilder.20260708041001`), `SYSTEMD running`, and `remoteproc0 ... state
offline` ([`torizon-check-before.txt`](board-regression/verdin-am62p-2026-12-13/torizon-check-before.txt),
[`torizon-check-after.txt`](board-regression/verdin-am62p-2026-12-13/torizon-check-after.txt)).
Last lines after the run, verbatim (observed 2026-12-13):

```
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
rc=0
```

The board never left its Torizon boot chain during this task. — observed 2026-12-13.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios-README.md`,
`scripts/display-guard-README.md`, `scripts/am62p-torizon-check-README.md`,
`scripts/am62p-state-snapshot-README.md`, `scripts/camera-check.py` (bilinear corner map),
[`board-regression.md`](board-regression.md) §3 and §5, and the route of the 2026-12-13
out-fence page. Below, the ssh destination is written as `<board>`, the camera unit's MCP
endpoint as `$CAMERA_MCP_URL` (taken from the lease, never written to a file), and the board
work directory as `$W`. The helpers are stored as `.txt` copies in
[`camera/`](board-regression/verdin-am62p-2026-12-13/camera/). The commands:

```
# host
bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # before, rc=0
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                           # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh \
    scripts/am62p-state-snapshot.sh mark-hook.sh run.sh cal.sh <board>:$W/
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot $W/state-before.txt'
# exposure lock: cal.sh stops the container (only if running), shows two-planes for 150 s,
# starts the container again from its EXIT trap; meanwhile the host calls calibrate_camera
ssh <board> -- 'cd $W && sh ./cal.sh' &  python3 -I shot.py "$CAMERA_MCP_URL" cal.jpg calibrate
# run of record
shoot-loop.sh <board> $W pictures/ &          # follows $W/marks.log, one picture per SHOOT line
ssh <board> -- 'cd $W && sh ./run.sh'         # foreground; run.sh below
# run.sh on the board: display-guard detect; display-guard stop $W/display.state;
#   docker stop slint-fx-demo (only if running); then
#   sh ./board-scenarios.sh --out $W/scen --trace --hold 30 --seconds 30 --pause 5 \
#       --modeset-compare drawing --device /dev/dri/card0 --hook $W/mark-hook.sh $W/drm-harness
#   EXIT trap: display-guard restore $W/display.state; docker start slint-fx-demo
rsync <board>:$W/ board/;  echo 6.6.138-7.6.1 > RUNDIR/kernel
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot ...; ... compare ...; rm -rf $W; ls /tmp'
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # after, rc=0
sh scripts/board-regression.sh judge RUNDIR --board verdin-am62p --commit 8b3833a --date 2026-12-13 \
    --source board --capture camera \
    --corners 0.9404,0.9463,0.0567,0.9161,0.0976,-0.1840,1.0006,0.2427 \
    --width 1024 --height 600 --evidence EV --out summary.txt
```

- **Foreground session.** The session runs in the foreground of one ssh connection, with a
  HUP/INT/TERM trap so the restore runs even if that connection drops. A `setsid` start is not
  used because a user's background processes on this board end at logout (`KillUserProcesses`
  left at its default). — observed 2026-12-13 (the default value is inferred from the commented
  line in `/etc/systemd/logind.conf`).
- **Marker hook.** `mark-hook.sh` appends `MARK <utc> ROW PHASE [LABEL]` to `marks.log` and, at
  `hold-start` and `restart-start`, a `SHOOT` line 6 s later
  ([`marks.log`](board-regression/verdin-am62p-2026-12-13/marks.log)). The host followed
  `marks.log` over ssh and took one picture per `SHOOT` line. After each picture was saved it
  wrote the `pictures.log` line in the hook format (`ROW PHASE UTC FILE taken`). — observed
  2026-12-13.
- **Holds and timing.** Every hold was 30 s (A2 `--hold 30`, 1800 frames; A3 `--pause 5`). One (observed 2026-12-13)
  picture takes about 10 s through the camera unit. Each `pictures.log` time (the end of the
  picture) is 16-17 s after its hold's `MARK`. The exception is A6's first hold: its picture
  waited for the A5 picture and ended 26 s after the `MARK`, still inside that 30 s hold. Every
  judged picture was therefore taken inside its own row's hold. — observed 2026-12-13
  (`marks.log` against `pictures/pictures.log`).
- **A5 hook call while BLOCKED.** The runner called the hook with `A5 hold-start` and
  `hold-end` in the same second, even though the row was BLOCKED. So one picture,
  `A5-hold-start-1.jpg`, was taken during A6's first hold. The wrapper does not judge it (`A5
  picture row BLOCKED`). — observed 2026-12-13.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`, so its trace has
  237 commits against the `VERDICT`'s 60 frames. The hook ignored `before-revoke`, so the judged (observed 2026-12-13)
  A4 picture is the `hold-start` one after the revoke. — read from source
  (`scripts/board-scenarios.sh`) and observed 2026-12-13.

### Camera

- **Framing.** The camera views the panel at an angle, from below and to the left. Every picture
  used one fixed quad of the camera frame: the same four pixel corners for every call, an
  axis-aligned crop around the panel, rectified to 1024x600 (`shot-helper.py.txt`, per-shot
  replies in [`camera/shots.txt`](board-regression/verdin-am62p-2026-12-13/camera/shots.txt)).
  The panel is a tilted quadrilateral inside that picture. Its bottom-right corner lies just
  below the bottom of the picture. — observed 2026-12-13.
- **Exposure.** `calibrate_camera` (lock) ran once, 15:27-15:30 UTC, on the harness two-planes
  scene shown for that purpose (`cal.sh`: `VERDICT two-planes PASS`, `harness exit 0`; container
  stopped only because it was running and started again, `running after: true`;
  [`camera/exposure-lock/`](board-regression/verdin-am62p-2026-12-13/camera/exposure-lock/)). The
  reply was "camera locked: lens 2.31 dpt, shutter 66.6 ms, gain 4.00, awb r1.62 b3.43; lens (observed 2026-12-13)
  measured and applied: λ 0.1450". The lock stayed for the run of record, and the camera was put
  back to automatic afterwards (`calibrate_camera lock=false`). The camera unit has no exposure
  setting. With the panel bright in a dark room, the locked exposure saturates the panel (see
  "Results"). — observed 2026-12-13.
- **Corners, from a full-screen picture.** The panel's four edges were measured on the first A1
  picture, where the two-planes scene lights the whole panel to its white edge. The helper
  scanned rows and columns for the lit area
  ([`camera/edges-A1-hold-start-1.txt`](board-regression/verdin-am62p-2026-12-13/camera/edges-A1-hold-start-1.txt)).
  The edges were fitted as lines through two scan points each, and their intersections give, in
  the upright picture, TL (0.0596, 0.0537), TR (0.9433, 0.0839), BR (0.9024, 1.1840, outside the
  picture) and BL (-0.0006, 0.7573). The wrapper's camera path always rotates the picture by 180
  degrees (`--rotation 180`). The camera unit's picture is already upright, so the corners passed
  are those points rotated by 180 degrees (`1-x, 1-y`), in the order TL, TR, BR, BL of the panel:
  `0.9404,0.9463,0.0567,0.9161,0.0976,-0.1840,1.0006,0.2427`. Every EXPECT region of A1-A6 maps
  inside the picture. With these corners, repeat pictures of a scene measure the same colours
  within a few units per channel, and the measured-colour distances on the two-planes pictures
  are 0.5-7.1 (see "Diagnostic: measured colours"). So the regions fall inside their planes and
  not across an edge (inferred). — observed 2026-12-13 (fit: inferred from the scan).

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/verdin-am62p-2026-12-13/summary.txt) (strict: harness colours).
Picture distances are from the camera-check output in
[`pictures/`](board-regression/verdin-am62p-2026-12-13/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 31,41 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=40 connector_name=LVDS-1 crtc=38 primary=31 overlays=41 objects=4`, observed 2026-12-13 | FAIL: 2 pictures, both camera-check FAIL on colour: blue seen as 3,13,246 (distance 117.8-120.1, tolerance 40), red as 248,208,225 (distance 285.2-291.4); the scene and the plane positions are right, observed 2026-12-13 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-13 | FAIL: 1 picture, rotate scene with the white bar crossing the top plane; blue distance 118.9, red 292.0, tolerance 72, observed 2026-12-13 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-13 | FAIL: 4 pictures (TERM and KILL holds, two restarts), colour only, blue 118.2-120.0, red 285.4-291.4, observed 2026-12-13 | PASS: 4 trace files ok, 5 lines each, commit 1 latched 1 (KILL included), observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |
| A4 lease-loss | PASS: 60 frames on planes 31,41, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, no commit after `before_revoke`, observed 2026-12-13 | FAIL: 1 picture (frozen revoke frame); blue 117.2, red 287.7, "no yellow frame" 295.4 FAIL, "no white frame" 30.3 PASS, tolerance 72, observed 2026-12-13 | PASS: 1 trace file, 1427 lines, commit 237 latched 237 released 474 device_lost 1, observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |
| A5 modeset | BLOCKED: `the connector offers only one mode (1024x600@59, 1 listed)`, harness exit 3, observed 2026-12-13 | BLOCKED (row BLOCKED; one picture was taken at the hook call but not judged), observed 2026-12-13 | BLOCKED (row BLOCKED; the trace has 1 line and parses), observed 2026-12-13 | BLOCKED, observed 2026-12-13 |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=7,8 last_shown=7,8 not_released=-`; new run `relatched=1769`, `crtc_active_end=true`, observed 2026-12-13 | FAIL: 2 pictures; before (blue 119.0, red 286.0) and after the recovery (green seen as 15,255,219, distance 212.3; yellow seen as 254,254,252, distance 254.2; tolerance 40), observed 2026-12-13 | PASS: 1 trace file, 21236 lines, commit 3539 latched 3539 released 7074, observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-13:

```
ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A3 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=FAIL trace=PASS row=FAIL
judge exit 1
```

The runner summary, verbatim
([`runner.txt`](board-regression/verdin-am62p-2026-12-13/runner.txt)), observed 2026-12-13:

```
A1 startup PASS host_start=2026-12-13T15:45:49Z host_end=2026-12-13T15:46:49Z host_seconds=60
A2 steady-state PASS host_start=2026-12-13T15:46:49Z host_end=2026-12-13T15:47:20Z host_seconds=31
./board-scenarios.sh: line 538:  7252 Killed                  "$harness" $common --source master --seconds 600 $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-13T15:47:20Z host_end=2026-12-13T15:49:32Z host_seconds=132
A4 lease-loss PASS host_start=2026-12-13T15:49:32Z host_end=2026-12-13T15:50:06Z host_seconds=34
A5 modeset BLOCKED host_start=2026-12-13T15:50:06Z host_end=2026-12-13T15:50:07Z host_seconds=1
A6 display-recovery PASS host_start=2026-12-13T15:50:07Z host_end=2026-12-13T15:51:08Z host_seconds=61
runner exit status: 3
```

The `Killed` line is the shell's report of A3's deliberate SIGKILL run. — read from source
(`scripts/board-scenarios.sh`), observed 2026-12-13.

### Why the picture leg fails: camera colour, not geometry

Every judged picture shows its own row's scene where the EXPECT puts it: two-planes (A1, A3,
A6-before), rotate bars (A2), the frozen revoke frame (A4) and the green/yellow recovery scene
(A6-after). — observed 2026-12-13 (pictures read by eye; sha256 in `omitted-files.sha256.txt`).
The colours are not those of the harness. The locked exposure saturates the panel, and the
oblique view makes the bottom plane change from blue at the edges to cyan in the middle. The
regions measure blue as about 3,13,246, red as about 248,208,225 (pink-white), green as
15,255,219 and yellow as 254,254,252 (white). — observed 2026-12-13 (camera-check output). This
is the same kind of camera-side colour failure as on the i.MX95 camera
([`board-regression-imx95-2026-12-03.md`](board-regression-imx95-2026-12-03.md)). The baseline
records it as a known FAIL with that reason.

### Diagnostic: measured colours

For a camera that shifts the harness colours, the wrapper's documented route is a colours file
(`--colours`). The run was judged again with
[`camera/colours`](board-regression/verdin-am62p-2026-12-13/camera/colours). Blue and red in it
were measured on the first A1 picture. Green and yellow were measured on the A6-after picture
itself, because no other picture shows them, so those two are circular. Result
([`summary-calibrated.txt`](board-regression/verdin-am62p-2026-12-13/summary-calibrated.txt),
[`camera/check-calibrated/`](board-regression/verdin-am62p-2026-12-13/camera/check-calibrated/)),
observed 2026-12-13:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 1
```

- Distances with the measured colours: A1, A3 and A6-before 0.5-7.1 (tolerance 40); A2 blue
  44.3, red 16.1 (tolerance 72); A4 blue 7.9, red 14.5, "no white frame" 30.3; A6-after 0.4 and
  0.0 (circular). — observed 2026-12-13.
- A4 still fails `no yellow frame, top plane top edge`: it measured 230,213,236 against the
  harness red, distance 295.4. The colours file names only the four plane regions, so that edge
  region keeps the harness red. It was not added afterwards because, under this exposure, it
  could not tell anything apart: the camera's red and yellow are about 54 apart, inside the
  tolerance of 72. — observed 2026-12-13 (distances); the weakness is inferred from the measured
  colours.
- The calibrated picture PASS therefore says the planes are where they should be, in the colours
  this camera gives. It does not say red is red: under this exposure red, yellow and white are
  close. This diagnostic is not the result of record, and the baseline stays strict, as on the
  i.MX95 page.

## Earlier attempt and earlier session (not judged, not part of the result)

1. **15:30 UTC, first start of this session, no pictures.** The marker hook copy on the board
   was not executable, so every hook call failed (`mark-hook.sh: Permission denied`), no `SHOOT`
   line was written and no picture was taken. The rows themselves ran with the same verdicts:
   A1-A4 and A6 PASS, A5 BLOCKED. The restore ran: `DISPLAY-GUARD none`, `restore exit 0`, and
   the container started again with `running after: true`. Its runner output and restore files
   are in [`attempt-1-no-pictures/`](board-regression/verdin-am62p-2026-12-13/attempt-1-no-pictures/).
   The hook was made executable, the run's output on the board was removed, and the run of
   record started at 15:45. — observed 2026-12-13.
2. **An earlier session the same day (about 14:57 UTC, at `57676de`)** ran the same rows with
   the same verdicts. Its change was not merged, and its files are not in the repository. This
   page and its bundle come only from the 15:45 run. — observed 2026-12-13.

## Notes

- **A6 passes the log leg with `still_busy=7,8`.** The row judges buffer release by
  `not_released` (read from source, `scripts/board-scenarios.sh`). The two buffers on screen
  are still reported busy after the master loss: this is the behaviour plan #454 is about, as on
  the NanoPC-T6 (`5,6`). — observed 2026-12-13.
- **A2 frames counted at an assumed 60 Hz.** The panel runs at 58.843 Hz, so the 1800 frames (observed 2026-12-13)
  took about 30.6 s. The runner assumes `--fps 60` and does not read the sink (read from source,
  `scripts/board-scenarios-README.md`). — observed 2026-12-13.
- **Weak picture evidence for A1, A3 and A6-before.** These scenes share the blue/red colours,
  so a picture PASS would say the colours were right, not that the frame was this row's own.
  The picture times inside each hold are the evidence that they were. — observed 2026-12-13.
- **Work directory name in logs.** The harness logs name the `mktemp` work directory under
  `/tmp`. It is a random name, not an address or host name. — observed 2026-12-13.

## Result directory

[`board-regression/verdin-am62p-2026-12-13/`](board-regression/verdin-am62p-2026-12-13/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the (empty)
  `*.trace-check.err`;
- `summary.txt` (the wrapper's strict summary, the result of record), `summary-calibrated.txt`
  (the diagnostic), `runner.txt`, `marks.log`;
- `display-stop.txt`, `display-restore.txt`, `container-before.txt`, `container-stop.txt`,
  `container-after.txt`;
- `torizon-check-before.txt`, `torizon-check-after.txt`, `state-before.txt`, `state-after.txt`,
  `state-snapshot-compare.txt`, `board-tmp-before.txt`, `board-tmp-after.txt`, `build.txt`;
- `pictures/pictures.log` and the camera-check output of each judged picture (`*.check.txt`);
- `camera/`: the colours file, the calibrated camera-check output, the edge scan, the per-shot
  replies of the camera unit (`shots.txt`), the exposure-lock session (`exposure-lock/`), and the
  host and board helpers as `.txt` copies. The camera endpoint is not in them:
  `shoot-loop.sh.txt` reads it from `$CAMERA_MCP_URL`;
- `attempt-1-no-pictures/`: runner output and restore result of the first start;
- [`scenarios-2026-12-13-results-am62p.txt`](board-regression/verdin-am62p-2026-12-13/scenarios-2026-12-13-results-am62p.txt):
  the output of `board-regression.sh results` for the run, with a `# kernel: 6.6.138-7.6.1` line,
  passed through `scripts/redact-board-log.sh`. "Defects seen" explains why it is not a `bundle`
  file.

Not committed because of their size: `A2/rotate.trace`, `A6/recovery.trace` and
`A6/recovery.log` (each over 300 kB), the 11 camera JPEGs of the run, the two exposure-lock
pictures and the two after-restore pictures. `omitted-files.sha256.txt` gives their sha256 and
sizes, and line counts for the text files. The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/verdin-am62p-2026-12-13/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. Every file of the result directory went
through `scripts/redact-board-log.sh`. Only one line changed: in `state-before.txt` and
`state-after.txt` a device-tree path was rewritten to `<host>`, a false match of the redactor
that is kept as redacted. `scripts/check-no-board-secrets.sh` over the folder printed
`clean (files)`, and `scripts/check-no-farm-ids.sh` over every file printed `clean`. — observed
2026-12-13.

## Defects seen (described, not fixed)

- **`bundle` has no AM62P value for `--soc`.** `board-regression.sh bundle` and
  `board-run-bundle.sh` accept only `rk3588|rk3572|bcm2711|bcm2712|imx95|stm32mp257|imx8mp`.
  The dated bundle file could not be made without naming a wrong SoC. Instead, the `results`
  output was stored, scrubbed with `redact-board-log.sh` and checked with
  `check-no-board-secrets.sh`. This item did not change any script. — read from source
  (`scripts/board-regression.sh`, `scripts/board-run-bundle.sh`), observed 2026-12-13.
- **The runner calls the A5 hook on a BLOCKED row.** `hold-start` and `hold-end` came in the
  same second, so a capture side that follows the hook takes a picture of the next row. —
  observed 2026-12-13.
- **A host-side `pictures.log` is still hand-made.** `picture-hook.sh` runs on the board and
  cannot reach the camera unit. The pictures were taken from the host at `SHOOT` markers, by
  helpers that are not in the repository (copies in `camera/`). — observed 2026-12-13; read
  from source (`scripts/picture-hook-README.md`).
- **The camera path assumes an upside-down picture and a panel given by corners.** This camera
  unit returns an upright, rectified picture. Both were handled with the `--corners` arithmetic
  above, not with a wrapper option. — observed 2026-12-13.
- **A hook without the execute bit fails silently for the row.** `board-scenarios.sh` calls
  `--hook` as a program. A non-executable hook prints `Permission denied` to the runner log, and
  the rows still pass, so a capture side that relies on the hook gets nothing (attempt 1). —
  observed 2026-12-13.
