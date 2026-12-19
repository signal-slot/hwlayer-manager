# Board regression run: Verdin AM62P (A53 Linux, tidss, Torizon OS), board camera, camera palette, nearest-palette judge, observed 2026-12-19

This is the fourth X-05 board regression run on the Toradex Verdin AM62P, and the second on
2026-12-19. The earlier run that day is
[`board-regression-verdin-am62p-2026-12-19.md`](board-regression-verdin-am62p-2026-12-19.md). This
page has the board name `verdin-am62p-nearest` in its file name only so that it does not clash
with that page. The board is the same, and the summary says `BOARD verdin-am62p`. The method is
the same as that run's: [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method
and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows A1-A6 of
[`board-scenarios.md`](board-scenarios.md), with `scripts/board-scenarios.sh --trace --palette
camera` over `tools/drm-harness` on the board's A53 cores. The display driver is Linux `tidss`
on `/dev/dri/card0` under Torizon OS. Two things changed:

- **The judge.** The run is judged with the camera palette and the **nearest-palette rule**
  (`--palette camera --match nearest`, no colours file). Each region is judged by the median over
  the region shrunk by 0.2 each side. It passes only if its expected palette entry is the nearest
  one and nearest / second-nearest is below 0.75 (read from source,
  `scripts/scenario-expect-README.md`, "Region rule"). That judge is the result of record.
- **The room.** The room was dark during this session, so there was no lamp reflection on the
  panel glass. The camera was locked on a bright scene (lock E2 below), and the pictures were
  taken at panel backlight 1. — observed 2026-12-19.

**Result of record (camera palette, `--match nearest`, no colours file):** A1, A2, A3, A4 and A6
PASS on all three legs (log, picture, trace), and A5 is BLOCKED (one mode). So the rows are PASS,
PASS, PASS, PASS, BLOCKED, PASS, and `judge` exits 3 (no FAIL, a row BLOCKED). All 24 judged
regions of the 10 judged pictures pass. Their nearest / second-nearest ratios are 0.21-0.58,
against the 0.75 limit. Compared with the 2026-12-19 baseline the result is `DIFFERENT`, with 11
changes: `MATCH` distance to nearest, and the picture leg and row of A1-A4 and A6 FAIL to PASS
(see "Compare"). — observed 2026-12-19.

## A53 Linux path only, portability evidence

This is the **A53 Linux path** (tidss, Torizon OS), **not the M3 path**. It does not use the R5F,
remoteproc, yakogl or the M3-03 scenes, and no firmware was loaded.
These runs never count toward M1, M2 or M3: M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P R5F
run. No row of this page satisfies an acceptance condition of those milestones, and none should
be cited as doing so.

Tags: **observed 2026-12-19** (seen in this session; board times are the board's `date -u`,
picture times the host's; the two clocks were not compared in this session (not measured), but
every picture ends after its `SHOOT` marker), **read from source** (file or diff named), **inferred** (a conclusion, not
seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `5d2921e` (`5d2921e58deb`, the tip of `main` this item started from; `tools/drm-harness`, `crates/` and `scripts/` as there, with `--palette` and `--match nearest`) | observed 2026-12-19 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, rustc 1.100.1, 2181880 bytes, sha256 `72b32e7aa268...`, the same as the 2026-12-19 run's binary ([`build.txt`](board-regression/verdin-am62p-nearest-2026-12-19/build.txt)). The copy on the board had the same sha256 | observed 2026-12-19 |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker | observed 2026-12-19 |
| Kernel | `6.6.138-7.6.1` (`uname -r`, Toradex vendor kernel) | observed 2026-12-19 |
| Boot | boot id `8040527e-3345-4b1b-b23f-77e4e32e9f2b`, one boot throughout. That is a different boot from the earlier 2026-12-19 run. The board had been up 44 min when this item started, and this item did not restart it | observed 2026-12-19 |
| DRM device | `/dev/dri/card0`, driver `tidss` | observed 2026-12-19 |
| Output | connector 40 `LVDS-1`, CRTC 38, 1024x600, one mode listed (`1024x600@59`) | observed 2026-12-19 |
| Planes | every run used planes 31 (primary, bottom) and 41 (overlay, top); the kernel lease held `primary=31 overlays=41 objects=4` | observed 2026-12-19 |
| Palette | `board-scenarios.sh --palette camera`; the run wrote `camera` to `OUT/palette` ([`palette`](board-regression/verdin-am62p-nearest-2026-12-19/palette)); every calibration and exposure scene also ran with `--palette camera` | observed 2026-12-19 |
| Region rule | `board-regression.sh judge ... --palette camera --match nearest`, no colours file; the summary carries `PALETTE camera` and `MATCH nearest` | observed 2026-12-19 |
| User | the ordinary lease user over ssh; no `sudo` for any step | observed 2026-12-19 |
| Capture | the leased camera unit's `take_screenshot`, called from the host through the unit's MCP server (`$CAMERA_MCP_URL`). The quad was the same as in the earlier 2026-12-19 run, `[[900,600],[3800,600],[3800,2591],[900,2591]]` of the 4608x2592 frame, rectified to 1024x600, JPEG, `rotation_degrees` 180. A raw frame put the panel at about x 1130-3355, y 815-2459, inside that quad | observed 2026-12-19 |
| Exposure | `calibrate_camera` lock E2 (lens 1.13 dpt, shutter 60.0 ms, gain 2.78, awb r2.98 b1.52, lens λ 0.0752), taken on the camera-palette recovery-after scene at panel backlight 7; pictures taken at backlight 1 (see "Camera exposure") | observed 2026-12-19 |
| Room | dark: the raw frame shows only the lit panel and small LEDs, and the pictures show no reflection on the panel glass | observed 2026-12-19 |
| Panel backlight | `/sys/class/backlight/backlight-verdin-dsi/brightness` was 7 (max 7) before. It was changed during the exposure trials, set to 1 for the calibration pictures and the run, and put back to 7 at 20:56:52 UTC (see "Panel backlight: changed and restored") | observed 2026-12-19 |
| Board time of the run of record | 20:50:35 (display-guard stop) to 20:56:07 UTC (restore, container started); rows 20:50:48 to 20:56:07 | observed 2026-12-19 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh`, `am62p-state-snapshot.sh`, a marker hook and the session scripts `run.sh` and `scene.sh`, in one `mktemp -d` directory under `/tmp`, removed afterwards. `ls /tmp` before (taken just after the `mktemp`, so it lists that directory) and after differ only by that directory ([`board-tmp-before.txt`](board-regression/verdin-am62p-nearest-2026-12-19/board-tmp-before.txt), [`board-tmp-after.txt`](board-regression/verdin-am62p-nearest-2026-12-19/board-tmp-after.txt)) | observed 2026-12-19 |

No package was installed and no module was loaded. Nothing was changed in DRM, udev, seat, U-Boot,
ostree, the device tree or the boot configuration. No driver was unbound, no remoteproc was
touched, and the board was not rebooted. The only board setting changed was the panel backlight,
and it was restored as shown below. The serial console was not used, because the board stayed on
Torizon and could be reached over ssh. — observed 2026-12-19 (the commands of this session, under
"Method").

## Display state before and after

As in the earlier runs, no display manager runs under systemd. The panel shows the
`slint-fx-demo` Docker container, which was running before the run. `display-guard.sh detect`
printed nothing, and `stop` and `restore` printed `DISPLAY-GUARD none`. `run.sh` stopped the
container with `docker stop` only because it was running. Its EXIT trap started it again with
`docker start`. The `tailscale` container was not touched. Verbatim, observed 2026-12-19
([`display-stop.txt`](board-regression/verdin-am62p-nearest-2026-12-19/display-stop.txt),
[`display-restore.txt`](board-regression/verdin-am62p-nearest-2026-12-19/display-restore.txt),
[`container-stop.txt`](board-regression/verdin-am62p-nearest-2026-12-19/container-stop.txt),
[`container-after.txt`](board-regression/verdin-am62p-nearest-2026-12-19/container-after.txt)):

```
Sat Dec 19 20:50:35 UTC 2026
DISPLAY-GUARD none
stop exit 0
```

```
Sat Dec 19 20:56:07 UTC 2026
DISPLAY-GUARD none
restore exit 0
```

```
Sat Dec 19 20:56:07 UTC 2026
container slint-fx-demo was running: true
slint-fx-demo
docker start exit 0
running after: true
slint-fx-demo Up 5 seconds
tailscale Up About an hour
```

The display-restore result is **`DISPLAY-GUARD none`, `restore exit 0`; container `slint-fx-demo`
started again, `running after: true`**. There is no `restore-failed`. The exposure session
(`scene.sh exp`) and the calibration session (`scene.sh cal`) each stopped the container only
because it was running, and each started it again from its EXIT trap. Both
`*-container-after.txt` files end with `running after: true`. `am62p-state-snapshot.sh compare`
of the snapshot taken at 20:40 UTC, before the first exposure trial, against the one taken at
20:56:46 UTC, after the run, printed `SAME`. — observed 2026-12-19
([`state-snapshot-compare.txt`](board-regression/verdin-am62p-nearest-2026-12-19/state-snapshot-compare.txt)):

```
Sat Dec 19 20:56:46 UTC 2026
snapshot exit 0
SAME
compare exit 0
Running true StartedAt 2026-12-19T20:56:08.326186606Z RestartCount 0
pgrep drm-harness 0
pgrep tail-workdir 0
```

A camera picture taken after the backlight restore and the camera unlock shows the Slint demo on
the panel again (`after-restore.jpg`, sha256 in `omitted-files.sha256.txt`). — observed
2026-12-19.

### Panel backlight: changed and restored

The backlight was the only board setting changed. It is a sysfs value that the `video` group can
write, and the lease user is in that group. Every write is in
[`camera/exposure/backlight-trials.txt`](board-regression/verdin-am62p-nearest-2026-12-19/camera/exposure/backlight-trials.txt):

| Time (UTC) | Write | Why |
| --- | --- | --- |
| 20:42:46 | 7 to 3 | exposure trial under lock E1 |
| 20:42:55 | 3 to 1 | exposure trial under lock E1 |
| 20:43:06 | 1 to 0 | exposure trial under lock E1; the panel goes dark at 0 |
| 20:43:19 | 0 to 1 | after the trial |
| 20:45:04 | 1 to 7 | for the E2 lock |
| 20:45:56 | 7 to 1 | for the calibration pictures and the run of record |

The restore, verbatim
([`backlight-restore.txt`](board-regression/verdin-am62p-nearest-2026-12-19/backlight-restore.txt)),
observed 2026-12-19:

```
Sat Dec 19 20:56:52 UTC 2026
before 1
write exit 0
after 7 actual 7 max 7
```

Afterwards the camera was put back to automatic exposure: `calibrate_camera` with `lock=false`
at 20:56:52 UTC replied "camera back to automatic focus, exposure and white balance"
([`camera/camera-unlock.txt`](board-regression/verdin-am62p-nearest-2026-12-19/camera/camera-unlock.txt)).
— observed 2026-12-19.

## Torizon boot chain: torizon-check before and after

`scripts/am62p-torizon-check.sh` ran over ssh before the session (20:38:20 UTC) and after it
(20:57:11 UTC). Both runs printed `TORIZON UP` and `rc=0`. Both show the same boot id
`8040527e-3345-4b1b-b23f-77e4e32e9f2b` (`PROC_UPTIME` 2645.86 s before, 3777.07 s after), the
same ostree deployment (`* torizon ea00696984e9...`, version
`7.6.1+build.38-tcbuilder.20260708041001`), `SYSTEMD running`, and `remoteproc0 ... state
offline`
([`torizon-check-before.txt`](board-regression/verdin-am62p-nearest-2026-12-19/torizon-check-before.txt),
[`torizon-check-after.txt`](board-regression/verdin-am62p-nearest-2026-12-19/torizon-check-after.txt)).
The last lines after the run, verbatim (observed 2026-12-19):

```
BOOT_ID 8040527e-3345-4b1b-b23f-77e4e32e9f2b
PROC_UPTIME 3777.07
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
rc=0
```

The board never left its Torizon boot chain during this task. — observed 2026-12-19.

## Method

Read from source: the earlier 2026-12-19 page and its helpers, `scripts/board-regression-README.md`
("Region rule"), `scripts/scenario-expect-README.md` ("Region rule (`--match`) and `--judge`"),
`scripts/board-scenarios-README.md`. Below, the ssh destination is written as `<board>`, the
camera unit's MCP endpoint as `$CAMERA_MCP_URL` (taken from the lease, never written to a file),
and the board work directory as `$W`. The helpers are stored as `.txt` copies in
[`camera/`](board-regression/verdin-am62p-nearest-2026-12-19/camera/). `mcp.py`, `shot.sh`,
`scene.sh`, `cal-loop.sh`, `shoot-loop.sh`, `run.sh`, `mark-hook.sh` and `corners2.py` are the
earlier 2026-12-19 helpers, unchanged. `bl.sh` is new: it writes the backlight and logs the write.
No script under `scripts/` or `tools/` was changed. The commands:

```
# host
bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # before, rc=0
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                           # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh \
    scripts/am62p-state-snapshot.sh scene.sh run.sh mark-hook.sh <board>:$W/
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot $W/state-before.txt'
# exposure trials (scene.sh exp: two-planes 150 s, then recovery), locks E1 and E2, bl.sh writes
# calibration pictures under E2 at backlight 1:
ssh <board> -- 'cd $W && sh ./scene.sh cal "24,38|--palette camera --source master --seconds 40 two-planes" \
    "19,30|--palette camera --source master --frames 1800 --buffers 3 rotate" \
    "26,38|--palette camera --source kernel-lease --frames 60 --buffers 3 --seconds 40 --pre-revoke-ms 3000 revoke" \
    "26,40,66,80|--palette camera --source master --seconds 40 recovery"'      # with cal-loop.sh on the host
python3 -I corners2.py scripts calibration/cal-1-1.jpg                         # -> corners
sh scripts/board-regression.sh expect EXP --capture camera --corners C --width 1024 --height 600 \
    --palette camera --match nearest
python3 scripts/scenario-expect.py --judge calibration/cal-N-K.jpg EXP/<row>.json --rotation 180
# run of record
shoot-loop.sh <board> $W pictures/ &          # follows $W/marks.log, one picture per SHOOT line
ssh <board> -- 'cd $W && sh ./run.sh'         # foreground
# run.sh on the board: display-guard detect; display-guard stop $W/display.state;
#   docker stop slint-fx-demo (only if running); then
#   sh ./board-scenarios.sh --out $W/scen --trace --palette camera --hold 30 --seconds 30 --pause 5 \
#       --modeset-compare drawing --device /dev/dri/card0 --hook $W/mark-hook.sh $W/drm-harness
#   EXIT trap: display-guard restore $W/display.state; docker start slint-fx-demo
rsync <board>:$W/ board/;  RUNDIR = scenarios/ (board/scen), pictures/, palette (board/scen/palette),
    kernel (6.6.138-7.6.1); no RUNDIR/colours, no RUNDIR/match
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot ...; ... compare ...'
bl.sh 7 backlight-restore.txt                                                  # restore
python3 -I mcp.py "$CAMERA_MCP_URL" calibrate_camera '{"lock": false}'            # camera auto
ssh <board> -- 'rm -rf $W; ls /tmp'
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # after, rc=0
sh scripts/board-regression.sh judge RUNDIR --board verdin-am62p --commit 5d2921e --date 2026-12-19 \
    --source board --capture camera \
    --corners 0.1681,0.1184,0.8413,0.1595,0.7736,0.9271,0.0989,0.6416 \
    --width 1024 --height 600 --palette camera --match nearest --evidence EV --out summary.txt
sh scripts/board-regression.sh compare summary.txt docs/board-regression/verdin-am62p-2026-12-19.baseline
```

- **Foreground session, marker hook, holds.** As in the earlier runs, the session ran over one
  ssh connection in the foreground, with a HUP/INT/TERM trap. `mark-hook.sh` appends `MARK`
  lines. At `hold-start` and `restart-start` it also appends a `SHOOT` line 6 s later
  ([`marks.log`](board-regression/verdin-am62p-nearest-2026-12-19/marks.log)). Every hold was
  30 s. — observed 2026-12-19.
- **Pictures inside their holds.** Each picture takes about 10 s. For A1-A4, every
  `pictures.log` time (the end of the picture) is 14-18 s after its hold's `MARK`, inside that
  30 s hold. The A5 picture ended at 20:55:21, 15 s after A6's first `MARK`. A6's first picture
  waited for it and ended at 20:55:30, 24 s after its `MARK` and 6 s before the `hold-end` at
  20:55:36. A6's second picture ended 16 s after its `MARK`. — observed 2026-12-19 (`marks.log`
  against `pictures/pictures.log`).
- **A5 hook call while BLOCKED.** As before, the runner called the hook with `A5 hold-start` and
  `hold-end` in the same second. So `A5-hold-start-1.jpg` was taken during A6's first hold, and
  the wrapper does not judge it (`A5 picture row BLOCKED`). — observed 2026-12-19.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`. Its trace therefore
  has 237 commits, against the 60 frames of the `VERDICT`. The judged A4 picture is the
  `hold-start` one, taken after the revoke. — read from source (`scripts/board-scenarios.sh`)
  and observed 2026-12-19.
- **`tail -F` loops.** This time `shoot-loop.sh` ended by itself on the board's `DONE`
  (`board DONE` in
  [`pictures/shoot-loop.txt`](board-regression/verdin-am62p-nearest-2026-12-19/pictures/shoot-loop.txt)).
  The host-side `ssh ... tail -F` processes of the run and of the calibration loop were killed on
  the host afterwards. No `tail` of the work directory was left on the board (`pgrep` 0). —
  observed 2026-12-19.

### Camera exposure

The unit's tools are the same as in the earlier runs: `calibrate_camera` takes only `lock`, and
`take_screenshot` has no exposure argument. The unit's own service has no exposure option either
(read from its `--help` over ssh, nothing changed). Every exposure tried
([`camera/exposure/`](board-regression/verdin-am62p-nearest-2026-12-19/camera/exposure/),
[`locks.txt`](board-regression/verdin-am62p-nearest-2026-12-19/camera/exposure/locks.txt),
[`exposure-nearest-checks.txt`](board-regression/verdin-am62p-nearest-2026-12-19/camera/exposure/exposure-nearest-checks.txt)),
observed 2026-12-19:

| Trial | Camera | Backlight | Reply of the unit | Nearest-rule result |
| --- | --- | --- | --- | --- |
| E0 | automatic, camera-palette two-planes | 7 | - | by eye: red drawn as orange-yellow, blue as cyan (overexposed) |
| E1 | lock on two-planes, room dark | 7 at the lock; pictures at 7, 3, 1, 0 | lens 1.00 dpt, shutter 66.6 ms, gain 8.83, awb r2.15 b1.86, λ 0.1079 | two-planes FAIL at 7, 3 and 1 (red seen as 254,233,130 / 253,182,91 / 253,122,71, nearest WHITE or YELLOW); recovery-after at 1 FAIL (yellow seen as 254,255,190, nearest WHITE); backlight 0 is a dark panel |
| E2 | lock on the recovery-after scene (green full screen, yellow plane), the 2026-12-15 E5 recipe | 7 at the lock, 1 for pictures | lens 1.13 dpt, shutter 60.0 ms, gain 2.78, awb r2.98 b1.52, λ 0.0752 | **used for the calibration pictures and the run of record** |

E1's gain (8.83) is about 3.5 times E2's (2.78) at a similar shutter. The likely reason is that
the dark room pulls the automatic exposure up unless a bright, large scene is on the panel at the
lock. — observed 2026-12-19 (values); the reason is inferred.

- **Corners.** `corners2.py` on the calibration picture `cal-1-1` gives the upright corners
  `0.1681,0.1184,0.8413,0.1595,0.7736,0.9271,0.0989,0.6416`. `cal-1-2` agrees within 0.006, and
  so does the run's own `A1-hold-start-1` (fitted afterwards for comparison only)
  ([`camera/calibration/corners-*.txt`](board-regression/verdin-am62p-nearest-2026-12-19/camera/calibration/)).
  They differ from the earlier run's corners because the E2 lock measured a different lens λ
  (0.0752 against 0.0932) and the camera view is not quite the same. — observed 2026-12-19; the
  cause is inferred.

### Calibration pictures

Before the run of record, `scene.sh cal` showed four camera-palette scenes on their own (20:46:29
to 20:50:03 UTC; the container was stopped and started again). The scenes were `two-planes`,
`rotate`, `revoke` with `--source kernel-lease --pre-revoke-ms 3000`, and `recovery`. The host
took ten pictures under the E2 lock at backlight 1. Each harness run ended with `harness exit 0`
([`camera/calibration/board/`](board-regression/verdin-am62p-nearest-2026-12-19/camera/calibration/board/)).
The nearest-rule checks of these pictures
(`camera/calibration/cal-*.nearest-check.txt`) are:

- `cal-1-1`, `cal-1-2`, `cal-2-1`, `cal-2-2`, `cal-3-1`, `cal-3-2`, `cal-4-1` and `cal-4-3`
  PASS against their row's EXPECT.
- `cal-4-2` was taken after the recovery scene had switched to green/yellow, and it FAILs against
  the blue/red EXPECT. That is the expected result for a picture of the other scene.
- `cal-4-4` was taken after the scene had ended, so the panel was black, and it FAILs.

These two pictures show that the rule rejects a wrong scene. — observed 2026-12-19.

## Results

The verdicts are from the wrapper's
[`summary.txt`](board-regression/verdin-am62p-nearest-2026-12-19/summary.txt) (camera palette,
`--match nearest`, no colours file: the result of record). The region values are from the
nearest-rule output in
[`pictures/`](board-regression/verdin-am62p-nearest-2026-12-19/pictures/), where each line gives
the median, the nearest and second-nearest entries, their distances and the ratio.

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 31,41 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=40 connector_name=LVDS-1 crtc=38 primary=31 overlays=41 objects=4`, observed 2026-12-19 | PASS: 2 pictures; blue median 0,17,75-76 nearest BLUE (ratio 0.30-0.31), red median 239,0,1 nearest RED (ratio 0.50), observed 2026-12-19 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-19 | PASS, observed 2026-12-19 |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 2 missed vblanks (`allow_drops=0` concerns drops only), observed 2026-12-19 | PASS: 1 picture, rotate scene; blue ratio 0.30, red ratio 0.50, observed 2026-12-19 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-19 | PASS, observed 2026-12-19 |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-19 | PASS: 4 pictures (TERM and KILL holds, two restarts); blue ratio 0.21-0.30, red ratio 0.50, observed 2026-12-19 | PASS: 4 trace files ok, 5 lines each, commit 1 latched 1 (KILL included), observed 2026-12-19 | PASS, observed 2026-12-19 |
| A4 lease-loss | PASS: 60 frames on planes 31,41, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, observed 2026-12-19 | PASS: 1 picture (frozen revoke frame with the white band); blue 0.30, red 0.48, "no white frame" edge strip median 0,36,136 nearest BLUE 0.42, "no yellow frame" strip 233,0,2 nearest RED 0.48, observed 2026-12-19 | PASS: 1 trace file, 1427 lines, commit 237 latched 237 released 474 device_lost 1, observed 2026-12-19 | PASS, observed 2026-12-19 |
| A5 modeset | BLOCKED: `the connector offers only one mode (1024x600@59, 1 listed)`, observed 2026-12-19 | BLOCKED (row BLOCKED; one picture was taken at the hook call but not judged), observed 2026-12-19 | BLOCKED (row BLOCKED; the trace has 1 line and parses), observed 2026-12-19 | BLOCKED, observed 2026-12-19 |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=7,8 last_shown=7,8 not_released=-`; new run `relatched=1770`, `crtc_active_end=true`, observed 2026-12-19 | PASS: 2 pictures; before the loss blue 0.30, red 0.50; after the recovery green median 56,133,0 nearest GREEN (0.52), yellow 250,215,0 nearest YELLOW (0.58), observed 2026-12-19 | PASS: 1 trace file, 21242 lines, commit 3540 latched 3540 released 7076, observed 2026-12-19 | PASS, observed 2026-12-19 |

The wrapper's per-row verdicts, verbatim (stdout of `judge` with `--palette camera --match
nearest` and no colours file,
[`judge.txt`](board-regression/verdin-am62p-nearest-2026-12-19/judge.txt)), observed 2026-12-19:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 3
```

The summary carries `PALETTE camera` and `MATCH nearest`. Exit 3 means no row FAILs but a row is
BLOCKED (read from source, `scripts/board-regression-README.md`, "Exit status").

The runner summary, verbatim
([`runner.txt`](board-regression/verdin-am62p-nearest-2026-12-19/runner.txt)), observed 2026-12-19:

```
A1 startup PASS host_start=2026-12-19T20:50:48Z host_end=2026-12-19T20:51:49Z host_seconds=61
A2 steady-state PASS host_start=2026-12-19T20:51:49Z host_end=2026-12-19T20:52:20Z host_seconds=31
./board-scenarios.sh: line 551:  2611 Killed                  "$harness" $common --source master --seconds 600 $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-19T20:52:20Z host_end=2026-12-19T20:54:31Z host_seconds=131
A4 lease-loss PASS host_start=2026-12-19T20:54:31Z host_end=2026-12-19T20:55:06Z host_seconds=35
A5 modeset BLOCKED host_start=2026-12-19T20:55:06Z host_end=2026-12-19T20:55:06Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-19T20:55:06Z host_end=2026-12-19T20:56:07Z host_seconds=61
runner exit status: 3
```

The `Killed` line is the shell's report of A3's deliberate SIGKILL run. — read from source
(`scripts/board-scenarios.sh`), observed 2026-12-19.

Read by eye, every judged picture shows its own row's camera-palette scene where the EXPECT puts
it:

- two-planes (A1, A3, A6-before);
- the rotate scene (A2);
- the frozen revoke frame, with the white band on both planes (A4);
- the green/yellow recovery scene (A6-after).

No picture shows a reflection. — observed 2026-12-19 (pictures read by eye; sha256 in
`omitted-files.sha256.txt`).

**What the camera response looks like.** Under lock E2 at backlight 1 the camera shows the
camera palette as follows:

| Palette entry | Seen as | Distance |
| --- | --- | --- |
| red 160,8,8 | about 239,0,1 | 79.7 |
| blue 0,24,96 | about 0,17,76 | 21.2 |
| green 8,144,8 | about 56,133,0 | 49.9 |
| yellow 160,144,0 | about 250,215,0 | 114.6 |

Every one of those distances is outside the `distance` rule's tolerances of 40 and 72, except
blue. So the absolute judge would still fail red and yellow. The nearest rule passes them
because each colour stays clearly nearer its own entry than any other: red's second-nearest is
RED_HALF at 159.1, and yellow's is WHITE at 197.1. The earlier 2026-12-19 run measured red at
about 200,77,73 under a lit room, a lamp reflection and a different lock, and there red sat
about equally near RED and WHITE. That run's pictures were not re-judged here. — observed
2026-12-19 (values); the comparison with the earlier run is inferred from its page.

## Compare

`compare` of the new summary against the earlier 2026-12-19 baseline, verbatim
([`compare.txt`](board-regression/verdin-am62p-nearest-2026-12-19/compare.txt)), observed 2026-12-19:

```
$ sh scripts/board-regression.sh compare docs/board-regression/verdin-am62p-nearest-2026-12-19/summary.txt docs/board-regression/verdin-am62p-2026-12-19.baseline
CHANGED MATCH: baseline=distance run=nearest
CHANGED A1 picture: baseline=FAIL run=PASS
CHANGED A1 row: baseline=FAIL run=PASS
CHANGED A2 picture: baseline=FAIL run=PASS
CHANGED A2 row: baseline=FAIL run=PASS
CHANGED A3 picture: baseline=FAIL run=PASS
CHANGED A3 row: baseline=FAIL run=PASS
CHANGED A4 picture: baseline=FAIL run=PASS
CHANGED A4 row: baseline=FAIL run=PASS
CHANGED A6 picture: baseline=FAIL run=PASS
CHANGED A6 row: baseline=FAIL run=PASS
DIFFERENT: 11 change(s) against the baseline
compare exit 1
```

`CHANGED MATCH` is expected: the earlier baseline has no `MATCH` line and is read as
`distance`. The other 10 changes are on the picture leg and the row of A1-A4 and A6, all FAIL
to PASS. No log or trace leg changed, and A5 stays BLOCKED. The changes come from the judging
rule and the camera side: the region rule, the dark room and the E2 lock. They do not come from
the display stack, because the log and trace evidence of both runs is of the same kind and
passes. — observed 2026-12-19 (output); the reading is inferred from the legs that changed.

The new baseline,
[`board-regression/verdin-am62p-nearest-2026-12-19.baseline`](board-regression/verdin-am62p-nearest-2026-12-19.baseline),
is the summary of record with comment lines. `compare` of `summary.txt` against it prints `SAME:
the summary matches the baseline`. — observed 2026-12-19.

## Notes

- **A2 had 2 missed vblanks.** The `VERDICT` line says `0 dropped, 2 missed vblanks`. The row
  judges drops (`allow_drops=0`), not missed vblanks, so the log leg passes. The earlier
  2026-12-19 run had 0 missed vblanks. — observed 2026-12-19; read from source for the rule.
- **A6 passes the log leg with `still_busy=7,8`.** The row judges buffer release by
  `not_released` (read from source, `scripts/board-scenarios.sh`). As before, the two buffers on
  screen are still reported busy after the master loss; plan #454 is about this behaviour. —
  observed 2026-12-19.
- **A2 frames counted at an assumed 60 Hz** (`--fps 60`); the panel runs at about 58.8 Hz. —
  read from the earlier pages; the rate was not measured again here.
- **Weak picture evidence for A1, A3 and A6-before.** These scenes share the blue/red colours.
  Even with the picture leg passing, it says only that the colours and positions are right, not
  that the frame was this row's own. The evidence that they were is the time of each picture
  inside its hold. — observed 2026-12-19.
- **The nearest rule is weaker against a uniform colour shift** than the `distance` rule. A
  wrong plane colour still fails when it lies nearer another entry (read from source,
  `scripts/scenario-expect-README.md`). On this run the calibration pictures of the wrong scene
  (`cal-4-2`) and of a black panel (`cal-4-4`) failed as they should. — observed 2026-12-19.
- **Work directory name in logs.** The harness logs name the `mktemp` work directory under
  `/tmp`. It is a random name, not an address or host name. — observed 2026-12-19.

## Result directory

[`board-regression/verdin-am62p-nearest-2026-12-19/`](board-regression/verdin-am62p-nearest-2026-12-19/) holds:

- for each row: `result.txt`, the harness logs, the traces, `*.trace-check` and the (empty)
  `*.trace-check.err`;
- the judge's output: `summary.txt` and `judge.txt` (the result of record), `compare.txt`,
  `runner.txt`, `marks.log`, `palette` (the run's `OUT/palette`), and `expect/` (the generated
  nearest-rule EXPECT JSONs that `judge` used);
- the display and container state: `display-stop.txt`, `display-restore.txt`,
  `container-before.txt`, `container-stop.txt`, `container-after.txt`, `backlight-restore.txt`;
- the board state: `torizon-check-before.txt`, `torizon-check-after.txt`, `state-before.txt`,
  `state-after.txt`, `state-snapshot-compare.txt`, `board-tmp-before.txt`, `board-tmp-after.txt`,
  `build.txt`;
- `pictures/`: `pictures.log`, `shots.txt`, `shoot-loop.txt`, and the nearest-rule output of
  each judged picture (`*.check.txt`);
- `camera/`:
  - `calibration/`: the picture log, the replies, the nearest check of each calibration picture,
    the corner fits, and the board side of `scene.sh cal`;
  - `exposure/`: `locks.txt`, `backlight-trials.txt`, `exposure-nearest-checks.txt`, and the
    board side of `scene.sh exp`;
  - `camera-unlock.txt`;
  - the host and board helpers as `.txt` copies (`mcp.py`, `shot.sh`, `scene.sh`, `cal-loop.sh`,
    `shoot-loop.sh`, `run.sh`, `mark-hook.sh`, `corners2.py`, `bl.sh`). The camera endpoint is
    not in them: the host helpers read it from `$CAMERA_MCP_URL`, and `bl.sh` reads the ssh
    destination from `$BOARD_DEST`;
- [`scenarios-2026-12-19-results-am62p.txt`](board-regression/verdin-am62p-nearest-2026-12-19/scenarios-2026-12-19-results-am62p.txt):
  the output of `board-regression.sh results` for the run, with a `# kernel: 6.6.138-7.6.1`
  line.

Some files are not committed because of their size: `A2/rotate.trace`, `A6/recovery.trace` and
`A6/recovery.log` (each over 300 kB), and the `recovery` logs of the calibration and exposure
sessions (`cal-4.log`, `exp-2.log`). The non-commit records of those two logs are kept as
`*.records.txt`. Every JPEG is also left out: the 11 pictures of the run, 10 calibration
pictures, the exposure-trial and probe pictures, and the after-restore picture.
`omitted-files.sha256.txt` gives their sha256 and sizes, and line counts for the text files. The
first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/verdin-am62p-nearest-2026-12-19/A6/recovery.log.excerpt.txt).
Every file of the result directory went through `scripts/redact-board-log.sh`. As on the earlier
pages, only one line changed: in `state-before.txt` and `state-after.txt` the redactor rewrote a
device-tree path to `<host>`. That is a false match, and the line is kept as redacted. —
observed 2026-12-19.

## Defects seen (described, not fixed)

- **The `distance` rule would still fail on this camera.** Red and yellow come out 79.7 and 114.6
  from their palette values even in a dark room under lock E2. A pass needs the nearest rule (as
  here) or measured colours. — observed 2026-12-19.
- **The exposure depends on what the panel shows at the lock and on the room light.** The unit
  has no exposure setting. A lock on a small or dark scene in a dark room (E1) overexposes, and
  the nearest rule then fails. The recipe that passed was the E2 lock on the bright
  recovery-after scene at backlight 7, with pictures at backlight 1. A lit room with the lamp
  reflection (earlier 2026-12-19 run) was not tried with the nearest rule on the board. —
  observed 2026-12-19.
- **As before:** the runner calls the A5 hook on a BLOCKED row; the host-side `pictures.log` is
  still made by helpers that are not in the repository; the host-side `ssh ... tail -F` of the
  calibration loop keeps waiting after the board's `DONE` until it is killed;
  `board-regression.sh judge` has no `--rotation` for the Linux path; `bundle` has no AM62P
  `--soc`. No script was changed by this item. — observed 2026-12-19.
