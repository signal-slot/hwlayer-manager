# Board regression run: Verdin AM62P (A53 Linux, tidss, Torizon OS), board camera, camera palette, observed 2026-12-19

This is the third X-05 board regression run on the Toradex Verdin AM62P. It repeats the method of
the 2026-12-15 run ([`board-regression-verdin-am62p-2026-12-15.md`](board-regression-verdin-am62p-2026-12-15.md))
with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass rule:
[`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows A1-A6 of
[`board-scenarios.md`](board-scenarios.md), with `scripts/board-scenarios.sh --trace` over
`tools/drm-harness` on the board's A53 cores. The display driver is Linux `tidss` on
`/dev/dri/card0` under Torizon OS. What changed is the scene colours. The harness now draws the
**camera palette** (`--palette camera`, colours below full scale, `Palette::CAMERA` in
`tools/drm-harness/src/draw.rs`), and the wrapper judges with the same palette and **no colours
file**. That judge is the result of record.

**Result of record (camera palette, no colours file):** log and trace PASS on A1, A2, A3, A4 and
A6. The picture leg FAILs on A1, A2, A3, A4 and A6, and A5 is BLOCKED (one mode). So the rows are
FAIL, FAIL, FAIL, FAIL, BLOCKED, FAIL (judge exit 1). There are two causes, both observed
2026-12-19. First, the camera does not reproduce the palette's absolute values: red `160,8,8` is
seen as about `200,77,73` even clear of the glare. Second, a lamp reflection on the panel glass
lies inside the top-plane regions (see "Camera view and glare"). Compare against the 2026-12-15
baseline: `DIFFERENT`, 11 changes (`PALETTE` harness to camera, and the picture leg and row of
A1-A4 and A6 from PASS to FAIL; see "Compare").

**What the palette was for:** clear of the glare, camera-palette yellow (211.0,201.8,72.9) and
white (162.3,180.4,204.1) are **141.6 apart** in the judged pictures (142.3 in the calibration
pictures). With the harness colours on 2026-12-15 they were 21.0 apart. Red-yellow is 125.4 and
red-white 171.0. So the camera palette keeps yellow and white apart on this camera. It does not
make the absolute-value judge pass. — observed 2026-12-19
([`pictures/distances.txt`](board-regression/verdin-am62p-2026-12-19/pictures/distances.txt)).

## A53 Linux path only, portability evidence

This is the **A53 Linux path** (tidss, Torizon OS), **not the M3 path**. It does not use the R5F,
remoteproc, yakogl or the M3-03 scenes, and no firmware was loaded.
These runs never count toward M1, M2 or M3: M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P R5F
run. No row of this page satisfies an acceptance condition of those milestones, and none should
be cited as doing so. The AM62P path of X-05 (M3-01, `scripts/am62p-scenes.py`) is a separate
roadmap item in [`board-regression.md`](board-regression.md) §6 and is not touched here.

Tags: **observed 2026-12-19** (seen in this session; board `date -u` and host `date -u` agreed
within a few seconds), **read from source** (file or diff named), **inferred** (a conclusion,
not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `482cb22` (`482cb22191ee`, the tip of `main` this item started from; `tools/drm-harness`, `crates/` and `scripts/` as there, with `--palette` in the harness, `board-scenarios.sh` and `board-regression.sh`) | observed 2026-12-19 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, rustc 1.100.1, 2181880 bytes, sha256 `72b32e7aa268...` ([`build.txt`](board-regression/verdin-am62p-2026-12-19/build.txt)). The copy on the board had the same sha256 | observed 2026-12-19 |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker | observed 2026-12-19 |
| Kernel | `6.6.138-7.6.1` (`uname -r`, Toradex vendor kernel) | observed 2026-12-19 |
| Boot | boot id `91b2ed8e-1af4-4746-b1a1-c298bf20647e`, one boot throughout (a different boot from 2026-12-15; the board had been up 5 min when this item started, and this item did not restart it) | observed 2026-12-19 |
| DRM device | `/dev/dri/card0`, driver `tidss` | observed 2026-12-19 |
| Output | connector 40 `LVDS-1`, CRTC 38, 1024x600, one mode listed (`1024x600@59`) | observed 2026-12-19 |
| Planes | every run used planes 31 (primary, bottom) and 41 (overlay, top); the kernel lease held `primary=31 overlays=41 objects=4` | observed 2026-12-19 |
| Palette | `board-scenarios.sh --palette camera`; the run wrote `camera` to `OUT/palette` ([`palette`](board-regression/verdin-am62p-2026-12-19/palette)); every calibration and exposure scene also ran with `--palette camera` | observed 2026-12-19 |
| User | the ordinary lease user over ssh; no `sudo` for any step | observed 2026-12-19 |
| Capture | the leased camera unit's `take_screenshot`, called from the host through the unit's MCP server (`$CAMERA_MCP_URL`). The quad was new: `[[900,600],[3800,600],[3800,2591],[900,2591]]` of the 4608x2592 frame, rectified to 1024x600, JPEG, `rotation_degrees` 180 (see "Camera view and glare") | observed 2026-12-19 |
| Exposure | `calibrate_camera` lock E2 (focus 0.00 dpt, shutter 42.2 ms, gain 2.00, awb r2.37 b1.77, lens λ 0.0932), taken on the recovery-after scene at panel backlight 7; pictures taken at backlight 1 (see "Camera exposure") | observed 2026-12-19 |
| Panel backlight | `/sys/class/backlight/backlight-verdin-dsi/brightness` was 7 (max 7) before. It was set to 1 for the exposure trials, the calibration pictures and the run, and put back to 7 at 15:23:05 UTC (see "Panel backlight: changed and restored") | observed 2026-12-19 |
| Board time of the run of record | 15:16:51 (display-guard stop) to 15:22:23 UTC (restore, container started); rows 15:17:04 to 15:22:23 | observed 2026-12-19 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh`, `am62p-state-snapshot.sh`, a marker hook and the session scripts `run.sh` and `scene.sh`, in one `mktemp -d` directory under `/tmp`, removed afterwards. `ls /tmp` before (taken just after the `mktemp`, so it lists that directory) and after differ only by that directory ([`board-tmp-before.txt`](board-regression/verdin-am62p-2026-12-19/board-tmp-before.txt), [`board-tmp-after.txt`](board-regression/verdin-am62p-2026-12-19/board-tmp-after.txt)) | observed 2026-12-19 |

No package was installed and no module was loaded. No DRM, udev, seat, U-Boot, ostree, device tree
or boot configuration was changed, no driver was unbound, no remoteproc was touched, and the board
was not rebooted. The only setting changed on the board was the panel backlight, restored as shown
below. The serial console was not used, because the board stayed on Torizon and reachable over
ssh. — observed 2026-12-19 (the commands of this session, under "Method").

## Display state before and after

As on 2026-12-15, no display manager runs under systemd. The panel shows the `slint-fx-demo`
Docker container, which was running before the run. `display-guard.sh detect` printed nothing,
and `stop` and `restore` printed `DISPLAY-GUARD none`. `run.sh` stopped the container with
`docker stop` only because it was running, and started it again with `docker start` from its
EXIT trap. The `tailscale` container was not touched. Verbatim, observed 2026-12-19
([`display-stop.txt`](board-regression/verdin-am62p-2026-12-19/display-stop.txt),
[`display-restore.txt`](board-regression/verdin-am62p-2026-12-19/display-restore.txt),
[`container-stop.txt`](board-regression/verdin-am62p-2026-12-19/container-stop.txt),
[`container-after.txt`](board-regression/verdin-am62p-2026-12-19/container-after.txt)):

```
Sat Dec 19 15:16:51 UTC 2026
DISPLAY-GUARD none
stop exit 0
```

```
Sat Dec 19 15:22:23 UTC 2026
DISPLAY-GUARD none
restore exit 0
```

```
Sat Dec 19 15:22:23 UTC 2026
container slint-fx-demo was running: true
slint-fx-demo
docker start exit 0
running after: true
slint-fx-demo Up 5 seconds
tailscale Up 32 minutes
```

The display-restore result is **`DISPLAY-GUARD none`, `restore exit 0`; container `slint-fx-demo`
started again, `running after: true`**. There is no `restore-failed`. Every calibration and
exposure session (`scene.sh`, below) also stopped the container only because it was running and
started it again from its EXIT trap: each `*-container-after.txt` under `camera/` ends with
`running after: true`. `am62p-state-snapshot.sh compare` of the snapshot taken at 14:55 UTC,
before the first exposure trial, and the one taken at 15:22:58 UTC, after the run, printed `SAME`.
`docker inspect` then gave `Running true`, `StartedAt 15:22:24`, `RestartCount 0`, and no
`drm-harness` process was left (`pgrep -c` 0). — observed 2026-12-19
([`state-snapshot-compare.txt`](board-regression/verdin-am62p-2026-12-19/state-snapshot-compare.txt)):

```
Sat Dec 19 15:22:58 UTC 2026
snapshot exit 0
SAME
compare exit 0
Running true StartedAt 2026-12-19T15:22:24.015316856Z RestartCount 0
pgrep drm-harness 0
```

A camera picture taken after the backlight restore shows the Slint demo on the panel again
(`camera/after-restore.jpg`, sha256 in `omitted-files.sha256.txt`). — observed 2026-12-19.

### Panel backlight: changed and restored

The backlight was the only board setting changed. It is a sysfs value writable by the `video`
group, and the lease user is in that group. Every write is in
[`camera/exposure/backlight-trials.txt`](board-regression/verdin-am62p-2026-12-19/camera/exposure/backlight-trials.txt):
7 to 1 (15:02:49 UTC, after the E1 lock), 1 to 7 for the E2 lock (15:07:17 UTC), and back to 1
(15:10:38 UTC) for the calibration pictures and the run of record. The restore, verbatim
([`backlight-restore.txt`](board-regression/verdin-am62p-2026-12-19/backlight-restore.txt)),
observed 2026-12-19:

```
Sat Dec 19 15:23:05 UTC 2026
before 1
write exit 0
after 7 actual 7 max 7
```

The camera was put back to automatic exposure afterwards (`calibrate_camera` with `lock=false`
at 15:23:05 UTC, reply "camera back to automatic focus, exposure and white balance",
[`camera/camera-unlock.txt`](board-regression/verdin-am62p-2026-12-19/camera/camera-unlock.txt)).
— observed 2026-12-19.

## Torizon boot chain: torizon-check before and after

`scripts/am62p-torizon-check.sh` ran over ssh before the session (14:54:48 UTC) and after it
(15:23:20 UTC). Both runs printed `TORIZON UP`, `rc=0`, the same boot id
`91b2ed8e-1af4-4746-b1a1-c298bf20647e` (`PROC_UPTIME` 304.02 s before, 2015.63 s after), the same
ostree deployment (`* torizon ea00696984e9...` version `7.6.1+build.38-tcbuilder.20260708041001`),
`SYSTEMD running`, and `remoteproc0 ... state offline`
([`torizon-check-before.txt`](board-regression/verdin-am62p-2026-12-19/torizon-check-before.txt),
[`torizon-check-after.txt`](board-regression/verdin-am62p-2026-12-19/torizon-check-after.txt)).
Last lines after the run, verbatim (observed 2026-12-19):

```
BOOT_ID 91b2ed8e-1af4-4746-b1a1-c298bf20647e
PROC_UPTIME 2015.63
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

Read from source: the 2026-12-15 page and its helpers, `scripts/board-regression-README.md`,
`scripts/board-scenarios-README.md`, `scripts/scenario-expect.py` (`PALETTES`),
`tools/drm-harness/src/draw.rs` (`Palette::CAMERA`), `scripts/camera-check-README.md`. Below, the
ssh destination is written as `<board>`, the camera unit's MCP endpoint as `$CAMERA_MCP_URL`
(taken from the lease, never written to a file), and the board work directory as `$W`. The
helpers are stored as `.txt` copies in
[`camera/`](board-regression/verdin-am62p-2026-12-19/camera/). `mcp.py`, `scene.sh`,
`cal-loop.sh`, `shoot-loop.sh`, `mark-hook.sh` and `boxes.py` are the 2026-12-15 helpers
unchanged. `shot.sh` has the new quad and `rotation_degrees` 180, and `run.sh` adds
`--palette camera`. `corners2.py`, `palette-distances.py` and `cal-colours.py` are new. The
commands:

```
# host
bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # before, rc=0
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                           # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh \
    scripts/am62p-state-snapshot.sh scene.sh <board>:$W/
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot $W/state-before.txt'
# exposure trials, lock E2, calibration pictures (scene.sh as on 2026-12-15, every step with
# --palette camera; cal-loop.sh takes one picture per SHOOT line)
ssh <board> -- 'cd $W && sh ./scene.sh cal "10,24|--palette camera --source master --seconds 40 two-planes" \
    "6,19|--palette camera --source master --frames 1800 --buffers 3 rotate" \
    "12,26|--palette camera --source kernel-lease --frames 60 --buffers 3 --seconds 40 --pre-revoke-ms 3000 revoke" \
    "12,26,52,66|--palette camera --source master --seconds 40 recovery"'
python3 -I corners2.py scripts calibration/cal-1-1.jpg                         # -> corners
sh scripts/board-regression.sh expect EXP --capture camera --corners C --width 1024 --height 600 --palette camera
python3 scripts/camera-check.py calibration/cal-N-K.jpg EXP/<row>.json         # *.palette-check.txt
python3 -I palette-distances.py scripts red=... yellow=... white=...         # distances.txt
scp run.sh mark-hook.sh <board>:$W/;  ssh <board> -- 'chmod +x $W/mark-hook.sh'
# run of record
shoot-loop.sh <board> $W pictures/ &          # follows $W/marks.log, one picture per SHOOT line
ssh <board> -- 'cd $W && sh ./run.sh'         # foreground
# run.sh on the board: display-guard detect; display-guard stop $W/display.state;
#   docker stop slint-fx-demo (only if running); then
#   sh ./board-scenarios.sh --out $W/scen --trace --palette camera --hold 30 --seconds 30 --pause 5 \
#       --modeset-compare drawing --device /dev/dri/card0 --hook $W/mark-hook.sh $W/drm-harness
#   EXIT trap: display-guard restore $W/display.state; docker start slint-fx-demo
rsync <board>:$W/ board/;  echo 6.6.138-7.6.1 > RUNDIR/kernel;  cp board/scen/palette RUNDIR/palette
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot ...; ... compare ...'
ssh <board> -- 'echo 7 > /sys/class/backlight/backlight-verdin-dsi/brightness'   # restore
python3 -I mcp.py "$CAMERA_MCP_URL" calibrate_camera '{"lock": false}'            # camera auto
ssh <board> -- 'rm -rf $W; ls /tmp'
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # after, rc=0
sh scripts/board-regression.sh judge RUNDIR --board verdin-am62p --commit 482cb22 --date 2026-12-19 \
    --source board --capture camera \
    --corners 0.1512,0.1118,0.8491,0.1543,0.7783,0.9333,0.0768,0.6410 \
    --width 1024 --height 600 --palette camera --evidence EV --out summary.txt   # result of record
sh scripts/board-regression.sh judge ... (same) --colours camera/calibration/colours \
    --out summary-measured-colours.txt                                         # secondary only
sh scripts/board-regression.sh compare summary.txt docs/board-regression/verdin-am62p-2026-12-15.baseline
```

- **Foreground session, marker hook, holds.** As on 2026-12-15: one ssh connection in the
  foreground with a HUP/INT/TERM trap. `mark-hook.sh` appends `MARK` lines and, at `hold-start`
  and `restart-start`, a `SHOOT` line 6 s later
  ([`marks.log`](board-regression/verdin-am62p-2026-12-19/marks.log)). Every hold was 30 s. —
  observed 2026-12-19.
- **Pictures inside their holds.** Each picture takes about 10 s. Every `pictures.log` time (the
  end of the picture) is 15-17 s after its hold's `MARK`, inside that 30 s hold. A6's first
  picture waited for the A5 picture and ended at 15:21:50, 28 s after its `MARK` and 2 s before
  the `hold-end` at 15:21:52 (the loss). — observed 2026-12-19 (`marks.log` against
  `pictures/pictures.log`).
- **A5 hook call while BLOCKED.** As before, the runner called the hook with `A5 hold-start` and
  `hold-end` in the same second. So `A5-hold-start-1.jpg` was taken during A6's first hold, and
  the wrapper does not judge it (`A5 picture row BLOCKED`). — observed 2026-12-19.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`, so its trace has 237
  commits against the `VERDICT`'s 60 frames. The judged A4 picture is the `hold-start` one, after
  the revoke. — read from source (`scripts/board-scenarios.sh`) and observed 2026-12-19.
- **Leftover `tail -F`.** As on 2026-12-15, the host loops' `ssh ... tail -F` did not end after
  the board's `DONE`. They were killed on the host after the run, and no `tail` of the work
  directory was left on the board (`pgrep` 0). — observed 2026-12-19.

### Camera view and glare

The camera view is not the one of 2026-12-15. The 2026-12-15 quad
(`[[1400,950],[4100,950],[4100,2591],[1400,2591]]`) now shows only the lower right part of the
panel. The panel's text reads upright in the unrotated picture, while on 2026-12-15 it read upside
down. A raw frame (`capture_debug raw`) shows the panel at about x 1050-3650, y 740-2590 of the
4608x2592 frame. The quad was therefore set to `[[900,600],[3800,600],[3800,2591],[900,2591]]`,
which holds the whole panel and some bezel. The judge's camera path always rotates pictures by
180 degrees (`--rotation 180`, read from source, `scripts/board-regression.sh`). So that the
judge sees the panel upright, the pictures were taken with `rotation_degrees` 180. The stored
pictures are upside down, as on 2026-12-15. No script was changed for this. — observed 2026-12-19
(camera frames; the cause of the move is not known, not measured).

The room was lit during this session. A lamp reflection on the panel glass shows as a saturated
white disc about 220 px across in the stored picture, at about x 560-780, y 250-470. It covers
the right half of the top plane in the stored picture, so in the upright picture it lies inside
`red top plane` / `yellow top plane`. A weaker haze lies over the bottom plane's upper-left corner
in the upright picture, where `blue bottom plane` is sampled. The camera unit has no light
control: its LEDs are the Pi's own `ACT`, `default-on` and `mmc0`. The room light was not under
this task's control. — observed 2026-12-19 (pictures; the unit's `/sys/class/leds`).

### Camera exposure

The unit's tools are as on 2026-12-15: `calibrate_camera` takes only `lock`, and
`take_screenshot` has no exposure argument. Every exposure tried, with its reply
([`camera/exposure/`](board-regression/verdin-am62p-2026-12-19/camera/exposure/)), observed
2026-12-19:

| Trial | Camera | Backlight | Reply of the unit | Result |
| --- | --- | --- | --- | --- |
| E0 | automatic, camera-palette two-planes on the panel | 7 | - | colours look right by eye; glare disc over the top plane |
| E1 | lock on two-planes (15:01:22 UTC) | 7 at the lock | focus 6.73 dpt, shutter 60.0 ms, gain 2.33, awb r2.44 b1.62, λ 0.1050 | the two-planes scene had ended before the pictures (Slint demo on them); used for the `exp2` session at backlight 1 |
| exp2 | E1 lock, two-planes and recovery | 1 | - | red plane seen about 230,128,107; blue clear of the haze about 11,68,166 |
| E2 | lock on the recovery-after scene (green full screen, yellow plane), as E5 on 2026-12-15 (15:09:38 UTC) | 7 at the lock, 1 for pictures | focus 0.00 dpt, shutter 42.2 ms, gain 2.00, awb r2.37 b1.77, λ 0.0932 | **used for the calibration pictures and the run of record** |

Exposure chosen: the E2 lock, pictures at backlight 1, the same recipe as 2026-12-15's E5. The
reply gave focus 0.00 dpt. The pictures are sharp enough for the corner fit, with max residuals
of 0.9-2.9 px. — observed 2026-12-19.

- **Corners.** On the two-planes calibration picture `cal-1-1` (lit to its white edge),
  `corners2.py` walks out from an interior point to the panel's edges. It fits the four edges as
  lines and drops outliers while the residual is over 3 px, keeping 24/25, 16/25, 28/34 and
  32/34 points (max residuals 2.4, 0.9, 2.7 and 2.5 px). The upright corners are
  `0.1512,0.1118,0.8491,0.1543,0.7783,0.9333,0.0768,0.6410`. `cal-1-2`, `cal-4-3` and `cal-4-4`
  give the same corners within 0.003
  ([`camera/calibration/corners-*.txt`](board-regression/verdin-am62p-2026-12-19/camera/calibration/)).
  — observed 2026-12-19.

### Calibration pictures and measured distances

Before the run of record, `scene.sh cal` showed four camera-palette scenes on their own (15:11:57
to 15:15:18 UTC, container stopped and started again). These were `two-planes`, `rotate`,
`revoke` with `--source kernel-lease --pre-revoke-ms 3000`, and `recovery`. The host took ten
pictures under the E2 lock at backlight 1. Each harness run ended with its `VERDICT ... PASS` and
`harness exit 0` ([`camera/calibration/board/`](board-regression/verdin-am62p-2026-12-19/camera/calibration/board/)).
Each calibration picture, checked against the camera-palette EXPECT of its row, FAILs on every
plane region, with the same distances as the run pictures (`camera/calibration/*.palette-check.txt`).
— observed 2026-12-19.

The camera-palette red, yellow and white were measured clear of the glare and of the plane edges
([`palette-distances.py`](board-regression/verdin-am62p-2026-12-19/camera/palette-distances.py.txt)).
Red and yellow come from a 20x130 px box in the left part of the top plane. That box is about 20 px
inside the yellow frame and away from the glare halo; further right, the halo raises every channel.
White comes from the 32-pixel rotate band on the bottom plane of a revoke picture: per row, the
pixels with all three channels above 130, 2 px trimmed each side. Observed 2026-12-19:

| Colour (camera palette value) | Calibration pictures (mean of two) | Judged pictures of the run |
| --- | --- | --- |
| red (160,8,8) | 199.9,76.5,72.0 (`cal-1-1`, `cal-1-2`) | 201.0,76.8,73.7 (`A1-hold-start-1`, `-2`) |
| yellow (160,144,0) | 210.5,201.5,72.8 (`cal-4-3`, `cal-4-4`) | 211.0,201.8,72.9 (`A6-hold-start-2`) |
| white (128,128,128) | 163.1,181.3,205.4 (`cal-3-1`, `cal-3-2`) | 162.3,180.4,204.1 (`A4-hold-start-1`) |

| Pair | Palette | Calibration | Run | 2026-12-15 (harness colours) | Above tolerance 72 / 40 (run) |
| --- | --- | --- | --- | --- | --- |
| red - yellow | 136.2 | 125.4 | 125.4 | 182.8 | yes / yes |
| red - white | 172.7 | 173.6 | 171.0 | 197.7 | yes / yes |
| yellow - white | 132.9 | 142.3 | **141.6** | **21.0** | **yes / yes** |

([`camera/calibration/distances.txt`](board-regression/verdin-am62p-2026-12-19/camera/calibration/distances.txt),
[`pictures/distances.txt`](board-regression/verdin-am62p-2026-12-19/pictures/distances.txt).)
None of the three clips, and yellow and white are now 141.6 apart instead of 21.0. But each
measured colour is about 100 from its palette value (red 103.6, yellow 106.1, white 98.5), far
outside the EXPECT tolerances of 40 and 72. The camera's response, not clipping, is what the
absolute judge now trips on. Blue clear of the haze measured 1.5,41.9,132.0 on `cal-1-1`, 40.2
from the palette's 0,24,96
([`camera/calibration/blue-clear-boxes.txt`](board-regression/verdin-am62p-2026-12-19/camera/calibration/blue-clear-boxes.txt)).
— observed 2026-12-19 (values); the reading is inferred from them.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/verdin-am62p-2026-12-19/summary.txt) (camera palette, no colours
file: the result of record). Picture distances are from the camera-check output in
[`pictures/`](board-regression/verdin-am62p-2026-12-19/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 31,41 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=40 connector_name=LVDS-1 crtc=38 primary=31 overlays=41 objects=4`, observed 2026-12-19 | FAIL: 2 pictures, blue distance 101.1-111.3, red 241.0-242.0, tolerance 40, observed 2026-12-19 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-19 | FAIL, observed 2026-12-19 |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-19 | FAIL: 1 picture, rotate scene; blue 106.4, red 233.2, tolerance 72, observed 2026-12-19 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-19 | FAIL, observed 2026-12-19 |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-19 | FAIL: 4 pictures (TERM and KILL holds, two restarts), blue 101.2-101.5, red 240.7-241.0, tolerance 40, observed 2026-12-19 | PASS: 4 trace files ok, 5 lines each, commit 1 latched 1 (KILL included), observed 2026-12-19 | FAIL, observed 2026-12-19 |
| A4 lease-loss | PASS: 60 frames on planes 31,41, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, observed 2026-12-19 | FAIL: 1 picture (frozen revoke frame with the white band); blue 106.7, red 243.3, "no white frame" 63.9 (PASS), "no yellow frame" 232.7, tolerance 72, observed 2026-12-19 | PASS: 1 trace file, 1427 lines, commit 237 latched 237 released 474 device_lost 1, observed 2026-12-19 | FAIL, observed 2026-12-19 |
| A5 modeset | BLOCKED: `the connector offers only one mode (1024x600@59, 1 listed)`, observed 2026-12-19 | BLOCKED (row BLOCKED; one picture was taken at the hook call but not judged), observed 2026-12-19 | BLOCKED (row BLOCKED; the trace has 1 line and parses), observed 2026-12-19 | BLOCKED, observed 2026-12-19 |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=1770`, `crtc_active_end=true`, observed 2026-12-19 | FAIL: 2 pictures; before the loss blue 101.2, red 240.9; after the recovery green 116.1, yellow 203.0 (measured 229.7,226.9,171.7), tolerance 40, observed 2026-12-19 | PASS: 1 trace file, 21236 lines, commit 3539 latched 3539 released 7074, observed 2026-12-19 | FAIL, observed 2026-12-19 |

The wrapper's per-row verdicts, verbatim (stdout of `judge` with `--palette camera` and no
colours file, [`judge.txt`](board-regression/verdin-am62p-2026-12-19/judge.txt)), observed
2026-12-19:

```
ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A3 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=FAIL trace=PASS row=FAIL
judge exit 1
```

The summary carries `PALETTE camera`. Exit 1 means a row FAILs (read from source,
`scripts/board-regression-README.md`).

The runner summary, verbatim
([`runner.txt`](board-regression/verdin-am62p-2026-12-19/runner.txt)), observed 2026-12-19:

```
A1 startup PASS host_start=2026-12-19T15:17:04Z host_end=2026-12-19T15:18:04Z host_seconds=60
A2 steady-state PASS host_start=2026-12-19T15:18:04Z host_end=2026-12-19T15:18:35Z host_seconds=31
./board-scenarios.sh: line 551:  2820 Killed                  "$harness" $common --source master --seconds 600 $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-19T15:18:35Z host_end=2026-12-19T15:20:47Z host_seconds=132
A4 lease-loss PASS host_start=2026-12-19T15:20:47Z host_end=2026-12-19T15:21:21Z host_seconds=34
A5 modeset BLOCKED host_start=2026-12-19T15:21:21Z host_end=2026-12-19T15:21:22Z host_seconds=1
A6 display-recovery PASS host_start=2026-12-19T15:21:22Z host_end=2026-12-19T15:22:23Z host_seconds=61
runner exit status: 3
```

The `Killed` line is the shell's report of A3's deliberate SIGKILL run. — read from source
(`scripts/board-scenarios.sh`), observed 2026-12-19.

Read by eye, every judged picture shows its own row's camera-palette scene where the EXPECT puts
it: two-planes (A1, A3, A6-before), the rotate scene (A2; the band was not in view in that
picture), the frozen revoke frame with the white band on both planes (A4), and the green/yellow
recovery scene (A6-after). Each also shows the glare disc over the top plane. — observed
2026-12-19 (pictures read by eye; sha256 in `omitted-files.sha256.txt`).

Why the picture leg fails, region by region (observed 2026-12-19, the `*.check.txt` values):
`red top plane` measures about 224,172,172. That is the red plane (about 200,77,73 clear of the
glare) mixed with the glare disc inside the region. `blue bottom plane` measures about 71,92,121,
which is blue (1.5,41.9,132.0 clear of the haze) mixed with the haze. `yellow top plane` measures
229.7,226.9,171.7, and `green bottom plane` 85.5,138.4,94.2. Even with no glare, the clear red,
yellow and white are each about 100 from their palette values (previous section), so the
absolute judge would still fail at tolerances 40 and 72. — inferred from those measurements.

### Secondary judge with measured colours (not the result of record)

For comparison with 2026-12-15 only, the same run was judged with a colours file. Its colours were
measured on the camera-palette calibration pictures before the run, never on the judged pictures
([`camera/calibration/colours`](board-regression/verdin-am62p-2026-12-19/camera/calibration/colours),
`cal-colours.py`). It names the four plane regions and the two A4 edge strips, with no
tolerance line. Its output
([`summary-measured-colours.txt`](board-regression/verdin-am62p-2026-12-19/summary-measured-colours.txt),
[`judge-measured-colours.txt`](board-regression/verdin-am62p-2026-12-19/judge-measured-colours.txt),
[`camera/check-measured-colours/`](board-regression/verdin-am62p-2026-12-19/camera/check-measured-colours/)),
observed 2026-12-19:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 3
```

All 22 judged regions pass, at distances 0.3-15.3. The measured colours include the glare
(`red top plane` 224,172,172, `yellow top plane` 230,227,172). Inside the judged regions those
two are only about 55 apart, so this secondary judge tells red from yellow by a smaller margin
than the glare-free values do. — observed 2026-12-19 (values); the margin is inferred from them.

## Compare

`compare` of the new summary against the 2026-12-15 baseline, verbatim
([`compare.txt`](board-regression/verdin-am62p-2026-12-19/compare.txt)), observed 2026-12-19:

```
$ sh scripts/board-regression.sh compare docs/board-regression/verdin-am62p-2026-12-19/summary.txt docs/board-regression/verdin-am62p-2026-12-15.baseline
CHANGED PALETTE: baseline=harness run=camera
CHANGED A1 picture: baseline=PASS run=FAIL
CHANGED A1 row: baseline=PASS run=FAIL
CHANGED A2 picture: baseline=PASS run=FAIL
CHANGED A2 row: baseline=PASS run=FAIL
CHANGED A3 picture: baseline=PASS run=FAIL
CHANGED A3 row: baseline=PASS run=FAIL
CHANGED A4 picture: baseline=PASS run=FAIL
CHANGED A4 row: baseline=PASS run=FAIL
CHANGED A6 picture: baseline=PASS run=FAIL
CHANGED A6 row: baseline=PASS run=FAIL
DIFFERENT: 11 change(s) against the baseline
compare exit 1
```

`CHANGED PALETTE` is expected: the 2026-12-15 baseline has no `PALETTE` line and is read as
`harness`. The other 10 changes are on the picture leg and the row of A1-A4 and A6. No log or
trace leg changed, and A5 stays BLOCKED. The changes come from the judging and the camera side.
2026-12-15 was judged with a measured colours file in a dark room. This run is judged with the
palette's absolute values, in a lit room with glare and a moved camera. They do not come from the
display stack: the log and trace evidence of both runs is the same kind and passes. — observed
2026-12-19 (output); the reading is inferred from the legs that changed.

The new baseline, [`board-regression/verdin-am62p-2026-12-19.baseline`](board-regression/verdin-am62p-2026-12-19.baseline),
is the summary of record with comment lines. `compare` of `summary.txt` against it prints
`SAME: the summary matches the baseline`. — observed 2026-12-19.

## Notes

- **A6 passes the log leg with `still_busy=5,6`.** The row judges buffer release by
  `not_released` (read from source, `scripts/board-scenarios.sh`). As before, the two buffers on
  screen are still reported busy after the master loss: this is the behaviour plan #454 is about.
  — observed 2026-12-19.
- **A2 frames counted at an assumed 60 Hz** (`--fps 60`); the panel runs at about 58.8 Hz
  (`refresh_mhz=58843` in the harness log). — observed 2026-12-19 for the rate.
- **Weak picture evidence for A1, A3 and A6-before.** These scenes share the blue/red colours, so
  even a picture PASS would say only that the colours and positions are right, not that the frame
  was this row's own. The picture times inside each hold are the evidence that they were. —
  observed 2026-12-19.
- **Work directory name in logs.** The harness logs name the `mktemp` work directory under
  `/tmp`. It is a random name, not an address or host name. — observed 2026-12-19.

## Result directory

[`board-regression/verdin-am62p-2026-12-19/`](board-regression/verdin-am62p-2026-12-19/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the (empty)
  `*.trace-check.err`;
- `summary.txt` and `judge.txt` (camera palette, no colours file: the result of record),
  `summary-measured-colours.txt` and `judge-measured-colours.txt` (secondary judge),
  `compare.txt`, `runner.txt`, `marks.log`, `palette` (the run's `OUT/palette`);
- `display-stop.txt`, `display-restore.txt`, `container-before.txt`, `container-stop.txt`,
  `container-after.txt`, `backlight-restore.txt`;
- `torizon-check-before.txt`, `torizon-check-after.txt`, `state-before.txt`, `state-after.txt`,
  `state-snapshot-compare.txt`, `board-tmp-before.txt`, `board-tmp-after.txt`, `build.txt`;
- `pictures/pictures.log`, `pictures/shots.txt`, `pictures/distances.txt` and the camera-check
  output of each judged picture (`*.check.txt`);
- `camera/`: `calibration/` (picture log, replies, the palette check of each calibration picture,
  corner fits, distances, the clear-blue boxes, the secondary colours file, and the board side of
  `scene.sh cal`); `exposure/` (the E1 and E2 lock replies, backlight writes, the `exp2` picture
  log and the board side of the `exp`, `exp2` and `lock` sessions); `check-measured-colours/`;
  `camera-unlock.txt`; and the host and board helpers as `.txt` copies (`mcp.py`, `shot.sh`,
  `scene.sh`, `cal-loop.sh`, `shoot-loop.sh`, `run.sh`, `mark-hook.sh`, `boxes.py`, `corners2.py`,
  `palette-distances.py`, `cal-colours.py`). The camera endpoint is not in them: the host helpers
  read it from `$CAMERA_MCP_URL`;
- [`scenarios-2026-12-19-results-am62p.txt`](board-regression/verdin-am62p-2026-12-19/scenarios-2026-12-19-results-am62p.txt):
  the output of `board-regression.sh results` for the run, with a `# kernel: 6.6.138-7.6.1` line.

Not committed because of their size: `A2/rotate.trace`, `A6/recovery.trace` and `A6/recovery.log`
(each over 300 kB), and the `recovery` logs of the calibration and exposure sessions (`cal-4.log`,
`exp2-2.log`, `lock-1.log`), whose non-commit records are kept as `*.records.txt`. Every JPEG is
also left out: the 11 pictures of the run, 10 calibration pictures, the exposure-trial and probe
pictures and the after-restore picture. `omitted-files.sha256.txt` gives their sha256 and sizes,
and line counts for the text files. The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/verdin-am62p-2026-12-19/A6/recovery.log.excerpt.txt).
Every file of the result directory went through `scripts/redact-board-log.sh`. Only one line
changed, as on 2026-12-15: in `state-before.txt` and `state-after.txt` a device-tree path was
rewritten to `<host>`, a false match of the redactor that is kept as redacted. — observed
2026-12-19.

## Defects seen (described, not fixed)

- **The camera-palette judge compares absolute values the camera does not reproduce.** Clear of
  any glare, red, yellow and white each come out about 100 from their palette values under the
  only exposure control the unit offers (lock plus panel backlight). The palette fixes the
  yellow-white separation (141.6), but a pass on this camera still needs measured colours, a
  relative judge (for example region-to-region distances), or a calibrated camera. — observed
  2026-12-19 (distances); the remedies are not tried.
- **Glare.** A lamp reflection on the panel glass sits inside the top-plane regions. The EXPECT
  regions cannot avoid it, and `board-regression.sh` has no option to mask a part of the picture.
  A dark room (as on 2026-12-15) or a shade over the rig would remove it. — observed 2026-12-19.
- **The camera's view moved since 2026-12-15, and the judge's camera rotation is fixed at 180.**
  `board-regression.sh judge` has no `--rotation` for the Linux path, so an upright camera needs
  `rotation_degrees` 180 at capture. — observed 2026-12-19; read from source.
- **As before:** the runner calls the A5 hook on a BLOCKED row; the host-side `pictures.log` is
  still made by helpers that are not in the repository; a `tail -F` over ssh keeps a host loop
  waiting after the board's `DONE` until it is killed; `bundle` has no AM62P `--soc`. No script
  was changed by this item. — observed 2026-12-19.
