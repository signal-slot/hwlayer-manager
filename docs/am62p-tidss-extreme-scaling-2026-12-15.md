# Verdin AM62P, A53 Linux (`tidss`) on Torizon: 16x upscale, 40x and 64x downscale on overlay plane 41, photographed, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page closes the gap that [`am62p-tidss-capabilities-2026-12-14.md`](am62p-tidss-capabilities-2026-12-14.md) §8 leaves open ("the capabilities page" below): `TEST_ONLY` accepted 16x upscale and 40x/64x downscale on overlay plane 41, but no scaled real commit at those factors was made. Here each factor was a real `plane_commit` commit, held on screen, photographed by the leased camera and judged with `scripts/camera-check.py`. The method is the one of [`am62p-tidss-pictures-2026-12-14.md`](am62p-tidss-pictures-2026-12-14.md) ("the pictures page" below), with one change: each scaled case has its own position-matched 1:1 reference at the same destination size (§3.3).
The session ran once on the leased board on 2026-12-15, board clock 07:16:42Z to 07:28:44Z (UTC).

**Nothing on this page counts toward any milestone (no M3 claim, and no M1 or M2 claim either).** The session used only the A53 Linux `tidss` path; the R5F stayed `offline` throughout.

**The boot chain was not changed.** The only display change was stopping the `slint-fx-demo` container and starting it again, as the capabilities page's §2 did. Nothing was installed, loaded or written on the board apart from the tools directory under `/tmp`, which was removed at the end. The U-Boot environment, eMMC, device-tree overlays and kernel modules were not touched, and the serial console was not used. The board kept one boot throughout (§2).

The verdicts (last line of each `camera-check` output, verbatim). The **vs-reference** compare is the main judgement for each scaled case (§3.3); the calibrated and nominal files are kept as the task asks:

| Case | File | Verdict |
| --- | --- | --- |
| 16x upscale (src 25x15 → dst 400x240), same as the 1:1 400x240 reference | `camera-check-upscale-16x-vs-ref.txt` | `VERDICT: PASS` |
| 16x upscale, calibrated colours | `camera-check-upscale-16x-calibrated.txt` | `VERDICT: FAIL` (overlay green only, 52.5 against 50; the 1:1 reference fails the same way, §4) |
| 16x upscale, nominal colours | `camera-check-upscale-16x-nominal.txt` | `VERDICT: FAIL` |
| 40x downscale (src 8000x4800 → dst 200x120), same as the 1:1 200x120 reference | `camera-check-downscale-40x-vs-ref.txt` | `VERDICT: PASS` |
| 40x downscale, calibrated colours | `camera-check-downscale-40x-calibrated.txt` | `VERDICT: FAIL` (overlay green only; the 1:1 reference fails the same way, §5) |
| 40x downscale, nominal colours | `camera-check-downscale-40x-nominal.txt` | `VERDICT: FAIL` |
| 64x downscale (src 6400x3840 → dst 100x60), same as the 1:1 100x60 reference | `camera-check-downscale-64x-vs-ref.txt` | `VERDICT: PASS` |
| 64x downscale, calibrated colours | `camera-check-downscale-64x-calibrated.txt` | `VERDICT: FAIL` (overlay green only; the 1:1 reference fails the same way, §6) |
| 64x downscale, nominal colours | `camera-check-downscale-64x-nominal.txt` | `VERDICT: FAIL` |
| 1:1 reference 400x240 / 200x120 / 100x60, calibrated | `camera-check-ref-*-calibrated.txt` | `VERDICT: FAIL` each (overlay green only, 52.9 / 87.5 / 99.8) |

In short (observed 2026-12-15): **16x up, 40x down and 64x down on overlay 41 all reach the screen, at the requested size and place, with the quadrant layout intact and the same colours as an unscaled overlay of the same size at the same place** (every overlay region within 1.4 RGB units of its reference). **No `SYNC LOST`, underflow or FIFO line appeared in `dmesg`** during any of the seven commits (§7.1). The DSS register dump could not run: `REGDUMP SKIP: neither devmem nor devmem2 found` (§7.2).

Tags used on this page:
- **observed (2026-12-15)**: seen in this session on the board, with the file that holds the output.
- **read from source**: from [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md), [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md), `scripts/am62p-dss-regdump-README.md` or the doc comment of `crates/composition-drm/examples/plane_commit.rs`. Not re-read in the kernel for this page.
- **inferred**: a conclusion drawn from the above. Not seen directly.
- **not measured**: not looked at in this session.

Raw files are in `am62p-tidss-extreme-scaling-2026-12-15/` (§10). Every text file from the board went through `scripts/redact-board-log.sh`, which changed nothing. The boot id is written `<boot-id-1>` and the `mktemp` directory `/tmp/tidss-xs.XXXXXX`.

## 1. Versions and tools

| Item | Value |
| --- | --- |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, kernel `6.6.138-7.6.1` (`torizon-check.txt`, observed 2026-12-15). The same as on the capabilities and pictures pages |
| DRM device | `/dev/dri/card0`, `tidss` 1.0.0, mode `1024x600@59Hz`, connector 40, CRTC 38, running mode kept (no modeset) (`commit-*.txt`) |
| Repository commit | `6c21dc69ca5f` (main tip at the start), no local changes when the tools were built |
| Build | `scripts/cross-aarch64.sh -p composition-drm --example plane_commit --example downscale_probe --example props`. `toolchain: rustup, target: aarch64-unknown-linux-musl, rustc 1.100.1`; `file`: ELF 64-bit LSB executable, ARM aarch64, statically linked. `downscale_probe` was copied but not run: `plane_commit --test-only-only` checked the exact requests instead (§3.1) |
| On the board | `plane_commit`, `downscale_probe`, `props` and `scripts/display-guard.sh` copied to a fresh `mktemp -d /tmp/tidss-xs.XXXXXX`, run as the ordinary lease user (group `video`, no root). Removed at the end: `ls -d /tmp/tidss-xs.*` → `No such file or directory` (`torizon-check.txt`) |
| Camera | the leased camera's own server; raw 4608x2592 frames with its lens correction. Focus, exposure and white balance were **locked** on the calibration picture (`calibrate_camera`: lens 2.63 dpt, shutter 31.3 ms, gain 2.00) and returned to automatic at the end. One camera position and one lock for every picture |
| Serial console | not used (not leased to this item) |

## 2. Session, display state and restore (observed 2026-12-15)

1. **Before** (07:16:42Z, `torizon-check.txt`): `TORIZON UP`, `SYSTEMD running`, `REMOTEPROC remoteproc0 name 79000000.r5f state offline`, `BOOT_ID <boot-id-1>`, `PROC_UPTIME 508.71` (the board had booted about 8 minutes earlier, before this item's lease). `slint-fx-demo Up 7 minutes`, `weston` and `display-manager` `inactive`, `card0-LVDS-1` connected and enabled. The camera showed the slint shader demo.
2. **Stop** (`stop.txt`, verbatim):

   ```
   Tue Dec 15 07:18:35 UTC 2026
   detect exit 0
   slint-fx-demo
   docker stop exit 0
   running after stop: false
   /sys/class/drm/card0-LVDS-1 connected enabled On
   ```

   `display-guard.sh detect` printed no unit, so nothing but the container was stopped (as on the pictures page).
3. `props` with the container stopped (`props-stopped.txt`): plane 41 `alpha` 65535 and `zpos` 1, plane 31 `zpos` 0 (the 32768 the pictures page found on plane 41 was not there after this boot). `TEST_ONLY` sweep at 07:18:54Z (`test-only.txt`, §3.1). Real commits 07:19:47Z to 07:27:22Z (§3 to §6). Between commits the panel was black (`idle-between-commits-rectified.jpg`, 07:25:35Z), so a coloured picture can only come from a commit that is being held.
4. **Restore** (`restore.txt`): `docker start slint-fx-demo` at 07:27:50Z, `docker start exit 0`, `running=true`, `weston` and `display-manager` `inactive`, `card0-LVDS-1 connected enabled On`. The container log said `Rendering at 1024x600` at 07:27:51Z; at about 07:28:30Z the camera showed the slint shader demo again (`after-restore-rectified.jpg`). `props-after-commits.txt` is identical to `props-stopped.txt` (`diff`: no difference).
5. **After** (07:28:44Z, `torizon-check.txt`): `TORIZON UP`, same kernel, `SYSTEMD running`, R5F `offline`, `BOOT_ID <boot-id-1>`, equal to the id before, `PROC_UPTIME 1231.28` (up by 722.6 s since the before check, which matches the 12 min 2 s between them: no reboot). `--boot-id-before` was not passed (it is the reboot proof and fails on an equal id, capabilities page §2 step 5).

## 3. Method

### 3.1 Requests and the `TEST_ONLY` check

Every commit is `plane_commit --hold-ms N` with two layers:
- primary 31: XR24 1024x600 at 0,0, `zpos=0`, `pattern=quadrants` (red top left, green top right, blue bottom left, white bottom right);
- overlay 41: AR24, `zpos=1`, `alpha=65535`, `pattern=quadrants`, destination top-left at **60,330** inside the primary's blue quadrant, as on the pictures page. `plane_commit` uses the whole buffer as the source rectangle (read from source: `plane_commit` doc), so the source size is the buffer size.

Before the real commits, `plane_commit --test-only-only` sent each candidate (`test-only.txt`, observed 2026-12-15). All were `TEST_ONLY ok`:

| Source | Destination | Factor (h, v) | `TEST_ONLY` |
| --- | --- | --- | --- |
| 25x15 | 400x240 | 16x up, 16x up | ok |
| 4000x2400 | 100x60 | 40x, 40x down | ok |
| 2560x2560 | 64x64 | 40x, 40x down | ok |
| 4096x2560 | 64x40 | 64x, 64x down | ok |
| 4096x2400 | 64x37 | 64x, 64.9x down | ok |
| 6400x3840 | 100x60 | 64x, 64x down | ok |
| 8000x4800 | 200x120 | 40x, 40x down | ok |
| 1024x600 | 16x9 | 64x, 66.7x down | ok |

So `ADDFB2` took AR24 buffers up to 8000x4800 (about 147 MiB as a dumb buffer), wider than the 2560 the capabilities page had tried (observed 2026-12-15). The widest one that was not tried is not known. For the real commits the largest destinations were chosen, so camera-check can sample each overlay quadrant: **40x as 8000x4800 → 200x120** and **64x as 6400x3840 → 100x60**. The capabilities page's 1024x600 → 16x9 (64x) case would give 8x4-pixel quadrants, too small to judge with this camera, and was not committed.

The ssh session that runs `plane_commit` stays open from the host for the whole hold. For the 40x, 100x60-reference and 64x cases, `pgrep` on the board confirmed `plane_commit` was running a few seconds before the picture (07:24:59Z, 07:25:57Z, 07:26:45Z). The 400x240 reference, 16x and 200x120 pictures were taken within the first seconds of a 40 s to 45 s hold; with the black idle state between commits (§2 step 3), they can only show the held commit.

### 3.2 Perspective correction

The camera saw the panel at an angle, with its bottom-right corner just below the frame, as on the pictures page. With the camera locked and the primary quadrants alone on screen (`commit-calib.txt`, 07:19:47Z, picture `calib-rectified.jpg`), lines were fitted to the panel's four edges and the two quadrant boundaries in the raw frame (RMS 0.5 to 1.0 camera pixels per line). Their nine intersections give a least-squares homography from panel pixels to camera pixels; the nine points land within 2.2 panel pixels of their panel positions. The bottom edge was fitted on the blue quadrant only, and the bottom-right corner is extrapolated. The matrix, the points and the line RMS are in `rectify-geometry.json`. Every raw frame was resampled to a 1024x600 panel image with that matrix (Pillow, perspective, bilinear) on the host; the bottom-right wedge of about 40 lines is black in the rectified pictures because it is outside the camera frame. The camera did not move during the session, so one matrix serves every picture. Host helpers kept outside the repository did the fit, the resampling and the expect files; no repository code was added. The expect files' content is the whole definition.

The camera-check files therefore use `"rotation": 0` and `"panel": "full"`; every `rect` is a panel pixel rectangle divided by 1024 and 600.

### 3.3 Calibration and the position-matched references

Calibrated colours are the means of the primary's own quadrants in the calibration picture, over the inner rectangles x 40..470 / 550..990 and y 30..270 / 330..560 (330..530 for white): red **(225,15,7)**, green **(186,248,53)**, blue **(8,47,214)**, white **(243,247,247)** (observed 2026-12-15). Tolerance 50. The nominal files use pure sRGB colours at tolerance 120, as the earlier pages did.

Each overlay region is the inner 60 % of a quadrant of the destination rectangle. The red, green and white overlay quadrants are judged; the blue one is blue on blue and is not. The calibrated files also check the primary just right of the overlay (`primary-31-blue-right-of-overlay`, x from the overlay's right edge + 8 to + 40) and just above it (`primary-31-blue-above-overlay`, y 308 to the overlay top − 6), and `absent` checks find no blue inside the three overlay quadrants. Together these pin the overlay's size and place.

**The camera sees the lower-left part of the panel darker and with less red in the green** (observed 2026-12-14 on the pictures page §3.3, and again here): the overlay's green quadrant measures (139.5,237.7,30.0) at 400x240, (111.9,230.1,10.0) at 200x120 and (100.5,222.2,8.3) at 100x60, all **unscaled** (`camera-check-ref-*-calibrated.txt`), against (186,248,53) in the primary's green quadrant. The further left and lower the green sits, the further it is from the calibration colour. So every calibrated file fails on `overlay-41-tr-green`, the 1:1 references included, and the calibrated verdict cannot tell a scaling fault from the camera's position effect.

The main judgement is therefore the **vs-reference compare**: for each scaled case a 1:1 overlay of the **same destination size at the same place** was committed and photographed with the same locked camera (`ref-400x240`, `ref-200x120`, `ref-100x60`), and `camera-check --compare` asserts `"expect": "same"` (threshold 30) for the four primary regions and the three overlay regions (`expect-vs-ref-<W>x<H>.json`). This also settles the open point of the pictures page §4.3: its 8x picture's green FAIL at 200x120 matches the camera's effect at that place, since the unscaled 200x120 overlay fails the same region by more (87.5, `camera-check-ref-200x120-calibrated.txt`) (observed 2026-12-15).

## 4. 16x upscale: AR24 src 25x15 → dst 400x240 at 60,330 (observed 2026-12-15)

Commit `commit-upscale-16x.txt` (07:23:12Z, hold 45 s): `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=41 fb=53 zpos=1 alpha=65535`, `RECOVER ok`, `RESTORE ok`, `exit=0`. Picture `upscale-16x-rectified.jpg`. Factor 400/25 = 240/15 = 16.0 on both axes, the `upscale_limit` (read from source: capabilities page §8).

`camera-check-upscale-16x-vs-ref.txt` (A = 1:1 400x240 reference, B = 16x upscale), verbatim:

```
PASS  compare primary-31-tl-red want same    distance    1.8 threshold  30.0  A (225.2, 14.8,  7.2) B (223.7, 15.7,  7.5)
PASS  compare primary-31-tr-green want same    distance    1.1 threshold  30.0  A (184.9,247.6, 54.3) B (184.7,246.9, 55.1)
PASS  compare primary-31-bl-blue-left want same    distance    0.5 threshold  30.0  A (  0.7, 30.8,194.9) B (  1.0, 30.5,195.2)
PASS  compare primary-31-br-white want same    distance    0.4 threshold  30.0  A (243.0,246.9,247.3) B (243.3,247.2,247.5)
PASS  compare overlay-41-tl-red want same    distance    0.4 threshold  30.0  A (212.7, 11.4,  1.8) B (212.4, 11.6,  1.6)
PASS  compare overlay-41-tr-green want same    distance    1.4 threshold  30.0  A (139.5,237.7, 30.0) B (139.3,237.4, 31.4)
PASS  compare overlay-41-br-white want same    distance    0.4 threshold  30.0  A (220.0,229.1,230.7) B (219.9,229.0,230.3)
VERDICT: PASS
```

`camera-check-upscale-16x-calibrated.txt`, overlay and surround lines, verbatim (the four primary regions pass with distance 0.6 to 26.0):

```
PASS  overlay-41-tl-red measured (212.4, 11.6,  1.6) expected (225.0, 15.0,  7.0) distance   14.1 tol  50.0
FAIL  overlay-41-tr-green measured (139.3,237.4, 31.4) expected (186.0,248.0, 53.0) distance   52.5 tol  50.0
PASS  overlay-41-br-white measured (219.9,229.0,230.3) expected (243.0,247.0,247.0) distance   33.7 tol  50.0
PASS  primary-31-blue-right-of-overlay measured ( 23.0, 67.8,191.6) expected (  8.0, 47.0,214.0) distance   34.0 tol  50.0
PASS  primary-31-blue-above-overlay measured ( 10.6, 55.1,220.8) expected (  8.0, 47.0,214.0) distance   10.9 tol  50.0
PASS  absent no-blue-in-overlay-41-tl-red colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-tr-green colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-br-white colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: FAIL
```

The 1:1 reference's own calibrated file fails the same region with 52.9 (`camera-check-ref-400x240-calibrated.txt`).

What it shows (observed 2026-12-15): the 25x15 buffer fills 400x240 at 60,330; inside the quadrants the colours equal the unscaled overlay's within 1.4. The quadrant boundaries are **soft**, a blend roughly 20 to 30 panel pixels wide, clearly wider than the sharp edges of the 1:1 reference (compare `upscale-16x-rectified.jpg` with `ref-400x240-rectified.jpg`). That fits a filtered (FIR) upscale of 16 (inferred; the blur width was read by eye, not measured). The boundaries sit left of and above the destination centre, near x 252 and y 442: with an odd 25x15 buffer `plane_commit` gives the left and top quadrants 12 columns and 7 rows (inferred from the integer halving, not read in the code for this page), which scale to 192 and 112 pixels. The sampled regions lie inside each quadrant either way.

## 5. 40x downscale: AR24 src 8000x4800 → dst 200x120 at 60,330 (observed 2026-12-15)

Commit `commit-downscale-40x.txt` (07:24:47Z, hold 45 s): `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=41 fb=53 zpos=1 alpha=65535`, `RECOVER ok`, `RESTORE ok`, `exit=0`. Picture `downscale-40x-rectified.jpg` (taken at about 07:25:00Z, `plane_commit` confirmed running at 07:24:59Z). Factor 8000/200 = 4800/120 = 40.0 on both axes. Overlay quadrants are 100x60 on screen.

`camera-check-downscale-40x-vs-ref.txt` (A = 1:1 200x120 reference, B = 40x downscale), verbatim:

```
PASS  compare primary-31-tl-red want same    distance    1.2 threshold  30.0  A (224.6, 14.7,  7.1) B (223.6, 15.3,  7.1)
PASS  compare primary-31-tr-green want same    distance    1.0 threshold  30.0  A (185.1,247.7, 54.3) B (184.5,247.1, 54.8)
PASS  compare primary-31-bl-blue-left want same    distance    0.4 threshold  30.0  A (  0.9, 30.6,195.5) B (  0.9, 30.6,195.1)
PASS  compare primary-31-br-white want same    distance    0.2 threshold  30.0  A (243.4,247.2,247.6) B (243.3,247.1,247.5)
PASS  compare overlay-41-tl-red want same    distance    0.5 threshold  30.0  A (209.5, 10.2,  1.6) B (209.1, 10.6,  1.7)
PASS  compare overlay-41-tr-green want same    distance    1.1 threshold  30.0  A (111.9,230.1, 10.0) B (112.8,229.6, 10.3)
PASS  compare overlay-41-br-white want same    distance    0.4 threshold  30.0  A (220.1,229.7,230.9) B (220.3,230.0,230.9)
VERDICT: PASS
```

`camera-check-downscale-40x-calibrated.txt`, overlay and surround lines, verbatim:

```
PASS  overlay-41-tl-red measured (209.1, 10.6,  1.7) expected (225.0, 15.0,  7.0) distance   17.3 tol  50.0
FAIL  overlay-41-tr-green measured (112.8,229.6, 10.3) expected (186.0,248.0, 53.0) distance   86.8 tol  50.0
PASS  overlay-41-br-white measured (220.3,230.0,230.9) expected (243.0,247.0,247.0) distance   32.7 tol  50.0
PASS  primary-31-blue-right-of-overlay measured (  8.2, 54.1,225.0) expected (  8.0, 47.0,214.0) distance   13.1 tol  50.0
PASS  primary-31-blue-above-overlay measured (  2.7, 44.7,230.9) expected (  8.0, 47.0,214.0) distance   17.8 tol  50.0
PASS  absent no-blue-in-overlay-41-tl-red colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-tr-green colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-br-white colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: FAIL
```

The 1:1 200x120 reference fails the same region with 87.5 (`camera-check-ref-200x120-calibrated.txt`).

What it shows (observed 2026-12-15): the 8000x4800 buffer is shown at 200x120 at the right place, with sharp quadrant edges and the same colours as the unscaled 200x120 overlay within 1.1. The quadrant pattern has no fine detail, so the aliasing that decimation can cause (read from source: [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) §4, the FIR sees only every `xinc`-th pixel of every `yinc`-th line) **could not show** in this picture: decimation quality on detailed content is not measured.

## 6. 64x downscale: AR24 src 6400x3840 → dst 100x60 at 60,330 (observed 2026-12-15)

Commit `commit-downscale-64x.txt` (07:26:37Z, hold 45 s): `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=41 fb=53 zpos=1 alpha=65535`, `RECOVER ok`, `RESTORE ok`, `exit=0`. Picture `downscale-64x-rectified.jpg` (taken at about 07:26:46Z, `plane_commit` confirmed running at 07:26:45Z). Factor 6400/100 = 3840/60 = 64.0 on both axes. Overlay quadrants are 50x30 on screen; the sampled regions are the inner 30x18 pixels of each, small but well inside the quadrant given the 2.2-pixel geometry fit.

`camera-check-downscale-64x-vs-ref.txt` (A = 1:1 100x60 reference, B = 64x downscale), verbatim:

```
PASS  compare primary-31-tl-red want same    distance    0.9 threshold  30.0  A (224.8, 14.6,  6.6) B (223.9, 14.6,  6.8)
PASS  compare primary-31-tr-green want same    distance    1.6 threshold  30.0  A (185.3,248.0, 53.8) B (184.1,247.0, 54.2)
PASS  compare primary-31-bl-blue-left want same    distance    0.2 threshold  30.0  A (  1.0, 30.2,195.4) B (  1.1, 30.4,195.4)
PASS  compare primary-31-br-white want same    distance    0.3 threshold  30.0  A (243.5,247.4,247.6) B (243.3,247.2,247.5)
PASS  compare overlay-41-tl-red want same    distance    0.4 threshold  30.0  A (207.0,  9.6,  3.6) B (207.1, 10.1,  3.5)
PASS  compare overlay-41-tr-green want same    distance    0.7 threshold  30.0  A (100.5,222.2,  8.3) B ( 99.9,222.3,  8.3)
PASS  compare overlay-41-br-white want same    distance    1.2 threshold  30.0  A (214.7,225.0,225.4) B (213.9,224.6,224.6)
VERDICT: PASS
```

`camera-check-downscale-64x-calibrated.txt`, overlay and surround lines, verbatim:

```
PASS  overlay-41-tl-red measured (207.1, 10.1,  3.5) expected (225.0, 15.0,  7.0) distance   18.9 tol  50.0
FAIL  overlay-41-tr-green measured ( 99.9,222.3,  8.3) expected (186.0,248.0, 53.0) distance  100.4 tol  50.0
PASS  overlay-41-br-white measured (213.9,224.6,224.6) expected (243.0,247.0,247.0) distance   43.0 tol  50.0
PASS  primary-31-blue-right-of-overlay measured (  3.1, 45.6,231.3) expected (  8.0, 47.0,214.0) distance   18.0 tol  50.0
PASS  primary-31-blue-above-overlay measured (  1.6, 41.7,228.1) expected (  8.0, 47.0,214.0) distance   16.4 tol  50.0
PASS  absent no-blue-in-overlay-41-tl-red colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-tr-green colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-in-overlay-41-br-white colour (  8.0, 47.0,214.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: FAIL
```

The 1:1 100x60 reference fails the same region with 99.8 (`camera-check-ref-100x60-calibrated.txt`).

What it shows (observed 2026-12-15): the 6400x3840 buffer is shown at 100x60 at the right place, quadrants in order, colours equal to the unscaled 100x60 overlay within 1.2.
**Inferred** (arithmetic on the source study's formulas, [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) §4; the registers were not read): a 6400-wide RGB source is above `in_width_max_3tap_rgb = 2560`, so the plane uses the 3-tap limit of 2 and horizontal decimation `xinc = 32`, exactly `xinc_max`: 64x is at the edge of what the driver accepts horizontally on this path, with no margin. The 40x case would use `xinc = 10` or more by the same formulas.

## 7. SYNC_LOST, underflow and DSS IRQ status

### 7.1 dmesg (observed 2026-12-15)

`dmesg` was saved on the board before and after each of the seven commits, and at the start and end of the session. `dmesg-per-commit.txt` holds the new lines of each commit; `dmesg-session-new.txt` holds all 63 lines new between the start (07:18Z) and the end (07:27Z). They are only `wlan: ... START SCAN` / `SCAN COMPLETED` lines (57) and six `docker0`/`veth` lines from the container stop. **No `tidss` line, no `CRTC%u SYNC LOST` line, no `Plane%u underflow` line and no FIFO line appeared during the session** (`dmesg-grep.txt`: `grep -inE 'sync.?lost|underflow|fifo|tidss|dss|dispc'` over the new lines gives `matches: 0`; over the whole log it finds only the boot-time probe lines at 0.04 s to 1.8 s).

What this means (read from source: [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) §2 and §5): `tidss` enables VP SYNC_LOST and plane FIFO underflow interrupts from probe and logs each as one `dev_err_ratelimited` line (`CRTC%u SYNC LOST: (irq %llx)`, `Plane%u underflow (irq %llx)`), with no recovery action. **Inferred:** at 16x up, 40x down and 64x down on overlay 41 over a full-screen primary at 1024x600@59 Hz, the DSS raised neither event during the 45 s holds, nor at the commit or restore of any of the seven runs. The ratelimit cannot hide a whole burst: at least one line would have been printed.

### 7.2 DSS register dump (observed 2026-12-15)

`ssh <board> sh -s < scripts/am62p-dss-regdump.sh` as the lease user before the commits (07:17Z, `regdump-before-user.txt`), and `ssh <board> sudo -n sh -s < scripts/am62p-dss-regdump.sh` before and after the commits (07:17Z, 07:27Z, `regdump-before.txt`, `regdump-after.txt`), all printed, verbatim:

```
REGDUMP SKIP: neither devmem nor devmem2 found
```

The Torizon image has neither `devmem` nor `devmem2`, and nothing was installed (the item forbids persistent changes). `python3 -I scripts/am62p-dss-regs.py --irq regdump-after.txt` therefore has nothing to decode: `am62p-dss-regs: unknown input format`, exit 2 (`regdump-decode.txt`). **The DSS `VP_IRQSTATUS` (SYNC_LOST bit 4) was not measured.** The source study also notes that the script reads no plane IRQ register, so it could not show a plane underflow anyway, and that the driver clears the status bits as it reads them (read from source, [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) §3 and §6).

One read-only side figure (observed 2026-12-15, `proc-interrupts-dss.txt`): `/proc/interrupts` showed 37274 `tidss` interrupts (GICv3 62, all on CPU0) at 07:27Z, read once after the last commit. With no read before, it says nothing about errors (about 30 interrupts per second averaged over the 1220 s of uptime, which includes time before the panel was driven; not interpreted further).

> Later measurement (2026-12-16): `VP_IRQSTATUS` (SYNC_LOST bit 4, 0 in every dump, weak evidence), `FIRH`, `FIRV`, `PIXEL_INC`, `ROW_INC` and the `xinc`/`yinc` and tap choice were read during the 16x, 40x and 64x holds (observed 2026-12-16). See [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §6, §7, §8, §9 and §11.

## 8. What this run did not observe

- The DSS IRQ status registers (`REGDUMP SKIP`, §7.2), the scaling registers (`FIRH`, `FIRV`, `PIXEL_INC`, `ROW_INC`), and so the `xinc`/`yinc` and tap choice the driver made: **not measured**; §6's `xinc = 32` is inferred only.
- Decimation quality on detailed content (thin lines, text, moire): the quadrant pattern cannot show it (§5). **Not measured.**
- Non-uniform factors (for example 64x horizontally with 1x vertically), NV12 at these factors, downscale above 64x on either axis, and factors between 16x and 40x on the real screen.
- The largest buffer `ADDFB2` accepts: 8000x4800 AR24 was the largest tried (§3.1).
- Bandwidth or timing figures, and a second CRTC.
- The panel's bottom-right ~40 lines (outside the camera frame).
- The overlay-only (primary 31 off) and `tidss` re-bind cases: other items of the plan.

> Later measurement (2026-12-16): `VP_IRQSTATUS` (SYNC_LOST bit 4, 0 in every dump, weak evidence), `FIRH`, `FIRV`, `PIXEL_INC`, `ROW_INC` and the `xinc`/`yinc` and tap choice were read during the 16x, 40x and 64x holds (observed 2026-12-16). See [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §6, §7, §8, §9 and §11.

## 9. Hygiene checks (run 2026-12-15 on the host)

- `scripts/redact-board-log.sh`: every board text file went through it; it changed nothing.
- `python3 -I scripts/strip-photo-meta.py` on each of the 9 JPEGs: `CLEAN`. `sh scripts/check-photo-metadata.sh docs/am62p-tidss-extreme-scaling-2026-12-15/*.jpg`: exit 0, no `meta` lines.
- `sh scripts/check-no-board-secrets.sh -- docs/am62p-tidss-extreme-scaling-2026-12-15/ docs/am62p-tidss-extreme-scaling-2026-12-15.md`, printed:

  ```
  check-no-board-secrets: clean (files)
  ```

- `sh scripts/check-am62p-tidss-page.sh extreme-scaling docs/am62p-tidss-extreme-scaling-2026-12-15.md`, printed:

  ```
  PAGE-CHECK OK extreme-scaling
  ```

- `sh scripts/check-md-links.sh` and `sh scripts/check-doc-tags.sh` on this page: printed nothing, exit 0.

## 10. Raw files

In `am62p-tidss-extreme-scaling-2026-12-15/`:

| File | What |
| --- | --- |
| `torizon-check.txt` | `am62p-torizon-check.sh` before and after, the `/tmp` removal, `docker ps` at the end |
| `stop.txt`, `restore.txt` | the container stop and start records (§2) |
| `props-stopped.txt`, `props-after-commits.txt` | `props` with the container stopped, before and after the commits (identical) |
| `test-only.txt` | the `plane_commit --test-only-only` sweep (§3.1) |
| `commit-*.txt` | each `plane_commit` run, board date first and `exit=` last: `calib`, `ref-400x240`, `upscale-16x`, `ref-200x120`, `downscale-40x`, `ref-100x60`, `downscale-64x` |
| `*-rectified.jpg` | the perspective-corrected camera pictures (1024x600 panel pixels): the seven commits above, `idle-between-commits`, `after-restore` |
| `rectify-geometry.json` | the homography, the nine fitted points and the line RMS (§3.2) |
| `expect-*.json` | camera-check expectation files: `-calibrated`, `-nominal` per case, `expect-vs-ref-<W>x<H>.json` |
| `camera-check-*.txt` | camera-check outputs, each followed by an `exit=` line added by the host |
| `dmesg-per-commit.txt`, `dmesg-session-new.txt`, `dmesg-grep.txt` | the dmesg lines new during each commit and during the session, and the error grep (§7.1). The full boot log is not committed |
| `regdump-before-user.txt`, `regdump-before.txt`, `regdump-after.txt`, `regdump-decode.txt` | the register dump result and the decode attempt (§7.2) |
| `proc-interrupts-dss.txt` | the one `/proc/interrupts` read (§7.2) |

The raw camera frames (4608x2592, about 1.8 MB each) are not committed; they hold nothing that the rectified pictures and the geometry file do not.

## Draft rows (not applied)

These blocks are meant for the files named; this page does not edit them (plans #450 and #451 own `docs/platform-capabilities.md` and `docs/open-issues.md`). Every row is observed on 2026-12-15 on the Verdin AM62P, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`, Linux `tidss` on `/dev/dri/card0`, A53, unless tagged otherwise, and cites this page. None of it is milestone evidence (no M3 claim).

### For `docs/platform-capabilities.md` (TI AM62P section)

| Item | Value | Tag | Evidence |
| --- | --- | --- | --- |
| Extreme scaling on screen (Linux) | overlay 41 AR24, real commits held 45 s: 16x up (25x15 → 400x240), 40x down (8000x4800 → 200x120), 64x down (6400x3840 → 100x60) all shown at the requested size and place, colours equal to an unscaled overlay of the same size at the same place within 1.4 RGB units: camera-check vs-reference `VERDICT: PASS` for each. 16x up shows soft (filtered) quadrant edges | observed (2026-12-15), Linux `tidss`, camera | [`am62p-tidss-extreme-scaling-2026-12-15.md`](am62p-tidss-extreme-scaling-2026-12-15.md) §4 to §6 |
| SYNC_LOST / underflow at extreme scaling (Linux) | no `SYNC LOST`, `underflow` or FIFO line in `dmesg` during any of the seven commits (16x, 40x, 64x and their references) | observed (2026-12-15), Linux `tidss` | same page §7.1 |
| DSS IRQ status during scaling | not measured: `REGDUMP SKIP: neither devmem nor devmem2 found` on the Torizon image | not measured | same page §7.2 |
| Largest framebuffer accepted (Linux) | AR24 8000x4800 passed `ADDFB2` and `TEST_ONLY` on overlay 41 (largest tried; the upper limit is not known) | observed (2026-12-15), Linux `tidss` | same page §3.1 |

### For `docs/am62p-imx95-matrix.md` (Scaling row, AM62P column; sentences to append)

- **Scaling:** Extreme factors on screen: 16x up, 40x down and 64x down on overlay 41 shown at the right size and place with the same colours as an unscaled overlay at the same place (camera-check vs-reference PASS each); no SYNC_LOST or underflow line in `dmesg` (observed (2026-12-15), Linux `tidss`, camera, [`am62p-tidss-extreme-scaling-2026-12-15.md`](am62p-tidss-extreme-scaling-2026-12-15.md)). Decimation quality on detailed content is not measured; at 64x from a 6400-wide RGB source the driver is inferred to be at `xinc_max` = 32.

In that cell the words "(`TEST_ONLY` only, no scaled picture)" would then become "(`TEST_ONLY`; on screen see below)". The pictures page's own draft sentence for the same cell (4x up, 2x and 8x down) stays as it is; its 8x green-region FAIL is explained by this page's §3.3 (the unscaled 200x120 overlay fails the same region at the same place).

### For `docs/open-issues.md`

No new issue: the three factors worked on screen. Two follow-ups, if the maintainers want them as one entry:

> **AM62P `tidss` extreme scaling: register-level evidence and decimation quality still open** (observed 2026-12-15, Linux `tidss`, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`). 16x up, 40x and 64x down on overlay 41 were shown correctly with no SYNC_LOST/underflow line in `dmesg` ([`am62p-tidss-extreme-scaling-2026-12-15.md`](am62p-tidss-extreme-scaling-2026-12-15.md)). Open: (1) the Torizon image has no `devmem`/`devmem2`, so `scripts/am62p-dss-regdump.sh` prints `REGDUMP SKIP` and the VP IRQ status and the `xinc`/`yinc` actually programmed were not read; a read-only route that needs no install (or a debugfs view) is needed; (2) a detailed test pattern (one-pixel lines, text) at 40x and 64x to see decimation aliasing. Not milestone evidence; the R5F path was not used (no M3 claim).

## End of session: Torizon check

`sh scripts/am62p-torizon-check.sh <board>` at 07:28:44Z, after the container restart and the `/tmp` removal (`torizon-check.txt`), verbatim apart from the boot id placeholder:

```
DATE 2026-12-15T07:28:44Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  07:28:44 up 20 min,  1 user,  load average: 0.78, 0.39, 0.42
BOOT_ID <boot-id-1>
PROC_UPTIME 1231.28
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```
