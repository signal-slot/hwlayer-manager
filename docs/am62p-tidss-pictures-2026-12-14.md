# Verdin AM62P, A53 Linux (`tidss`) pictures on Torizon: scaling, blend modes, swapped zpos, NV12, 2026-12-14

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page is the picture follow-up to [`am62p-tidss-capabilities-2026-12-14.md`](am62p-tidss-capabilities-2026-12-14.md) (called "the capabilities page" below). It covers the cases that page's §10 lists as not observed: a scaled overlay-41 picture, Coverage against Pre-multiplied blending on screen, the swapped zpos order on screen, and the colours of a YUV (NV12) overlay. Each case was a real `plane_commit` commit, photographed by the leased camera and judged with `scripts/camera-check.py`.
The session ran once on the leased board on 2026-12-14, board clock 08:06:21Z to 08:23:12Z (UTC).

**Nothing on this page counts toward M3 or any other milestone.** M3 is the AM62P R5F path, and this session used none of it. The R5F stayed `offline` throughout. **No hardware milestone (M1, M2 or M3) is claimed.**

**The boot chain was not changed.** The only display change was stopping the `slint-fx-demo` container and starting it again, as the capabilities page's §2 did. Nothing else was stopped, installed, loaded or written on the board, apart from the tools directory under `/tmp`, which was removed at the end. The board kept one boot throughout (§2).

`scripts/am62p-torizon-check.sh` printed, before the session (08:06:28Z) and after it (08:23:12Z), with the same `BOOT_ID <boot-id-1>`:

```
TORIZON UP
```

```
TORIZON UP
```

`slint-fx-demo` was running before the session (`Up 26 minutes`) and was running again after it (`Up About a minute` at 08:23:12Z, its log saying `Rendering at 1024x600`).

The verdicts (last line of each `camera-check` output, verbatim). The main judgement is the **calibrated** file of each case; the nominal files are kept as the task asks and fail on this camera's green, as on the capabilities page (§9.3):

| Case | File | Verdict |
| --- | --- | --- |
| 1:1 reference (overlay 400x240, not scaled) | `camera-check-ref-1to1-calibrated.txt` | `VERDICT: PASS` |
| upscale 4x (src 100x60 → dst 400x240) | `camera-check-upscale-4x-calibrated.txt` | `VERDICT: PASS` |
| upscale 4x, same as the 1:1 reference | `camera-check-upscale-4x-vs-ref.txt` | `VERDICT: PASS` |
| downscale 2x (src 800x480 → dst 400x240) | `camera-check-downscale-2x-calibrated.txt` | `VERDICT: PASS` |
| downscale 2x, same as the 1:1 reference | `camera-check-downscale-2x-vs-ref.txt` | `VERDICT: PASS` |
| downscale 8x (src 1600x960 → dst 200x120) | `camera-check-downscale-8x-calibrated.txt` | `VERDICT: FAIL` (one colour region, §4.3) |
| Pre-multiplied, fbalpha 128 | `camera-check-blend-premultiplied-calibrated.txt` | `VERDICT: FAIL` |
| Coverage, fbalpha 128 | `camera-check-blend-coverage-calibrated.txt` | `VERDICT: FAIL` (one region, §5.2) |
| Pre-multiplied against Coverage (`--compare`, overlay must change) | `camera-check-blend-compare.txt` | `VERDICT: FAIL` |
| Pre-multiplied, fbalpha 0, Coverage model | `camera-check-blend-premultiplied-a0-coverage-model.txt` | `VERDICT: PASS` |
| Pre-multiplied, fbalpha 0, Pre-multiplied model | `camera-check-blend-premultiplied-a0-premultiplied-model.txt` | `VERDICT: FAIL` |
| swapped zpos (31 → 1, 41 → 0) | `camera-check-zpos-swapped-calibrated.txt` | `VERDICT: PASS` |
| NV12 overlay against the calibrated RGB colours | `camera-check-nv12-calibrated.txt` | `VERDICT: FAIL` (two regions, by 4.2 and 0.2, §7) |
| NV12 overlay, same as the 1:1 AR24 reference | `camera-check-nv12-vs-ref.txt` | `VERDICT: PASS` |

Nominal files, all `VERDICT: FAIL`: `camera-check-ref-1to1-nominal.txt`, `camera-check-upscale-4x-nominal.txt`, `camera-check-downscale-2x-nominal.txt`, `camera-check-downscale-8x-nominal.txt`, `camera-check-blend-premultiplied-nominal.txt`, `camera-check-blend-coverage-nominal.txt`, `camera-check-zpos-swapped-nominal.txt`, `camera-check-nv12-nominal.txt`.

In short (observed 2026-12-14): scaled overlays (4x up, 2x down, 8x down) are shown with the quadrant layout intact at the requested size and place; the 4x and 2x pictures are the same as the unscaled one within 0.4 RGB units. Swapped zpos puts the primary over the overlay. NV12 quadrants show the right colours, slightly darker than the same AR24 overlay. **Pre-multiplied and Coverage gave the same picture.** Both match the Coverage formula, and the fbalpha 0 test rules out the Pre-multiplied formula on screen (§5).

Tags used on this page:
- **observed (2026-12-14)**: seen in this session on the board, with the file that holds the output.
- **read from source**: from [`am62p-dss-source.md`](am62p-dss-source.md), [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md) or the doc comment of `crates/composition-drm/examples/plane_commit.rs`. Not re-read in the kernel for this page.
- **inferred**: a conclusion drawn from the above. Not seen directly.

Raw files are in `am62p-tidss-pictures-2026-12-14/` (§10). Every text file from the board went through `scripts/redact-board-log.sh`, which changed nothing. The boot id is written `<boot-id-1>` and the `mktemp` directory `/tmp/tidss-pic.XXXXXX`.

## 1. Versions and tools

| Item | Value |
| --- | --- |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, kernel `6.6.138-7.6.1` (`torizon-check.txt`, observed 2026-12-14). The same as the capabilities page |
| DRM device | `/dev/dri/card0`, `tidss` 1.0.0, mode `1024x600@59Hz`, connector 40, CRTC 38, running mode kept (no modeset) (`commit-*.txt`) |
| Repository commit | `ad5a1e3c019f` (main tip at the start, includes `plane_commit` `blend=` and `fbalpha=`), no local changes when the tools were built |
| Build | `scripts/cross-aarch64.sh -p composition-drm --example plane_commit --example props --example probe`. `toolchain: active, target: aarch64-unknown-linux-musl`; `file`: ELF 64-bit LSB executable, ARM aarch64, statically linked. `probe` was copied but not run |
| On the board | `plane_commit`, `props`, `probe` and `scripts/display-guard.sh` copied to a fresh `mktemp -d /tmp/tidss-pic.XXXXXX`, run as the ordinary lease user (group `video`). Removed at the end: `ls -d /tmp/tidss-pic.*` → `No such file or directory` (`torizon-check.txt`) |
| Camera | the leased camera's own server; raw 4608x2592 frames with its lens correction. Focus, exposure and white balance were **locked** (`calibrate_camera`: shutter 30.0 ms, gain 1.81) on the calibration picture before every case picture, and returned to automatic at the end. So all case pictures have the same exposure, unlike the capabilities page |
| Serial console | leased as a watch, but its bridge never connected during the turn (`unavailable: connecting ... timed out` at the start, in the middle and at the end). Nothing was sent to it. The reboot watch was therefore the boot id and `PROC_UPTIME` only (§2) |

## 2. Session, display state and restore (observed 2026-12-14)

1. **Before** (08:06:28Z, `torizon-check.txt`): `TORIZON UP`, `SYSTEMD running`, `REMOTEPROC remoteproc0 name 79000000.r5f state offline`, `PROC_UPTIME 32179.27`. `slint-fx-demo Up 26 minutes` (started 07:40:02Z, after the metrics item's session), `weston` and `display-manager` `inactive`.
2. **Stop** (`stop.txt`, verbatim):

   ```
   Mon Dec 14 08:08:27 UTC 2026
   detect exit 0
   slint-fx-demo
   docker stop exit 0
   running after stop: false
   /sys/class/drm/card0-LVDS-1 connected enabled On
   ```

   `display-guard.sh detect` printed no unit (nothing active), so nothing but the container was stopped. `display-guard.sh stop` was not run (the capabilities page ran it with an empty result; this session kept to `detect` and `docker stop`).
3. `props` with the container stopped (`props-stopped.txt`). Then the real commits, 08:08:54Z to 08:21:30Z (§3 to §7). Between commits the panel was black (`idle-between-commits-rectified.jpg`), so a coloured picture can only come from a commit that is being held.
4. **Restore** (`restore.txt`): `docker start slint-fx-demo` at 08:22:08Z, `docker start exit 0`, `running=true`, `weston` and `display-manager` `inactive`, `card0-LVDS-1 connected enabled On`. At 08:22:13Z the log said `Rendering at 1024x600`. A picture right then was still black (`after-restore-early-rectified.jpg`), as on the capabilities page; at 08:22:56Z (`Up 46 seconds`) the camera showed the slint shader demo (`after-restore-rectified.jpg`).
5. **After** (08:23:12Z, `torizon-check.txt`): `TORIZON UP`, same kernel, `SYSTEMD running`, R5F `offline`, `BOOT_ID <boot-id-1>`, equal to the id read before (checked on the board: `yes`), `PROC_UPTIME 33183.26` (up by 1004 s since the before check, which matches the 16 min 44 s between them: no reboot). `--boot-id-before` was not passed (capabilities page §2 step 5).

**Found but not changed (observed 2026-12-14):** with the container stopped, plane 41's `alpha` read **32768**, not the default 65535 (`props-stopped.txt`). Plane 41 was off, so nothing on screen showed it. Who left it is not known (the capabilities page read 65535 at 05:45Z; `plane_commit` restores what it reads at its start). Every overlay layer of this session therefore set `alpha=65535` explicitly. `plane_commit` put 32768 back at the end of each run, so `props-after-commits.txt` reads 32768 again: the board was left as found.

## 3. Method: pictures, perspective and calibration

### 3.1 Layout and commits

Every commit is `plane_commit --hold-ms N` with two layers:
- primary 31: XR24 1024x600 at 0,0, `zpos=0` (`zpos=1` in §6), `pattern=quadrants`: red top left, green top right, blue bottom left, white bottom right (as the capabilities page §9.1);
- overlay 41: `zpos=1` (`0` in §6), `alpha=65535`, `pattern=quadrants`, placed at **60,330** inside the primary's blue quadrant, as on the capabilities page. Its red, green and white quadrants are judged; its blue quadrant is blue on blue and is not.

The ssh session that runs `plane_commit` stays open from the host for the whole hold, and the picture is taken while it holds (capabilities page §9.3).

### 3.2 Perspective correction (different from the capabilities page)

With the camera locked and the primary quadrants alone on screen (`commit-calib.txt`, 08:08:54Z), lines were fitted to the panel's four edges and to the two quadrant boundaries in the raw frame. Their nine intersections (four corners, four edge midpoints, centre) give a least-squares homography from panel pixels to camera pixels; the nine points land within 2 panel pixels of their panel positions. The matrix and the points are in `rectify-geometry.json`. Every raw frame was then resampled to a 1024x600 panel image with that matrix (Pillow `Image.transform`, perspective, bilinear) on the host. This replaces the camera server's own correction used on the capabilities page, because the panel's bottom-right corner lies just below the camera frame: the bottom-right ~40 panel lines are black in the rectified pictures (the wedge at the lower right). The panel's top 560 lines are visible across the full width. The camera did not move during the session, so one matrix serves every picture.

The camera-check files therefore use `"rotation": 0` and `"panel": "full"`, and every `rect` is a panel pixel rectangle divided by 1024 and 600. The expect JSON files were written by a host helper kept outside the repository (no repository code was added); their content is the whole definition.

### 3.3 Calibration (§9.3 of the capabilities page)

Expected colours are the means of the primary's own quadrants in the **calibration picture** (`calib-rectified.jpg`, primary only, locked camera), measured over large inner rectangles: red **(232,1,0)**, green **(183,252,1)**, blue **(1,54,216)**, white **(244,245,241)**. Tolerance 50 (60 for the blend mixes, as the capabilities page §9.2). The nominal files use pure sRGB colours at tolerance 120, as the capabilities page did.

Unlike the capabilities page, the calibration picture is not the picture being judged, so the primary regions are a real check too (they pass in every picture with distance 0.4 to 2.8, except `primary-31-bl-blue-left`, see below).

Two known limits, both visible in every calibrated run:
- **The camera sees the lower-left part of the panel darker** (observed 2026-12-14): the opaque 1:1 overlay's quadrants at 60,330 measure red (210.7,3.3,0.6), green (141.0,238.2,1.4), white (223.0,224.0,217.7) (`camera-check-ref-1to1-calibrated.txt`), 21 to 44 away from the quadrant means; the narrow `primary-31-bl-blue-left` strip at the panel's left edge (x 12 to 46) measures about (0.8,36,178), distance about 42. The green's red channel, which the camera adds to pure green, changes most with the position (inferred: viewing angle and the camera's colour response, not the panel signal). The regions were chosen before the first judgement and were not moved afterwards.
- So each overlay case is also compared, region by region, with the **1:1 reference picture** (`ref-1to1-rectified.jpg`, commit `commit-ref-1to1.txt`: the same AR24 overlay, 400x240, not scaled, at the same place), with `--compare` and `"expect": "same"`, threshold 30 (`expect-vs-ref-400x240.json`). This is the position-matched form of the §9.3 calibration: the same panel colours, at the same panel place, seen by the same locked camera.

## 4. Scaled overlay 41 (observed 2026-12-14)

All three requests are inside the limits `TEST_ONLY` accepted on the capabilities page (§8: up to 16x up, 64x down). All were `TEST_ONLY ok`, `COMMIT ok`, and `STATE plane=41 fb=53 zpos=1 alpha=65535`.

Calibrated checks per picture: the three overlay quadrants must show red, green, white; `absent` checks find no blue in them; the primary must be blue just right of the overlay (`primary-31-blue-right-of-overlay`, from x = dst right + 8) and just above it (`primary-31-blue-above-overlay`, y 308 to dst top − 6). Together these pin the overlay's size and place: an unscaled 100x60 source would leave the green and white regions blue, and an overflowing one would cover the blue strips.

### 4.1 Upscale 4x: AR24 src 100x60 → dst 400x240 at 60,330

Commit `commit-upscale-4x.txt` (08:14:11Z, hold 60 s). Picture `upscale-4x-rectified.jpg`. `camera-check-upscale-4x-calibrated.txt`, verbatim:

```
PASS  primary-31-tl-red measured (231.7,  0.7,  0.5) expected (232.0,  1.0,  0.0) distance    0.6 tol  50.0
PASS  primary-31-tr-green measured (183.1,252.4,  0.8) expected (183.0,252.0,  1.0) distance    0.5 tol  50.0
PASS  primary-31-bl-blue-left measured (  0.9, 36.3,178.3) expected (  1.0, 54.0,216.0) distance   41.6 tol  50.0
PASS  primary-31-br-white measured (244.6,245.4,241.5) expected (244.0,245.0,241.0) distance    0.9 tol  50.0
PASS  overlay-41-tl-red measured (210.5,  3.6,  0.7) expected (232.0,  1.0,  0.0) distance   21.7 tol  50.0
PASS  overlay-41-tr-green measured (140.9,238.1,  1.5) expected (183.0,252.0,  1.0) distance   44.3 tol  50.0
PASS  overlay-41-br-white measured (222.8,223.8,217.4) expected (244.0,245.0,241.0) distance   38.2 tol  50.0
PASS  primary-31-blue-right-of-overlay measured (  1.1, 77.9,242.4) expected (  1.0, 54.0,216.0) distance   35.6 tol  50.0
PASS  primary-31-blue-above-overlay measured (  1.4, 64.6,233.2) expected (  1.0, 54.0,216.0) distance   20.2 tol  50.0
PASS  absent no-blue-in-overlay-41-tl-red colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-tr-green colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-br-white colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: PASS
```

`camera-check-upscale-4x-vs-ref.txt` (A = 1:1 reference, B = upscale), verbatim:

```
PASS  compare primary-31-tl-red want same    distance    0.2 threshold  30.0  A (231.9,  0.7,  0.4) B (231.7,  0.7,  0.5)
PASS  compare primary-31-tr-green want same    distance    0.2 threshold  30.0  A (183.2,252.3,  0.7) B (183.1,252.4,  0.8)
PASS  compare primary-31-bl-blue-left want same    distance    0.2 threshold  30.0  A (  0.8, 36.3,178.2) B (  0.9, 36.3,178.3)
PASS  compare primary-31-br-white want same    distance    0.2 threshold  30.0  A (244.7,245.5,241.6) B (244.6,245.4,241.5)
PASS  compare overlay-41-tl-red want same    distance    0.3 threshold  30.0  A (210.7,  3.3,  0.6) B (210.5,  3.6,  0.7)
PASS  compare overlay-41-tr-green want same    distance    0.2 threshold  30.0  A (141.0,238.2,  1.4) B (140.9,238.1,  1.5)
PASS  compare overlay-41-br-white want same    distance    0.4 threshold  30.0  A (223.0,224.0,217.7) B (222.8,223.8,217.4)
VERDICT: PASS
```

What it shows (observed 2026-12-14): the 100x60 buffer fills 400x240 at 60,330. Inside the quadrants the colours equal those of the unscaled overlay within 0.4. The quadrant edges are slightly soft in the picture, which fits a filtered upscale (inferred; the camera blur is of the same order).

**First attempt (kept):** `commit-upscale-4x-try1.txt` (08:13:02Z) is the same request with the same output, but no picture was taken. `plane_commit`'s output over ssh is block-buffered, so its `HOLD` line arrived only after the hold, and the host waited for it. From then on each picture was taken right after the commit started, and the black idle picture (§2 step 3) shows that a coloured picture cannot come from between commits.

### 4.2 Downscale 2x: AR24 src 800x480 → dst 400x240 at 60,330

Commit `commit-downscale-2x.txt` (08:16:01Z, hold 40 s). Picture `downscale-2x-rectified.jpg`. `camera-check-downscale-2x-calibrated.txt`, verbatim:

```
PASS  primary-31-tl-red measured (231.9,  0.8,  0.5) expected (232.0,  1.0,  0.0) distance    0.5 tol  50.0
PASS  primary-31-tr-green measured (183.1,252.3,  0.7) expected (183.0,252.0,  1.0) distance    0.4 tol  50.0
PASS  primary-31-bl-blue-left measured (  0.7, 36.2,177.9) expected (  1.0, 54.0,216.0) distance   42.1 tol  50.0
PASS  primary-31-br-white measured (244.7,245.5,241.6) expected (244.0,245.0,241.0) distance    1.0 tol  50.0
PASS  overlay-41-tl-red measured (210.8,  3.5,  0.8) expected (232.0,  1.0,  0.0) distance   21.4 tol  50.0
PASS  overlay-41-tr-green measured (141.0,238.1,  1.3) expected (183.0,252.0,  1.0) distance   44.2 tol  50.0
PASS  overlay-41-br-white measured (222.9,223.9,217.5) expected (244.0,245.0,241.0) distance   38.0 tol  50.0
PASS  primary-31-blue-right-of-overlay measured (  0.8, 78.2,242.2) expected (  1.0, 54.0,216.0) distance   35.7 tol  50.0
PASS  primary-31-blue-above-overlay measured (  1.3, 63.7,232.8) expected (  1.0, 54.0,216.0) distance   19.4 tol  50.0
PASS  absent no-blue-in-overlay-41-tl-red colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-tr-green colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-br-white colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: PASS
```

`camera-check-downscale-2x-vs-ref.txt`: every compare `want same`, overlay distances 0.3, 0.1, 0.3, then

```
VERDICT: PASS
```

What it shows (observed 2026-12-14): the 800x480 buffer is shown at 400x240 with the same colours as the unscaled overlay.

### 4.3 Stronger downscale 8x: AR24 src 1600x960 → dst 200x120 at 60,330

Commit `commit-downscale-8x.txt` (08:16:56Z, hold 40 s). 8x is above the 4x (5-tap) filter limit of the source study, so it needs decimation (read from source, capabilities page §8); `TEST_ONLY` had accepted up to 64x. Picture `downscale-8x-rectified.jpg`. Overlay quadrants are 100x60 on screen. `camera-check-downscale-8x-calibrated.txt`, verbatim:

```
PASS  primary-31-tl-red measured (233.4,  0.6,  0.4) expected (232.0,  1.0,  0.0) distance    1.5 tol  50.0
PASS  primary-31-tr-green measured (185.7,252.7,  0.6) expected (183.0,252.0,  1.0) distance    2.8 tol  50.0
PASS  primary-31-bl-blue-left measured (  0.9, 36.6,181.0) expected (  1.0, 54.0,216.0) distance   39.1 tol  50.0
PASS  primary-31-br-white measured (245.6,246.4,242.5) expected (244.0,245.0,241.0) distance    2.6 tol  50.0
PASS  overlay-41-tl-red measured (209.3,  2.8,  0.6) expected (232.0,  1.0,  0.0) distance   22.8 tol  50.0
FAIL  overlay-41-tr-green measured (120.5,226.5,  1.7) expected (183.0,252.0,  1.0) distance   67.5 tol  50.0
PASS  overlay-41-br-white measured (222.6,224.8,215.9) expected (244.0,245.0,241.0) distance   38.7 tol  50.0
PASS  primary-31-blue-right-of-overlay measured (  0.8, 62.8,230.8) expected (  1.0, 54.0,216.0) distance   17.2 tol  50.0
PASS  primary-31-blue-above-overlay measured (  1.5, 54.3,223.0) expected (  1.0, 54.0,216.0) distance    7.0 tol  50.0
PASS  absent no-blue-in-overlay-41-tl-red colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-tr-green colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-br-white colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: FAIL
```

What it shows (observed 2026-12-14): **the layout survives**: the overlay is 200x120 at 60,330 with its quadrants in order, no blue inside them, and blue around them. Red and white pass. The green quadrant is green, but its camera colour (120.5,226.5,1.7) is 67.5 away from the quadrant mean (tolerance 50), mostly in the red channel.
Why (inferred, not checked): at 8x the green quadrant sits at x 180 to 240, further into the panel's lower-left area than any green measured elsewhere, and the camera's red-in-green falls off strongly there (§3.3: 183 in the primary quadrant, 141 at x 300 to 420). No position-matched reference exists for that place, because the 1:1 overlay has red there. A colour change from decimation (mixing with the neighbouring quadrants) is not ruled out by this picture, but the absent-blue checks and the sharp edges in the picture do not point to it. The case stays `FAIL` as printed.

## 5. Pre-multiplied against Coverage, fbalpha 128 (observed 2026-12-14)

Requests: overlay 41 AR24 400x240 at 60,330 (1:1), `alpha=65535`, `pattern=quadrants`, `fbalpha=128` (every pixel's alpha byte 0x80; the colour bytes stay at 255, so the buffer is not premultiplied, read from source: `plane_commit` doc), with `blend=premultiplied` (`commit-blend-premultiplied.txt`, 08:17:39Z) and `blend=coverage` (`commit-blend-coverage.txt`, 08:19:17Z). Both `TEST_ONLY ok`, `COMMIT ok`. The kernel reported the mode set: `STATE plane=41 fb=53 zpos=1 alpha=65535 blend=0` (Pre-multiplied) and `... blend=1` (Coverage). Pictures `blend-premultiplied-rectified.jpg` and `blend-coverage-rectified.jpg`.

### 5.1 Prediction (inferred)

With a = 128/255, C the buffer colour and D the primary's blue below:
- Pre-multiplied: out = C + D·(1−a). Red over blue → about (255,0,127), green → (0,255,127), white → white (clipped).
- Coverage: out = C·a + D·(1−a). Red → (128,0,127), green → (0,128,127), white → (128,128,255).

So Pre-multiplied should be clearly brighter and more saturated, and white should stay white. The calibrated expectations apply the same formulas to the calibrated camera colours (a camera-space model, as the capabilities page §9.2 used for its 50 % mix): Pre-multiplied red (232,28,108), green (183,255,109), white (244,255,255); Coverage red (117,27,108), green (92,153,108), white (123,150,229). Tolerance 60.

### 5.2 Results

`camera-check-blend-premultiplied-calibrated.txt`, verbatim:

```
PASS  primary-31-tl-red measured (231.9,  0.6,  0.4) expected (232.0,  1.0,  0.0) distance    0.6 tol  60.0
PASS  primary-31-tr-green measured (183.2,252.3,  0.6) expected (183.0,252.0,  1.0) distance    0.5 tol  60.0
PASS  primary-31-bl-blue-left measured (  0.8, 35.8,178.2) expected (  1.0, 54.0,216.0) distance   41.9 tol  60.0
PASS  primary-31-br-white measured (244.9,245.6,241.7) expected (244.0,245.0,241.0) distance    1.3 tol  60.0
FAIL  overlay-41-tl-red-a128-over-blue measured ( 96.5, 21.0,103.2) expected (232.0, 28.0,108.0) distance  135.8 tol  60.0
FAIL  overlay-41-tr-green-a128-over-blue measured ( 31.9,138.5,136.2) expected (183.0,255.0,109.0) distance  192.7 tol  60.0
FAIL  overlay-41-br-white-a128-over-blue measured ( 90.3,132.7,219.8) expected (244.0,255.0,255.0) distance  199.5 tol  60.0
VERDICT: FAIL
```

`camera-check-blend-coverage-calibrated.txt`, verbatim:

```
PASS  primary-31-tl-red measured (232.0,  0.8,  0.5) expected (232.0,  1.0,  0.0) distance    0.5 tol  60.0
PASS  primary-31-tr-green measured (183.2,252.3,  0.7) expected (183.0,252.0,  1.0) distance    0.5 tol  60.0
PASS  primary-31-bl-blue-left measured (  0.9, 36.0,178.0) expected (  1.0, 54.0,216.0) distance   42.0 tol  60.0
PASS  primary-31-br-white measured (244.8,245.6,241.6) expected (244.0,245.0,241.0) distance    1.2 tol  60.0
PASS  overlay-41-tl-red-a128-over-blue measured ( 95.1, 20.5,102.2) expected (117.0, 27.0,108.0) distance   23.5 tol  60.0
FAIL  overlay-41-tr-green-a128-over-blue measured ( 31.9,137.4,134.8) expected ( 92.0,153.0,108.0) distance   67.6 tol  60.0
PASS  overlay-41-br-white-a128-over-blue measured ( 89.6,132.4,219.4) expected (123.0,150.0,229.0) distance   39.0 tol  60.0
VERDICT: FAIL
```

`camera-check-blend-compare.txt` (A = Pre-multiplied, B = Coverage; the overlay regions must change, the primary must not), verbatim:

```
PASS  compare primary-31-tl-red want same    distance    0.2 threshold  30.0  A (231.9,  0.6,  0.4) B (232.0,  0.8,  0.5)
PASS  compare primary-31-tr-green want same    distance    0.0 threshold  30.0  A (183.2,252.3,  0.6) B (183.2,252.3,  0.7)
PASS  compare primary-31-bl-blue-left want same    distance    0.3 threshold  30.0  A (  0.8, 35.8,178.2) B (  0.9, 36.0,178.0)
PASS  compare primary-31-br-white want same    distance    0.1 threshold  30.0  A (244.9,245.6,241.7) B (244.8,245.6,241.6)
FAIL  compare overlay-41-tl-red want changed distance    1.7 threshold  30.0  A ( 96.5, 21.0,103.2) B ( 95.1, 20.5,102.2)
FAIL  compare overlay-41-tr-green want changed distance    1.8 threshold  30.0  A ( 31.9,138.5,136.2) B ( 31.9,137.4,134.8)
FAIL  compare overlay-41-br-white want changed distance    0.9 threshold  30.0  A ( 90.3,132.7,219.8) B ( 89.6,132.4,219.4)
VERDICT: FAIL
```

**What it shows (observed 2026-12-14): Pre-multiplied and Coverage gave the same picture**, within 1.8 RGB units in every overlay region, although the kernel reported the two different `pixel blend mode` values. Both show purple, teal and light blue: dimmed buffer colours plus half the blue, i.e. the **Coverage** formula. The predicted direction (Pre-multiplied brighter, white staying white) was **not** seen. The Coverage file fails only in the green-over-blue region (67.6 against 60): the camera-space mean model does not fit this camera's green, as on the capabilities page §9.2, where the same mix passed with distance 36.5 under automatic exposure (inferred).

**First attempt (kept):** `commit-blend-coverage-try1.txt` (08:18:23Z) is the Coverage request with the same output (`blend=1`), but the camera server returned `the arbiter cannot be reached` three times during its hold, so no picture exists. The request was repeated at 08:19:17Z with the camera back. The camera was still locked (the same primary colours within 1 unit).

### 5.3 Extra check: fbalpha 0 with Pre-multiplied

To tell the two formulas apart without the camera-space model, the Pre-multiplied request was repeated with `fbalpha=0` (`commit-blend-premultiplied-a0.txt`, 08:21:30Z, `STATE ... blend=0`). Prediction (inferred): Pre-multiplied gives out = C + D, so red, green and white **over blue become magenta, cyan and white**. Coverage gives out = D, so **the overlay disappears**. Picture `blend-premultiplied-a0-rectified.jpg`: the overlay is not visible; the blue quadrant is uniform.

`camera-check-blend-premultiplied-a0-coverage-model.txt` (overlay regions must be the calibrated blue), verbatim:

```
PASS  primary-31-tl-red measured (231.9,  0.6,  0.4) expected (232.0,  1.0,  0.0) distance    0.6 tol  50.0
PASS  primary-31-tr-green measured (183.1,252.2,  0.6) expected (183.0,252.0,  1.0) distance    0.5 tol  50.0
PASS  primary-31-bl-blue-left measured (  0.8, 35.6,178.3) expected (  1.0, 54.0,216.0) distance   41.9 tol  50.0
PASS  primary-31-br-white measured (244.8,245.6,241.6) expected (244.0,245.0,241.0) distance    1.2 tol  50.0
PASS  overlay-41-tl-red-a0-over-blue measured (  1.0, 49.5,214.7) expected (  1.0, 54.0,216.0) distance    4.7 tol  50.0
PASS  overlay-41-tr-green-a0-over-blue measured (  1.1, 68.5,239.2) expected (  1.0, 54.0,216.0) distance   27.3 tol  50.0
PASS  overlay-41-br-white-a0-over-blue measured (  0.8, 55.5,220.7) expected (  1.0, 54.0,216.0) distance    4.9 tol  50.0
VERDICT: PASS
```

`camera-check-blend-premultiplied-a0-premultiplied-model.txt` (overlay regions must be the calibrated colour plus blue, clipped), last four lines verbatim:

```
FAIL  overlay-41-tl-red-a0-over-blue measured (  1.0, 49.5,214.7) expected (233.0, 55.0,216.0) distance  232.1 tol  50.0
FAIL  overlay-41-tr-green-a0-over-blue measured (  1.1, 68.5,239.2) expected (184.0,255.0,217.0) distance  262.2 tol  50.0
FAIL  overlay-41-br-white-a0-over-blue measured (  0.8, 55.5,220.7) expected (245.0,255.0,255.0) distance  317.2 tol  50.0
VERDICT: FAIL
```

**Observed (2026-12-14):** with `pixel blend mode` = Pre-multiplied (value 0, as the kernel reported), an AR24 buffer with alpha 0 and full colour bytes is invisible. The display applied the per-pixel alpha to the colour, which is what Coverage does. A Coverage request with fbalpha 0 was not made (its prediction is the same invisible overlay, so it would not have separated anything).

**Inferred:** on this board and kernel, switching `pixel blend mode` between Pre-multiplied and Coverage does not change what the panel shows; both behave as Coverage (straight alpha). The source study says Pre-multiplied sets `DISPC_VID_ATTRIBUTES` bit 28 and other modes clear it (read from source, [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md) §5). Whether the bit is not written on this path, not latched, or has no effect in this DSS is not known from these pictures. Default clients that hand premultiplied buffers to tidss in the default mode would then get their colour multiplied by alpha twice (darker edges and translucent areas) (inferred). See the open-issues text at the end.

## 6. Swapped zpos: primary 31 above overlay 41 (observed 2026-12-14)

Request (`commit-zpos-swapped.txt`, 08:20:02Z): primary 31 `zpos=1`, overlay 41 AR24 400x240 at 60,330, `zpos=0`, opaque. `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=31 fb=52 zpos=1 alpha=65535`, `STATE plane=41 fb=53 zpos=0 alpha=65535`: the overlay had a framebuffer and was enabled. Picture `zpos-swapped-rectified.jpg`. `camera-check-zpos-swapped-calibrated.txt`, verbatim:

```
PASS  primary-31-tl-red measured (231.9,  0.6,  0.4) expected (232.0,  1.0,  0.0) distance    0.5 tol  50.0
PASS  primary-31-tr-green measured (183.0,252.2,  0.6) expected (183.0,252.0,  1.0) distance    0.4 tol  50.0
PASS  primary-31-bl-blue-left measured (  0.8, 36.0,178.3) expected (  1.0, 54.0,216.0) distance   41.8 tol  50.0
PASS  primary-31-br-white measured (244.7,245.5,241.6) expected (244.0,245.0,241.0) distance    1.0 tol  50.0
PASS  primary-31-blue-over-overlay-41-tl measured (  0.9, 49.5,214.7) expected (  1.0, 54.0,216.0) distance    4.7 tol  50.0
PASS  primary-31-blue-over-overlay-41-tr measured (  1.1, 68.5,239.0) expected (  1.0, 54.0,216.0) distance   27.2 tol  50.0
PASS  primary-31-blue-over-overlay-41-br measured (  0.9, 55.9,220.7) expected (  1.0, 54.0,216.0) distance    5.1 tol  50.0
PASS  absent no-overlay-red-at-41-tl colour (232.0,  1.0,  0.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-overlay-green-at-41-tr colour (183.0,252.0,  1.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-overlay-white-at-41-br colour (244.0,245.0,241.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: PASS
```

What it shows (observed 2026-12-14): with zpos swapped, the primary covers the enabled overlay completely: no overlay colour is visible, and the primary's four quadrants are intact. So `zpos` orders the planes on screen in both directions, and the primary (XR24) is opaque when it is on top.

## 7. NV12 overlay (observed 2026-12-14)

Request (`commit-nv12.txt`, 08:20:47Z): overlay 41 **NV12** 400x240 at 60,330, `zpos=1`, `alpha=65535`, `pattern=quadrants`. `TEST_ONLY ok`, `COMMIT ok`. `plane_commit` writes the quadrants as BT.601 **limited-range** YCbCr: red (82,90,240), green (144,54,34), blue (41,240,110), white (235,128,128) (read from source: `plane_commit` doc comment). `plane_commit` does not set `COLOR_ENCODING` or `COLOR_RANGE`; at their defaults they read (`props-stopped.txt`, both planes): `COLOR_ENCODING ... = 0 (ITU-R BT.601 YCbCr)`, `COLOR_RANGE ... = 1 (YCbCr full range)`.

Prediction (inferred): the encoding matches, but the range does not: the limited-range data is read as full range. BT.601 full-range decoding of the values above gives red ≈ (239,15,15), green ≈ (12,237,13), blue ≈ (16,15,240), white (235,235,235): the same hues, slightly darker and less saturated, white at 235 instead of 255.

`camera-check-nv12-calibrated.txt`, verbatim:

```
PASS  primary-31-tl-red measured (232.1,  0.7,  0.4) expected (232.0,  1.0,  0.0) distance    0.6 tol  50.0
PASS  primary-31-tr-green measured (183.2,252.2,  0.6) expected (183.0,252.0,  1.0) distance    0.5 tol  50.0
PASS  primary-31-bl-blue-left measured (  0.8, 36.2,177.9) expected (  1.0, 54.0,216.0) distance   42.1 tol  50.0
PASS  primary-31-br-white measured (244.8,245.6,241.6) expected (244.0,245.0,241.0) distance    1.1 tol  50.0
PASS  overlay-41-tl-red measured (203.4,  9.2,  0.8) expected (232.0,  1.0,  0.0) distance   29.8 tol  50.0
FAIL  overlay-41-tr-green measured (133.0,231.3,  1.3) expected (183.0,252.0,  1.0) distance   54.2 tol  50.0
FAIL  overlay-41-br-white measured (215.8,216.2,211.1) expected (244.0,245.0,241.0) distance   50.2 tol  50.0
PASS  primary-31-blue-right-of-overlay measured (  1.0, 77.7,242.5) expected (  1.0, 54.0,216.0) distance   35.6 tol  50.0
PASS  primary-31-blue-above-overlay measured (  1.3, 63.7,232.5) expected (  1.0, 54.0,216.0) distance   19.2 tol  50.0
PASS  absent no-blue-in-overlay-41-tl-red colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-tr-green colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-br-white colour (  1.0, 54.0,216.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: FAIL
```

`camera-check-nv12-vs-ref.txt` (A = 1:1 AR24 reference at the same place, B = NV12), verbatim:

```
PASS  compare primary-31-tl-red want same    distance    0.3 threshold  30.0  A (231.9,  0.7,  0.4) B (232.1,  0.7,  0.4)
PASS  compare primary-31-tr-green want same    distance    0.1 threshold  30.0  A (183.2,252.3,  0.7) B (183.2,252.2,  0.6)
PASS  compare primary-31-bl-blue-left want same    distance    0.4 threshold  30.0  A (  0.8, 36.3,178.2) B (  0.8, 36.2,177.9)
PASS  compare primary-31-br-white want same    distance    0.1 threshold  30.0  A (244.7,245.5,241.6) B (244.8,245.6,241.6)
PASS  compare overlay-41-tl-red want same    distance    9.4 threshold  30.0  A (210.7,  3.3,  0.6) B (203.4,  9.2,  0.8)
PASS  compare overlay-41-tr-green want same    distance   10.6 threshold  30.0  A (141.0,238.2,  1.4) B (133.0,231.3,  1.3)
PASS  compare overlay-41-br-white want same    distance   12.5 threshold  30.0  A (223.0,224.0,217.7) B (215.8,216.2,211.1)
VERDICT: PASS
```

What it shows (observed 2026-12-14): the NV12 overlay is shown with the right colour in each quadrant, at the right size and place. Compared with the same AR24 overlay at the same place, every quadrant is slightly darker (red 203 against 211, green 231 against 238, white 216 against 223), distance 9 to 13. Against the calibrated quadrant means (not position-matched), green and white miss tolerance 50 by 4.2 and 0.2, because the lower-left darkening (§3.3) and the NV12 darkening add up.
**Inferred:** the darker NV12 colours fit limited-range data shown with the default `COLOR_RANGE` full range (predicted about 8 % lower at the panel input; the camera's response compresses that to about 3 %). The BT.601 matrix itself looks right: the hues are correct and no colour cast appears. Other causes of a 3 % difference were not ruled out.

## 8. What this run did not observe

- YUYV or UYVY overlays (`plane_commit` makes only XR24, AR24 and NV12), NV12 on the primary plane on screen, and NV12 with `COLOR_RANGE` limited or `COLOR_ENCODING` BT.709 (`plane_commit` cannot set them).
- A scaled NV12 overlay, downscales above 8x (16x to 64x, accepted by `TEST_ONLY`), non-uniform scale factors, and upscales above 4x.
- Coverage with fbalpha 0, plane alpha combined with fbalpha, and an XRGB buffer under Coverage.
- Why Pre-multiplied looks like Coverage (§5.3): the `DISPC_VID_ATTRIBUTES` register was not read (no root, no debugfs used), and `drm.debug` was not touched.
- The panel's bottom-right ~40 lines (outside the camera frame).
- Any underflow, bandwidth limit or timing figure; DRM leases; a second CRTC.
- Live serial-console output: the console bridge did not connect during the turn (§1). That no reboot happened is shown by the boot id and `PROC_UPTIME` instead.

## 9. Hygiene checks (run 2026-12-14 on the host)

- `scripts/redact-board-log.sh`: every board text file went through it; it changed nothing.
- `scripts/check-no-board-secrets.sh -- docs/am62p-tidss-pictures-2026-12-14/`:

  ```
  check-no-board-secrets: clean (files)
  ```

- `scripts/check-no-farm-ids.sh` (all tracked files, with this page and the raw directory staged): `clean`, see below.
- `python3 -I scripts/strip-photo-meta.py` on every new JPEG: `CLEAN` for all 13 (no metadata was present: the rectified pictures were written by Pillow without EXIF). `sh scripts/check-photo-metadata.sh docs/am62p-tidss-pictures-2026-12-14/*.jpg`: exit 0, no `meta` lines.
- `scripts/check-md-links.sh` and `scripts/check-doc-tags.sh` on this page: see below.

Results, as printed:

```
check-no-board-secrets: clean (files)
check-no-farm-ids: clean
```

`scripts/check-no-board-secrets.sh -- docs/am62p-tidss-pictures-2026-12-14/ docs/am62p-tidss-pictures-2026-12-14.md` printed the first line (exit 0); `scripts/check-no-farm-ids.sh` printed the second (exit 0). `sh scripts/check-md-links.sh docs/am62p-tidss-pictures-2026-12-14.md` and `sh scripts/check-doc-tags.sh docs/am62p-tidss-pictures-2026-12-14.md` printed nothing and exited 0. `sh scripts/check-photo-metadata.sh docs/am62p-tidss-pictures-2026-12-14/*.jpg` exited 0.

## 10. Raw files

In `am62p-tidss-pictures-2026-12-14/`:

| File | What |
| --- | --- |
| `torizon-check.txt` | `am62p-torizon-check.sh` before and after, `docker ps`, the boot id comparison, the `/tmp` removal |
| `stop.txt`, `restore.txt` | the container stop and start records (§2) |
| `props-stopped.txt`, `props-after-commits.txt` | `props` with the container stopped, before and after the commits |
| `commit-*.txt` | each `plane_commit` run, with the board date first and `exit=` last; `-try1` are the first attempts of §4.1 and §5.2 |
| `*-rectified.jpg` | the perspective-corrected camera pictures (1024x600 panel pixels): `calib`, `ref-1to1`, `upscale-4x`, `downscale-2x`, `downscale-8x`, `blend-premultiplied`, `blend-coverage`, `blend-premultiplied-a0`, `zpos-swapped`, `nv12`, `idle-between-commits`, `after-restore-early`, `after-restore` |
| `rectify-geometry.json` | the homography and the nine fitted points (§3.2) |
| `expect-*.json` | the camera-check expectation files: `-nominal`, `-calibrated`, `expect-vs-ref-400x240.json`, `expect-blend-compare.json`, the two fbalpha 0 models |
| `camera-check-*.txt` | the camera-check outputs, each followed by an `exit=` line added by the host |

The raw camera frames (4608x2592, about 1.2 MB each) are not committed; they hold nothing that the rectified pictures and the geometry file do not.

## Ready-to-copy text (not edits)

These blocks are meant for the files named; this page does not edit them. Every row is observed on 2026-12-14 on the Verdin AM62P, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`, Linux `tidss` on `/dev/dri/card0`, A53, and cites this page. None is M3 evidence.

### For `docs/platform-capabilities.md` (TI AM62P section)

| Item | Value | Tag | Evidence |
| --- | --- | --- | --- |
| Scaled overlay on screen (Linux) | overlay 41 AR24 upscaled 4x (100x60 → 400x240) and downscaled 2x (800x480 → 400x240) shown at the requested size and place, colours equal to the unscaled overlay within 0.4 RGB units: camera-check `VERDICT: PASS`; downscale 8x (1600x960 → 200x120): layout intact, one colour region outside tolerance, `VERDICT: FAIL` | observed (2026-12-14), Linux `tidss`, camera | [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §4 |
| Blend modes on screen (Linux) | Pre-multiplied and Coverage give the same picture with an AR24 buffer at alpha 0x80 (within 1.8 RGB units; compare `VERDICT: FAIL`); both follow the Coverage formula, and alpha 0x00 under Pre-multiplied hides the overlay | observed (2026-12-14), Linux `tidss`, camera | [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §5 |
| zpos swapped on screen (Linux) | primary 31 at zpos 1 covers the enabled overlay 41 at zpos 0 completely: `VERDICT: PASS` | observed (2026-12-14), Linux `tidss`, camera | [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §6 |
| NV12 overlay on screen (Linux) | NV12 400x240 on overlay 41 shows the right quadrant colours, 9 to 13 RGB units darker than the same AR24 overlay (`VERDICT: PASS` against it); defaults `COLOR_ENCODING` BT.601, `COLOR_RANGE` full | observed (2026-12-14), Linux `tidss`, camera | [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §7 |

### For `docs/am62p-imx95-matrix.md` (section 1, AM62P column; sentences to append to each cell)

- **Formats:** An NV12 overlay (BT.601 limited-range data, plane defaults BT.601 / full range) was shown with the right quadrant colours, slightly darker than the same AR24 overlay (observed (2026-12-14), Linux `tidss`, camera, [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §7).
- **Scaling:** Scaled overlay-41 pictures: 4x upscale and 2x downscale shown correctly (camera-check PASS, same colours as unscaled); 8x downscale keeps the layout, one colour region outside tolerance (observed (2026-12-14), Linux `tidss`, camera, [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §4).
- **Blending / alpha:** Coverage on screen: Pre-multiplied and Coverage give the same picture, both following the Coverage formula (alpha 0 under Pre-multiplied hides the buffer) (observed (2026-12-14), Linux `tidss`, camera, [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §5).
- **Z-order:** The swapped order on screen: primary at zpos 1 covers the overlay at zpos 0 (observed (2026-12-14), Linux `tidss`, camera, [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §6).

The existing phrases "Coverage on screen: not observed." (Blending / alpha) and "The swapped order on screen: not observed." (Z-order), and "no scaled picture" (Scaling), would then be replaced by the sentences above.

### For `docs/open-issues.md` (new entry, if the maintainers want it)

> **AM62P `tidss`: `pixel blend mode` Pre-multiplied looks like Coverage on screen** (observed 2026-12-14, Linux `tidss`, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`). With an AR24 buffer whose colour bytes are not premultiplied, Pre-multiplied and Coverage gave the same camera picture at alpha 0x80, and alpha 0x00 under Pre-multiplied hid the overlay ([`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) §5). The source study says Pre-multiplied sets `DISPC_VID_ATTRIBUTES` bit 28. Open: read the register (or `drm.debug`) on the board in each mode; check whether a premultiplied client is shown too dark. Not M3 evidence; the R5F path was not used.
