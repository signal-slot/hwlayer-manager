# Verdin AM62P, A53 Linux (`tidss`) on Torizon: DSS register dumps during overlay-only, 16x/40x/64x scaling and two-plane holds, 2026-12-16

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page fills in the DSS register readings that three 2026-12-15 pages left as "not measured": [`am62p-tidss-overlay-only-2026-12-15.md`](am62p-tidss-overlay-only-2026-12-15.md) ("the overlay-only page"), [`am62p-tidss-extreme-scaling-2026-12-15.md`](am62p-tidss-extreme-scaling-2026-12-15.md) ("the extreme-scaling page") and [`am62p-tidss-rebind-2026-12-15.md`](am62p-tidss-rebind-2026-12-15.md) ("the rebind page"). Each of those printed `REGDUMP SKIP: neither devmem nor devmem2 found`. `scripts/am62p-dss-regdump.sh` now has a read-only `python3-mmap` route. On the board it printed `# route: python3-mmap` for every dump (§1). The expected values come from [`am62p-dss-register-source-2026-12-16.md`](am62p-dss-register-source-2026-12-16.md) ("the source map").

The session ran on the leased board on 2026-12-16, on one boot. The board clock read 07:53:00Z to 08:05:47Z (UTC).

**Nothing on this page counts toward any milestone (no M3 claim, and no M1 or M2 claim either).** Only the A53 Linux `tidss` path was used. The R5F stayed `offline` throughout. No R5F image, no remoteproc and no reflash were used. `tidss` was not unbound, removed or reloaded.

**The boot chain was not changed, and no register was written.** The only display change was stopping the `slint-fx-demo` container and starting it again, as on the 2026-12-15 pages. The only things put on the board were `plane_commit`, `props` and `scripts/display-guard.sh` in a fresh `mktemp -d /tmp/tidss-rd.XXXXXX`, which was removed at the end. `ls -d /tmp/tidss-rd.*` then printed `No such file or directory` (`cleanup` part of `torizon-check.txt`). The register dump is a pipe into `sudo -n sh -s`. Its python program is inline and opens `/dev/mem` with `O_RDONLY` and `PROT_READ` only (`scripts/am62p-dss-regdump-README.md`). Nothing was copied for it.

In short (observed 2026-12-16, every value read twice about 1 s apart during the hold, the two reads identical in every case):

| Question left open on 2026-12-15 | Answer |
| --- | --- |
| Is the primary's pipe disabled in hardware when plane 31 is off? | **Yes.** `VID0 ATTRIBUTES` (the `vidl1` pipe of plane 31) bit 0 = 0 in both overlay-only holds (`0x1000004e`), and the overlay manager has only one layer enabled, the `vid` pipe of plane 41 (§4, §5) |
| Is the black around the overlay the default colour 0? | **The default colour is 0** (`OVR1 DEFAULT_COLOR` = `DEFAULT_COLOR2` = `0x00000000`) and no other layer is enabled. So the black is the overlay manager's default colour, which reads 0 (§4) |
| `xinc_max = 32` at 64x? | **Yes.** `PIXEL_INC` = 125 gives `xinc` = 32, and `ROW_INC` gives `yinc` = 32. FIR 2.0 on both axes, 3 vertical taps (§8) |
| 40x: `xinc`? | `xinc` = `yinc` = **20**, 3 taps, FIR 2.0. The extreme-scaling page's "`xinc = 10` or more" was a 5-tap estimate (§7) |
| 16x up | FIR `0x00020000` (1/16) on both axes, **5** vertical taps, no decimation (§6) |
| SYNC_LOST (VP_IRQSTATUS bit 4) | 0 in every dump. This is weak evidence, because the driver clears the register in its interrupt handler (§9) |

Tags used on this page:
- **observed (2026-12-16)**: read on the board in this session. The file that holds it is named.
- **read from source**: from the source map, `scripts/am62p-dss-regdump-README.md`, [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md), [`am62p-dss-irq-source.md`](am62p-dss-irq-source.md) or the doc comment of `crates/composition-drm/examples/plane_commit.rs`. Not re-read in the kernel for this page.
- **inferred**: a conclusion drawn from the above. Not seen directly.
- **not measured**: not looked at in this session.

The raw files are in `am62p-dss-regdump-2026-12-16/` (§12). Every board text file went through `scripts/redact-board-log.sh`. The only change it made was to replace the boot id with `<boot-id-1>`. The board is written `<board>`, and the `mktemp` directory `/tmp/tidss-rd.XXXXXX`.

Case letters on this page follow this item's list. The source map letters its cases differently: this page's A is the source map's F (two-plane), B is its A, C is its B, D is its C, E is its D and F is its E. This page's two-plane reference uses the overlay-only geometry (XR24 400x240 at 480,200), not the extreme-scaling references (AR24 at 60,330).

## 1. Versions, tools, route and DSS instance

| Item | Value | Tag |
| --- | --- | --- |
| Board | Toradex Verdin AM62P, Torizon OS 7.6.1+build.38 (scarthgap), variant Docker, kernel `6.6.138-7.6.1`. The same as on the 2026-12-15 pages (`torizon-check.txt`) | observed (2026-12-16) |
| DRM device | `/dev/dri/card0`, `tidss` 1.0.0, mode `1024x600@59Hz`, connector 40, CRTC 38. The running mode was kept (no modeset). Planes 31 `Primary` and 41 `Overlay` (`commit-*.txt`, `props-stopped.txt`) | observed (2026-12-16) |
| Repository commit | `b63c9091e41f` (main tip at the start), no local changes when the tools were built | observed (2026-12-16) |
| Build | `scripts/cross-aarch64.sh -p composition-drm --example plane_commit --example props`. It printed `toolchain: rustup, target: aarch64-unknown-linux-musl, rustc 1.100.1`. `file` reported ELF 64-bit LSB executable, ARM aarch64, statically linked | observed (2026-12-16) |
| On the board | the three files in `mktemp -d /tmp/tidss-rd.XXXXXX`. `plane_commit` and `props` ran as the lease user (group `video`, no root), the regdump under `sudo -n`. Removed at the end | observed (2026-12-16) |
| Camera | the leased camera's own server, `take_screenshot` with four fixed corners, output 1024x600, auto exposure. See §2 for what the pictures can and cannot show | observed (2026-12-16) |
| Serial console | not used (not leased to this item) | — |

**Route line.** Every dump on the right DSS instance starts with these two lines, verbatim (`regdump-*.txt`):

```
# am62p-dss-regdump (read-only; not run on a board until a report says so)
# route: python3-mmap
```

**Default bases: REGDUMP SKIP.** At idle (container running, 07:53Z), `ssh <board> sudo -n sh -s < scripts/am62p-dss-regdump.sh` with the script's default bases printed, verbatim (`regdump-idle-defaultbase.txt`):

```
REGDUMP SKIP: cannot read DSS registers through /dev/mem (python3 failed at the first read, status 135)
```

Status 135 is 128 + 7, `SIGBUS`. As the README warns, the defaults are the first DSS instance (`dss0`), which this board does not drive. This was the only `REGDUMP SKIP` line of the session.

**Which DSS instance.** Read only, on the board (observed 2026-12-16):
- `/proc/device-tree/bus@f0000/` has `dss@30200000` with `status` `disabled` and `dss@30220000` with `status` `okay`. Both list `reg-names` `common vidl1 vid ovr1 ovr2 vp1 vp2 common1`.
- The `reg` of `dss@30220000` gives `common` `0x30220000`, `vidl1` `0x30222000`, `vid` `0x30226000`, `ovr1` `0x30227000`, `ovr2` `0x30228000`, `vp1` `0x3022a000`, `vp2` `0x3022b000` and `common1` `0x30221000`. These are each default plus `0x20000`.
- `/proc/iomem` (under `sudo`) lists the same seven regions for `30220000.dss`.
- The boot log says `[drm] Initialized tidss 1.0.0 20180215 for 30220000.dss on minor 0`.

So every dump on this page ran as:

```
ssh <board> sudo -n env DSS_BASE_COMMON=0x30220000 DSS_BASE_VP0=0x3022a000 DSS_BASE_VP1=0x3022b000 \
  DSS_BASE_OVR0=0x30227000 DSS_BASE_OVR1=0x30228000 DSS_BASE_VID0=0x30222000 DSS_BASE_VID1=0x30226000 \
  sh -s < scripts/am62p-dss-regdump.sh
```

**SIZE_SCREEN check.** At idle `VP1 SIZE_SCREEN = 0x025703ff`, which is 1024x600, and `VP1 CONTROL = 0x00000341` (bit 0, enable, = 1). `VP0 SIZE_SCREEN = 0` and `VP0 CONTROL` bit 0 = 0 (`regdump-idle.txt`, observed 2026-12-16). The panel is on `vp2` (regdump `VP1`, overlay manager `OVR1`) of the second instance. This agrees with the source map §1 premise, which was inferred from the 2026-12-11 report.

## 2. Session, display state and restore (observed 2026-12-16)

1. **Before** (07:53:00Z, `torizon-check.txt`): `TORIZON UP`, `SYSTEMD running`, `REMOTEPROC remoteproc0 name 79000000.r5f state offline`, `BOOT_ID <boot-id-1>`, `PROC_UPTIME 4384.75`. `slint-fx-demo` was up. Idle regdump `regdump-idle.txt`.
2. **Stop** (`stop.txt`, verbatim):

   ```
   Wed Dec 16 07:54:36 UTC 2026
   detect exit 0
   slint-fx-demo
   docker stop exit 0
   running after stop: false
   /sys/class/drm/card0-LVDS-1 connected enabled On
   ```

   `display-guard.sh detect` printed no unit, so only the container was stopped. `props-stopped.txt`: plane 31 on CRTC 38 with fb 48 and `zpos` 0, plane 41 on no CRTC with `zpos` 1. Idle regdump with the container stopped: `regdump-idle-stopped.txt`.
3. **Per case**:
   - `plane_commit --hold-ms 45000` (60000 for case A) ran over one ssh session. `dmesg` was saved on the board just before and just after it.
   - About 4 s after the start, `pgrep -l plane_commit` showed it running. Then came the regdump (`-1`), a 1 s pause, the second regdump (`-2`) and `pgrep` again (`pgrep-*.txt`).
   - Then came one camera picture, which landed in the hold in every case (§2.1).
   - The panel showed plane 31's restored fb 48 between commits, which the camera sees as black, as on the 2026-12-15 pages.
4. **Restore** (`restore.txt`):
   - `docker start slint-fx-demo` at 08:04:49Z gave `docker start exit 0` and `running=true`.
   - `weston` and `display-manager` were `inactive`, as before, and `card0-LVDS-1` was `connected enabled On`.
   - The container log said `Rendering at 1024x600`, and the camera showed the shader demo again (`after-restore-rectified.jpg`, saved 08:05:41Z).
   - `props-after-commits.txt` is identical to `props-stopped.txt` (`diff`: no difference).
   - The regdump after the restore is `regdump-after-restore.txt`.
5. **After** (08:05:47Z, after the `/tmp` removal; quoted in the last section).
   - `BOOT_ID <boot-id-1>`, the same id as before, and `PROC_UPTIME 5150.95`.
   - Uptime rose by 766.2 s, which matches the 12 min 47 s between the two checks, so there was no reboot.

**Case A was run three times.**
- **Attempt 1** (07:54:57Z, hold 25 s): the camera tool's screen detection used up the hold, so no picture was taken. Its commit output and dumps are kept as `*-attempt1*`.
- **Attempt 2** (07:55:43Z, hold 60 s): the corners reused from an earlier detection were wrong, and the only frame of the held state is a `capture_debug` frame with drawn outlines, which is not committed. Its files are `*-attempt2*`.
- **Attempt 3** (07:57:24Z) is the one used on this page.

All three printed the same `COMMIT ok`/`RESTORE ok` lines, and their register dumps are identical to attempt 3's (`cmp`).

### 2.1 Pictures: what they show (observed 2026-12-16)

In this session the camera saw the panel at a steep angle. The panel's bottom edge and its far left lay outside the frame (compare `capture_debug`: corners at panel top left and top right, with the lower corners clipped at the frame edge). The four corners passed to `take_screenshot` are therefore the panel's top corners and two points on the frame's bottom edge. The "rectified" pictures are **not** geometrically true: the bottom of the panel is cut off and the lower part is stretched. They were not judged with `camera-check`. They are only meant to show that the held state is the intended one:

| Case | Picture | Taken (saved by) | Hold | What it shows |
| --- | --- | --- | --- | --- |
| A | `A-two-plane-rectified.jpg` | 07:57:50Z | 07:57:24Z + 60 s | primary quadrants (red, green, blue, white) with a smaller four-quadrant overlay across the centre |
| B | `B-overlay-only-400x240-rectified.jpg` | 07:59:07Z | 07:58:42Z + 45 s | one bright rectangle (overexposed by auto exposure, quadrant colours visible at its edges) on a dark panel. No primary quadrants |
| C | `C-overlay-only-fullscreen-rectified.jpg` | 08:00:19Z | 07:59:55Z + 45 s | full-screen quadrants, the same layout as the primary in A |
| D | `D-upscale-16x-rectified.jpg` | 08:01:30Z | 08:01:06Z + 45 s | primary quadrants and a 400x240 overlay in the blue quadrant with soft quadrant boundaries (FIR upscale), as on the extreme-scaling page §4 |
| E | `E-downscale-40x-rectified.jpg` | 08:02:41Z | 08:02:15Z + 45 s | primary quadrants and a small four-quadrant overlay near the left edge of the blue quadrant |
| F | `F-downscale-64x-rectified.jpg` | 08:03:52Z | 08:03:26Z + 45 s | as E, smaller again |
| — | `after-restore-rectified.jpg` | 08:05:41Z | — | the slint shader demo, back after the restore |

The times are when the picture file was saved on the host, a few seconds after the shot. Each lies inside its hold. The overlay in E and F is partly cut at the left of the picture, because the panel's far left lies outside the frame. The overlay positions are established by `OVR ATTRIBUTES`, not by the pictures.

## 3. Case A: two-plane reference, primary 31 full screen plus overlay 41 XR24 400x240 at 480,200 (observed 2026-12-16)

Request (`commit-A-two-plane.txt`): `plane_commit --hold-ms 60000 --layer plane=31,format=XR24,src=1024x600,dst=0,0,1024x600,zpos=0,pattern=quadrants --layer plane=41,format=XR24,src=400x240,dst=480,200,400x240,zpos=1,pattern=quadrants`. The output was `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=31 fb=52 zpos=0 alpha=65535`, `STATE plane=41 fb=53 zpos=1 alpha=65535`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` and `exit=0`. The two REGDUMP lines `regdump-A-two-plane-1.txt` and `-2.txt` (07:57:27Z to 07:57:31Z) are identical. The relevant lines, verbatim:

```
VP1 IRQSTATUS = 0x00000000
COMMON IRQSTATUS_RAW = 0x00000032
VID0 ATTRIBUTES = 0x1000004f
VID1 ATTRIBUTES = 0x1000004f
VID1 SIZE = 0x00ef018f
VID1 PICTURE_SIZE = 0x00ef018f
VID1 FIRH = 0x00200000
VID1 FIRV = 0x00200000
VID1 PIXEL_INC = 0x00000001
VID1 ROW_INC = 0x00000001
OVR1.L0 ATTRIBUTES = 0x00000003
OVR1.L1 ATTRIBUTES = 0x06407801
OVR1 DEFAULT_COLOR = 0x00000000
OVR1 DEFAULT_COLOR2 = 0x00000000
```

**Plane-41-to-pipe mapping (observed 2026-12-16).** `OVR1.L1 = 0x06407801` decodes as EN 1, CHANNELIN 0, POSX 480, POSY 200. That is plane 41's requested position. CHANNELIN 0 is hw plane 0 = `vid` = regdump `VID1` (read from source, regdump README "Plane numbering"). `VID1 PICTURE_SIZE`/`SIZE` = 400x240 matches plane 41's buffer. `OVR1.L0 = 0x00000003` decodes as EN 1, CHANNELIN 1 (`vidl1` = `VID0`) at 0,0, which is plane 31 with `VID0 PICTURE_SIZE` 1024x600. So **plane 41 = `vid` pipe (`VID1`), plane 31 = `vidl1` lite pipe (`VID0`)**. This was established on the board by matching the requested position and size against `OVR ATTRIBUTES` and `PICTURE_SIZE`, and it confirms the source map §1 mapping (there tagged inferred). Cases B to F give the same mapping with other positions and sizes.

| Register (pipe or layer) | Raw | Decoded | Tag |
| --- | --- | --- | --- |
| DISPC_VID_ATTRIBUTES, `VID0` (`vidl1`, plane 31) | `0x1000004f` | EN 1, FORMAT `0x27` (XRGB8888), H/V resize 0, bit 21 0, PREMULT (bit 28) 1 | observed (2026-12-16) |
| DISPC_VID_ATTRIBUTES, `VID1` (`vid`, plane 41) | `0x1000004f` | EN 1, FORMAT `0x27` (XRGB8888), H/V resize 0, bit 21 0 (not written: no scaling), PREMULT 1 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 0 | `0x00000003` | EN 1, CHANNELIN 1 (`vidl1`, plane 31), pos 0,0 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 1 | `0x06407801` | EN 1, CHANNELIN 0 (`vid`, plane 41), pos 480,200 | observed (2026-12-16) |
| OVR_DEFAULT_COLOR / `DEFAULT_COLOR2` (`OVR1`) | `0x00000000` / `0x00000000` | ARGB12121212 all 0: black, alpha 0 | observed (2026-12-16) |
| VP_IRQSTATUS (`VP1`) | `0x00000000` | SYNC_LOST (bit 4) 0, no bit set | observed (2026-12-16); weak, see §9 |
| COMMON IRQSTATUS_RAW | `0x00000032` | bits 1, 4, 5. Read as VP1, plane `vid`, plane `vidl1` summary bits | value observed (2026-12-16); bit names inferred (§9) |
| plane 41: PICTURE_SIZE / SIZE | `0x00ef018f` / `0x00ef018f` | 400x240 in, 400x240 out | observed (2026-12-16) |
| plane 41: FIRH / FIRV | `0x00200000` / `0x00200000` | 1.0. Not written in a 1:1 commit (resize bits 0): the reset or last value | value observed (2026-12-16); "not written" read from source |
| plane 41: PIXEL_INC / ROW_INC | `1` / `1` | `xinc` 1, `yinc` 1 (400-wide buffer) | observed (2026-12-16); `yinc` derived, inferred |
| plane 41: taps | — | none (no scaling) | read from source + observed bits |

Matches the source map §4.2-§4.4 for a 1:1 XR24 overlay: `VID1 ATTRIBUTES & 0x100803ff` = `0x1000004f`, `VID0` the same, OVR layer 0 = `0x00000003`, default colour 0.

## 4. Case B: overlay-only 400x240, `--off 31`, overlay 41 XR24 at 480,200 (observed 2026-12-16)

Request (`commit-B-overlay-only-400x240.txt`): `plane_commit --hold-ms 45000 --off 31 --layer plane=41,format=XR24,src=400x240,dst=480,200,400x240,pattern=quadrants`. This is the spec of the overlay-only page §3.1. The output was `LAYER plane=31 off`, `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=41 fb=52 zpos=1 alpha=65535`, `STATE plane=31 fb=0 zpos=0 alpha=65535`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` and `exit=0`. The two REGDUMP lines `regdump-B-overlay-only-400x240-1.txt`/`-2.txt` (07:58:44Z to 07:58:48Z) are identical. The relevant lines, verbatim:

```
VP1 IRQSTATUS = 0x00000000
COMMON IRQSTATUS_RAW = 0x00000032
VID0 ATTRIBUTES = 0x1000004e
VID1 ATTRIBUTES = 0x1000004f
VID1 SIZE = 0x00ef018f
VID1 PICTURE_SIZE = 0x00ef018f
VID1 FIRH = 0x00200000
VID1 FIRV = 0x00200000
VID1 PIXEL_INC = 0x00000001
VID1 ROW_INC = 0x00000001
OVR1.L0 ATTRIBUTES = 0x06407801
OVR1.L1 ATTRIBUTES = 0x06407800
OVR1 DEFAULT_COLOR = 0x00000000
OVR1 DEFAULT_COLOR2 = 0x00000000
```

| Register (pipe or layer) | Raw | Decoded | Tag |
| --- | --- | --- | --- |
| DISPC_VID_ATTRIBUTES, `VID0` (`vidl1`, plane 31) | `0x1000004e` | **EN 0**. FORMAT `0x27` and PREMULT 1 are left over from the last buffer | observed (2026-12-16) |
| DISPC_VID_ATTRIBUTES, `VID1` (`vid`, plane 41) | `0x1000004f` | EN 1, XRGB8888, no resize, PREMULT 1 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 0 | `0x06407801` | EN 1, CHANNELIN 0 (`vid`, plane 41), pos 480,200 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 1 | `0x06407800` | **EN 0**. CHANNELIN/pos stale from case A | observed (2026-12-16) |
| OVR_DEFAULT_COLOR / `DEFAULT_COLOR2` | `0x00000000` / `0x00000000` | black, alpha 0 | observed (2026-12-16) |
| VP_IRQSTATUS (`VP1`) | `0x00000000` | SYNC_LOST (bit 4) 0 | observed (2026-12-16); weak (§9) |
| COMMON IRQSTATUS_RAW | `0x00000032` | as case A | value observed; bit names inferred |
| plane 41: PICTURE_SIZE / SIZE | `0x00ef018f` / `0x00ef018f` | 400x240 → 400x240 | observed (2026-12-16) |
| plane 41: FIRH / FIRV | `0x00200000` / `0x00200000` | 1.0, not written (1:1) | value observed; "not written" read from source |
| plane 41: PIXEL_INC / ROW_INC | `1` / `1` | `xinc` 1, `yinc` 1 | observed; `yinc` inferred |
| plane 41: taps | — | none | — |

What it shows: with primary 31 off, **the primary's pipe is disabled in hardware** (`VID0` EN 0). Plane 41 moves to overlay layer 0 (zpos normalized to 0, as the source map §3.3 inferred). Layer 1 is disabled. **No layer but plane 41's is enabled, and the default colour is 0.** So the black around the overlay on the overlay-only page §4 is the overlay manager's default colour. Its register value is now observed as 0 (observed 2026-12-16 for the registers; that the 2026-12-15 picture had the same register state is inferred, since the request and kernel were the same). The source map §4.4 predicted exactly these values.

## 5. Case C: overlay-only full screen, `--off 31`, overlay 41 XR24 1024x600 (observed 2026-12-16)

Request (`commit-C-overlay-only-fullscreen.txt`): `plane_commit --hold-ms 45000 --off 31 --layer plane=41,format=XR24,src=1024x600,dst=0,0,1024x600,pattern=quadrants`. The output was `LAYER plane=31 off`, `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=41 fb=52 ...`, `STATE plane=31 fb=0 ...`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` and `exit=0`. The two REGDUMP lines `regdump-C-overlay-only-fullscreen-1.txt`/`-2.txt` (07:59:57Z to 08:00:01Z) are identical. The relevant lines, verbatim:

```
VP1 IRQSTATUS = 0x00000000
COMMON IRQSTATUS_RAW = 0x00000032
VID0 ATTRIBUTES = 0x1000004e
VID1 ATTRIBUTES = 0x1000004f
VID1 SIZE = 0x025703ff
VID1 PICTURE_SIZE = 0x025703ff
VID1 FIRH = 0x00200000
VID1 FIRV = 0x00200000
VID1 PIXEL_INC = 0x00000001
VID1 ROW_INC = 0x00000001
OVR1.L0 ATTRIBUTES = 0x00000001
OVR1.L1 ATTRIBUTES = 0x06407800
OVR1 DEFAULT_COLOR = 0x00000000
OVR1 DEFAULT_COLOR2 = 0x00000000
```

| Register (pipe or layer) | Raw | Decoded | Tag |
| --- | --- | --- | --- |
| DISPC_VID_ATTRIBUTES, `VID0` (plane 31) | `0x1000004e` | **EN 0** | observed (2026-12-16) |
| DISPC_VID_ATTRIBUTES, `VID1` (plane 41) | `0x1000004f` | EN 1, XRGB8888, no resize | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 0 | `0x00000001` | EN 1, CHANNELIN 0 (`vid`, plane 41), pos 0,0 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 1 | `0x06407800` | EN 0 (stale fields) | observed (2026-12-16) |
| OVR_DEFAULT_COLOR / `DEFAULT_COLOR2` | `0x00000000` / `0x00000000` | black, alpha 0 | observed (2026-12-16) |
| VP_IRQSTATUS (`VP1`) | `0x00000000` | SYNC_LOST 0 | observed; weak (§9) |
| COMMON IRQSTATUS_RAW | `0x00000032` | as case A | value observed; bit names inferred |
| plane 41: PICTURE_SIZE / SIZE | `0x025703ff` / `0x025703ff` | 1024x600 → 1024x600 | observed (2026-12-16) |
| plane 41: FIRH / FIRV | `0x00200000` / `0x00200000` | 1.0, not written | value observed; "not written" read from source |
| plane 41: PIXEL_INC / ROW_INC | `1` / `1` | `xinc` 1, `yinc` 1 | observed; `yinc` inferred |
| plane 41: taps | — | none | — |

What it shows: the full panel is scanned from the `vid` pipe alone, and the lite pipe is off. That is why the overlay-only page §5 found the picture indistinguishable from primary 31 showing the same buffer. It matches the source map §4.2/§4.4 (its case B) exactly.

## 6. Case D: 16x upscale, overlay 41 AR24 src 25x15 to dst 400x240 at 60,330, primary on (observed 2026-12-16)

Request (`commit-D-upscale-16x.txt`): `plane_commit --hold-ms 45000 --layer plane=31,format=XR24,src=1024x600,dst=0,0,1024x600,zpos=0,pattern=quadrants --layer plane=41,format=AR24,src=25x15,dst=60,330,400x240,zpos=1,alpha=65535,pattern=quadrants`. These are the extreme-scaling page §3.1 layers. The output was `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=31 fb=52 ...`, `STATE plane=41 fb=53 zpos=1 alpha=65535`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` and `exit=0`. The two REGDUMP lines `regdump-D-upscale-16x-1.txt`/`-2.txt` (08:01:08Z to 08:01:12Z) are identical. The relevant lines, verbatim:

```
VP1 IRQSTATUS = 0x00000000
COMMON IRQSTATUS_RAW = 0x00000032
VID0 ATTRIBUTES = 0x1000004f
VID1 ATTRIBUTES = 0x1020018f
VID1 SIZE = 0x00ef018f
VID1 PICTURE_SIZE = 0x000e0018
VID1 FIRH = 0x00020000
VID1 FIRV = 0x00020000
VID1 PIXEL_INC = 0x00000001
VID1 ROW_INC = 0x00000001
OVR1.L0 ATTRIBUTES = 0x00000003
OVR1.L1 ATTRIBUTES = 0x0a500f01
OVR1 DEFAULT_COLOR = 0x00000000
OVR1 DEFAULT_COLOR2 = 0x00000000
```

| Register (pipe or layer) | Raw | Decoded | Tag |
| --- | --- | --- | --- |
| DISPC_VID_ATTRIBUTES, `VID0` (plane 31) | `0x1000004f` | EN 1, XRGB8888, no resize | observed (2026-12-16) |
| DISPC_VID_ATTRIBUTES, `VID1` (plane 41) | `0x1020018f` | EN 1, FORMAT `0x07` (ARGB8888), **HRESIZE 1, VRESIZE 1, bit 21 (vertical 5 taps) 1**, PREMULT 1 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 0 | `0x00000003` | EN 1, CHANNELIN 1 (plane 31), pos 0,0 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 1 | `0x0a500f01` | EN 1, CHANNELIN 0 (plane 41), pos 60,330 | observed (2026-12-16) |
| OVR_DEFAULT_COLOR / `DEFAULT_COLOR2` | `0x00000000` / `0x00000000` | black, alpha 0 | observed (2026-12-16) |
| VP_IRQSTATUS (`VP1`) | `0x00000000` | SYNC_LOST 0 | observed; weak (§9) |
| COMMON IRQSTATUS_RAW | `0x00000032` | as case A | value observed; bit names inferred |
| plane 41: PICTURE_SIZE / SIZE | `0x000e0018` / `0x00ef018f` | 25x15 in → 400x240 out | observed (2026-12-16) |
| plane 41: FIRH / FIRV | `0x00020000` / `0x00020000` | 0x200000 × 25/400 = 1/16 on both axes, **exactly** the 16x `upscale_limit` | observed (2026-12-16); limit read from source |
| plane 41: PIXEL_INC / ROW_INC | `1` / `1` | `xinc` 1 (no decimation); `ROW_INC` 1 = `pixinc(1 + yinc*25 - 1*25, 4)` gives `yinc` 1 | observed; `yinc` derivation inferred (fb width 25, unpadded pitch) |
| plane 41: taps | — | **5 vertical taps** (bit 21 = 1; source 25 ≤ 1280) | observed bit (2026-12-16); rule read from source |

It matches the source map §4.2 (its case C) bit for bit.

## 7. Case E: 40x downscale, overlay 41 AR24 src 8000x4800 to dst 200x120 at 60,330 (observed 2026-12-16)

Request (`commit-E-downscale-40x.txt`): as D, with plane 41 `src=8000x4800,dst=60,330,200x120`. The output was `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=41 fb=53 zpos=1 alpha=65535`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` and `exit=0`. The two REGDUMP lines `regdump-E-downscale-40x-1.txt`/`-2.txt` (08:02:19Z to 08:02:23Z) are identical. The relevant lines, verbatim:

```
VP1 IRQSTATUS = 0x00000000
COMMON IRQSTATUS_RAW = 0x00000032
VID0 ATTRIBUTES = 0x1000004f
VID1 ATTRIBUTES = 0x1000018f
VID1 SIZE = 0x007700c7
VID1 PICTURE_SIZE = 0x00ef018f
VID1 FIRH = 0x00400000
VID1 FIRV = 0x00400000
VID1 PIXEL_INC = 0x0000004d
VID1 ROW_INC = 0x00094701
OVR1.L0 ATTRIBUTES = 0x00000003
OVR1.L1 ATTRIBUTES = 0x0a500f01
OVR1 DEFAULT_COLOR = 0x00000000
OVR1 DEFAULT_COLOR2 = 0x00000000
```

| Register (pipe or layer) | Raw | Decoded | Tag |
| --- | --- | --- | --- |
| DISPC_VID_ATTRIBUTES, `VID0` (plane 31) | `0x1000004f` | EN 1, XRGB8888 | observed (2026-12-16) |
| DISPC_VID_ATTRIBUTES, `VID1` (plane 41) | `0x1000018f` | EN 1, ARGB8888, HRESIZE 1, VRESIZE 1, **bit 21 = 0 (3 vertical taps)**, PREMULT 1 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 0 / 1 | `0x00000003` / `0x0a500f01` | plane 31 at 0,0 / plane 41 at 60,330, both EN 1 | observed (2026-12-16) |
| OVR_DEFAULT_COLOR / `DEFAULT_COLOR2` | `0x00000000` / `0x00000000` | black, alpha 0 | observed (2026-12-16) |
| VP_IRQSTATUS (`VP1`) | `0x00000000` | SYNC_LOST 0 | observed; weak (§9) |
| COMMON IRQSTATUS_RAW | `0x00000032` | as case A | value observed; bit names inferred |
| plane 41: PICTURE_SIZE / SIZE | `0x00ef018f` / `0x007700c7` | 400x240 after decimation → 200x120 | observed (2026-12-16) |
| plane 41: FIRH / FIRV | `0x00400000` / `0x00400000` | 2.0 on both axes, the 3-tap `downscale_limit` | observed (2026-12-16); limit read from source |
| plane 41: PIXEL_INC / ROW_INC | `77` / `608001` | `xinc` = 1 + (77-1)/4 = **20**. `ROW_INC` = `pixinc(1 + yinc*8000 - 20*400, 4)` gives `yinc` = **20** | `xinc` observed (exact); `yinc` inferred (assumes fb width 8000, unpadded pitch; consistent with PICTURE_SIZE 240 = 4800/20) |
| plane 41: taps | — | 3 vertical taps (source 8000 > 1280); 8000/20 = 400, 400/2 = 200 | observed bit; rule read from source |

Total factor 20 × 2.0 = 40 on both axes. It matches the source map §4.2 (its case D) exactly, including `ROW_INC` `0x00094701`, so the dumb buffer's pitch is unpadded (inferred).

## 8. Case F: 64x downscale, overlay 41 AR24 src 6400x3840 to dst 100x60 at 60,330 (observed 2026-12-16)

Request (`commit-F-downscale-64x.txt`): as D, with plane 41 `src=6400x3840,dst=60,330,100x60`. The output was `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=41 fb=53 ...`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` and `exit=0`. The two REGDUMP lines `regdump-F-downscale-64x-1.txt`/`-2.txt` (08:03:30Z to 08:03:35Z) are identical. The relevant lines, verbatim:

```
VP1 IRQSTATUS = 0x00000000
COMMON IRQSTATUS_RAW = 0x00000032
VID0 ATTRIBUTES = 0x1000004f
VID1 ATTRIBUTES = 0x1000018f
VID1 SIZE = 0x003b0063
VID1 PICTURE_SIZE = 0x007700c7
VID1 FIRH = 0x00400000
VID1 FIRV = 0x00400000
VID1 PIXEL_INC = 0x0000007d
VID1 ROW_INC = 0x000c1c01
OVR1.L0 ATTRIBUTES = 0x00000003
OVR1.L1 ATTRIBUTES = 0x0a500f01
OVR1 DEFAULT_COLOR = 0x00000000
OVR1 DEFAULT_COLOR2 = 0x00000000
```

| Register (pipe or layer) | Raw | Decoded | Tag |
| --- | --- | --- | --- |
| DISPC_VID_ATTRIBUTES, `VID0` (plane 31) | `0x1000004f` | EN 1, XRGB8888 | observed (2026-12-16) |
| DISPC_VID_ATTRIBUTES, `VID1` (plane 41) | `0x1000018f` | EN 1, ARGB8888, HRESIZE 1, VRESIZE 1, bit 21 = 0 (3 vertical taps), PREMULT 1 | observed (2026-12-16) |
| DISPC_OVR_ATTRIBUTES, `OVR1` layer 0 / 1 | `0x00000003` / `0x0a500f01` | plane 31 at 0,0 / plane 41 at 60,330, both EN 1 | observed (2026-12-16) |
| OVR_DEFAULT_COLOR / `DEFAULT_COLOR2` | `0x00000000` / `0x00000000` | black, alpha 0 | observed (2026-12-16) |
| VP_IRQSTATUS (`VP1`) | `0x00000000` | SYNC_LOST 0 | observed; weak (§9) |
| COMMON IRQSTATUS_RAW | `0x00000032` | as case A | value observed; bit names inferred |
| plane 41: PICTURE_SIZE / SIZE | `0x007700c7` / `0x003b0063` | 200x120 after decimation → 100x60 | observed (2026-12-16) |
| plane 41: FIRH / FIRV | `0x00400000` / `0x00400000` | 2.0 on both axes | observed (2026-12-16) |
| plane 41: PIXEL_INC / ROW_INC | `125` / `793601` | `xinc` = 1 + 124/4 = **32 = `xinc_max`**. `ROW_INC` gives `yinc` = **32** | `xinc` observed (exact); `yinc` inferred (fb width 6400, unpadded pitch; consistent with 3840/32 = 120) |
| plane 41: taps | — | 3 vertical taps (6400 > 1280) | observed bit; rule read from source |

What it shows: **`xinc` is exactly `xinc_max` = 32 at 64x.** `PIXEL_INC` 125 is the largest value with `xinc` ≤ 32 at 4 bytes per pixel. This confirms the extreme-scaling page §6 inference on the hardware (observed 2026-12-16). It matches the source map §4.2 (its case E) exactly. The source map's margin note (a 99-wide destination would be refused) was not tried here (not measured).

## 9. VP_IRQSTATUS, SYNC_LOST and the raw common status

**VP_IRQSTATUS.** `VP1 IRQSTATUS` (the port that drives the panel) and `VP0 IRQSTATUS` read `0x00000000` in all 20 dumps of the session: idle, holds A to F (attempts included) and after the restore (observed 2026-12-16). **SYNC_LOST (bit 4) was never seen set.** This is **weak evidence**: `tidss` reads and clears this register in its interrupt handler on every interrupt (`dispc_k3_read_and_clear_irqstatus`, read from source, regdump README "VP IRQSTATUS bits"). Even FRAMEDONE and VSYNC read 0, so the register mostly shows "nothing since the handler last ran" (inferred). A 0 does not prove that no sync loss happened during the hold. The stronger evidence is still `dmesg`: `tidss` logs SYNC_LOST and plane underflow as `dev_err_ratelimited` lines (read from source, [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md)).

**dmesg.** `dmesg-per-commit.txt` holds the lines new during each commit, and `dmesg-session-new.txt` the 82 lines new between the start (07:54Z) and the end (08:05Z): `wlan: ... SCAN` lines and the `docker0`/`veth` lines of the container stop and start. `dmesg-grep.txt`: `grep -inE 'sync.?lost|underflow|fifo|tidss|dss|dispc'` over the new lines gives **`matches: 0`** (observed 2026-12-16). Over the whole boot log the grep finds only the probe lines at 0.04 s to 1.76 s, including `[drm] Initialized tidss 1.0.0 20180215 for 30220000.dss on minor 0`. The full boot log is not committed.

**COMMON IRQSTATUS_RAW** (`DISPC_IRQSTATUS_RAW`, common `0x28`):
- Values (observed 2026-12-16): `0x00000022` at idle, both before the container stop (`regdump-idle.txt`) and after it (`regdump-idle-stopped.txt`). `0x00000032` in every dump from the first commit on (case A attempt 1, 07:54:57Z), including after the restore.
- tidss neither reads nor writes this register (read from source, regdump README), and `am62p-dss-regs.py` ignores the line.
- **Bit names, inferred:** the top-level `DISPC_IRQSTATUS` puts VP `n` at bit `n` and hw plane `m` at bit `4 + m` (read from source, [`am62p-dss-irq-source.md`](am62p-dss-irq-source.md)). Taking the raw register to use the same layout (inferred, TRM not read):
  - bit 1 = `vp2` (the panel's port);
  - bit 5 = hw plane 1 (`vidl1`, plane 31);
  - bit 4 = hw plane 0 (`vid`, plane 41), set from the first time plane 41 was used.
- **This bit 4 is not SYNC_LOST**: SYNC_LOST is bit 4 of the per-VP `VP_IRQSTATUS`, a different register.
- A plane's summary bit says only that some raw plane event is pending. The per-plane `DISPC_VID_IRQSTATUS(_RAW)` was not read (not measured).
- The `vidl1` bit 5 is set at idle too, while that plane scans out the demo with no underflow line in `dmesg`. So a set plane summary bit is inferred to be a normal, non-error event, not an underflow. That bit 4 means no underflow on plane 41 rests on `dmesg` (no `Plane%u underflow` line), not on this register.

`/proc/interrupts` showed 266286 `tidss` interrupts (GICv3 62, CPU0) after the commits (`proc-interrupts-after-commits.txt`, observed 2026-12-16). It was read once and is not interpreted further.

## 10. Idle baselines and the rebind page

**Idle, container running** (`regdump-idle.txt`, 07:53Z, observed 2026-12-16):
- `VP1` enabled at 1024x600, `VP0` off.
- `VID0` (`vidl1`, plane 31) `0x1000004f`, `PICTURE_SIZE` 1024x600, `PIXEL_INC`/`ROW_INC` 1.
- `VID1` (`vid`, plane 41) `ATTRIBUTES` `0x00000000` (disabled), `FIRH`/`FIRV` `0x00200000`.
- `OVR1` layer 0 `0x00000003` (plane 31 at 0,0, EN 1), layer 1 `0x00000000`.
- `DEFAULT_COLOR` 0, `VP1 IRQSTATUS` 0, `COMMON IRQSTATUS_RAW` `0x00000022`.

So the shader demo scans out from the lite pipe alone on overlay layer 0, and the `vid` pipe is unused. With the container stopped (`regdump-idle-stopped.txt`) the dump is identical: plane 31 still shows fb 48 after the stop. `regdump-idle-after-commits.txt` (container stopped, after F) and `regdump-after-restore.txt` (demo back) differ from the idle dumps in only three ways: `VID1 ATTRIBUTES` `0x1000018e` (EN 0, with F's format and resize bits left in place), F's `SIZE`/`PICTURE_SIZE`/`FIR*`/`*_INC` left over in `VID1`, and `OVR1.L1` `0x0a500f00` (EN 0, F's position left over). That is, `tidss` disables a plane by clearing only the enable bits and leaves every other field as the last commit wrote it (observed 2026-12-16; consistent with the source map §3.2 item 6 "stale fields").

**The rebind page.** The rebind itself was **not repeated** here. Unbinding `tidss` on this board oopsed and rebooted it on 2026-12-15 (the rebind page), and this item forbids an unbind. This page gives only the **idle baseline** above, which is the register state the rebind page could not read before its unbind (`REGDUMP SKIP`). The state after a rebind remains not measured.

## 11. Comparison with the 2026-12-15 inferences, and the gaps closed

| Page and section | What was inferred or not measured | Result here |
| --- | --- | --- |
| Overlay-only page §4 | the black outside the overlay is the default colour 0 (inferred) | `OVR1 DEFAULT_COLOR` = `DEFAULT_COLOR2` = 0, and only plane 41's layer is enabled (case B, §4). **Closed: observed 2026-12-16** |
| Overlay-only page §6, §7 ("not measured") | which pipes and overlay layers were enabled with 31 off; `DISPC_VID_ATTRIBUTES` bit 0 of the primary's pipe; `DISPC_OVR_ATTRIBUTES`; `DISPC_OVR_DEFAULT_COLOR`; IRQ status | `VID0` EN 0, `VID1` EN 1, `OVR1` layer 0 = plane 41, layer 1 EN 0, default colour 0, `VP1 IRQSTATUS` 0 (cases B, C, §4-§5). **Closed: observed 2026-12-16**; IRQ status weak (§9) |
| Overlay-only page "Draft rows" | "the primary's pipe was disabled in hardware is inferred" | **Observed 2026-12-16** (`VID0 ATTRIBUTES` `0x1000004e`) |
| Extreme-scaling page §6 | 64x: 3 taps, `xinc` = 32 = `xinc_max` (inferred) | `PIXEL_INC` 125 → `xinc` 32, bit 21 = 0 (3 taps), FIR 2.0 (case F, §8). **Closed: observed 2026-12-16** |
| Extreme-scaling page §6 | 40x: "`xinc = 10` or more" (inferred) | `xinc` = `yinc` = 20, 3 taps (case E, §7). Within "10 or more", but the 5-tap basis was wrong (source map §4.1). **Closed: observed 2026-12-16** |
| Extreme-scaling page §7.2, §8 ("not measured") | `VP_IRQSTATUS` (SYNC_LOST bit 4); `FIRH`, `FIRV`, `PIXEL_INC`, `ROW_INC`; `xinc`/`yinc` and tap choice | all read during the holds (cases D, E, F). SYNC_LOST 0 in every dump (weak, §9). **Closed: observed 2026-12-16** |
| Extreme-scaling page §4 | 16x is the `upscale_limit` (read from source) | FIR `0x00020000` = 1/16 exactly, 5 taps (case D, §6). **Observed 2026-12-16** |
| Rebind page | DSS registers not read (`REGDUMP SKIP`) | idle baseline only (§10). The rebind was not repeated. **Partly closed**: baseline observed 2026-12-16; post-rebind state not measured |

## 12. Raw files

In `am62p-dss-regdump-2026-12-16/`:

| File | What |
| --- | --- |
| `torizon-check.txt` | `am62p-torizon-check.sh` at the start and at the end, the `/tmp` removal and the container list at the end |
| `stop.txt`, `restore.txt` | the container stop and start records (§2) |
| `props-stopped.txt`, `props-after-commits.txt` | `props` with the container stopped, before and after the commits (identical) |
| `commit-<case>.txt` | each `plane_commit` run: board date first, `exit=` last. Cases `A-two-plane`, `B-overlay-only-400x240`, `C-overlay-only-fullscreen`, `D-upscale-16x`, `E-downscale-40x`, `F-downscale-64x`, plus `A-two-plane-attempt1`/`-attempt2` (§2) |
| `pgrep-<case>.txt` | `plane_commit` seen running before the first and after the second dump of each hold |
| `regdump-<case>-1.txt`, `-2.txt` | the two dumps of each hold, about 1 s apart |
| `regdump-idle.txt`, `regdump-idle-stopped.txt`, `regdump-idle-after-commits.txt`, `regdump-after-restore.txt` | the baselines (§10) |
| `regdump-idle-defaultbase.txt` | the default-base run: `REGDUMP SKIP` (§1) |
| `decode-<name>.txt`, `decode-<name>.json` | `python3 -I scripts/am62p-dss-regs.py --irq` and `--json` of every regdump file but the SKIP one. Re-generated 2026-12-17 with the fixed parser; §13 is the 2026-12-16 decoder note and §13.1 lists the cells that changed |
| `dmesg-per-commit.txt`, `dmesg-session-new.txt`, `dmesg-grep.txt` | dmesg lines new during each commit and the whole session, and the error grep (§9) |
| `proc-interrupts-after-commits.txt` | the `tidss` line of `/proc/interrupts` |
| `*-rectified.jpg` | one picture per hold and one after the restore (§2.1); metadata stripped |

## 13. Decoder note (`am62p-dss-regs.py`)

**This note is superseded in part.** It was written on 2026-12-16 against the parser of that day. Of the faults it describes, the layer-lookup one (`zorder`, `vp`, `layer on`), the lite-pipe `size` and the lite plane's `out (SIZE)` were fixed in `scripts/am62p-dss-regs.py` on 2026-12-17, and every committed `decode-*` file was regenerated the same day. The `position` fault still holds. §13.1 lists what changed. The paragraph below is kept as it was written on 2026-12-16.

The decoded files were made with the repository's parser unchanged. Its **Planes** table (and the `planes[]` entries of `--json`) has wrong `position`, `zorder`, `vp` and `layer on` columns for plane 1 (`VID1`) whenever `OVR0` (the unused `ovr1`) reads all zeros. The plane loop takes the first overlay layer whose CHANNELIN maps to the plane, and an all-zero disabled `OVR0.L0` has CHANNELIN 0, which maps to `VID1`, so it wins over the enabled `OVR1` layer. Example: `decode-A-two-plane-1.txt` shows plane 1 at `0,0`, `vp 0`, `layer on no`, while `OVR1.L1 = 0x06407801` puts it at 480,200 on `vp 1`, enabled. The **Overlays** table, the scaler table and the video-port table are right. The tables on this page are decoded by hand from the raw words with the field layout of the regdump README, and every one agrees with the source map. Also, the Planes `size` column shows `1x1` for the lite `VID0`, because tidss never writes `VID0 SIZE` (the scaler table's `in (PICTURE_SIZE)` is right). Both are reported to the planner and not fixed here (this item changes no script).

### 13.1 Correction note (2026-12-17): the committed `decode-*` files re-decoded with the fixed parser

`scripts/am62p-dss-regs.py` now does two things it did not do on 2026-12-16: it picks a plane's overlay layer among *all* layers whose `CHANNELIN` names that pipe, preferring the layer whose ENABLE bit is set on the overlay manager of the enabled video port (instead of the first `CHANNELIN` match in `(ovr, layer)` order), and it sizes the lite pipe `VID0` from `PICTURE_SIZE` instead of from `DISPC_VID_SIZE`, which tidss writes only for a non-lite plane (read from source; the parser's own comment block and `scripts/am62p-dss-regs-README.md`).

All 40 committed decode files in `am62p-dss-regdump-2026-12-16/` (20 `.txt` and 20 `.json`, one pair per dump except the `REGDUMP SKIP` file `regdump-idle-defaultbase.txt`, which has no decode file) were regenerated from the untouched raw dumps with that parser. **No `regdump-*.txt` was changed**: the raw words are the 2026-12-16 observation and only the parser's reading of them changed. The command, run from the repository root:

```
for rd in docs/am62p-dss-regdump-2026-12-16/regdump-*.txt; do
    b=$(basename "$rd" .txt); n=${b#regdump-}
    d=docs/am62p-dss-regdump-2026-12-16
    [ -f "$d/decode-$n.txt" ] || continue          # the SKIP file has none
    { printf '$ python3 -I scripts/am62p-dss-regs.py --irq %s.txt\n' "$b"
      python3 -I scripts/am62p-dss-regs.py --irq "$rd"
      printf 'exit=%s\n' "$?"
    } > "$d/decode-$n.txt"
    python3 -I scripts/am62p-dss-regs.py --json "$rd" > "$d/decode-$n.json"
done
```

**Cells that changed.** One column of the Planes table for plane 0, one for plane 1, and one column of the Plane scaler table. Every other cell of all 40 files is byte-identical.

| Table | Cell | Was (2026-12-16 parser) | Now (2026-12-17 parser) | Which dumps |
| --- | --- | --- | --- | --- |
| Planes | plane 0 (`VID0`, plane 31) `size` | `1x1` | `1024x600` | all 20 |
| Plane scaler and increments | plane 0 `out (SIZE)` | `1x1` | `1024x600` | all 20 |
| Planes | plane 1 (`VID1`, plane 41) `vp` | `0` | `1` | all 20 |
| Planes | plane 1 `zorder` | `0` | `1` where plane 41 sits on `OVR1` layer 1, `0` where it sits on layer 0 | see below |
| Planes | plane 1 `layer on` | `no` | `yes` where the layer is enabled, `no` where it is not | see below |

Per dump, for plane 1 (`zorder` / `vp` / `layer on`):

| Dumps | Files | Was | Now |
| --- | --- | --- | --- |
| A two-plane, all three attempts | `decode-A-two-plane-1`, `-2`, `-attempt1-1`, `-attempt1-2`, `-attempt2-1`, `-attempt2-2` | `0 / 0 / no` | `1 / 1 / yes` |
| B overlay-only 400x240 | `decode-B-overlay-only-400x240-1`, `-2` | `0 / 0 / no` | `0 / 1 / yes` |
| C overlay-only full screen | `decode-C-overlay-only-fullscreen-1`, `-2` | `0 / 0 / no` | `0 / 1 / yes` |
| D 16x upscale | `decode-D-upscale-16x-1`, `-2` | `0 / 0 / no` | `1 / 1 / yes` |
| E 40x downscale | `decode-E-downscale-40x-1`, `-2` | `0 / 0 / no` | `1 / 1 / yes` |
| F 64x downscale | `decode-F-downscale-64x-1`, `-2` | `0 / 0 / no` | `1 / 1 / yes` |
| Baselines: `idle`, `idle-stopped`, `idle-after-commits`, `after-restore` | `decode-idle`, `decode-idle-stopped`, `decode-idle-after-commits`, `decode-after-restore` | `0 / 0 / no` | `1 / 1 / no` |

In the four baselines plane 41 is off, so `layer on` stays `no`; only its owning layer and video port were wrong before. The values now agree with `OVR1 ATTRIBUTES` read by hand in §3 to §8 (observed 2026-12-16).

**Cells that did not change, and one that is still wrong.**

- **(Superseded the same day, see the 2026-12-17 refresh line below.) `position` is still `0,0` for both planes in all 20 dumps, and it is still wrong** (this is §13's remaining fault). The parser prefers a `VID POSITION` line over the `OVR ATTRIBUTES` position when the line is present, and `scripts/am62p-dss-regdump.sh` prints `VID0 POSITION` and `VID1 POSITION` as `0x00000000` because AM62P has no `DISPC_VID_POSITION` (read from source). The true positions, read by hand from `OVR ATTRIBUTES`: plane 1 is at 480,200 in A and B, 0,0 in C and 60,330 in D, E and F; plane 0 is at 0,0 on `OVR1` layer 0 in A, D, E, F and in the baselines, and in B and C no layer names it at all, because plane 31 is off there (observed 2026-12-16). Fixing the precedence would change the pinned behaviour of the older `regdump.txt` fixture, so it was left out of the 2026-12-17 parser fix.
- **The lite plane's `out (SIZE)` column no longer reads from `SIZE`.** For plane 0 it now shows the `PICTURE_SIZE` value, so the column header `out (SIZE)` is a misnomer for that one row; the register named in the header is still listed in the row's `not written by tidss` column, unchanged at `FIRH,FIRV,SIZE` in all 20 dumps.
- The video-port table and the Overlays table are unchanged in all 40 files.
- The baselines' plane 1 `size` stays `1x1`. There `VID1 SIZE` and `VID1 PICTURE_SIZE` both read `0x00000000`, because plane 41 has no buffer. That is register truth, not a parser fault (observed 2026-12-16).

**Effect on this page: none.** The tables in §3 to §10 were decoded by hand from the raw words, not from the `decode-*` files, so no cell of this page other than the §12 row above and this section changes. The draft update blocks below are likewise unaffected: every value in them comes from those hand-decoded tables, and none of them quotes a Planes-table cell.

**2026-12-17 refresh (later the same day, parser commit 455f865c).** The Planes-table `position` fault above was fixed in `scripts/am62p-dss-regs.py`: when the `VID POSITION` line reads zero, the position now comes from the `OVR ATTRIBUTES` of the winning layer (read from source: the parser's comment block). `scripts/check-am62p-dss-regdump-decodes.sh` then reported 16 of the 20 decodes stale, and those 16 `.txt` + `.json` pairs were regenerated from the untouched raw dumps with the same command and flags as above. The only changed cell is plane 1 `position`: `0,0` before, now `480,200` in A (all three attempts, 6 dumps) and B (2 dumps), and `60,330` in D, E, F (6 dumps) and in the baselines `idle-after-commits` and `after-restore` (plane 41 is off there; the position is the stale field F left behind, observed 2026-12-16). Unchanged: C (`0,0` is the real position), `idle` and `idle-stopped` (layer word zero), plane 0 (`0,0`), and every raw `regdump-*.txt`. The values now equal the hand-read positions in the bullet below and in §3 to §8 (observed 2026-12-16). The checker reports all decodes fresh. The tables in §3 to §10 and the update blocks quote no Planes-table cell, so none of them changes.

**2026-12-17 re-anchoring.** The draft update blocks below were re-anchored against the tips of `docs/platform-capabilities.md` and `docs/open-issues.md` after plan #463 merged: they now use the target tables' four columns, quote the old rows' opening text as anchors, and add `docs/open-issues.md` rows instead of replacing entries that the target does not have. Values are unchanged (observed 2026-12-16).

## Draft update blocks (not applied)

These blocks are meant for the files named. This page does not edit them: `docs/open-issues.md` may be changed by plan #463, and the AM62P rows belong to their owners. Unless tagged otherwise, every cell is observed on 2026-12-16 on the Verdin AM62P (Torizon OS 7.6.1, kernel `6.6.138-7.6.1`, Linux `tidss` on `/dev/dri/card0`, A53, DSS1 `vp2`) and cites this page. None of it is milestone evidence (no M3 claim).

### For `docs/platform-capabilities.md` (TI AM62P section)

Re-anchored 2026-12-17. The target table is the one under "TI AM62P, Linux (Toradex BSP kernel), read from source" (columns `Item`, `Finding`, `Source doc`, `Tag`). Each replacement row below starts with the exact text of the row it replaces, so the old row is found by its first cell and the first words of its finding.

Replacement for the row that starts `| Primary plane required | tidss has no rule; a CRTC with no visible primary is not refused by the driver.`:

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| Primary plane required | No. Atomic commit with primary 31 `FB_ID=0`/`CRTC_ID=0` and overlay 41 alone: `TEST_ONLY ok`, `COMMIT ok`, shown at 400x240 and full screen ([2026-12-15 page](am62p-tidss-overlay-only-2026-12-15.md)). Registers during the hold: primary pipe `vidl1` `DISPC_VID_ATTRIBUTES` EN 0, plane 41 (`vid`) on overlay layer 0, layer 1 disabled, `DISPC_OVR_DEFAULT_COLOR` = 0, so the uncovered area is the default colour 0 (black). tidss and the DRM core have no rule | `DSS`; [overlay-only page](am62p-tidss-overlay-only-2026-12-15.md); [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §4-§5; [`am62p-tidss-primary-off-source.md`](am62p-tidss-primary-off-source.md) | observed (2026-12-15 picture; 2026-12-16 registers), Linux `tidss`; rule absence read from source |

Replacement for the row that starts `| Scaling, on the board | Linux `tidss`: `TEST_ONLY` accepts overlay (plane 41) scaling`:

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| Scaling, on the board | Linux `tidss`: `TEST_ONLY` accepts overlay (plane 41, `vid` pipe) scaling and refuses all scaling on primary 31 (2026-12-14). Real commits on screen: 16x up, 40x and 64x down on plane 41 (2026-12-15, camera). Registers during the hold (2026-12-16): 16x up (25x15 → 400x240) FIRH = FIRV = `0x20000` (1/16, the limit), 5 vertical taps, no decimation; 40x down (8000x4800 → 200x120) `xinc` = `yinc` = 20, FIR 2.0, 3 taps; 64x down (6400x3840 → 100x60) `xinc` = `yinc` = 32 = `xinc_max`, FIR 2.0, 3 taps. All equal to the source prediction | `DSS`; [page](am62p-tidss-capabilities-2026-12-14.md) §8; [extreme-scaling page](am62p-tidss-extreme-scaling-2026-12-15.md); [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §6-§8 | observed (2026-12-14 `TEST_ONLY`, 2026-12-15 camera, 2026-12-16 registers), Linux `tidss`; `yinc` inferred from `ROW_INC` (unpadded pitch) |

New row, inserted directly after the row that starts `| Sync lost on layer disable, on the board |` (the target has no "DSS IRQ status" row):

| Item | Finding | Source doc | Tag |
| --- | --- | --- | --- |
| DSS IRQ status (Linux `tidss`) | `VP_IRQSTATUS` of the panel's port (`vp2`) read 0 (SYNC_LOST bit 4 clear) in all 20 dumps: idle, overlay-only, 16x/40x/64x scaling, two-plane. Weak evidence: `tidss` clears it in its interrupt handler. No `SYNC LOST`/underflow line in `dmesg`. `DISPC_IRQSTATUS_RAW` `0x22` idle, `0x32` once plane 41 was used (bits inferred: `vp2`, `vid`, `vidl1` summary; not SYNC_LOST). Read through `scripts/am62p-dss-regdump.sh` `python3-mmap` route with the DSS1 bases | `GO`, `DSS`; [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §9 | observed (2026-12-16); raw-bit names inferred |

### For `docs/open-issues.md`

Re-anchored 2026-12-17. The target has no AM62P `tidss` entry: neither of the two earlier drafts ("background colour origin not read from the hardware", "register-level evidence and decimation quality still open") was added, so there is nothing to replace. Add the two rows below to the table of the section "M3: AM62P portability" (columns `ID`, `Issue`, `Evidence`, `What would close it`), after the row that starts `| M3-05 |` and before `| M3-06 |`. The IDs `M3-07` and `M3-08` are the next free ones; the owner may renumber. Row M3-04 still says scaling is "not observed"; this page does not change it.

| ID | Issue | Evidence | What would close it |
| --- | --- | --- | --- |
| M3-07 | **AM62P Linux `tidss` overlay-only: background colour origin — closed** (observed 2026-12-15 picture, 2026-12-16 registers, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`). With primary 31 off and overlay 41 alone, the registers read during the hold show the primary's `vidl1` pipe disabled (`DISPC_VID_ATTRIBUTES` EN 0), only plane 41's layer enabled, and `DISPC_OVR_DEFAULT_COLOR` = 0. The black is the default colour 0. The register route is the read-only `python3-mmap` fallback of `scripts/am62p-dss-regdump.sh`. Not milestone evidence; the R5F path was not used (no M3 claim) | [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §4-§5; [`am62p-tidss-overlay-only-2026-12-15.md`](am62p-tidss-overlay-only-2026-12-15.md) | Nothing for this question. |
| M3-08 | **AM62P Linux `tidss` extreme scaling: decimation quality still open; registers settled** (observed 2026-12-15 camera, 2026-12-16 registers, Torizon OS 7.6.1, kernel `6.6.138-7.6.1`). 16x up, 40x and 64x down on overlay 41 are shown correctly with no SYNC_LOST/underflow line in `dmesg`. The registers read during the holds match the source: 16x FIR 1/16 with 5 taps; 40x `xinc` 20 with 3 taps and FIR 2.0; 64x `xinc` 32 = `xinc_max` with 3 taps and FIR 2.0, so a wider horizontal downscale from that source is refused. `VP_IRQSTATUS` read 0 throughout, which is weak evidence since the driver clears it. Not milestone evidence (no M3 claim) | [`am62p-dss-regdump-2026-12-16.md`](am62p-dss-regdump-2026-12-16.md) §6-§9; [`am62p-tidss-extreme-scaling-2026-12-15.md`](am62p-tidss-extreme-scaling-2026-12-15.md) | Aliasing from decimation on content with fine detail (the quadrant pattern cannot show it) and the per-plane `DISPC_VID_IRQSTATUS` (not read by the script): a board run with a fine-detail pattern and a read of that register. |

## 14. Hygiene checks (run 2026-12-16 on the host)

- `scripts/redact-board-log.sh`: every board text file went through it. It changed nothing apart from the boot id, which was replaced with `<boot-id-1>` afterwards.
- `python3 -I scripts/strip-photo-meta.py` printed `CLEAN` for each of the 7 JPEGs. `sh scripts/check-photo-metadata.sh docs/am62p-dss-regdump-2026-12-16/*.jpg`: exit 0, no output.
- `sh scripts/check-no-board-secrets.sh -- docs/am62p-dss-regdump-2026-12-16/ docs/am62p-dss-regdump-2026-12-16.md` printed:

  ```
  check-no-board-secrets: clean (files)
  ```

  It also printed one `grep: ...: binary file matches` line on stderr, naming a file in its own temporary copy (a JPEG). The verdict is `clean`, exit 0. The JPEGs carry no metadata (line above).
- `sh scripts/check-md-links.sh` and `sh scripts/check-doc-tags.sh` on this page: printed nothing, exit 0.

- `sh scripts/check-am62p-dss-regdump-page.sh docs/am62p-dss-regdump-2026-12-16.md` printed:

  ```
  REGDUMP-PAGE OK am62p-dss-regdump-2026-12-16.md
  ```

## End of session: Torizon check

`sh scripts/am62p-torizon-check.sh <board>` at 08:05:47Z, after the container restart and the `/tmp` removal (`torizon-check.txt`), verbatim apart from the boot id placeholder. The id is the same as at the start (07:53:00Z), so the board did not reboot in this session:

```
DATE 2026-12-16T08:05:47Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  08:05:47 up  1:25,  1 user,  load average: 1.09, 0.60, 0.84
BOOT_ID <boot-id-1>
PROC_UPTIME 5150.95
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```
