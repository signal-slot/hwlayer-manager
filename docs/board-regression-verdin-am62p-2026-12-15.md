# Board regression run: Verdin AM62P (A53 Linux, tidss, Torizon OS), board camera, observed 2026-12-15

This is the second X-05 board regression run on the Toradex Verdin AM62P. It repeats the method of
the first run ([`board-regression-verdin-am62p-2026-12-13.md`](board-regression-verdin-am62p-2026-12-13.md))
with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass rule:
[`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows A1-A6 of
[`board-scenarios.md`](board-scenarios.md), with `scripts/board-scenarios.sh --trace` over
`tools/drm-harness` on the board's A53 cores. The display driver is Linux `tidss` on
`/dev/dri/card0` under Torizon OS. What changed is the camera side. On 2026-12-13 every picture
failed on the camera's colour response. This time the exposure was chosen so that the panel is
less saturated, and the colours were measured on calibration pictures taken before the run.

**Result of record (strict, measured colours file):** log, picture and trace PASS on A1, A2, A3,
A4 and A6. A5 is BLOCKED (one mode). So the rows are PASS, PASS, PASS, PASS, BLOCKED, PASS (judge
exit 3). The colours file covers the four plane regions and both A4 edge strips, and it was
measured only on pre-run calibration pictures. Judged with the harness colours (no colours file),
the picture leg still FAILs on A1-A4 and A6 (see "Strict harness-colour judge"). Compare against
the 2026-12-13 baseline: `DIFFERENT`, 10 changes, all of them picture and row FAIL to PASS (see
"Compare").

**Limit found:** red, yellow and white are now far apart for red (red-yellow 182.8, red-white
197.7, tolerance 72). Yellow and white are not: they are 21.0 apart, because both still clip. The
camera unit offers no darker exposure, and backlight 1 is the lowest level that keeps the panel
on (see "Camera exposure"). — observed 2026-12-15.

## A53 Linux path only, portability evidence

This is the **A53 Linux path** (tidss, Torizon OS), **not the M3 path**. It does not use the R5F,
remoteproc, yakogl or the M3-03 scenes, and no firmware was loaded.
These runs never count toward M1, M2 or M3: M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P R5F
run. No row of this page satisfies an acceptance condition of those milestones, and none should
be cited as doing so. The AM62P path of X-05 (M3-01, `scripts/am62p-scenes.py`) is a separate
roadmap item in [`board-regression.md`](board-regression.md) §6 and is not touched here.

Tags: **observed 2026-12-15** (seen in this session; board `date -u` and host `date -u` agreed to
the second), **read from source** (file or diff named), **inferred** (a conclusion, not seen),
**not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `b012640` (`b0126406e698`, the tip of `main` this item started from; `tools/drm-harness` and `crates/` as there) | observed 2026-12-15 |
| Harness | `bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, rustc 1.100.1, 1999416 bytes, sha256 `be882945494e...` ([`build.txt`](board-regression/verdin-am62p-2026-12-15/build.txt)). The copy on the board had the same sha256 | observed 2026-12-15 |
| Board | Toradex Verdin AM62P on Dahlia Board, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker | observed 2026-12-15 |
| Kernel | `6.6.138-7.6.1` (`uname -r`, Toradex vendor kernel) | observed 2026-12-15 |
| Boot | boot id `6308ec4d-4a69-4f51-ad42-ef26756cbba4`, one boot throughout (a different boot from 2026-12-13; the board had been restarted before this item, not by it) | observed 2026-12-15 |
| DRM device | `/dev/dri/card0`, driver `tidss` | observed 2026-12-15 |
| Output | connector 40 `LVDS-1`, CRTC 38, 1024x600, one mode listed (`1024x600@59`) | observed 2026-12-15 |
| Planes | every run used planes 31 (primary, bottom) and 41 (overlay, top); the kernel lease held `primary=31 overlays=41 objects=4` | observed 2026-12-15 |
| User | the ordinary lease user over ssh; no `sudo` for any step | observed 2026-12-15 |
| Capture | the leased camera unit's `take_screenshot`, called from the host through the unit's MCP server (`$CAMERA_MCP_URL`), with the same fixed quad of the camera frame as on 2026-12-13, rectified to 1024x600, JPEG | observed 2026-12-15 |
| Exposure | `calibrate_camera` lock E5 (shutter 66.6 ms, gain 4.57, awb r1.95 b2.00, lens λ 0.1300), taken at panel backlight 7; pictures taken at backlight 1 (see "Camera exposure") | observed 2026-12-15 |
| Panel backlight | `/sys/class/backlight/backlight-verdin-dsi/brightness` was 7 (max 7) before. It was set to 1 for the calibration pictures and the run, and put back to 7 at 17:12:05 UTC (see "Panel backlight: changed and restored") | observed 2026-12-15 |
| Board time of the run of record | 17:06:06 (display-guard stop) to 17:11:38 UTC (restore, container started); rows 17:06:19 to 17:11:38 | observed 2026-12-15 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh`, `am62p-state-snapshot.sh`, a marker hook and the session scripts `run.sh` and `scene.sh`, in one `mktemp -d` directory under `/tmp`, removed afterwards. `ls /tmp` before (taken just after the `mktemp`, so it lists that directory) and after differ only by that directory ([`board-tmp-before.txt`](board-regression/verdin-am62p-2026-12-15/board-tmp-before.txt), [`board-tmp-after.txt`](board-regression/verdin-am62p-2026-12-15/board-tmp-after.txt)) | observed 2026-12-15 |

No package was installed and no module was loaded. No DRM, udev, seat, U-Boot, ostree, device tree
or boot configuration was changed, no driver was unbound, no remoteproc was touched, and the board
was not rebooted. The only setting changed on the board was the panel backlight, restored as shown
below. The serial console was not used, because the board stayed on Torizon and reachable over
ssh. — observed 2026-12-15 (the commands of this session, under "Method").

## Display state before and after

As on 2026-12-13, no display manager runs under systemd. The panel shows the `slint-fx-demo` Docker
container, which was running before the run. `display-guard.sh detect` printed nothing, and `stop`
and `restore` printed `DISPLAY-GUARD none`. `run.sh` stopped the container with `docker stop` only
because it was running, and started it again with `docker start` from its EXIT trap. The
`tailscale` container was not touched. Verbatim, observed 2026-12-15
([`display-stop.txt`](board-regression/verdin-am62p-2026-12-15/display-stop.txt),
[`display-restore.txt`](board-regression/verdin-am62p-2026-12-15/display-restore.txt),
[`container-stop.txt`](board-regression/verdin-am62p-2026-12-15/container-stop.txt),
[`container-after.txt`](board-regression/verdin-am62p-2026-12-15/container-after.txt)):

```
Tue Dec 15 17:06:06 UTC 2026
DISPLAY-GUARD none
stop exit 0
```

```
Tue Dec 15 17:11:38 UTC 2026
DISPLAY-GUARD none
restore exit 0
```

```
Tue Dec 15 17:11:38 UTC 2026
container slint-fx-demo was running: true
slint-fx-demo
docker start exit 0
running after: true
slint-fx-demo Up 5 seconds
tailscale Up 49 minutes
```

The display-restore result is **`DISPLAY-GUARD none`, `restore exit 0`; container `slint-fx-demo`
started again, `running after: true`**. There is no `restore-failed`. Every calibration and
exposure session (`scene.sh`, below) also stopped the container only because it was running and
started it again from its EXIT trap: each `*-container-after.txt` under `camera/` ends with
`running after: true`. `am62p-state-snapshot.sh compare` of the snapshot taken at 16:34 UTC, before
the first exposure trial, and the one taken at 17:12 UTC, after the run, printed `SAME`.
`docker inspect` then gave `Running true`, `StartedAt 17:11:39`, `RestartCount 0`, and no
`drm-harness` process was left (`pgrep -c` 0). — observed 2026-12-15
([`state-snapshot-compare.txt`](board-regression/verdin-am62p-2026-12-15/state-snapshot-compare.txt),
[`board-tmp-after.txt`](board-regression/verdin-am62p-2026-12-15/board-tmp-after.txt)):

```
snapshot exit 0
SAME
compare exit 0
```

A camera picture taken after the backlight restore shows the Slint demo on the panel again
(`camera/after-restore.jpg`, sha256 in `omitted-files.sha256.txt`). — observed 2026-12-15.

### Panel backlight: changed and restored

The backlight was the only board setting changed. It is a sysfs value writable by the `video`
group, and the lease user is in that group. Its `brightness-levels` in the device tree are
`0 45 63 88 119 158 203 255` (read, not changed), so level 1 is 45/255 of the PWM and level 0
turns the panel off. Every write is in
[`camera/exposure/backlight-trials.txt`](board-regression/verdin-am62p-2026-12-15/camera/exposure/backlight-trials.txt)
and [`camera/exposure/exposures.txt`](board-regression/verdin-am62p-2026-12-15/camera/exposure/exposures.txt):
7 to 3, 1, 0, 1, 7, 1 (exposure trials, 16:36-16:39 UTC), 1 to 7 and back to 1 around the E5
lock (16:52-16:55 UTC), then 1 for the calibration pictures and the run of record. The restore,
verbatim ([`backlight-restore.txt`](board-regression/verdin-am62p-2026-12-15/backlight-restore.txt)),
observed 2026-12-15:

```
Tue Dec 15 17:12:05 UTC 2026
before 1
write exit 0
after 7 actual 7 max 7
```

The camera was put back to automatic exposure afterwards (`calibrate_camera` with `lock=false`
at 17:12:10 UTC, reply "camera back to automatic focus, exposure and white balance",
[`camera/camera-unlock.txt`](board-regression/verdin-am62p-2026-12-15/camera/camera-unlock.txt)).
— observed 2026-12-15.

## Torizon boot chain: torizon-check before and after

`scripts/am62p-torizon-check.sh` ran over ssh before the session (16:34:10 UTC) and after it
(17:12:35 UTC). Both runs printed `TORIZON UP`, `rc=0`, the same boot id
`6308ec4d-4a69-4f51-ad42-ef26756cbba4` (`PROC_UPTIME` 781.64 s before, 3086.98 s after), the same
ostree deployment (`* torizon ea00696984e9...` version `7.6.1+build.38-tcbuilder.20260708041001`),
`SYSTEMD running`, and `remoteproc0 ... state offline`
([`torizon-check-before.txt`](board-regression/verdin-am62p-2026-12-15/torizon-check-before.txt),
[`torizon-check-after.txt`](board-regression/verdin-am62p-2026-12-15/torizon-check-after.txt)).
Last lines after the run, verbatim (observed 2026-12-15):

```
BOOT_ID 6308ec4d-4a69-4f51-ad42-ef26756cbba4
PROC_UPTIME 3086.98
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
rc=0
```

The board never left its Torizon boot chain during this task. — observed 2026-12-15.

## Method

Read from source: the 2026-12-13 page and its helpers, `scripts/board-regression-README.md`
(including "Measured colours"), `scripts/board-scenarios-README.md`,
`scripts/display-guard-README.md`, `scripts/am62p-torizon-check-README.md`,
`scripts/am62p-state-snapshot-README.md`, `scripts/camera-check-README.md`,
`tools/drm-harness/src/scenarios.rs` (what each scene draws). Below, the ssh destination is
written as `<board>`, the camera unit's MCP endpoint as `$CAMERA_MCP_URL` (taken from the lease,
never written to a file), and the board work directory as `$W`. The helpers are stored as `.txt`
copies in [`camera/`](board-regression/verdin-am62p-2026-12-15/camera/). The commands:

```
# host
bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # before, rc=0
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                           # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh \
    scripts/am62p-state-snapshot.sh scene.sh <board>:$W/
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot $W/state-before.txt'
# exposure trials and calibration pictures: scene.sh stops the container (only if running),
# shows harness scenes, writes SHOOT lines at given delays, starts the container from its
# EXIT trap; the host takes one picture per SHOOT line (cal-loop.sh, shot.sh)
ssh <board> -- 'cd $W && sh ./scene.sh cal2 "10,24|--source master --seconds 40 two-planes" \
    "6,19|--source master --frames 1800 --buffers 3 rotate" \
    "12,26|--source kernel-lease --frames 60 --buffers 3 --seconds 40 --pre-revoke-ms 3000 revoke" \
    "12,26,52,66|--source master --seconds 40 recovery"'
python3 -I cal-measure.py calibration/      # -> colours, distances.txt
scp run.sh mark-hook.sh <board>:$W/;  ssh <board> -- 'chmod +x $W/mark-hook.sh'
# run of record
shoot-loop.sh <board> $W pictures/ &          # follows $W/marks.log, one picture per SHOOT line
ssh <board> -- 'cd $W && sh ./run.sh'         # foreground; run.sh as on 2026-12-13
# run.sh on the board: display-guard detect; display-guard stop $W/display.state;
#   docker stop slint-fx-demo (only if running); then
#   sh ./board-scenarios.sh --out $W/scen --trace --hold 30 --seconds 30 --pause 5 \
#       --modeset-compare drawing --device /dev/dri/card0 --hook $W/mark-hook.sh $W/drm-harness
#   EXIT trap: display-guard restore $W/display.state; docker start slint-fx-demo
rsync <board>:$W/ board/;  echo 6.6.138-7.6.1 > RUNDIR/kernel
ssh <board> -- 'sh $W/am62p-state-snapshot.sh snapshot ...; ... compare ...'
ssh <board> -- 'echo 7 > /sys/class/backlight/backlight-verdin-dsi/brightness'   # restore
python3 -I mcp.py "$CAMERA_MCP_URL" calibrate_camera '{"lock": false}'            # camera auto
ssh <board> -- 'rm -rf $W; ls /tmp'
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh            # after, rc=0
sh scripts/board-regression.sh judge RUNDIR --board verdin-am62p --commit b012640 --date 2026-12-15 \
    --source board --capture camera \
    --corners 0.9713,0.7393,0.1078,0.9068,0.0533,-0.2487,0.9683,0.0402 \
    --width 1024 --height 600 --colours camera/colours --evidence EV --out summary.txt
sh scripts/board-regression.sh judge ... (same, without --colours) --out summary-harness-colours.txt
sh scripts/board-regression.sh compare summary.txt docs/board-regression/verdin-am62p-2026-12-13.baseline
```

- **Foreground session, marker hook, holds.** As on 2026-12-13: one ssh connection in the
  foreground with a HUP/INT/TERM trap; `mark-hook.sh` (made executable before the run) appends
  `MARK` lines and, at `hold-start` and `restart-start`, a `SHOOT` line 6 s later
  ([`marks.log`](board-regression/verdin-am62p-2026-12-15/marks.log)); every hold was 30 s. —
  observed 2026-12-15.
- **Pictures inside their holds.** Each picture takes about 10 s. Every `pictures.log` time (the
  end of the picture) is 16-18 s after its hold's `MARK`, inside that 30 s hold. A6's first
  picture waited for the A5 picture and ended at 17:11:04, 26 s after its `MARK` and 3 s before
  the `hold-end` at 17:11:07 (the loss). — observed 2026-12-15 (`marks.log` against
  `pictures/pictures.log`).
- **A5 hook call while BLOCKED.** As on 2026-12-13, the runner called the hook with `A5
  hold-start` and `hold-end` in the same second. So `A5-hold-start-1.jpg` was taken during A6's
  first hold, and the wrapper does not judge it (`A5 picture row BLOCKED`). — observed 2026-12-15.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`, so its trace has 237
  commits against the `VERDICT`'s 60 frames. The judged A4 picture is the `hold-start` one, after
  the revoke. — read from source (`scripts/board-scenarios.sh`) and observed 2026-12-15.

### Camera exposure

The camera unit's tools were tried first. `calibrate_camera` takes only `lock` (true or false),
and `take_screenshot` takes a capture size but no exposure. `list_formats` lists the IMX708 Wide
modes 1536x864, 2304x1296 and 4608x2592. The unit's service has an rpicam argument option, but
changing it needs root on the unit, which the lease does not give, so it was not tried. In this
dark room the camera's AE runs into the long-shutter end. Every lock gave shutter 66.6 ms, and the
gain depended on the panel brightness at the moment of the lock. Every exposure tried, with its
observed values. The boxes are red plane / blue left / blue right, mean R,G,B in upright picture
pixels ([`camera/exposure/exposures.txt`](board-regression/verdin-am62p-2026-12-15/camera/exposure/exposures.txt)),
observed 2026-12-15:

| Trial | Camera | Backlight | Reply of the unit | Red plane box | Result |
| --- | --- | --- | --- | --- | --- |
| E0 | automatic (`lock=false`), `skip_frames` 10 | 7 | - | 247.6,215.9,135.9 | saturated, as on 2026-12-13 |
| E1 | lock on two-planes | 7 | shutter 66.6 ms, gain 6.24, awb r1.92 b2.02, λ 0.1100 | 251.0,244.9,167.0 | saturated (red seen pale yellow) |
| E1, backlight 3 | E1 lock kept | 3 | - | 248.0,208.0,129.9 | saturated |
| E1, backlight 1 | E1 lock kept | 1 | - | 241.5,164.0,111.3 | less, still saturated |
| E1, backlight 0 | E1 lock kept | 0 | - | 0.9,0.9,0.9 | panel off |
| E2 | lock on two-planes, darker panel | 1 | shutter 66.6 ms, gain 9.14, awb r1.98 b1.97, λ kept 0.1100 | 249.0,220.9,132.1 | worse: AE raised the gain |
| E3 | lock on two-planes, then dim | 7 at the lock, 1 for pictures | shutter 66.6 ms, gain 4.43, awb r1.96 b2.00, λ 0.1200 | 228.0,109.5,89.5 | red is red; used for the first calibration set (superseded) |
| exp4 | none: a wrong scene order (recovery 5 s, then two-planes), stopped with SIGTERM, no picture | 7 | - | - | discarded |
| E5 | lock on the recovery-after scene (green full screen, yellow plane) | 7 at the lock, 1 for pictures | shutter 66.6 ms, gain 4.57, awb r1.95 b2.00, λ 0.1300 | (yellow scene) 253.9,254.8,226.5 yellow | **used for the calibration pictures and the run of record** |
| E6 | E5 lock kept, capture 2304x1296 | 1 | - | 253.1,231.2,141.9 | brighter than full size: worse |

Exposure chosen: the E5 lock, pictures at backlight 1. Its red, blue and green are well inside
the camera's range. Yellow and white still clip (next section). The E5 lock re-measured the lens
(λ 0.1300 instead of 0.1450 on 2026-12-13), so the rectified picture moved, and the corners were
measured again (next point). E3 and E5 give the same red within a few units. E5 was kept because
re-locking moves the lens correction again. — observed 2026-12-15.

- **Corners, remeasured.** On the two-planes calibration picture `cal2-1-1` (lit to its white
  edge), the panel's edges were found by scanning rows and columns for a run of 8 lit pixels, and
  fitted as lines (max residuals 1.3, 3.6, 1.9 and 0.4 px). Their intersections, in the upright
  picture, are TL (0.0287, 0.2607), TR (0.8922, 0.0932), BR (0.9467, 1.2487, outside the picture)
  and BL (0.0317, 0.9598). Passed rotated by 180 degrees, as on 2026-12-13:
  `0.9713,0.7393,0.1078,0.9068,0.0533,-0.2487,0.9683,0.0402`. The recovery-after picture
  `cal2-4-3` gives the same corners within 0.0004
  ([`camera/calibration/corners-cal2-1-1.txt`](board-regression/verdin-am62p-2026-12-15/camera/calibration/corners-cal2-1-1.txt),
  [`corners-cal2-4-3.txt`](board-regression/verdin-am62p-2026-12-15/camera/calibration/corners-cal2-4-3.txt)).
  The wrapper's corner map is bilinear and the view is oblique, so the mapped plane edges lie a few
  tens of pixels off the real ones. Every region still falls inside its plane, except the A4 edge
  strips. Those are measured where they fall, which is the reason for measuring them. — observed
  2026-12-15 (fit); the offset is inferred from the mapped top-plane corners against the picture.

### Calibration pictures and the measured colours file

Before the run of record, `scene.sh cal2` showed four harness scenes on their own (16:57:10 to
17:00:38 UTC, container stopped and started again). The host took two pictures of each, under the
E5 lock at backlight 1. The scenes were: `two-planes` (blue full screen, red plane: A1, A3, A6
before), `rotate` (A2's scene), `revoke` with `--source kernel-lease --pre-revoke-ms 3000` (A4's
frozen frame after the revoke, with the white rotate band on both planes) and `recovery` (blue/red
before the loss, green full screen and yellow plane after it). Each harness run ended with its
`VERDICT ... PASS` and `harness exit 0`
([`camera/calibration/`](board-regression/verdin-am62p-2026-12-15/camera/calibration/),
`board/cal2-*.log`). Each picture was measured with the wrapper's own EXPECT of the matching row
(`board-regression.sh expect` with the corners above, harness colours), so the regions are exactly
the judged ones. The colours file is the mean of the two pictures per region
([`camera/colours`](board-regression/verdin-am62p-2026-12-15/camera/colours),
`cal-measure.py.txt`), observed 2026-12-15:

```
2 9 222 blue bottom plane
229 130 100 red top plane
85 246 48 green bottom plane
254 255 231 yellow top plane
24 37 177 no white frame, bottom plane top edge
219 158 137 no yellow frame, top plane top edge
```

| Region (names as `scenario-expect.py` prints) | Calibration pictures | Measured (mean) |
| --- | --- | --- |
| `blue bottom plane` | `cal2-1-1`, `cal2-1-2` (two-planes, A1 region) | 2,9,222 |
| `red top plane` | `cal2-1-1`, `cal2-1-2` | 229,130,100 |
| `green bottom plane` | `cal2-4-3`, `cal2-4-4` (recovery after the loss) | 85,246,48 |
| `yellow top plane` | `cal2-4-3`, `cal2-4-4` | 254,255,231 |
| `no white frame, bottom plane top edge` | `cal2-3-1`, `cal2-3-2` (revoke, A4 region) | 24,37,177 |
| `no yellow frame, top plane top edge` | `cal2-3-1`, `cal2-3-2` | 219,158,137 |

No `tolerance` line: the EXPECT defaults stay (40 for A1, A3 and A6; 72 for A2 and A4). The
regions measured on the `rotate` and `revoke` pictures (A2 and A4, larger, with the white band)
are within 26.8-43.2 of the file's red and 1.5-2.0 of its blue, inside 72. A judge of every
calibration picture against the colours file passes all 24 regions (`check-measured-colours/`).
— observed 2026-12-15.

- **The A4 edge strips.** Each strip is about 6 panel rows high. On the camera it samples the
  plane's edge together with its neighbour. On the revoke calibration picture the bottom-plane
  strip measures 24,37,177 (blue with some of the dark border above it) and the top-plane strip
  219,158,137 (the red plane's top edge). Taken from A4's own scene before the run, these are what
  a correct A4 frame looks like at those strips. — observed 2026-12-15.
- **White.** No harness scene has a white plane. White was measured on the 32-pixel white rotate
  band in the revoke calibration pictures, the pixels with all three channels above 200, 2 px
  trimmed at each side: 253.8,254.0,252.0 on both planes and both pictures
  ([`camera/calibration/white-band.txt`](board-regression/verdin-am62p-2026-12-15/camera/calibration/white-band.txt)).
  — observed 2026-12-15.

Distances between the calibrated colours (Euclidean, R,G,B), from
[`camera/calibration/distances.txt`](board-regression/verdin-am62p-2026-12-15/camera/calibration/distances.txt),
observed 2026-12-15:

| Pair | Distance | Above tolerance 72 (A2, A4) / 40 (A1, A3, A6) |
| --- | --- | --- |
| red - yellow | 182.8 | yes / yes |
| red - white | 197.7 | yes / yes |
| yellow - white | **21.0** | **no / no** |
| blue - white | 352.6 | yes / yes |
| red - green | 192.1 | yes / yes |
| `no yellow frame` strip - yellow | 139.5 | yes / yes |
| `no white frame` strip - white | 324.8 | yes / yes |

On 2026-12-13 red, yellow and white were all about 54 apart. Now red is 182.8 from yellow and
197.7 from white, so the checks that tell red from yellow or white work: A4's `no yellow frame`
strip and A6's before/after. Yellow and white are still only 21.0 apart, because at the lowest
lit backlight both clip on the camera (yellow's blue channel reads 231). No region of A1-A6 has to
tell yellow from white. But a PASS on `yellow top plane` (A6 after) does not exclude a white
plane: the judged A6-after picture measured 253.9,254.7,240.5, which is 9.5 from the calibrated
yellow and 11.5 from the calibrated white. — observed 2026-12-15 (distances); the consequence is inferred from the EXPECT regions.

The first calibration set, taken under the E3 lock at 16:41-16:45 UTC, is kept in
[`camera/calibration-superseded/`](board-regression/verdin-am62p-2026-12-15/camera/calibration-superseded/).
It showed the same clipping of yellow (253.9,254.8,228.3). It was not used, because the E5
re-lock changed the lens correction and so the corners. — observed 2026-12-15.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/verdin-am62p-2026-12-15/summary.txt) (strict, measured colours
file). Picture distances are from the camera-check output in
[`pictures/`](board-regression/verdin-am62p-2026-12-15/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 31,41 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=40 connector_name=LVDS-1 crtc=38 primary=31 overlays=41 objects=4`, observed 2026-12-15 | PASS: 2 pictures, blue distance 0.3-0.5, red 2.1-2.3, tolerance 40, observed 2026-12-15 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-15 | PASS, observed 2026-12-15 |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-15 | PASS: 1 picture, rotate scene with the white bar on both planes; blue 2.4, red 14.8, tolerance 72, observed 2026-12-15 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-15 | PASS, observed 2026-12-15 |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-15 | PASS: 4 pictures (TERM and KILL holds, two restarts), blue 0.5-1.0, red 2.6-3.3, tolerance 40, observed 2026-12-15 | PASS: 4 trace files ok, 5 lines each, commit 1 latched 1 (KILL included), observed 2026-12-15 | PASS, observed 2026-12-15 |
| A4 lease-loss | PASS: 60 frames on planes 31,41, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, no commit after `before_revoke`, observed 2026-12-15 | PASS: 1 picture (frozen revoke frame); blue 2.3, red 26.5, "no white frame" 4.0, "no yellow frame" 5.6, tolerance 72, observed 2026-12-15 | PASS: 1 trace file, 1427 lines, commit 237 latched 237 released 474 device_lost 1, observed 2026-12-15 | PASS, observed 2026-12-15 |
| A5 modeset | BLOCKED: `the connector offers only one mode (1024x600@59, 1 listed)`, harness exit 3, observed 2026-12-15 | BLOCKED (row BLOCKED; one picture was taken at the hook call but not judged), observed 2026-12-15 | BLOCKED (row BLOCKED; the trace has 1 line and parses), observed 2026-12-15 | BLOCKED, observed 2026-12-15 |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=7,8 last_shown=7,8 not_released=-`; new run `relatched=1770`, `crtc_active_end=true`, observed 2026-12-15 | PASS: 2 pictures; before the loss blue 0.6, red 3.3; after the recovery green 9.1, yellow 9.5 (measured 253.9,254.7,240.5), tolerance 40, observed 2026-12-15 | PASS: 1 trace file, 21242 lines, commit 3540 latched 3540 released 7076, observed 2026-12-15 | PASS, observed 2026-12-15 |

The wrapper's per-row verdicts, verbatim (stdout of `judge` with `--colours camera/colours`,
[`judge.txt`](board-regression/verdin-am62p-2026-12-15/judge.txt)), observed 2026-12-15:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 3
```

Exit 3 means no FAIL, but a row is BLOCKED (read from source,
`scripts/board-regression-README.md`).

The runner summary, verbatim
([`runner.txt`](board-regression/verdin-am62p-2026-12-15/runner.txt)), observed 2026-12-15:

```
A1 startup PASS host_start=2026-12-15T17:06:19Z host_end=2026-12-15T17:07:20Z host_seconds=61
A2 steady-state PASS host_start=2026-12-15T17:07:20Z host_end=2026-12-15T17:07:51Z host_seconds=31
./board-scenarios.sh: line 538:  3465 Killed                  "$harness" $common --source master --seconds 600 $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-15T17:07:51Z host_end=2026-12-15T17:10:03Z host_seconds=132
A4 lease-loss PASS host_start=2026-12-15T17:10:03Z host_end=2026-12-15T17:10:37Z host_seconds=34
A5 modeset BLOCKED host_start=2026-12-15T17:10:37Z host_end=2026-12-15T17:10:37Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-15T17:10:37Z host_end=2026-12-15T17:11:38Z host_seconds=61
runner exit status: 3
```

The `Killed` line is the shell's report of A3's deliberate SIGKILL run. — read from source
(`scripts/board-scenarios.sh`), observed 2026-12-15.

Every judged picture shows its own row's scene where the EXPECT puts it: two-planes (A1, A3,
A6-before), rotate bars (A2), the frozen revoke frame with the white band (A4) and the green/yellow
recovery scene (A6-after). The A4 frame is the same frozen frame as the revoke calibration
picture, with the band in the same place. — observed 2026-12-15 (pictures read by eye; sha256 in
`omitted-files.sha256.txt`).

### Strict harness-colour judge

The same run judged without a colours file (harness colours), as on 2026-12-13
([`summary-harness-colours.txt`](board-regression/verdin-am62p-2026-12-15/summary-harness-colours.txt),
[`judge-harness-colours.txt`](board-regression/verdin-am62p-2026-12-15/judge-harness-colours.txt),
[`camera/check-harness-colours/`](board-regression/verdin-am62p-2026-12-15/camera/check-harness-colours/)),
observed 2026-12-15:

```
ROW A1 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A3 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=FAIL trace=PASS row=FAIL
judge exit 1
```

With the harness colours, blue is seen as about 2,9,222 (distance 94.5-96.7), red as about
230,132,100 (139.0-161.3), green as 89.9,248.1,55.4 (100.7) and yellow as 253.9,254.7,240.5
(242.9). A4's `no white frame` strip passes (58.3) and its `no yellow frame` strip fails (182.7).
The distances are smaller than on 2026-12-13 (blue 117-120, red 285-292), but still above every
tolerance. — observed 2026-12-15. The two judges differ only in the picture leg of A1-A4 and A6.

## Compare

`compare` of the new summary against the 2026-12-13 baseline, verbatim
([`compare.txt`](board-regression/verdin-am62p-2026-12-15/compare.txt)), observed 2026-12-15:

```
$ sh scripts/board-regression.sh compare docs/board-regression/verdin-am62p-2026-12-15/summary.txt docs/board-regression/verdin-am62p-2026-12-13.baseline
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
DIFFERENT: 10 change(s) against the baseline
compare exit 1
```

The new baseline, [`board-regression/verdin-am62p-2026-12-15.baseline`](board-regression/verdin-am62p-2026-12-15.baseline),
gives the same output against the 2026-12-13 baseline, and `compare` of `summary.txt` against it
prints `SAME: the summary matches the baseline`. All 10 changes are on the picture leg and the row
of A1, A2, A3, A4 and A6, from FAIL to PASS. No log or trace leg changed, and A5 stays BLOCKED.
There are two reasons for the changes. The 2026-12-13 baseline was judged with the harness colours
under a saturating exposure. This run is judged with colours measured before the run under a
darker one. So the change is in the camera side and the judging, not in the display stack: the
log and trace evidence of both runs is the same kind and passes. — observed 2026-12-15 (output);
the reading is inferred from the legs that changed.

The next Verdin AM62P run compares with the 2026-12-15 baseline.

## Notes

- **A6 passes the log leg with `still_busy=7,8`.** The row judges buffer release by
  `not_released` (read from source, `scripts/board-scenarios.sh`). As on 2026-12-13, the two
  buffers on screen are still reported busy after the master loss: this is the behaviour plan #454
  is about. — observed 2026-12-15.
- **A2 frames counted at an assumed 60 Hz** (`--fps 60`); the panel runs at about 58.8 Hz. —
  read from source (`scripts/board-scenarios-README.md`), observed 2026-12-13 for the rate; not
  measured again here.
- **Weak picture evidence for A1, A3 and A6-before.** These scenes share the blue/red colours, so
  a picture PASS says the colours and positions are right, not that the frame was this row's own.
  The picture times inside each hold are the evidence that they were. — observed 2026-12-15.
- **`scene.sh` replaced while running.** `scene.sh` was copied to the board again while the
  first exposure session (`exp`) was still running from the old copy. At the end, after the
  harness had exited on SIGTERM, the shell printed `unexpected EOF while looking for matching`.
  The EXIT trap still ran and started the container again (`exp-container-after.txt`, `running
  after: true`). — observed 2026-12-15 (`camera/exposure/board/exp-ssh.txt`).
- **Work directory name in logs.** The harness logs name the `mktemp` work directory under
  `/tmp`. It is a random name, not an address or host name. — observed 2026-12-15.

## Result directory

[`board-regression/verdin-am62p-2026-12-15/`](board-regression/verdin-am62p-2026-12-15/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the (empty)
  `*.trace-check.err`;
- `summary.txt` (strict, measured colours: the result of record), `judge.txt`,
  `summary-harness-colours.txt` and `judge-harness-colours.txt` (the harness-colour judge),
  `compare.txt`, `runner.txt`, `marks.log`;
- `display-stop.txt`, `display-restore.txt`, `container-before.txt`, `container-stop.txt`,
  `container-after.txt`, `backlight-restore.txt`;
- `torizon-check-before.txt`, `torizon-check-after.txt`, `state-before.txt`, `state-after.txt`,
  `state-snapshot-compare.txt`, `board-tmp-before.txt`, `board-tmp-after.txt`, `build.txt`;
- `pictures/pictures.log` and the camera-check output of each judged picture, with the measured
  colours (`*.check.txt`);
- `camera/`: the colours file; `calibration/` (the pre-run calibration of record: picture log,
  per-shot replies, harness-colour checks of each calibration picture, corner fits, white band,
  distances, the round-trip check against the colours file, and the board side of `scene.sh cal2`);
  `calibration-superseded/` (the first set under E3); `exposure/` (every exposure and backlight
  trial, with the board side of each `scene.sh` session); `check-harness-colours/`; `shots.txt`;
  `camera-unlock.txt`; and the host and board helpers as `.txt` copies (`mcp.py`, `shot.sh`,
  `scene.sh`, `cal-loop.sh`, `shoot-loop.sh`, `run.sh`, `mark-hook.sh`, `boxes.py`, `corners.py`,
  `white.py`, `cal-measure.py`). The camera endpoint is not in them: the host helpers read it from
  `$CAMERA_MCP_URL`;
- [`scenarios-2026-12-15-results-am62p.txt`](board-regression/verdin-am62p-2026-12-15/scenarios-2026-12-15-results-am62p.txt):
  the output of `board-regression.sh results` for the run, with a `# kernel: 6.6.138-7.6.1` line
  (`bundle` still has no AM62P `--soc`, as on 2026-12-13).

Not committed because of their size: `A2/rotate.trace`, `A6/recovery.trace` and `A6/recovery.log`
(each over 300 kB); the `recovery` logs of the calibration and exposure sessions (`cal2-4.log`,
`cal-4.log`, `exp5-1.log`, `exp6-1.log`, whose records are kept as `*.records.txt`); and every
JPEG: the 11 pictures of the run, 10 calibration pictures, 10 superseded calibration pictures, 10
exposure-trial pictures and the after-restore picture. `omitted-files.sha256.txt` gives their
sha256 and sizes, and line counts for the text files. The first and last 40 lines of the A6 log
are in [`A6/recovery.log.excerpt.txt`](board-regression/verdin-am62p-2026-12-15/A6/recovery.log.excerpt.txt).
Every file of the result directory went through `scripts/redact-board-log.sh`. Only one line
changed, as on 2026-12-13: in `state-before.txt` and `state-after.txt` a device-tree path was
rewritten to `<host>`, a false match of the redactor that is kept as redacted.
`scripts/check-no-board-secrets.sh` over the folder printed `clean (files)`, and
`scripts/check-no-farm-ids.sh` over every file printed `clean`. — observed 2026-12-15.

## Defects seen (described, not fixed)

- **The camera unit has no exposure control.** `calibrate_camera` locks what AE chose, and in a
  dark room that is the long-shutter end. The panel then clips, and the only way down is the panel
  backlight, whose lowest lit level is 45/255. A darker exposure needs a camera-side setting (for
  example a target or a shutter/gain argument in `calibrate_camera`), or more light in the room. —
  observed 2026-12-15.
- **Each lock re-measures the lens and moves the rectified picture.** λ went 0.1100, 0.1200 and
  0.1300 over three locks with the camera unmoved, so the corners have to be measured again after
  every lock. — observed 2026-12-15.
- **The wrapper's corner map is bilinear.** On this oblique view, mapped plane edges are off by a
  few tens of pixels. The plane regions still fall inside their planes. The A4 edge strips are
  measured where they fall, which only works because the calibration uses the same scene. —
  observed 2026-12-15 (offset inferred from the picture).
- **As on 2026-12-13:** `bundle` has no AM62P `--soc`; the runner calls the A5 hook on a BLOCKED
  row; the host-side `pictures.log` is still made by helpers that are not in the repository; a
  `tail -F` over ssh keeps a host loop waiting after the board's `DONE` until it is killed. No
  script was changed by this item. — observed 2026-12-15.
