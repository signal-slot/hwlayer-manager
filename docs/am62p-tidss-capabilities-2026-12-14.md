# Verdin AM62P, A53 Linux (`tidss`) display capabilities on Torizon, 2026-12-14

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page records what the Linux DRM driver `tidss` offers on the Toradex Verdin AM62P, under Torizon OS, on the A53 cores: the plane list, formats and modifiers, plane-to-CRTC binding, zpos, alpha and blend properties, and scaling limits. It ends with one real two-plane commit that the camera judged.
It fills the Linux-side cells that [`am62p-imx95-matrix.md`](am62p-imx95-matrix.md) and [`observed/am62p.md`](observed/am62p.md) marked `not observed` or `not recorded`.
The session ran once on the leased board on 2026-12-14, board clock 05:42:49Z to 05:55:56Z (UTC, in step with the host).

**Nothing on this page counts toward M3.** M3 is the AM62P R5F path (remoteproc, the R5F firmware, the M3-03 scenes), and this session used none of it. The R5F stayed `offline` throughout. **No hardware milestone (M1, M2 or M3) is claimed.**

**The boot chain was not changed.** The only display change was stopping the `slint-fx-demo` container and starting it again. That container is the board's display client; Weston and `display-manager` were `inactive` before, during and after the session (§2). The board kept one boot throughout (same boot id before and after, §2).

`scripts/am62p-torizon-check.sh` printed, before the session (05:42:49Z) and after it (05:55:56Z):

```
TORIZON UP
```

```
TORIZON UP
```

The verdicts of the two-plane commit (§9), as `scripts/camera-check.py` printed them:

```
camera-check commit A (opaque overlay, calibrated colours):  VERDICT: PASS
camera-check commit B (50 % plane alpha, compared with A):   VERDICT: PASS
```

(These are the last lines of `camera-check-commit-a-calibrated.txt` and `camera-check-commit-b-compare.txt`. The first attempts that printed `VERDICT: FAIL` are kept and explained in §9.3.)

Tags used on this page:
- **observed (2026-12-14)**: seen in this session on the board, with the file that holds the output.
- **read from source**: from [`am62p-dss-source.md`](am62p-dss-source.md) or [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md), which cite the Toradex 6.6 `tidss` files and lines. Not re-read for this page.
- **inferred**: a conclusion drawn from the above. Not seen directly.

Raw files are in `am62p-tidss-capabilities-2026-12-14/`. Every text file went through `scripts/redact-board-log.sh`, which changed nothing. `scripts/check-no-board-secrets.sh -- docs/am62p-tidss-capabilities-2026-12-14/` reports `clean (files)` and `scripts/check-no-farm-ids.sh` over every file reports `clean`. In `torizon-check.txt` the boot id is written `<boot-id-1>`.

## 1. Versions and tools

| Item | Value |
| --- | --- |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker (`torizon-check.txt`, observed 2026-12-14) |
| Kernel | `6.6.138-7.6.1` (observed 2026-12-14), the same as on 2026-12-13 and on the morning of 2026-12-14 |
| DRM device | `/dev/dri/card0`: `tidss` 1.0.0, date 20180215, "TI Keystone DSS". `/dev/dri/card1` is bound to `pvrsrvkm` (the GPU, `uevent`); it was not probed for KMS |
| Display | `card0-LVDS-1` connected, enabled, DPMS On, one mode `1024x600@59` (58.843 Hz, 51.2 MHz pixel clock, `harness-combos.txt`) |
| Repository commit | `d6ba42ec4db6` (main tip at the start), no local changes when the tools were built |
| Build | `scripts/cross-aarch64.sh` (no arguments: `probe` and `drm-harness`), then `scripts/cross-aarch64.sh -p composition-drm --example props --example scale_probe --example downscale_probe --example zpos_probe --example kms_sweep --example plane_commit`, then `--example downscale_ladder`. Toolchain route `active`, target `aarch64-unknown-linux-musl`, static. `file`: ELF 64-bit LSB executable, ARM aarch64, statically linked |
| On the board | All binaries and `scripts/display-guard.sh` were copied to a fresh `mktemp -d /tmp/tidss-cap.XXXXXX` directory, run as the ordinary lease user (no root needed: the user is in group `video`, and every tool became DRM master once the container had stopped), and the directory was removed at the end (`ls -d /tmp/tidss-cap.*`: no such file) |

## 2. Session, display state and restore (observed 2026-12-14)

1. **Before:** `am62p-torizon-check.sh` → `TORIZON UP`, `SYSTEMD running`, `REMOTEPROC remoteproc0 name 79000000.r5f state offline` (`torizon-check.txt`). `slint-fx-demo` was running (`restart=unless-stopped`); `tailscale` was up; `weston` and `display-manager` were `inactive`. The camera showed the slint shader demo on the panel. `props` and `probe --raw` were taken read-only while the container held card0 (`props-before.txt`, `probe-raw-before.txt`).
2. **Stop** (`stop.txt`, verbatim):

   ```
   Mon Dec 14 05:45:20 UTC 2026
   detect exit 0
   DISPLAY-GUARD none
   stop exit 0
   slint-fx-demo
   docker stop exit 0
   running after stop: false
   /sys/class/drm/card0-LVDS-1 connected enabled On
   ```

3. Probes and sweeps, 05:45:38Z to 05:47Z, `TEST_ONLY` only (§3 to §8). Then the real commits, 05:49:05Z to 05:54:40Z (§9).
4. **Restore** (`restore.txt`, verbatim):

   ```
   Mon Dec 14 05:54:50 UTC 2026
   DISPLAY-GUARD none
   restore exit 0
   slint-fx-demo
   docker start exit 0
   /slint-fx-demo running=true started=2026-12-14T05:54:51.415192054Z
   slint-fx-demo Up 5 seconds
   tailscale Up 7 hours
   inactive
   inactive
   enabled
   On
   ```

   The two `inactive` lines are `weston` and `display-manager`. About 30 s after the start, `docker ps` showed `slint-fx-demo Up 33 seconds` and its log said `Rendering at 1024x600`. The camera then showed the slint shader demo on the panel again (`after-restore-rectified.jpg`). A picture taken 5 s after the start was still black, because the application had not drawn its first frame yet.
5. **After:** `am62p-torizon-check.sh` → `TORIZON UP`, same kernel, `SYSTEMD running`, R5F `offline`, same boot id as before, `PROC_UPTIME 24347.82` (`torizon-check.txt`). The first end run was given `--boot-id-before` by mistake. That option is the reboot proof, so an equal boot id makes it print `TORIZON NOT-UP same boot id, no reboot happened`, which here confirms that no reboot happened. The plain run right after it printed `TORIZON UP`. Both outputs are in `torizon-check.txt`.

## 3. Plane list (observed 2026-12-14)

From `props` and `probe --raw` (`props-stopped.txt`, `probe-raw-stopped.txt`):

| Object | Id | Facts |
| --- | --- | --- |
| CRTC | 38 (index 0) | the only CRTC; active at 1024x600; properties `ACTIVE`, `MODE_ID`, `OUT_FENCE_PTR`, `VRR_ENABLED`, `CTM`, `GAMMA_LUT` (256 entries) |
| Encoder | 39 | possible CRTCs `0b1` |
| Connector | 40 `LVDS-1` | connected, one mode |
| Plane | 31 | `type` Primary, `possible_crtcs 0b1` (CRTC 38 only), attached to CRTC 38 before the session |
| Plane | 41 | `type` Overlay, `possible_crtcs 0b1` (CRTC 38 only), not attached before the session |

- **observed (2026-12-14):** the kernel exposes **2 planes in total** on card0: one primary and one overlay, **no cursor plane**. (The driver still reports the generic `cursor width/height 64`, a DRM default, but no plane has type Cursor.) `kms_sweep combos`: 1 plane and 2 planes accepted, `COMBO_MAX accepted_k=2` (`kms-combos.txt`). The harness `combos` scenario refused a third layer in the planner, `NoPlane { layer: 2, reasons: IN_USE }` (`harness-combos.txt`).
- **read from source:** one enabled DSS instance has 2 pipelines, the full `vid` and the lite `vidl1` ([`am62p-dss-source.md`](am62p-dss-source.md), rows "Planes per instance"). The second DSS instance is disabled on this board (observed 2026-11-30, [`m3-am62p-report.md`](m3-am62p-report.md) §Panel).
- **inferred:** plane 31 is the lite `vidl1` pipe and plane 41 is the full `vid` pipe. `.vid_order = {1, 0}` (read from source) says so, and §8 agrees: 31 refuses every scale factor and 41 scales.

## 4. Formats and modifiers (observed 2026-12-14)

- `IN_FORMATS` blob, identical on both planes: **29 formats, 1 modifier** (`0x0`, linear):
  `AR12 AB12 RA12 RG16 BG16 AR15 AB15 AR24 AB24 RA24 BA24 RG24 BG24 AR30 AB30 XR12 XB12 RX12 XR15 XB15 XR24 XB24 RX24 BX24 XR30 XB30 YUYV UYVY NV12` (`props-stopped.txt`).
- `kms_sweep modifiers`: all **58 of 58** listed (plane, format, linear) pairs passed `ADDFB2` and `TEST_ONLY` (`kms-modifiers.txt`).
- An unlisted modifier, `afbc-16x16` (`0x0800000000000001`) on XR24, was refused by `ADDFB2` with `EINVAL` on both planes, so `TEST_ONLY` was never reached (`kms-modifiers-afbc.txt`).
- `plane_commit --test-only-only`: NV12 and AR24 full screen on the primary, and XR24, AR24 and NV12 on the overlay, were all `TEST_ONLY ok` (`plane-commit-sweep.txt`). So the **primary (lite) plane also takes NV12 and YUYV/UYVY formats**, per its list, and NV12 at 1:1 on the primary passed the check.
- Plane colour properties on both planes: `COLOR_ENCODING` enum {BT.601=0, BT.709=1}, default BT.601; `COLOR_RANGE` enum {limited=0, full=1}, default full.
- **No `rotation` property on either plane**: `plane_commit` refused `rotation=180` before sending, with `plane 41 has no rotation property`. This matches "Rotation: no property" (read from source).

## 5. Plane-to-CRTC binding (observed 2026-12-14)

- Both planes have `possible_crtcs 0b1`: with one CRTC, each plane can go only on CRTC 38.
- The primary plane does not have to cover the CRTC. A primary-only request with a 256x256 buffer at 100,100 was `TEST_ONLY ok` (`pri-partial`). The harness case `1-layer-partial` (128x75 at 256,150) was accepted too.
- Partly off-screen overlays (`dst=-100,-100` and `dst=900,500`, 256x256 each) were `TEST_ONLY ok`. The harness cases `off-screen` and `partly-off-screen` were accepted.
- **read from source:** every plane may go on any CRTC, the primary type included ([`am62p-dss-source.md`](am62p-dss-source.md), row "Which planes on which CRTC"). That could not be exercised with one CRTC: **not observed**.

## 6. zpos (observed 2026-12-14)

- Property `zpos` on both planes, **mutable** (no immutable flag). The initial values are 31 → 0 and 41 → 1 (`props-stopped.txt`).
- The `drm` crate decodes a 0..1 range property as a boolean, so `props`, `probe` and `zpos_probe` print it as `bool` or `zpos fixed`. `zpos_probe` therefore skipped its cases (`zpos-probe.txt`), as noted on the libliftoff page of the same day. The range below is the kernel's answer to `TEST_ONLY` requests.
- `plane_commit --test-only-only`, primary XR24 1024x600 plus overlay AR24 256x256 at 100,100 (`plane-commit-sweep.txt`):

  | Case | zpos (31, 41) | TEST_ONLY |
  | --- | --- | --- |
  | normal | 0, 1 | ok |
  | swapped | 1, 0 | ok |
  | equal | 0, 0 | ok |
  | equal | 1, 1 | ok |
  | overlay out of range | 0, 2 | EINVAL |
  | primary out of range | 2, 1 | EINVAL |

- **observed:** the zpos range is **0..1 and writable on both planes**. 2 is refused on either plane, and an equal zpos is accepted.
- **read from source:** `drm_plane_create_zpos_property(plane, num_planes, 0, num_planes - 1)` and `normalize_zpos = true`. That explains the 0..1 range and why equal values are accepted (DRM breaks the tie by normalising).
- **not observed:** the picture of the swapped order (overlay below the primary). Only `TEST_ONLY` was sent for it.

## 7. Alpha and blend properties (observed 2026-12-14)

- `alpha`: mutable range **0..65535**, default 65535, on both planes. `TEST_ONLY ok` for 0, 32768 and 65535 on the overlay and for 32768 on the primary. 65536 was not sent, because the tool refused it before sending (`alpha 65536 is above 65535`).
- `pixel blend mode`: mutable enum **{Pre-multiplied=0, Coverage=1}**, default Pre-multiplied, on both planes. **No `None` value is offered.** The harness `combos` scenario sent `blend-premultiplied` and `blend-coverage` (overlay over a full-screen primary) and both were accepted by `TEST_ONLY`. `argb-opaque` was refused by the planner (`NoPlane { layer: 1, reasons: BLEND }`) and not sent (`harness-combos.txt`).
- The CRTC has no background-colour property.
- **observed with the camera:** plane alpha 32768 on the overlay gave a visible 50 % mix with the primary below it (§9.2).
- **read from source:** only 8 bits of `alpha` reach the hardware (`DISPC_VID_GLOBAL_ALPHA = alpha >> 8`). Pre-multiplied sets one attribute bit, and any other mode clears it.
- **not observed:** the Coverage mode on screen, and whether an XRGB buffer under Coverage is shown opaque (inferred hardware behaviour in the source study). Only Pre-multiplied (the default) was on screen in §9.

## 8. Scaling and size limits (observed 2026-12-14, `TEST_ONLY` only)

Tools: `scale_probe` (destination fixed, source shrinks), `downscale_probe` (source fixed at 1024x600, destination shrinks) and `downscale_ladder` (destination 64x64, source grows past the mode). In every request an overlay sits over a full-screen primary, and a primary is tested alone. Files: `scale-probe.txt`, `scale-probe-41-full.txt`, `scale-probe-41-small.txt`, `downscale-probe.txt`, `downscale-ladder.txt`.

**Plane 31 (primary):** every scaled request is refused with `EINVAL`. Upscale is refused from factor 1.0039 up, on h, v and both. Downscale 0.5, 0.75 and 0.9 is refused. Shrinking the destination of a 1024x600 source by ratio 1.0039 is refused too. `RESULT plane=31 ... max_upscale_h=1.0000 max_upscale_v=1.0000 max_upscale_both=1.0000 downscale=rejected`. **observed: the primary plane does not scale at all.**

**Plane 41 (overlay):**

| Test | Destination | Largest accepted | Smallest refused |
| --- | --- | --- | --- |
| upscale h | 512x300, 1024x600, 128x64 | 16.0000 | 16.0039 |
| upscale v | 128x64 | 16.0000 | 16.0039 |
| upscale v | 512x300 | 15.7891 (source 19.0005 lines) | 15.7930 (source 18.9958 lines) |
| upscale v | 1024x600 | 15.7891 (source 38.0010 lines) | 15.7930 (source 37.9916 lines) |
| downscale (scale_probe) | 512x300, 1024x600, 128x64 | 0.5 on h, v and both (only 0.5, 0.75, 0.9 tried) | none |
| shrink (downscale_probe), source 1024x600 | down to 16x600, 1024x9, 16x9 | ratio 64 (h), 66.67 (v), 66.67 (both) | none (the ladder ended at its top) |
| shrink (downscale_ladder), destination 64x64 | source up to 2560x64 and 64x2560 | 1/40 on w and h | none |

- **observed:** the overlay plane accepts **upscale up to 16x** per axis. A vertical upscale with a fractional source height is accepted only up to 15.79 with 300- and 600-line destinations.
- **observed:** `TEST_ONLY` accepts **downscale at every ratio tried**, up to 64x horizontally and 66.7x vertically from a 1024x600 source, and 40x with a 2560-wide or 2560-tall source.
- **observed:** a 2560-pixel-wide XR24 source on the overlay was accepted.
- **read from source:** `.upscale_limit = 16`; `.downscale_limit_5tap = 4` and `_3tap = 2`, with horizontal decimation (`xinc`) up to 32, so horizontal downscale is refused only beyond 128 (5-tap); vertical decimation (`yinc`) has no cap in the code read. The 64x horizontal acceptance fits that.
- **inferred:** the vertical limit below 16 comes from a whole-line source height, rounded down, against the 16x limit: 300 / 18 = 16.7 is refused, while 300 / 19 = 15.79 is accepted. This was not checked in the source.
- **not observed:** any scaled picture. No scaled real commit was made, so whether the hardware shows a 40x or 64x downscale correctly (decimation quality, bandwidth, underflow) is open.

**Minimum sizes:**
- **observed:** framebuffers smaller than **8 pixels** in either dimension are refused at `ADDFB2` with `EINVAL`. 1x1, 2x2, 4x4, 1x64, 2x64, 4x64, 64x1, 64x2 and 64x4 were refused; 8x8, 8x64 and 64x8 were accepted (`plane-commit-sweep.txt`). 8x8 on either plane at 1:1 was `TEST_ONLY ok`.
- **observed:** a source rectangle of 8x4 inside a larger buffer, upscaled 16x to 128x64, was accepted on the overlay (`scale-probe-41-small.txt`). Destinations down to 16x9 were accepted (`downscale-probe.txt`). No smaller destination was tried.
- **inferred:** the 8-pixel limit is the DRM mode-config minimum framebuffer size of `tidss`, not a plane check. It is not in the source studies.

## 9. Real two-plane commit, judged by the camera (observed 2026-12-14)

Tool: `plane_commit` (real commit, then hold, then a state read, recovery and restore of the properties it touched). The panel is 1024x600 and the camera looks at it at an angle.

### 9.1 Commit A: opaque primary and opaque overlay

Request (`commit-a2.txt`, 05:50:57Z):
- primary 31: XR24 1024x600 at 0,0, zpos 0, quadrants red (top left), green (top right), blue (bottom left), white (bottom right);
- overlay 41: AR24 400x240 at **60,330**, zpos 1, the same quadrant pattern, full alpha. The overlay sits inside the primary's blue quadrant, so its red, green and white quadrants contrast with the blue. Its blue quadrant is blue on blue and is not judged.

```
TEST_ONLY ok
COMMIT ok
HOLD ms=150000
STATE plane=31 fb=52 zpos=0 alpha=65535
STATE plane=41 fb=53 zpos=1 alpha=65535
CRTC active=1
RECOVER ok
RESTORE ok
VERDICT plane_commit: DONE
```

`commit-a.txt` (05:49:05Z) is the same request with a 90 s hold and the same output. The raw camera frames during it were looked at, but not kept. The picture was taken during `commit-a2`.

Picture: `commit-a-rectified.jpg`, made by the camera's own perspective correction with manual corners. The panel's bottom edge lies below the camera frame, so the corrected image covers the top 524 of 600 panel lines at 1:1 scale (1024x524). Regions are placed in that image and avoid a large glare spot of the room lamp on the upper left.

`camera-check-commit-a-calibrated.txt`, verbatim:

```
PASS  primary-31-tl-red measured (163.1, 57.2, 46.5) expected (163.0, 57.0, 47.0) distance    0.5 tol  50.0
PASS  primary-31-tr-green measured (142.4,232.3, 68.6) expected (142.0,232.0, 69.0) distance    0.6 tol  50.0
PASS  primary-31-bl-blue-left measured (  0.4, 55.9,182.9) expected ( 12.0, 61.0,206.0) distance   26.3 tol  50.0
PASS  primary-31-bl-blue-right measured ( 12.3, 61.2,206.3) expected ( 12.0, 61.0,206.0) distance    0.5 tol  50.0
PASS  primary-31-br-white measured (219.1,238.4,242.2) expected (219.0,238.0,242.0) distance    0.5 tol  50.0
PASS  overlay-41-tl-red measured (166.1, 64.7, 53.2) expected (163.0, 57.0, 47.0) distance   10.3 tol  50.0
PASS  overlay-41-tr-green measured (132.6,226.6,105.5) expected (142.0,232.0, 69.0) distance   38.1 tol  50.0
PASS  overlay-41-br-white measured (189.7,214.2,217.4) expected (219.0,238.0,242.0) distance   45.0 tol  50.0
PASS  absent no-blue-under-overlay-41-tl-red colour ( 12.0, 61.0,206.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-under-overlay-41-tr-green colour ( 12.0, 61.0,206.0) fraction 0.000 threshold 0.020 tol  50.0
PASS  absent no-blue-under-overlay-41-br-white colour ( 12.0, 61.0,206.0) fraction 0.000 threshold 0.020 tol  50.0
VERDICT: PASS
```

What it shows (observed 2026-12-14): both planes were on screen at once. The overlay's red, green and white quadrants appear where the primary is blue, with no blue left in them, and the primary's four quadrants are intact around the overlay. So the overlay (zpos 1) is above the primary (zpos 0) at the requested position.

### 9.2 Commit B: the same, with the overlay at 50 % plane alpha

Request (`commit-b.txt`, 05:53:39Z): as commit A, with `alpha=32768` on plane 41 (pixel blend mode left at its default, Pre-multiplied; the buffer's own alpha is 0xff).

```
TEST_ONLY ok
COMMIT ok
EXPECT phase=commit skipped reason=plane-alpha plane=41
HOLD ms=60000
STATE plane=31 fb=52 zpos=0 alpha=65535
STATE plane=41 fb=53 zpos=1 alpha=32768
CRTC active=1
RECOVER ok
RESTORE ok
VERDICT plane_commit: DONE
```

Picture: `commit-b-rectified.jpg`, same corners and camera position. It is judged against commit A with `--compare`. The primary regions must stay the same. The overlay regions must change, and they must come close to the mean of the camera's overlay colour and the camera's blue (a 50 % mix in camera space, tolerance 60). `camera-check-commit-b-compare.txt`, verbatim:

```
PASS  after:primary-31-tl-red measured (164.8, 57.9, 47.2) expected (163.0, 57.0, 47.0) distance    2.0 tol  60.0
PASS  after:primary-31-tr-green measured (138.1,235.6, 60.2) expected (142.0,232.0, 69.0) distance   10.3 tol  60.0
PASS  after:primary-31-bl-blue-left measured (  0.3, 56.4,185.2) expected ( 12.0, 61.0,206.0) distance   24.3 tol  60.0
PASS  after:primary-31-bl-blue-right measured (  9.7, 63.0,217.7) expected ( 12.0, 61.0,206.0) distance   12.1 tol  60.0
PASS  after:primary-31-br-white measured (220.7,239.6,243.0) expected (219.0,238.0,242.0) distance    2.6 tol  60.0
PASS  after:overlay-41-tl-red-half-over-blue measured ( 83.6, 64.1,111.8) expected ( 88.0, 59.0,126.0) distance   15.7 tol  60.0
PASS  after:overlay-41-tr-green-half-over-blue measured ( 82.7,163.0,169.7) expected ( 77.0,146.0,138.0) distance   36.5 tol  60.0
PASS  after:overlay-41-br-white-half-over-blue measured ( 66.0,128.6,218.5) expected (116.0,150.0,224.0) distance   54.7 tol  60.0
PASS  compare primary-31-tl-red want same    distance    2.0 threshold  30.0  A (163.1, 57.2, 46.5) B (164.8, 57.9, 47.2)
PASS  compare primary-31-tr-green want same    distance   10.0 threshold  30.0  A (142.4,232.3, 68.6) B (138.1,235.6, 60.2)
PASS  compare primary-31-bl-blue-left want same    distance    2.3 threshold  30.0  A (  0.4, 55.9,182.9) B (  0.3, 56.4,185.2)
PASS  compare primary-31-bl-blue-right want same    distance   11.8 threshold  30.0  A ( 12.3, 61.2,206.3) B (  9.7, 63.0,217.7)
PASS  compare primary-31-br-white want same    distance    2.1 threshold  30.0  A (219.1,238.4,242.2) B (220.7,239.6,243.0)
PASS  compare overlay-41-tl-red want changed distance  101.2 threshold  30.0  A (166.1, 64.7, 53.2) B ( 83.6, 64.1,111.8)
PASS  compare overlay-41-tr-green want changed distance  103.2 threshold  30.0  A (132.6,226.6,105.5) B ( 82.7,163.0,169.7)
PASS  compare overlay-41-br-white want changed distance  150.5 threshold  30.0  A (189.7,214.2,217.4) B ( 66.0,128.6,218.5)
VERDICT: PASS
```

What it shows (observed 2026-12-14): with plane alpha 32768, the overlay's quadrants became visible mixes with the primary's blue below them: purple, teal and light blue. The primary was unchanged.
The white-over-blue region passed with a small margin: distance 54.7 against a tolerance of 60. It is darker than the camera-space mean predicts, which is to be expected because the camera's response is not linear (inferred).

### 9.3 What went wrong first, and how the check was set up

- **A first attempt** (overlay at 312,180) was killed when the ssh session that launched it in the background closed. The process ended after `COMMIT ok`, before `HOLD`, and the panel then showed only black. Its log was overwritten by the next run. The overlay in it would also have been the same colour as the primary under each quadrant. So the overlay was moved to 60,330, and every later commit was run with the ssh session held open from the host.
- **Nominal colours fail.** With expected colours of pure sRGB (255,0,0) and so on, at tolerance 120, camera-check printed `VERDICT: FAIL` (`camera-check-commit-a-nominal.txt`, `expect-commit-a.json`): this camera shows green as about (142,232,69). As `scripts/camera-check-README.md` advises, the expected colours were then taken from the camera's view of the same panel colours. They are the means of the primary's own four quadrants in the commit A picture: red (163,57,47), green (142,232,69), blue (12,61,206), white (219,238,242).
  So the primary regions of commit A pass by construction. **The test is in the overlay regions:** the overlay colours must match the panel's pure colours as the camera sees them, and the `absent` checks must find no blue there. The tolerance is 50.
- **One region was moved.** The first calibrated run (`camera-check-commit-a-calibrated-run1.txt`, `VERDICT: FAIL`) failed only in `primary-31-bl-blue-left`, a strip at the bottom-left image edge (x 10 to 45, y 470 to 515), with distance 53.0. That strip is darker from vignetting. The region was moved to x 20 to 50, y 360 to 440, inside the same blue quadrant, and the run in §9.1 passed. No overlay region was changed. The JSON files kept are the final ones.
- The judgement covers only the top 524 lines of the panel. The overlay's bottom 46 lines (y 524 to 570) and the panel's last 76 lines were outside the camera frame.

## 10. What this run did not observe

- Any scaled picture, and Coverage blending on screen (§7, §8).
- The swapped zpos order on screen (§6).
- A second CRTC, a second DSS instance, or a plane moving between CRTCs (one CRTC on this board).
- DRM leases, commit-to-flip latency, vblank timing, underflow, and bandwidth limits.
- `drm.debug`: `/sys/module/drm/parameters/debug` is not readable by the lease user, and it was not changed.

## 11. Matrix cells moved by this page

In [`am62p-imx95-matrix.md`](am62p-imx95-matrix.md), section 1, AM62P column, the rows "Planes (count, type)", "Plane → CRTC", "Formats", "Scaling", "Blending / alpha", "Z-order" and "Rotation", and in section 3 the row "Weston on the board" (until now `not recorded`), gained a sentence tagged **observed (2026-12-14), Linux `tidss`**, citing this page. The existing R5F-side observations of 2026-11-30 and the source tags stay as they were. No other cell was changed.

## Rows for platform-capabilities (TI AM62P)

Ready to copy into the TI AM62P section of `docs/platform-capabilities.md` (item `pc-am62p-rows`). Every row is observed on 2026-12-14 on the Verdin AM62P, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`, Linux `tidss` on `/dev/dri/card0`, A53, and cites this page. None is M3 evidence.

| Item | Value | Tag | Evidence |
| --- | --- | --- | --- |
| Linux planes | 2 in total: plane 31 Primary, plane 41 Overlay; no cursor plane; one CRTC (38), one connector (`LVDS-1`, 1024x600) | observed (2026-12-14), Linux `tidss` | this page §3 |
| Plane → CRTC (Linux) | both planes `possible_crtcs 0b1`, CRTC 38 only; primary may be smaller than the CRTC; partly off-screen overlays accepted | observed (2026-12-14), Linux `tidss` | this page §5 |
| Formats (Linux) | the same 29 formats on both planes: AR12 AB12 RA12 RG16 BG16 AR15 AB15 AR24 AB24 RA24 BA24 RG24 BG24 AR30 AB30 XR12 XB12 RX12 XR15 XB15 XR24 XB24 RX24 BX24 XR30 XB30 YUYV UYVY NV12 | observed (2026-12-14), Linux `tidss` | this page §4 |
| Modifiers (Linux) | linear (0x0) only; all 58 listed pairs pass `ADDFB2` and `TEST_ONLY`; AFBC 16x16 refused at `ADDFB2` (`EINVAL`) | observed (2026-12-14), Linux `tidss` | this page §4 |
| zpos (Linux) | mutable on both planes, range 0..1 (2 refused `EINVAL`), initial 31 → 0, 41 → 1; swapped and equal values accepted by `TEST_ONLY` | observed (2026-12-14), Linux `tidss`, `TEST_ONLY` | this page §6 |
| Plane alpha (Linux) | `alpha` 0..65535, default 65535, both planes; 50 % on the overlay seen as a 50 % mix by the camera | observed (2026-12-14), Linux `tidss`, camera | this page §7, §9.2 |
| Blend modes (Linux) | `pixel blend mode` {Pre-multiplied=0, Coverage=1}, default Pre-multiplied, no None; both accepted by `TEST_ONLY` | observed (2026-12-14), Linux `tidss`, `TEST_ONLY` | this page §7 |
| Colour properties (Linux) | `COLOR_ENCODING` BT.601/BT.709 (default 601), `COLOR_RANGE` limited/full (default full); CRTC `GAMMA_LUT` 256, `CTM`; no background colour | observed (2026-12-14), Linux `tidss` | this page §3, §4, §7 |
| Rotation (Linux) | no `rotation` property on either plane | observed (2026-12-14), Linux `tidss` | this page §4 |
| Scaling, primary 31 (Linux) | none: every up- or downscale refused (`EINVAL`) | observed (2026-12-14), Linux `tidss`, `TEST_ONLY` | this page §8 |
| Scaling, overlay 41 (Linux) | upscale up to 16x per axis (15.79 vertically with 300- and 600-line destinations); downscale accepted up to 64x (h) and 66.7x (v) from 1024x600 and 40x from a 2560 source; no scaled picture checked | observed (2026-12-14), Linux `tidss`, `TEST_ONLY` | this page §8 |
| Minimum framebuffer (Linux) | 8x8: framebuffers below 8 pixels in width or height refused at `ADDFB2` | observed (2026-12-14), Linux `tidss` | this page §8 |
| Two planes on screen (Linux) | opaque XR24 primary plus AR24 overlay at 60,330, overlay above primary: camera-check `VERDICT: PASS`; with overlay alpha 32768: `VERDICT: PASS` | observed (2026-12-14), Linux `tidss`, camera | this page §9 |
| Display client on Torizon | `slint-fx-demo` container holds card0; Weston and `display-manager` inactive; stopping and starting the container is enough to free and return the display | observed (2026-12-14) | this page §2 |
