# Verdin AM62P, A53 Linux (`tidss`) on Torizon: overlay plane 41 alone with primary plane 31 off, photographed, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page closes the "Primary plane required" row of [`platform-capabilities.md`](platform-capabilities.md). That row says tidss has no rule (read from source) and that an overlay-only commit is inferred but not measured. Here overlay plane 41 was committed with primary plane 31 switched off (`FB_ID=0`, `CRTC_ID=0`): first with `TEST_ONLY`, then as a real commit held on screen, photographed by the leased camera and judged with `scripts/camera-check.py`. The method follows [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) and [`am62p-tidss-extreme-scaling-2026-12-15.md`](am62p-tidss-extreme-scaling-2026-12-15.md) ("the extreme-scaling page" below). The expectation comes from the source study [`am62p-tidss-primary-off-source.md`](am62p-tidss-primary-off-source.md) ("the source study" below).
The session ran on the leased board on 2026-12-15 in two passes, both on one boot, board clock 08:21:37Z to 08:40:51Z (UTC). §2 explains why there were two.

**Nothing on this page counts toward any milestone (no M3 claim, and no M1 or M2 claim either).** Only the A53 Linux `tidss` path was used. The R5F stayed `offline` throughout.

**The boot chain was not changed.** The only display change was stopping the `slint-fx-demo` container and starting it again, as on the extreme-scaling page. The only thing put on the board was a tools directory under `/tmp`, removed at the end of each pass. Nothing was installed, loaded or written anywhere else. The U-Boot environment, eMMC, device-tree overlays and kernel modules were not touched, and the serial console was not used. The board kept one boot for the whole session (§2).

The answer (observed 2026-12-15): **`tidss` accepts an atomic commit with primary 31 off and only overlay 41 on, and shows it.**

| Request (`--off 31`) | `TEST_ONLY` | Real commit | Picture |
| --- | --- | --- | --- |
| overlay 41 XR24 400x240 at 480,200 | `TEST_ONLY ok` | `COMMIT ok`, `STATE plane=31 fb=0`, `CRTC active=1` | overlay at the requested place; the rest of the panel black |
| overlay 41 XR24 1024x600 at 0,0 (full screen) | `TEST_ONLY ok` | `COMMIT ok`, `STATE plane=31 fb=0`, `CRTC active=1` | the four quadrants, the same as primary 31 showing the same buffer |

The verdicts (last line of each `camera-check` output, verbatim):

| Case | File | Verdict |
| --- | --- | --- |
| 400x240 overlay-only against the black panel between commits (background *same*, overlay *changed*) | `camera-check-overlay-only-400x240-vs-idle.txt` | `VERDICT: PASS` |
| 400x240 overlay-only, calibrated colours, plus no overlay colour in the background | `camera-check-overlay-only-400x240-calibrated.txt` | `VERDICT: PASS` |
| 400x240 overlay-only, nominal colours (background expected `#000000`) | `camera-check-overlay-only-400x240-nominal.txt` | `VERDICT: FAIL` (green only: distance 120.0 against tolerance 120; every background region passes) |
| full-screen overlay-only against the full-screen primary calibration commit | `camera-check-overlay-only-fullscreen-vs-calib.txt` | `VERDICT: PASS` |
| full-screen overlay-only, calibrated colours | `camera-check-overlay-only-fullscreen-calibrated.txt` | `VERDICT: PASS` |
| full-screen overlay-only, nominal colours | `camera-check-overlay-only-fullscreen-nominal.txt` | `VERDICT: FAIL` (green only, 129.1) |

The nominal files fail on green for the camera's own reason: this camera sees the panel's green with a lot of red in it (about (118,234,46)). Every earlier camera page shows the same thing (§3.3). **No `SYNC LOST`, underflow or FIFO line appeared in `dmesg`** during either pass (§6). The DSS register dump could not run: `REGDUMP SKIP: neither devmem nor devmem2 found` (§6).

Tags used on this page:
- **observed (2026-12-15)**: seen in this session on the board, with the file that holds the output.
- **read from source**: from [`am62p-tidss-primary-off-source.md`](am62p-tidss-primary-off-source.md), [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) or the doc comment of `crates/composition-drm/examples/plane_commit.rs`. Not re-read in the kernel for this page.
- **inferred**: a conclusion drawn from the above. Not seen directly.
- **not measured**: not looked at in this session.

The raw files are in `am62p-tidss-overlay-only-2026-12-15/` (§8). Every text file from the board went through `scripts/redact-board-log.sh`, which changed nothing. The boot id is written `<boot-id-1>`, the board `<board>`, and the `mktemp` directory `/tmp/tidss-oo.XXXXXX`.

## 1. Versions and tools

| Item | Value |
| --- | --- |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, kernel `6.6.138-7.6.1` (`torizon-check.txt`, observed 2026-12-15). The same as on the extreme-scaling page |
| DRM device | `/dev/dri/card0`, `tidss` 1.0.0, mode `1024x600@59Hz`, connector 40, CRTC 38. The running mode was kept (no modeset) (`commit-*.txt`) |
| Planes | 31 `Primary`, 41 `Overlay`, both `possible_crtcs 0b1`; `zpos` 0 and 1, `alpha` 65535 each (`props-stopped.txt`) |
| Repository commit | `8121790b1932` (main tip at the start), no local changes when the tools were built. `plane_commit --off` comes from item plane-commit-off |
| Build | `scripts/cross-aarch64.sh -p composition-drm --example plane_commit --example props`. It printed `toolchain: active, target: aarch64-unknown-linux-musl, rustc 1.100.1`; `file` reported ELF 64-bit LSB executable, ARM aarch64, statically linked |
| On the board | `plane_commit`, `props` and `scripts/display-guard.sh` were copied to a fresh `mktemp -d /tmp/tidss-oo.XXXXXX` in each pass and run as the ordinary lease user (group `video`, no root). They were removed at the end of each pass: `ls -d /tmp/tidss-oo.*` printed `No such file or directory` (`torizon-check.txt`) |
| Camera | The leased camera's own server, with raw 4608x2592 frames (`take_screenshot raw=true`, no lens correction). Focus, exposure and white balance were **locked** on the calibration picture of pass 2 (`calibrate_camera`: lens 4.69 dpt, shutter 30.0 ms, gain 1.28) and returned to automatic at the end. One camera position and one lock served every picture of pass 2 |
| Serial console | not used (not leased to this item) |

## 2. Session, display state and restore (observed 2026-12-15)

The session ran in two passes. **Pass 1** (08:21Z to 08:34Z) made the `TEST_ONLY` sweep and the three real commits. Its pictures were taken with the camera tool's `capture_debug`, whose saved frames turned out to carry drawn outlines, corner dots and numbered labels on top of the panel. They were not used for judging and are not committed. **Pass 2** (08:35Z to 08:40Z) repeated the three real commits unchanged and photographed them with clean raw frames. All photos and camera-check results on this page are from pass 2. The commit outputs of both passes are kept (`commit-pass1-*.txt`, `commit-*.txt`) and agree line for line apart from `DATE` and `HOLD`.

1. **Before** (08:21:37Z, `torizon-check.txt`): `TORIZON UP`, `SYSTEMD running`, `REMOTEPROC remoteproc0 name 79000000.r5f state offline`, `BOOT_ID <boot-id-1>`, `PROC_UPTIME 4403.94`. `slint-fx-demo` was up, `weston` and `display-manager` were `inactive`, and `card0-LVDS-1` was connected and enabled. The camera showed the slint shader demo.
2. **Stop**, once per pass (`stop.txt`). Pass 2, verbatim:

   ```
   Tue Dec 15 08:35:37 UTC 2026
   detect exit 0
   slint-fx-demo
   docker stop exit 0
   running after stop: false
   /sys/class/drm/card0-LVDS-1 connected enabled On
   ```

   `display-guard.sh detect` printed no unit, so only the container was stopped.
3. `props` with the container stopped (`props-stopped.txt`): plane 31 `zpos` 0 and `alpha` 65535, plane 41 `zpos` 1 and `alpha` 65535, plane 41 not on a CRTC. In pass 1 the `TEST_ONLY` sweep ran at 08:25:45Z (§3.1) and the real commits at 08:23:33Z, 08:25:49Z and 08:27:45Z. In pass 2 the real commits ran at 08:35:51Z (calibration), 08:37:08Z (400x240) and 08:38:14Z (full screen). Between commits the panel was black (`idle-between-commits-rectified.jpg`, 08:39Z). After `RESTORE`, plane 31 is back on its saved framebuffer 48 (`START ... primary_fb=48`), which the camera shows as black, so a coloured picture can only come from a commit that is being held.
4. **Restore**, once per pass (`restore.txt`). Pass 2: `docker start slint-fx-demo` at 08:39:43Z, `docker start exit 0`, `running=true`, `weston` and `display-manager` `inactive`, `card0-LVDS-1 connected enabled On`, and the container log said `Rendering at 1024x600`. The shader demo was back on the camera at about 08:40:30Z (`after-restore-rectified.jpg`). In pass 1 (start 08:30:57Z) the panel was still black in a picture taken about 30 s after the start and showed the demo again in one taken about two minutes after it; the container was running throughout. `props-after-commits.txt` is identical to `props-stopped.txt` (`diff`: no difference).
5. **After** (08:40:51Z, end of session, `torizon-check.txt`): `TORIZON UP`, the same kernel, `SYSTEMD running`, R5F `offline`, `BOOT_ID <boot-id-1>` (the same id as before), `PROC_UPTIME 5557.82`. Uptime rose by 1153.9 s, which matches the 19 min 14 s between the two checks, so there was no reboot. The check after pass 1 (08:34:35Z) and the one before pass 2 (08:35:35Z) show the same id. `--boot-id-before` was not passed: that option is the reboot proof and fails on an equal id.

## 3. Method

### 3.1 Requests and the `TEST_ONLY` check (observed 2026-12-15)

Every request is `plane_commit --off 31 --layer plane=41,...`. By the `plane_commit` doc comment (read from source), `--off 31` sets plane 31's `FB_ID=0` **and** `CRTC_ID=0` together, in the `TEST_ONLY` and in the real commit. This is the form the source study says the core accepts as a valid disable (`drm_atomic_plane_check`). `FB_ID=0` alone with `CRTC_ID` kept would be refused for an unrelated reason. The overlay is XR24 with `pattern=quadrants`: red top left, green top right, blue bottom left, white bottom right. `plane_commit` uses the whole buffer as the source rectangle.

`test-only.txt`, verbatim for each request (`plane_commit --off 31 --layer <spec> --test-only-only`; the `DATE` to `PLANE` lines are in the file):

```
=== --off 31 --layer plane=41,format=XR24,src=400x240,dst=480,200,400x240,pattern=quadrants --test-only-only
LAYER plane=31 off
LAYER plane=41 format=XR24 src=400x240 dst=480,200,400x240 zpos=none rotation=none alpha=none pattern=quadrants
TEST_ONLY ok
CRTC active=1
VERDICT plane_commit: DONE
exit=0
=== --off 31 --layer plane=41,format=XR24,src=1024x600,dst=0,0,1024x600,pattern=quadrants --test-only-only
LAYER plane=31 off
LAYER plane=41 format=XR24 src=1024x600 dst=0,0,1024x600 zpos=none rotation=none alpha=none pattern=quadrants
TEST_ONLY ok
CRTC active=1
VERDICT plane_commit: DONE
exit=0
```

Two variants were also checked, with the same result: AR24 400x240 at 480,200 gave `TEST_ONLY ok`, and XR24 400x240 at 480,200 with `zpos=0` (the primary's usual zpos) gave `TEST_ONLY ok`. So `TEST_ONLY` accepted all four overlay-only requests.

The 400x240 destination at 480,200 was chosen to keep the overlay clear of a bright reflection on the panel's glass at the upper left (about panel x 80 to 440, y 30 to 400 in every picture, a light in the room, not panel output). It also leaves uncovered panel on all four sides.

### 3.2 Perspective correction

The camera saw the panel at an angle, with its bottom-right corner just below the frame, as on the earlier pages. With the camera locked and the primary quadrants alone on screen (`commit-calib.txt`, 08:35:51Z, picture `calib-rectified.jpg`), lines were fitted to the panel's four edges and the two quadrant boundaries in the raw frame, with a robust fit that drops the points under the reflection. The line RMS was 1.0 to 4.7 camera pixels. The nine intersections give a least-squares homography from panel pixels to camera pixels, and the nine points land within 7.8 panel pixels of their panel positions. This is looser than the extreme-scaling page's 2.2 because these raw frames have no lens correction (inferred). The bottom-right corner is extrapolated below the frame. The matrix, the points and the line RMS are in `rectify-geometry.json`. Every raw frame was resampled to a 1024x600 panel image with that matrix (Pillow, perspective, bilinear) on the host. The bottom-right wedge is black in the rectified pictures because it is outside the camera frame. The camera did not move during pass 2, so one matrix serves every picture. The fit, the resampling and the expect files were made by host helpers kept outside the repository; no repository code was added. The expect files themselves are the full definition.

The camera-check files therefore use `"rotation": 0` and `"panel": "full"`. Every `rect` is a panel pixel rectangle divided by 1024 and 600.

### 3.3 Colours and regions

Calibrated colours are the means of the primary's own quadrants in the calibration picture, taken over rectangles that avoid the reflection: red x 445..500 / y 20..120, green x 550..990 / y 30..270, blue x 40..470 / y 400..560, white x 550..990 / y 330..560. The values are red **(227,75,57)**, green **(118,234,46)**, blue **(1,60,203)** and white **(195,222,227)** (observed 2026-12-15), with tolerance 50. The nominal files use pure sRGB colours at tolerance 120, as the earlier pages did, with `#000000` for the background, which is what `plane_commit`'s `EXPECT ... "background-tl"` / `"background-br"` lines say.

Each overlay region is the inner 60 % of a quadrant of the destination rectangle, and all four quadrants are judged; blue too, since it now lies on black. There are five background regions, chosen off the overlay, the reflection and the panel edge:
- `background-tl-corner`: x 10..60, y 10..40, near `plane_commit`'s `background-tl` sample at 0,0.
- `background-top`: x 480..780, y 20..160.
- `background-bottom-left`: x 40..420, y 470..580.
- `background-bottom-mid`: x 480..780, y 470..580.
- `background-right`: x 940..1010, y 300..560.

`plane_commit`'s `background-br` sample at 1023,599 lies in the bottom-right wedge outside the camera frame, so it was **not measured**.

**The panel's black is not dark on this camera.** The LCD leaks backlight, and the room light and the reflection add to it, so a "black" region reads anywhere from (2,4,2) to (42,54,52) depending on where it is. A fixed black colour at tolerance 50 cannot judge it fairly. The main judgement for the background is therefore a **position-matched compare** against the idle panel between commits, where plane 31 shows its restored framebuffer that the camera sees as black (`expect-overlay-only-400x240-vs-idle.json`). Every background region must be `same` (threshold 30) and every overlay region `changed`. The calibrated file adds `absent` checks: none of the four calibrated colours may appear in any background region. For the full-screen case the main judgement is a compare against the full-screen **primary** calibration commit (`expect-overlay-only-fullscreen-vs-calib.json`, `same` at threshold 30), with the red and blue regions kept off the reflection.

## 4. Overlay 41 400x240 at 480,200, primary 31 off (observed 2026-12-15)

Commit `commit-overlay-only-400x240.txt` (08:37:08Z, hold 60 s). The lines from `START` on, verbatim:

```
START crtc_active=1 primary=31 primary_fb=48
LAYER plane=31 off
LAYER plane=41 format=XR24 src=400x240 dst=480,200,400x240 zpos=none rotation=none alpha=none pattern=quadrants
TEST_ONLY ok
COMMIT ok
EXPECT phase=commit "41-tl" x=580 y=260 fx=0.5664 fy=0.4333 rgb=#ff0000
EXPECT phase=commit "41-tr" x=780 y=260 fx=0.7617 fy=0.4333 rgb=#00ff00
EXPECT phase=commit "41-bl" x=580 y=380 fx=0.5664 fy=0.6333 rgb=#0000ff
EXPECT phase=commit "41-br" x=780 y=380 fx=0.7617 fy=0.6333 rgb=#ffffff
EXPECT phase=commit "background-tl" x=0 y=0 fx=0.0000 fy=0.0000 rgb=#000000
EXPECT phase=commit "background-br" x=1023 y=599 fx=0.9990 fy=0.9983 rgb=#000000
HOLD ms=60000
STATE plane=41 fb=52 zpos=1 alpha=65535
STATE plane=31 fb=0 zpos=0 alpha=65535
CRTC active=1
RECOVER ok
RESTORE ok
VERDICT plane_commit: DONE
exit=0
```

Pass 1 (`commit-pass1-overlay-only-400x240.txt`, 08:25:49Z, hold 90 s) printed the same `TEST_ONLY ok`, `COMMIT ok`, `STATE`, `CRTC active=1`, `RECOVER ok` and `RESTORE ok` lines.

Picture `overlay-only-400x240-rectified.jpg`. `pgrep` on the board showed `plane_commit` running at 08:37:12Z, just before the picture, and still at 08:37:24Z, just after it.

`camera-check-overlay-only-400x240-vs-idle.txt` (A = this commit, B = the idle black panel `idle-between-commits-rectified.jpg`), verbatim:

```
PASS  compare overlay-41-tl-red want changed distance  207.9 threshold  30.0  A (237.1, 56.9, 39.1) B ( 30.1, 39.1, 34.8)
PASS  compare overlay-41-tr-green want changed distance  257.6 threshold  30.0  A (116.8,245.9, 26.0) B (  9.4, 12.3,  9.7)
PASS  compare overlay-41-bl-blue want changed distance  229.4 threshold  30.0  A (  0.9, 64.3,250.8) B ( 22.5, 29.6, 25.2)
PASS  compare overlay-41-br-white want changed distance  396.0 threshold  30.0  A (221.4,244.4,248.8) B (  8.9, 11.6,  9.0)
PASS  compare background-tl-corner want same    distance    1.1 threshold  30.0  A ( 42.0, 53.8, 51.9) B ( 42.9, 53.2, 52.1)
PASS  compare background-top   want same    distance    1.0 threshold  30.0  A ( 24.3, 31.0, 27.2) B ( 24.0, 30.3, 26.7)
PASS  compare background-bottom-left want same    distance    0.3 threshold  30.0  A ( 28.2, 36.9, 31.8) B ( 28.3, 36.8, 31.5)
PASS  compare background-bottom-mid want same    distance    1.7 threshold  30.0  A ( 13.8, 17.3, 14.4) B ( 13.5, 16.6, 12.9)
PASS  compare background-right want same    distance    0.6 threshold  30.0  A (  1.8,  4.4,  1.9) B (  1.7,  3.9,  1.7)
VERDICT: PASS
```

`camera-check-overlay-only-400x240-calibrated.txt`, the overlay lines and the verdict, verbatim. The 20 `absent` lines (four colours times five background regions) all read `PASS ... fraction 0.000 threshold 0.020`:

```
PASS  overlay-41-tl-red measured (237.1, 56.9, 39.1) expected (227.0, 75.0, 57.0) distance   27.4 tol  50.0
PASS  overlay-41-tr-green measured (116.8,245.9, 26.0) expected (118.0,234.0, 46.0) distance   23.3 tol  50.0
PASS  overlay-41-bl-blue measured (  0.9, 64.3,250.8) expected (  1.0, 60.0,203.0) distance   48.0 tol  50.0
PASS  overlay-41-br-white measured (221.4,244.4,248.8) expected (195.0,222.0,227.0) distance   40.9 tol  50.0
VERDICT: PASS
```

`camera-check-overlay-only-400x240-nominal.txt`, verbatim:

```
PASS  overlay-41-tl-red measured (237.1, 56.9, 39.1) expected (255.0,  0.0,  0.0) distance   71.3 tol 120.0
FAIL  overlay-41-tr-green measured (116.8,245.9, 26.0) expected (  0.0,255.0,  0.0) distance  120.0 tol 120.0
PASS  overlay-41-bl-blue measured (  0.9, 64.3,250.8) expected (  0.0,  0.0,255.0) distance   64.5 tol 120.0
PASS  overlay-41-br-white measured (221.4,244.4,248.8) expected (255.0,255.0,255.0) distance   35.8 tol 120.0
PASS  background-tl-corner measured ( 42.0, 53.8, 51.9) expected (  0.0,  0.0,  0.0) distance   85.7 tol 120.0
PASS  background-top   measured ( 24.3, 31.0, 27.2) expected (  0.0,  0.0,  0.0) distance   47.9 tol 120.0
PASS  background-bottom-left measured ( 28.2, 36.9, 31.8) expected (  0.0,  0.0,  0.0) distance   56.2 tol 120.0
PASS  background-bottom-mid measured ( 13.8, 17.3, 14.4) expected (  0.0,  0.0,  0.0) distance   26.4 tol 120.0
PASS  background-right measured (  1.8,  4.4,  1.9) expected (  0.0,  0.0,  0.0) distance    5.2 tol 120.0
VERDICT: FAIL
```

What it shows (observed 2026-12-15): the four quadrants sit at 480..880 x 200..440 in their buffer order. Everywhere else the panel matches the black idle panel within 1.7 RGB units, region by region. None of the overlay or primary colours appear outside the overlay. So with primary 31 off, the uncovered area showed what the camera reads as **black**, with no trace of the primary's last buffer (observed). The source study expected exactly this: the DSS default colour, which `tidss` programs as 0 (read from source, `tidss_dispc.c:2951`). That the panel shows the default colour, and not some other black, is **inferred**, because the register was not read (§6) and a black buffer on plane 31 would look the same to the camera. The overlay's colours are brighter than the calibration means because the calibration rectangles lie in darker corners of the panel (lower left for blue). This is the same position effect as on the extreme-scaling page §3.3; the calibrated file still passes. `STATE plane=41 ... zpos=1` is the property value. With 31 off, the normalized zpos 0 the source study predicts is **inferred**; it cannot be read from user space.

## 5. Overlay 41 full screen 1024x600, primary 31 off (observed 2026-12-15)

Commit `commit-overlay-only-fullscreen.txt` (08:38:14Z, hold 60 s): `LAYER plane=31 off`, `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=41 fb=52 zpos=1 alpha=65535`, `STATE plane=31 fb=0 zpos=0 alpha=65535`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok`, `exit=0`. `plane_commit` printed no `background-*` sample, because the full-screen layer covers every corner (read from source: `plane_commit` doc). Pass 1 (08:27:45Z) printed the same lines. Picture `overlay-only-fullscreen-rectified.jpg`; `plane_commit` was confirmed running at 08:38:19Z, just before it, and at 08:38:34Z, just after it.

`camera-check-overlay-only-fullscreen-vs-calib.txt` (A = full-screen primary 31 calibration commit, B = full-screen overlay 41 with 31 off, the same buffer content), verbatim:

```
PASS  compare overlay-41-tl-red want same    distance    0.3 threshold  30.0  A (227.1, 74.6, 57.2) B (227.1, 74.3, 57.3)
PASS  compare overlay-41-tr-green want same    distance    0.7 threshold  30.0  A (118.3,234.3, 46.2) B (118.5,234.1, 46.8)
PASS  compare overlay-41-bl-blue want same    distance    0.3 threshold  30.0  A (  1.4, 60.5,203.4) B (  1.3, 60.2,203.1)
PASS  compare overlay-41-br-white want same    distance    0.2 threshold  30.0  A (195.1,221.5,227.2) B (195.0,221.4,227.1)
VERDICT: PASS
```

The calibrated file (`camera-check-overlay-only-fullscreen-calibrated.txt`) passes with distances 0.4 to 0.9. That is close to the compare above, because the calibrated colours were taken from the same rectangles of the calibration picture. The nominal file fails on green only (129.1).

What it shows (observed 2026-12-15): overlay plane 41 alone can drive the whole 1024x600 panel, and the camera cannot tell its picture from primary 31 showing the same pattern (within 0.7 RGB units).

## 6. dmesg, SYNC_LOST/underflow and DSS registers (observed 2026-12-15)

`dmesg` was saved on the board before and after each commit and at the start and end of each pass. `dmesg-per-commit.txt` holds the lines that are new during each commit, and `dmesg-session-new.txt` the lines new in each pass (63 in pass 1, 39 in pass 2). They contain only `wlan: ... SCAN` lines and the six `docker0`/`veth` lines of each container stop. **No `tidss`, `SYNC LOST`, `underflow`, FIFO, `primary` or `plane` line appeared in either pass** (`dmesg-grep.txt`: `matches: 0` both times; over the whole log the grep finds only the boot-time probe lines at 0.04 s to 1.8 s).

Read from source ([`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md)): `tidss` logs VP SYNC_LOST and plane FIFO underflow as `dev_err_ratelimited` lines. **Inferred:** switching the primary off and putting the overlay alone on the CRTC, at 400x240 and at full screen, raised neither event at the commit, during the hold, or at `RECOVER`, when the primary is switched back on. The source study warns that disabling a layer can trip silicon advisory i2097 (a SYNC_LOST). It did not show up here in `dmesg`, but a single lost frame that the driver does not log would not be seen either (not measured).

`ssh <board> sh -s < scripts/am62p-dss-regdump.sh` as the lease user and `ssh <board> sudo -n sh -s < scripts/am62p-dss-regdump.sh` after the commits of pass 1, and the `sudo -n` form after the commits of pass 2 (`regdump.txt`), all printed, verbatim:

```
REGDUMP SKIP: neither devmem nor devmem2 found
```

The dump was not run during a hold, since it skips the same way at any time (the Torizon image has neither tool, and nothing was installed). So **which video pipelines and overlay-manager layers were enabled was not measured** (`DISPC_VID_ATTRIBUTES` bit 0 of the primary's pipe, `DISPC_OVR_ATTRIBUTES`, `DISPC_OVR_DEFAULT_COLOR`). The `STATE plane=31 fb=0` line and the picture are the evidence that plane 31 was off.

One read-only side figure: `/proc/interrupts` showed 235204 `tidss` interrupts after pass 1 and 253237 after pass 2 (GICv3 62, CPU0 only; not interpreted further).

> Later measurement (2026-12-16): the DSS registers this gap lists were read during the overlay-only holds at 400x240 and full screen, with plane 31's pipe disabled, only plane 41's overlay layer enabled and default colour 0 (observed 2026-12-16). IRQ status was read as 0 but is weak evidence. See [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §4, §5, §9 and §11.

## 7. What this run did not observe

- The DSS registers: which pipes and overlay layers were enabled, the default colour actually programmed, and the IRQ status (`REGDUMP SKIP`, §6). **Not measured.**
- Whether the black outside the overlay is the overlay manager's default colour or something else that is also black (§4). Inferred only. A commit with a non-black default colour would separate the two, but `tidss` exposes no background-colour property (read from source: the source study §3).
- The panel's bottom-right corner (`plane_commit`'s `background-br` sample), which is outside the camera frame.
- An fbdev or VT restore while the overlay is alone: when `plane_commit` exits, it restores plane 31 itself, so the fbdev path the source study §4 mentions was not exercised.
- NV12 on plane 41 alone, plane 41 with plane `alpha` below 65535 or an AR24 alpha below 255 over the background, rotation, a second CRTC, and timing or bandwidth.
- Extreme scaling and the `tidss` re-bind: other items of the plan.

> Later measurement (2026-12-16): the DSS registers this gap lists were read during the overlay-only holds at 400x240 and full screen, with plane 31's pipe disabled, only plane 41's overlay layer enabled and default colour 0 (observed 2026-12-16). IRQ status was read as 0 but is weak evidence. See [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §4, §5, §9 and §11.

## 8. Raw files

In `am62p-tidss-overlay-only-2026-12-15/`:

| File | What |
| --- | --- |
| `torizon-check.txt` | `am62p-torizon-check.sh` before and after each pass, the `/tmp` removal, the container state at the end |
| `stop.txt`, `restore.txt` | the container stop and start records of both passes (§2) |
| `props-stopped.txt`, `props-after-commits.txt` | `props` with the container stopped, before and after the pass 2 commits (identical) |
| `test-only.txt` | the `plane_commit --off 31 --test-only-only` sweep, four requests (§3.1) |
| `commit-*.txt`, `commit-pass1-*.txt` | each `plane_commit` run of pass 2 and pass 1, with the board date first and `exit=` last: `calib`, `overlay-only-400x240`, `overlay-only-fullscreen` |
| `*-rectified.jpg` | the perspective-corrected pass 2 pictures (1024x600 panel pixels): `calib`, `overlay-only-400x240`, `overlay-only-fullscreen`, `idle-between-commits`, `after-restore` |
| `rectify-geometry.json` | the homography, the nine fitted points and their errors, and the line RMS (§3.2) |
| `expect-*.json` | the camera-check expectation files: `-calibrated`, `-nominal` and `-vs-idle` for the 400x240 case; `-calibrated`, `-nominal` and `-vs-calib` for the full-screen case |
| `camera-check-*.txt` | the camera-check outputs, each followed by an `exit=` line added by the host |
| `dmesg-per-commit.txt`, `dmesg-session-new.txt`, `dmesg-grep.txt` | the dmesg lines new during each commit and each pass, and the error grep (§6). The full boot log is not committed |
| `regdump.txt` | the three `am62p-dss-regdump.sh` results (§6) |

The raw camera frames (4608x2592, about 1.4 to 1.9 MB each) are not committed. They hold nothing that the rectified pictures and the geometry file do not.

## 9. Hygiene checks (run 2026-12-15 on the host)

- `scripts/redact-board-log.sh`: every board text file went through it, and it changed nothing.
- `python3 -I scripts/strip-photo-meta.py` printed `CLEAN` for each of the 5 JPEGs. `sh scripts/check-photo-metadata.sh docs/am62p-tidss-overlay-only-2026-12-15/*.jpg`: exit 0, no `meta` lines.
- `sh scripts/check-no-board-secrets.sh -- docs/am62p-tidss-overlay-only-2026-12-15/ docs/am62p-tidss-overlay-only-2026-12-15.md` printed:

  ```
  check-no-board-secrets: clean (files)
  ```

- `sh scripts/check-am62p-tidss-page.sh overlay-only docs/am62p-tidss-overlay-only-2026-12-15.md` printed:

  ```
  PAGE-CHECK OK overlay-only
  ```

- `sh scripts/check-md-links.sh` and `sh scripts/check-doc-tags.sh` on this page: printed nothing, exit 0.

## Draft rows (not applied)

These blocks are meant for the files named. This page does not edit them; plans #450 and #451 own `docs/platform-capabilities.md` and `docs/open-issues.md`. Unless tagged otherwise, every row is observed on 2026-12-15 on the Verdin AM62P (Torizon OS 7.6.1, kernel `6.6.138-7.6.1`, Linux `tidss` on `/dev/dri/card0`, A53) and cites this page. None of it is milestone evidence (no M3 claim).

### For `docs/platform-capabilities.md` (TI AM62P section)

Replacement for the "Primary plane required" row:

| Item | Value | Unit | Tag |
| --- | --- | --- | --- |
| Primary plane required | No. Atomic commit with primary 31 `FB_ID=0`/`CRTC_ID=0` and overlay 41 alone: `TEST_ONLY ok` and `COMMIT ok` (XR24 400x240 at 480,200 and 1024x600 full screen; AR24 and `zpos=0` variants `TEST_ONLY ok`), `CRTC active=1`, `STATE plane=31 fb=0`. Camera: overlay at the requested place, rest of the panel the same as the black idle panel (camera-check vs-idle `VERDICT: PASS`); full-screen overlay-only the same as full-screen primary (vs-calib `VERDICT: PASS`). No SYNC_LOST/underflow line in `dmesg`. tidss and the DRM core have no rule (`drm_atomic_helper_check_crtc_primary_plane` exists but tidss does not call it). The background shown is black, inferred to be the VP default colour 0 (register not read) | `DSS` | observed (2026-12-15), Linux `tidss`, camera, [`am62p-tidss-overlay-only-2026-12-15.md`](am62p-tidss-overlay-only-2026-12-15.md); rule absence read from source ([`am62p-tidss-primary-off-source.md`](am62p-tidss-primary-off-source.md)); default-colour origin inferred; DSS registers not measured |

### For `docs/am62p-imx95-matrix.md` (AM62P column; sentence to append to the planes / primary row, or to a new "Primary plane required" row)

- **Primary plane required:** No. Overlay 41 alone with primary 31 off is accepted (`TEST_ONLY ok`, `COMMIT ok`) and shown, at 400x240 and full screen; uncovered area black on camera (observed (2026-12-15), Linux `tidss`, camera, [`am62p-tidss-overlay-only-2026-12-15.md`](am62p-tidss-overlay-only-2026-12-15.md)). Black is inferred to be the VP default colour 0 that `tidss` programs (read from source, `tidss_dispc.c:2951`); the registers were not measured (`REGDUMP SKIP`).

### For `docs/open-issues.md`

No new issue: the overlay-only commit worked. The source study's open item ("board `TEST_ONLY` and photograph of overlay 41 with primary 31 off ... open until the overlay-only session runs") can be closed with this page. If the maintainers want one follow-up entry:

> **AM62P `tidss` overlay-only: background colour origin not read from the hardware** (observed 2026-12-15, Linux `tidss`, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`). Overlay 41 alone with primary 31 off was accepted and shown, with the uncovered area black on camera ([`am62p-tidss-overlay-only-2026-12-15.md`](am62p-tidss-overlay-only-2026-12-15.md)). That the black is `DISPC_OVR_DEFAULT_COLOR` = 0 and that the primary's pipe was disabled in hardware is inferred: the Torizon image has no `devmem`/`devmem2`, so `scripts/am62p-dss-regdump.sh` prints `REGDUMP SKIP`. A read-only register route that needs no install would settle it. Not milestone evidence; the R5F path was not used (no M3 claim).

## End of session: Torizon check

`sh scripts/am62p-torizon-check.sh <board>` at 08:40:51Z, after the container restart and the `/tmp` removal (`torizon-check.txt`), verbatim apart from the boot id placeholder:

```
DATE 2026-12-15T08:40:51Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  08:40:51 up  1:32,  1 user,  load average: 1.20, 0.87, 0.91
BOOT_ID <boot-id-1>
PROC_UPTIME 5557.82
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```
