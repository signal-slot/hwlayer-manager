# Board regression run: Verdin AM62P (A53 Linux, tidss, Torizon OS), board camera, observed 2026-12-13

This is the first X-05 board regression run on the Toradex Verdin AM62P. It was made with
[`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass rule:
[`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows A1-A6 of
[`board-scenarios.md`](board-scenarios.md), with `scripts/board-scenarios.sh --trace` over
`tools/drm-harness` on the board's A53 cores. The display driver is Linux `tidss` on
`/dev/dri/card0` under Torizon OS, the route of
[`fences/out-fence-verdin-am62p-2026-12-13.md`](fences/out-fence-verdin-am62p-2026-12-13.md).
Pictures came from the leased camera unit over the board's LCD (target `am62p-camera`), taken
from the host at the board's markers. The wrapper judged the fetched result on the host.

**Result of record (strict, harness colours):** log and trace PASS on A1, A2, A3, A4 and A6;
picture FAIL on all five, on the camera's colour response only; A5 BLOCKED (one mode). So the
rows are FAIL, FAIL, FAIL, FAIL, BLOCKED, FAIL. With colours measured in this session the
picture leg passes on A1, A2, A3 and A6, and A4 still fails one edge region (see "Diagnostic:
measured colours"). This is the first baseline for this board, so there is no compare against
an earlier one.

## A53 Linux path only, portability evidence

This is the **A53 Linux path** (tidss, Torizon OS), **not the M3 path**. It does not use the R5F,
remoteproc, yakogl or the M3-03 scenes, and no firmware was loaded. These runs never count toward M1, M2 or M3:
M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P R5F run. No row of
this page satisfies an acceptance condition of those milestones, and none should be cited as
doing so. The AM62P path of X-05 (M3-01, `scripts/am62p-scenes.py`) is a separate roadmap item
in [`board-regression.md`](board-regression.md) §6 and is not touched here.

Tags: **observed 2026-12-13** (seen in this run; board `date -u` and host `date -u` agreed to the
second), **read from source** (file or diff named), **inferred** (a conclusion, not seen),
**not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `57676de` (`57676de0fd0f`, tip of `main` this item started from) | observed 2026-12-13 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, rustc 1.100.1, 1895240 bytes, sha256 `c8e9de9dfa56...` ([`build.txt`](board-regression/verdin-am62p-2026-12-13/build.txt)); the copy on the board had the same sha256 | observed 2026-12-13 |
| Board | Toradex Verdin AM62P WB on Dahlia Board, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker | observed 2026-12-13 |
| Kernel | `6.6.138-7.6.1` (`uname -r`, Toradex vendor kernel) | observed 2026-12-13 |
| DRM device | `/dev/dri/card0`, driver `tidss` (harness `session ... driver=tidss master=yes profile=generic`); `card1` is the GPU, not used | observed 2026-12-13 |
| Output | connector 40 `LVDS-1`, CRTC 38, 1024x600, `refresh_mhz=58843`, `clock_khz=51200`, one mode listed | observed 2026-12-13 |
| Planes | every run used planes 31 (primary, bottom) and 41 (overlay, top); the kernel lease held `primary=31 overlays=41 objects=4` | observed 2026-12-13 |
| User | the ordinary lease user over ssh, no sudo for any step of the run | observed 2026-12-13 |
| Capture | the leased camera unit's `take_screenshot`, called from the host through the unit's MCP server, fixed crop of the camera frame (no auto detection) rectified to 1024x600, JPEG; exposure locked once with `calibrate_camera` (see "Camera") | observed 2026-12-13 |
| Board time of the run of record | 14:57:35 (container stop) to 15:03:08 UTC (container started again); rows 14:57:49 to 15:03:08 | observed 2026-12-13 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh`, `am62p-state-snapshot.sh`, a marker hook and a session script, in one `mktemp -d` directory under `/tmp`, removed afterwards; `ls /tmp` the same before and after ([`board-tmp-before.txt`](board-regression/verdin-am62p-2026-12-13/board-tmp-before.txt), [`board-tmp-after.txt`](board-regression/verdin-am62p-2026-12-13/board-tmp-after.txt)) | observed 2026-12-13 |

No package was installed and no module was loaded (vkms was not loaded). No DRM, udev, seat,
U-Boot, ostree or boot configuration was changed, no driver was unbound, no remoteproc was
touched, and this task did not reboot the board. The serial console was leased but not used
(its bridge did not answer: "connecting ... timed out", observed 2026-12-13). — observed
2026-12-13 (the commands of this run, under "Method").

## Display state before and after

The board runs no display manager under systemd. The panel shows the `slint-fx-demo` Docker
container (a Slint demo that holds `card0`), which was running before the run.
`display-guard.sh detect` printed nothing, and `stop` and `restore` printed `DISPLAY-GUARD none`.
The session script stopped the container with `docker stop` only because it was running
(`docker inspect ... .State.Running` was `true`), and started it again with `docker start` from
its EXIT trap. The `tailscale` container was not touched. Verbatim, observed 2026-12-13
([`display-stop.txt`](board-regression/verdin-am62p-2026-12-13/display-stop.txt),
[`display-restore.txt`](board-regression/verdin-am62p-2026-12-13/display-restore.txt),
[`container-stop.txt`](board-regression/verdin-am62p-2026-12-13/container-stop.txt),
[`container-after.txt`](board-regression/verdin-am62p-2026-12-13/container-after.txt)):

```
Sun Dec 13 14:57:36 UTC 2026
DISPLAY-GUARD none
stop exit 0
```

```
Sun Dec 13 15:03:08 UTC 2026
DISPLAY-GUARD none
restore exit 0
```

```
Sun Dec 13 15:03:08 UTC 2026
container slint-fx-demo was running: true
slint-fx-demo
docker start exit 0
running after: true
slint-fx-demo Up 5 seconds
tailscale Up 38 minutes
```

The display-restore result is **`DISPLAY-GUARD none`, `restore exit 0`; container
`slint-fx-demo` started again, `running after: true`**. There is no `restore-failed`. A camera
picture after the restore shows the Slint demo on the panel again (sha256 in
`omitted-files.sha256.txt`, `camera/after-restore.jpg`). `am62p-state-snapshot.sh compare` of
the snapshots before and after printed `SAME` (container list, units, drivers, connector,
remoteproc, boot `ostree=`, firmware files), and no `drm-harness` process was left (`pgrep -c`
0). — observed 2026-12-13
([`state-snapshot-compare.txt`](board-regression/verdin-am62p-2026-12-13/state-snapshot-compare.txt)).

## Torizon boot chain: torizon-check before and after

`scripts/am62p-torizon-check.sh` over ssh before and after the run of record, both
`TORIZON UP`, `rc=0`, the same boot id `c010ec4d-4cad-4011-8651-8e4955bb9b59` (`PROC_UPTIME`
1964.25 s before the run of record and 2438.94 s after), the same ostree deployment
(`* torizon ea00696984e9...` version `7.6.1+build.38-tcbuilder.20260708041001`), `SYSTEMD
running`, `remoteproc0 ... state offline` both times
([`torizon-check-before.txt`](board-regression/verdin-am62p-2026-12-13/torizon-check-before.txt),
[`torizon-check-after.txt`](board-regression/verdin-am62p-2026-12-13/torizon-check-after.txt)).
Last lines after the run, verbatim (observed 2026-12-13):

```
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
rc=0
```

The board never left its Torizon boot chain during this task. See "Earlier attempts" for a
board reboot between attempts whose cause is not known.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios-README.md`,
`scripts/display-guard-README.md`, `scripts/am62p-torizon-check-README.md`,
`scripts/am62p-state-snapshot-README.md`, `scripts/camera-check.py` (bilinear corner map),
[`board-regression.md`](board-regression.md) §3 and §5, and the route of the 2026-12-13 out-fence
page. The commands, with the ssh destination written as `<board>` and the board work directory
as `$W` (the helpers are stored as `.txt` copies in
[`camera/`](board-regression/verdin-am62p-2026-12-13/camera/)):

```
# host
bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # before, rc=0
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                           # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh \
    scripts/am62p-state-snapshot.sh mark-hook.sh run.sh <board>:$W/
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot $W/state-before.txt'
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
sh scripts/board-regression.sh judge RUNDIR --board verdin-am62p --commit 57676de --date 2026-12-13 \
    --source board --capture camera \
    --corners 0.9384,0.9466,0.0567,0.9165,0.1173,-0.1786,0.9902,0.2421 \
    --width 1024 --height 600 --evidence EV --out summary.txt
```

- **Foreground session.** A first start with `setsid -f` died at once when the ssh session
  closed, before anything was stopped: `logind.conf` on the board leaves `KillUserProcesses` at
  its default, which kills a user's processes at logout (`Linger=no`). The container stayed
  running. The session was therefore run in the foreground of one ssh connection, with a
  HUP/INT/TERM trap so the restore runs even if that connection drops. — observed 2026-12-13
  (the default value is inferred from the commented line in `/etc/systemd/logind.conf`).
- **Marker hook.** `mark-hook.sh` appends `MARK <utc> ROW PHASE [LABEL]` to `marks.log` and, at
  `hold-start` and `restart-start`, a `SHOOT` line 6 s later
  ([`marks.log`](board-regression/verdin-am62p-2026-12-13/marks.log)). The host followed
  `marks.log` over ssh and took one picture per `SHOOT` line. It wrote the `pictures.log` line
  in the hook format (`ROW PHASE UTC FILE taken`) after the picture was saved. — observed 2026-12-13.
- **Holds and timing.** Every hold was 30 s (A2 `--hold 30`, 1800 frames; A3 `--pause 5`). One
  picture takes about 10 s through the camera unit. Each `pictures.log` time (the end of the
  picture) is 16-17 s after its hold's `MARK`, except A6's first hold, whose picture waited for
  the A5 picture before it (27 s, still inside that 30 s hold). Every judged picture was
  therefore taken inside its own row's hold. — observed 2026-12-13 (`marks.log` against
  `pictures/pictures.log`).
- **A5 hook call while BLOCKED.** The runner called the hook with `A5 hold-start` and
  `hold-end` in the same second, even though the row was BLOCKED. So one picture,
  `A5-hold-start-1.jpg`, was taken during A6's first hold. The wrapper does not judge it (`A5
  picture row BLOCKED`). — observed 2026-12-13.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`, so its trace has
  237 commits against the `VERDICT`'s 60 frames. The hook ignored `before-revoke`, so the judged
  A4 picture is the `hold-start` one after the revoke. — read from source
  (`scripts/board-scenarios.sh`) and observed 2026-12-13.

### Camera

- **Framing.** The camera views the panel obliquely from below and to the left. Auto detection
  of the panel jittered between calls and failed on a dark screen, and `manual_corners` outside
  the camera frame are refused ("manual_corners must lie inside the 4608x2592 frame"). So every
  picture used one fixed quad of the camera frame (an axis-aligned crop around the panel, the
  same four pixel corners for every call) rectified to 1024x600. The panel is a tilted
  quadrilateral inside that picture, and its bottom-right corner lies just below the bottom of
  the picture. — observed 2026-12-13.
- **Corners, from a full-screen picture.** The panel's four edges were measured on the first A1
  picture, where the two-planes scene lights the whole panel to its white edge. The helper
  scanned rows and columns for the lit area
  ([`camera/edges-A1-hold-start-1.txt`](board-regression/verdin-am62p-2026-12-13/camera/edges-A1-hold-start-1.txt)).
  The edges were fitted as lines, and their intersections give, in the upright picture,
  TL (0.0616, 0.0534), TR (0.9433, 0.0835), BR (0.8827, 1.1786, outside the picture) and BL
  (0.0098, 0.7579). The wrapper's camera path always rotates the picture by 180 degrees
  (`--rotation 180`). The camera unit's picture is already upright, so the corners passed are
  those points rotated by 180 degrees, `1-x, 1-y`, in the order TL, TR, BR, BL of the panel:
  `0.9384,0.9466,0.0567,0.9165,0.1173,-0.1786,0.9902,0.2421`. Every EXPECT region of A1-A6
  (all within 0.7 of the panel's top-left) maps inside the picture. With these corners the
  measured colours are the same within about 2 per channel on every picture of a scene, and
  the measured-colour distances are 0.2-1.9 on the two-planes pictures (see "Diagnostic:
  measured colours"); the regions therefore fall inside their planes and not across an edge
  (inferred). The edge scan of the A1 picture of an earlier
  attempt gave the same edges to within 2 px. — observed 2026-12-13 (fit: inferred from the
  scan).
- **Exposure.** `calibrate_camera` (lock) ran once, on the first A1 picture of the run before the
  run of record (two-planes scene on the panel), and stayed locked for the run of record:
  "shutter 66.6 ms, gain 4.10, awb r1.43 b3.96"
  ([`camera/shots-attempt-3.txt`](board-regression/verdin-am62p-2026-12-13/camera/shots-attempt-3.txt),
  first line; the run of record's replies are in
  [`camera/shots.txt`](board-regression/verdin-am62p-2026-12-13/camera/shots.txt)). The camera was put back
  to automatic exposure after the run (`calibrate_camera lock=false`). — observed 2026-12-13.
- The camera unit has no exposure setting. With the room dark and the panel bright, the locked
  exposure saturates the panel (see "Results"). — observed 2026-12-13.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/verdin-am62p-2026-12-13/summary.txt) (strict: harness colours).
Picture distances are from the camera-check output in
[`pictures/`](board-regression/verdin-am62p-2026-12-13/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 31,41 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=40 connector_name=LVDS-1 crtc=38 primary=31 overlays=41 objects=4`, observed 2026-12-13 | FAIL: 2 pictures, both camera-check FAIL on colour: blue seen as 4,18,244 (distance 117.7, tolerance 40), red as 249,208,240 (distance 296.4); the scene and the plane positions are right, observed 2026-12-13 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-13 | FAIL: 1 picture, rotate scene with the white bar crossing the top plane; blue distance 116.1, red 302.1, tolerance 72, observed 2026-12-13 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-13 | FAIL: 4 pictures (TERM and KILL holds, two restarts), colour only, blue 115-116, red 296-297, observed 2026-12-13 | PASS: 4 trace files ok, 5 lines each, commit 1 latched 1 (KILL included), observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |
| A4 lease-loss | PASS: 60 frames on planes 31,41, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, no commit after `before_revoke`, observed 2026-12-13 | FAIL: 1 picture (frozen revoke frame); blue 115.4, red 296.4, "no yellow frame" 301.5 FAIL, "no white frame" 16.1 PASS, tolerance 72, observed 2026-12-13 | PASS: 1 trace file, 1427 lines, commit 237 latched 237 released 474 device_lost 1, observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |
| A5 modeset | BLOCKED: `the connector offers only one mode (1024x600@59, 1 listed)`, harness exit 3, observed 2026-12-13 | BLOCKED (row BLOCKED; one picture was taken at the hook call but not judged), observed 2026-12-13 | BLOCKED (row BLOCKED; the trace has 1 line and parses), observed 2026-12-13 | BLOCKED, observed 2026-12-13 |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=7,8 last_shown=7,8 not_released=-`; new run `relatched=1770`, `crtc_active_end=true`, observed 2026-12-13 | FAIL: 2 pictures; before (blue 118.1, red 296.4) and after the recovery (green seen as 0,255,236, distance 229.0; yellow seen as 254,254,252, distance 254.2; tolerance 40), observed 2026-12-13 | PASS: 1 trace file, 21242 lines, commit 3540 latched 3540 released 7076, observed 2026-12-13 | FAIL (picture leg, camera colour), observed 2026-12-13 |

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
A1 startup PASS host_start=2026-12-13T14:57:49Z host_end=2026-12-13T14:58:50Z host_seconds=61
A2 steady-state PASS host_start=2026-12-13T14:58:50Z host_end=2026-12-13T14:59:21Z host_seconds=31
./board-scenarios.sh: line 538:  3849 Killed                  "$harness" $common --source master --seconds 600 $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-13T14:59:21Z host_end=2026-12-13T15:01:32Z host_seconds=131
A4 lease-loss PASS host_start=2026-12-13T15:01:32Z host_end=2026-12-13T15:02:07Z host_seconds=35
A5 modeset BLOCKED host_start=2026-12-13T15:02:07Z host_end=2026-12-13T15:02:07Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-13T15:02:07Z host_end=2026-12-13T15:03:08Z host_seconds=61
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
regions measure blue as about 4,19,244, red as about 249,209,240 (pink-white), green as
0,255,236 and yellow as 254,254,252 (white). Repeat pictures of the same scene agree within
about 2 per channel. — observed 2026-12-13 (camera-check output). This is the same kind of
camera-side colour failure as on the i.MX95 camera
([`board-regression-imx95-2026-12-03.md`](board-regression-imx95-2026-12-03.md)), and it is
recorded in the baseline as a known FAIL with that reason.

### Diagnostic: measured colours

The wrapper's documented route for a camera that shifts the harness colours is a colours file
(`--colours`). The run was judged again with
[`camera/colours`](board-regression/verdin-am62p-2026-12-13/camera/colours): blue and red as
measured on the first A1 picture, and green and yellow as measured on the A6-after picture
itself. No other picture shows green and yellow, so those two are circular. Result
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

- Distances with the measured colours: A1, A3 and A6-before 0.2-1.9 (tolerance 40); A2 blue
  8.7, red 15.5 (tolerance 72); A4 blue 7.6, red 14.9, "no white frame" 16.1; A6-after 0.4 and
  0.0 (circular). — observed 2026-12-13.
- A4 still fails `no yellow frame, top plane top edge` (measured 228,213,244 against the harness
  red, distance 301.5). The colours file names only the four plane regions, so that edge region
  keeps the harness red. It was not added afterwards, because under this exposure it could not
  tell anything apart: the camera's red and yellow are about 50 apart, inside the tolerance
  of 72. — observed 2026-12-13 (distances); the weakness is inferred from the measured colours.
- The calibrated picture PASS therefore says the planes are where they should be with the
  colours this camera gives. It does not say red is red: under this exposure red, yellow and
  white are close. This diagnostic is not the result of record. The baseline stays strict, as
  on the i.MX95 page.

## Earlier attempts (not judged, not part of the result)

1. **13:27 UTC, `setsid -f` start.** The session script died when the ssh session closed (see
   "Foreground session"), before it stopped anything. — observed 2026-12-13.
2. **13:28 UTC, first foreground start, lost.** The container was stopped at 13:28:22 and rows
   began; the first picture was badly overexposed (exposure locked earlier on the dim Slint
   screen). The host side of this task then restarted and its scratch files, including that
   attempt's pictures and results, were lost. When the task resumed at 14:48 UTC the board had
   booted again at 14:24:45 UTC (new boot id `c010ec4d-...`, earlier `90fb9a0c-...`). The work
   directory under `/tmp` was gone, and `slint-fx-demo` was `Exited (137)` since the 13:28:22
   `docker stop`, not started again because its restart policy is `unless-stopped`. The cause of
   the reboot is **not known**. The journal and `wtmp` are volatile and start at 14:24, there is no
   `pstore` entry, and the serial console bridge did not answer. Whether that attempt's run
   finished is not known either. On resuming, the container was started again with
   `docker start slint-fx-demo` (`Running true`), and `am62p-torizon-check.sh` printed
   `TORIZON UP`, `rc=0`, with the same ostree deployment as before. — observed 2026-12-13; cause not
   measured.
3. **14:51 UTC, second foreground start, complete but not used.** All rows ran (A1-A4 and A6
   PASS, A5 BLOCKED, restore `DISPLAY-GUARD none`, container started again, `running after:
   true`). `calibrate_camera` ran just before the first picture and took about 90 s. The
   picture queue therefore fell behind, and the A1 and A2 pictures were taken during A3's TERM
   hold, so they did not show their own rows. The run was not judged as a result. Its camera
   lock was kept for the run of record, which started at 14:57 with no calibration in between.
   Its A1 picture's panel edges agree with the run of record's to within 2 px. — observed
   2026-12-13.

No `kernel` line from `tidss`, the DSS or DRM appeared during the run of record: a `dmesg -w`
stream over ssh showed only wlan scans and the container network at `docker start`. —
observed 2026-12-13.

## Notes

- **A6 passes the log leg with `still_busy=7,8`.** The row judges buffer release by
  `not_released` (read from source, `scripts/board-scenarios.sh`). The two buffers on screen
  are still reported busy after the master loss, the behaviour plan #454 is about, as on the
  NanoPC-T6 (`5,6`). — observed 2026-12-13.
- **A2 frames counted at an assumed 60 Hz.** The panel runs at 58.843 Hz, so the 1800 frames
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
  replies of the camera unit (`shots.txt`) and the host and board helpers as `.txt` copies;
- [`scenarios-2026-12-13-results-am62p.txt`](board-regression/verdin-am62p-2026-12-13/scenarios-2026-12-13-results-am62p.txt):
  `board-regression.sh results` of the run with a `# kernel: 6.6.138-7.6.1` line, passed through
  `scripts/redact-board-log.sh` (see "Defects seen" for why it is not a `bundle` file).

Not committed because of their size: `A2/rotate.trace`, `A6/recovery.trace` and
`A6/recovery.log` (each over 300 kB), the 11 camera JPEGs and the after-restore picture. Their
sha256 and sizes, plus line counts for the text files, are in `omitted-files.sha256.txt`. The
first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/verdin-am62p-2026-12-13/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. Every file of the scenario tree was
passed through `scripts/redact-board-log.sh` and came out unchanged. In `state-before.txt` and
`state-after.txt` one device-tree path was rewritten to `<host>` (a false match of the redactor,
kept as redacted). `scripts/check-no-board-secrets.sh` over the folder printed `clean (files)`.
— observed 2026-12-13.

## Defects seen (described, not fixed)

- **`bundle` has no AM62P value for `--soc`.** `board-regression.sh bundle` and
  `board-run-bundle.sh` accept only `rk3588|rk3572|bcm2711|bcm2712|imx95|stm32mp257|imx8mp`.
  The dated bundle file could not be made without naming a wrong SoC. Instead the `results`
  output was stored and scrubbed with `redact-board-log.sh` and checked with
  `check-no-board-secrets.sh`. Scripts were not changed by this item. — read from source
  (`scripts/board-regression.sh`, `scripts/board-run-bundle.sh`), observed 2026-12-13.
- **The runner calls the A5 hook on a BLOCKED row.** `hold-start` and `hold-end` came in the
  same second, so a capture side that follows the hook takes a picture of the next row. —
  observed 2026-12-13.
- **A host-side `pictures.log` is still hand-made.** `picture-hook.sh` runs on the board and
  cannot reach the camera unit. The pictures were taken from the host at `SHOOT` markers by
  helpers that are not in the repository (copies in `camera/`). — observed 2026-12-13; read
  from source (`scripts/picture-hook-README.md`).
- **The camera path assumes a picture upside down and a panel set by corners.** This camera
  unit returns an upright, rectified picture and cannot pin corners outside its frame. Both were
  handled with the `--corners` arithmetic above, not with a wrapper option. — observed 2026-12-13.
- **Background sessions die at logout on this board.** With `KillUserProcesses` at its default,
  a `setsid` session ends when the ssh connection closes. A board session must run in the
  foreground of one connection and restore from a trap. — observed 2026-12-13.
