# STM32MP257F-DK (LTDC): session E part 2, Q-03 reflections, Q-04 NV12, Q-05 plane-34 upscale, 2026-12-26

Board session on the STM32MP257F-DK (ST OpenSTLinux, kernel 6.6.129, driver `stm`), screen
observed with the board's NanoKVM. Cases: **Q-03** (reflect-x, reflect-y and both on planes 42
and 49), **Q-04** (NV12 on plane 42 at 1:1, with `COLOR_ENCODING` and `COLOR_RANGE`) and
**Q-05** (a smaller source on plane 34 upscaled to the mode). Everything here is **portability
evidence only, never M1, M2 or M3**.

Tags: **observed 2026-12-26** (read from board output or a KVM still taken today),
**inferred** (a conclusion drawn from those), **read from source** (a file read today).

Artefacts are in [`stm32mp257-ltdc-session-e-q03-q05-2026-12-26/`](stm32mp257-ltdc-session-e-q03-q05-2026-12-26/):

| Path | Content |
| --- | --- |
| `stills/` | KVM stills (JPEG 1920x1080, metadata stripped) |
| `logs/pass1/`, `logs/pass2/`, `logs/pass4/` | `stm32mp257-session-run.sh` output: `session.txt`, `NN-cmd.txt` per command, `runner.txt` (pass 2 and 4) |
| `logs/*.cmds` | the commands files given to the runner (`pass4.cmds` was also run as pass 3, see below) |
| `expect/` | camera-check EXPECT files |
| `camera-check/` | camera-check output per still, plus `strip-check.txt` |

In the logs, network addresses in the `dmesg` tail were replaced by `<addr>` and host paths by
`<out>`. Nothing else was changed.

## Precondition, build, procedure

- **KVM precondition**: the newest `## KVM rehearsal` section of
  [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) (2026-12-26 06:13 UTC, thirteenth
  attempt) has the verdict **capture works**. That held today too: every case below has a still.
- **Commit built**: `ed5c859f` (`main` tip at the start of the item).
  `scripts/cross-aarch64.sh --locked -p composition-drm --example twoplane --example plane_commit --example props`
  built three static `ARM aarch64` executables (route `rustup`, target `aarch64-unknown-linux-musl`).
  Only `plane_commit` and `props` were copied to the board. `twoplane` belongs to Q-01 and was not
  run.
- **Procedure**: section 4 and 4.1 of the session-C runbook
  (`git show 3ec4792b:docs/stm32mp257-session-c-runbook.md`, read, not put back into the tree).
  Its bar EXPECT generator (section 1) was run from a scratch copy outside the repository.
  Differences from the runbook:
  - **Quadrants instead of bars for Q-03.** Following
    [`stm32mp257-transform-prediction.md`](stm32mp257-transform-prediction.md), Q-03 uses
    `pattern=quadrants`, so reflect-y can be judged as *flipped*.
  - **Plane 49 alone, not with plane 42 under it.** For the plane-49 cases the request has the
    primary and plane 49 only: the centres of plane 42's quadrants would lie exactly on plane 49's
    window edges.
  - **Explicit `zpos` and `alpha`.** Every layer has `zpos` set from `props` (34=0, 42=1, 49=2).
    The overlays also have `alpha=65535`, because `props` read plane 42's `alpha` as **32768**
    before the session (observed 2026-12-26; `plane_commit` restores it afterwards, and `props`
    after the run read 32768 again).
  - **One still per case, not three.** Each case has one still, taken as the second of a pair
    about 4-7 s into a 20 s hold. The first screenshot of a pair often returned the previous
    picture: this was seen at the first case, and again at the end, where `end-stale-first.jpg`
    still showed the last case after weston was back.
- **Board commands**: run through `scripts/stm32mp257-session-run.sh` with `BOARD_SSH` from the
  lease (not written anywhere). The runner stops `weston-graphical-session` and `seatd-weston`,
  runs the commands from a `/tmp/stm32-session.*` directory, starts the services again and removes
  the directory.

| Pass | Host UTC | Content | Runner result |
| --- | --- | --- | --- |
| 1 | 11:17:08-11:17:20 | `props`, then `--test-only-only` of every case | all `TEST_ONLY ok`, `RESTORE: OK` |
| 2 | 11:17:57-11:21:34 | `props`, LTDC counters, the 10 picture cases, counters, `props` | every step exit 0, `RESTORE: OK` |
| 3 | 11:21:50-11:22:23 | Q-04 repeat (see Q-04) | ran, `RESTORE: OK`; **no still** (my wait helper had a quoting bug and missed the hold); logs not kept |
| 4 | 11:23:08-11:23:41 | the same commands as pass 3, with stills | every step exit 0, `RESTORE: OK` |

Common prefix of the picture commands (pass 2 and 4):
`./plane_commit --device /dev/dri/card0 --hold-ms 20000`. Every one printed `TEST_ONLY ok`,
`COMMIT ok`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok`, `VERDICT plane_commit: DONE`
(observed 2026-12-26).

**Judging.** Each still was judged on the host with
`python3 scripts/camera-check.py STILL EXPECT --rotation 0 --panel full`, against two EXPECT files:

1. **Source EXPECT, tolerance 40.** For quadrants it is written by `scripts/twoplane-expect.py`
   from `plane_commit`'s `EXPECT` lines. For bars it comes from the runbook's `bars-expect.py`
   (`expect/bars-*.json`). It holds the colour as it is in the buffer.
2. **KVM-calibrated EXPECT, tolerance 15** (`expect/*-kvmcal.json`). These are the same regions,
   with each source colour replaced by what the KVM showed for that colour on the **XR24 primary
   at 1:1** in this session. The quadrant colours come from the primary of
   `q03-42-reflect-x.jpg`, the bar colours from the primary strip of `q04-nv12-bars.jpg`.

| Source colour | KVM showed |
| --- | --- |
| red | (219, 1, 15) |
| green | (28, 254, 20) |
| blue | (18, 1, 230) |
| white | (235, 235, 235) |
| yellow | (233, 250, 21) |
| cyan | (32, 255, 232) |
| magenta | (222, 0, 232) |
| black | (16, 16, 16) |

Why the second file is needed (observed 2026-12-26): the HDMI-to-KVM path itself moves every
colour by 28-40. White reads 235 and black 16 on XR24, which looks like a limited-range
conversion somewhere in the capture chain; that is inferred, not measured. So the source EXPECT
measures mostly the capture path, and bar magenta fails it on XR24 too (40.2 against 40). For an
XR24 layer at 1:1 the calibrated check is self-referential (distance 0). It means something for
the **NV12** and **scaled** layers, which are compared with the XR24 colour through the same
capture path. The tolerance of 15 follows the NV12 handoff. The camera-check EXPECT files of the
`expect-q04`/`expect-q05` items (`docs/stm32mp257-session-e-expect/`) were not in the tree when
this ran, so they were not used.

**Strip**: `python3 scripts/strip-photo-meta.py` removed one metadata segment from each still
(after camera-check; the image data is not re-encoded). `--check` prints `CLEAN` for all 14
stills (`camera-check/strip-check.txt`).

Besides camera-check, every still was decoded on the host with `scripts/jpeg_decode.py` and
scanned for isolated pixels (a pixel unlike its neighbours 3 px to either side) and for the edge
rows and columns. The scan was a scratch script, not kept. Its findings are under each case.

## Q-03: reflections on planes 42 and 49

Spec: `P=plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080,zpos=0,pattern=quadrants`.

| Case | Command (after the prefix) | Host UTC start / still | Still |
| --- | --- | --- | --- |
| 42 reflect-x | `--layer P --layer plane=42,format=XR24,src=640x480,dst=640,300,640x480,zpos=1,alpha=65535,pattern=quadrants,rotation=reflect-x` | 11:18:01 / 11:18:08 | `stills/q03-42-reflect-x.jpg` |
| 42 reflect-y | same, `rotation=reflect-y` | 11:18:21 / 11:18:28 | `stills/q03-42-reflect-y.jpg` |
| 42 both | same, `rotation=reflect-x+reflect-y` (0x31) | 11:18:41 / 11:18:48 | `stills/q03-42-reflect-xy.jpg` |
| 49 reflect-x | `--layer P --layer plane=49,format=XR24,src=320x240,dst=800,420,320x240,zpos=2,alpha=65535,pattern=quadrants,rotation=reflect-x` | 11:19:02 / 11:19:09 | `stills/q03-49-reflect-x.jpg` |
| 49 reflect-y | same, `rotation=reflect-y` | 11:19:22 / 11:19:29 | `stills/q03-49-reflect-y.jpg` |
| 49 both | same, `rotation=reflect-x+reflect-y` | 11:19:43 / 11:19:50 | `stills/q03-49-reflect-xy.jpg` |

Logs: `logs/pass2/03-cmd.txt` to `08-cmd.txt`. `STATE` after the hold read back the rotation
that was set (0x11, 0x21, 0x31) on the plane under test (observed 2026-12-26).

camera-check verdict lines (full output in `camera-check/<case>.txt` and `<case>-kvmcal.txt`):

| Case | Source EXPECT (tol 40) | KVM-calibrated (tol 15) | Window corners seen, TL TR / BL BR |
| --- | --- | --- | --- |
| 42 reflect-x | `VERDICT: PASS`, 8/8, max distance 39.0 | `VERDICT: PASS`, 8/8, 0.0 | green red / white blue |
| 42 reflect-y | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, 0.0 | blue white / red green |
| 42 both | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, 0.0 | white blue / green red |
| 49 reflect-x | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, 0.0 | green red / white blue |
| 49 reflect-y | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, 0.0 | blue white / red green |
| 49 both | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, 0.0 | white blue / green red |

Each window matches the prediction of the transform-prediction page (E3, E4, E5) in all four
corners. The primary stays unmirrored (red green / blue white) in every still (observed
2026-12-26).

Looked at besides camera-check:
- **No shifted or torn window edge** in any of the six stills.
- **One 2-row blip in the 42-both still**: row 301, columns 960-962, which is plane 42's centre
  column where its white and blue quadrants meet. Not seen in the four reflect-x/reflect-y stills
  or in the 49-both still. The same kind of blip appears in the Q-04 stills, where the primary is
  at reflect-x+reflect-y (see there).

**Verdicts:**
- `VERDICT Q-03 plane 42 reflect-x: PASS` (flipped left/right): observed 2026-12-26.
- `VERDICT Q-03 plane 42 reflect-y: PASS` (**flipped** top/bottom, judged with quadrants): observed 2026-12-26.
- `VERDICT Q-03 plane 42 reflect-x+reflect-y: PASS` (both flips). There is one small 2-row blip at the window's centre column; cause not separated: observed 2026-12-26.
- `VERDICT Q-03 plane 49 reflect-x: PASS`: observed 2026-12-26.
- `VERDICT Q-03 plane 49 reflect-y: PASS` (flipped): observed 2026-12-26.
- `VERDICT Q-03 plane 49 reflect-x+reflect-y: PASS`: observed 2026-12-26.

## Q-04: NV12 on plane 42 at 1:1

**COLOR_ENCODING and COLOR_RANGE**, read by `props`. Plane 42, the NV12 plane, has property ids
44/45; plane 34 has 36/37 and the same values. Plane 49 has neither property. The values are the
same before and after every pass (pass 2: `logs/pass2/01-cmd.txt`, `15-cmd.txt`; pass 4:
`logs/pass4/01-cmd.txt`, `05-cmd.txt`). `plane_commit` sets neither property. Observed 2026-12-26:

```text
COLOR_ENCODING (id 44): enum {ITU-R BT.601 YCbCr=0, ITU-R BT.709 YCbCr=1} = 0 (ITU-R BT.601 YCbCr)
COLOR_RANGE (id 45): enum {YCbCr limited range=0, YCbCr full range=1} = 0 (YCbCr limited range)
```

So the run used **BT.601, limited range**, the driver default
([`stm32mp257-nv12-colour-prediction.md`](stm32mp257-nv12-colour-prediction.md)). The board
offers only BT.601/BT.709 and limited/full, with no BT.2020, which matches that page's source
reading (observed 2026-12-26). The other three combinations were **not run**: setting the
properties needs a commit that sets them, and `plane_commit` has no option for that. Adding one
would be a code change, outside this item.

| Case | Command (after the prefix) | Host UTC start / still | Still |
| --- | --- | --- | --- |
| NV12 quadrants, coincident (pass 2) | `--layer P --layer plane=42,format=NV12,src=640x480,dst=640,300,640x480,zpos=1,alpha=65535,pattern=quadrants` | 11:20:03 / 11:20:11 | `stills/q04-nv12-quadrants-coincident.jpg` |
| NV12 bars (pass 2) | `--layer plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080,zpos=0 --layer plane=42,format=NV12,src=640x480,dst=640,300,640x480,zpos=1,alpha=65535` | 11:20:24 / 11:20:34 | `stills/q04-nv12-bars.jpg` |
| **NV12 quadrants (pass 4)** | `--layer plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080,zpos=0,pattern=quadrants,rotation=reflect-x+reflect-y --layer plane=42,format=NV12,src=640x480,dst=640,300,640x480,zpos=1,alpha=65535,pattern=quadrants` | 11:23:12 / 11:23:20 and 11:23:29 | `stills/q04-nv12-quadrants-g1.jpg`, `-g2.jpg` |

Why pass 4 was needed (inferred 2026-12-26). In the pass-2 quadrant case the overlay at
`640,300 640x480` is split at x 960, y 540, just like the unrotated primary. Each overlay quadrant
therefore lies on the primary quadrant of the same colour, and the still cannot show where the
overlay is: the screen looks like the primary alone. That still passes, but it proves nothing
about NV12. Pass 4 sets the primary to reflect-x+reflect-y, so every overlay quadrant lies on a
different colour. The overlay is clearly visible there, red green / blue white inside a
white-blue / green-red primary.

camera-check verdict lines:

| Still, EXPECT | Verdict | NV12 regions measured |
| --- | --- | --- |
| g1, source (tol 40) | `VERDICT: PASS`, 8/8 | 42-tl (219,1,15) 39.0; 42-tr (30,254,20) 36.1; 42-bl (18,1,230) 30.8; 42-br (235,235,235) 34.6 |
| g1, KVM-calibrated (tol 15) | `VERDICT: PASS`, 8/8 | distances 0.0, **2.0**, 0.0, 0.0 |
| g2, source / calibrated | `VERDICT: PASS` / `VERDICT: PASS` | the same values as g1 |
| bars, overlay `bars-overlay42.json` (tol 40) | `VERDICT: FAIL`: `FAIL bar4 magenta measured (222.0, 0.0,232.0) expected (255.0, 0.0,255.0) distance 40.2` | the other 7 bars PASS, 27.7-39.4 |
| bars, primary strip `bars-primary-strip.json` (tol 40), XR24 reference | `VERDICT: FAIL`, the **same** magenta 40.2 | identical to the overlay except green (28 vs 30) |
| bars, overlay, KVM-calibrated (tol 15) | `VERDICT: PASS`, 8/8, max 2.0 (green) | |
| coincident, source | `VERDICT: PASS` (no meaning, see above) | |

Reading (inferred 2026-12-26). Through the same capture path, the NV12 overlay shows the XR24
colours to within 2 (one green channel). That is in all four quadrants and all eight bars, in two
stills 9 s apart. The bars' tolerance-40 `FAIL` is the capture path's offset on magenta, which the
XR24 primary fails in exactly the same way; it is not an NV12 error.

The prediction page puts the other combinations 15-52 away from BT.601 limited (largest per pair
34.6-52.5) before the capture path. So a mis-decode under another combination would have shown at
tolerance 15. How much the capture path's range compression shrinks those gaps was not measured.

Looked at besides camera-check: the NV12 window edges are clean in all three stills. In g1 and g2
there are **2-row blips at columns 960-962 on the primary** (g1: rows 818-819, 824-825, 872-873;
g2: rows 45, 854-855, 1016-1017). That is the vertical seam of the primary, which is at
reflect-x+reflect-y. The rows differ between the two stills. The same kind of blip was in the
plane-42 reflect-x+reflect-y still of Q-03, while the unrotated or single-flip seams of every
other still are clean. These are primary-transform (Q-02 territory) or capture artefacts, not
separated here. The earlier report of a frame-to-frame changing CRC with reflect-x+reflect-y
(session B, quoted in the runbook) would fit, but that is inferred only.

**Verdicts:**
- `VERDICT Q-04 NV12 colours (plane 42, 1:1, COLOR_ENCODING=ITU-R BT.601 YCbCr (0), COLOR_RANGE=YCbCr limited range (0)): PASS`.
  The worst distance to the XR24 reference through the same capture path is 2.0 (green). Against
  the source colours at tolerance 40, the quadrants pass and the bars fail only on magenta (40.2),
  exactly as the XR24 primary does: observed 2026-12-26.
- BT.709 and full range: **NOT RUN** (no tool sets the properties without a code change).

## Q-05: plane 34 upscaled

| Case | Command (after the prefix) | Host UTC start / still | Still |
| --- | --- | --- | --- |
| 2x, bars | `--layer plane=34,format=XR24,src=960x540,dst=0,0,1920x1080` | 11:20:44 / 11:20:52 | `stills/q05-scale34-bars.jpg` |
| 2x, quadrants | `--layer plane=34,format=XR24,src=960x540,dst=0,0,1920x1080,pattern=quadrants` | 11:21:05 / 11:21:13 | `stills/q05-scale34-quadrants.jpg` |

Logs: `logs/pass2/11-cmd.txt`, `13-cmd.txt`. Both gave `TEST_ONLY ok`, `COMMIT ok`,
`CRTC active=1`. This is outcome **(a)** of
[`stm32mp257-upscale-prediction.md`](stm32mp257-upscale-prediction.md): plane 34 has a scaler
and the upscale is accepted. Observed 2026-12-26.

The LTDC counters were read from the debugfs `state` file (read only) before the cases, after
each scaled case and after pass 4 (`logs/pass2/02`, `12`, `14-cmd.txt`; `logs/pass4/04-cmd.txt`).
They stayed `transfer_error=0`, `fifo_underrun_error=0`, `fifo_underrun_warning=0`,
`fifo_underrun_rotation=0` (threshold 128), so no underrun warning was counted while the scaled
layer was shown (observed 2026-12-26). `dmesg | tail -5` showed no display lines; it showed only
network lines, which are redacted.

camera-check verdict lines:

| Still, EXPECT | Verdict |
| --- | --- |
| bars, `bars-full.json` (tol 40) | `VERDICT: FAIL`: only `FAIL bar4 magenta measured (222.0, 0.0,232.0) expected (255.0, 0.0,255.0) distance 40.2`, the capture-path offset that the unscaled XR24 primary also has; 7 PASS |
| bars, `bars-full-kvmcal.json` (tol 15) | `VERDICT: PASS`, 8/8, max 0.0 |
| quadrants, source (tol 40) | `VERDICT: PASS`, 4/4, max 39.0 |
| quadrants, KVM-calibrated (tol 15) | `VERDICT: PASS`, 4/4, max 0.0 |

Looked at besides camera-check (observed 2026-12-26):
- **Bar edges.** The bars fill the whole screen, 240 px each, and every boundary is within 1-2 px
  of x = 240k. Each boundary has a 2-3 px ramp of blended colours: for example white to yellow
  passes through (232,239,197), and red to blue through (107,10,126) and (98,1,117).
- **The ramp comes from the scaler, not from the capture.** The unscaled 1:1 bars in
  `q04-nv12-bars.jpg` have hard edges at the same x. No ringing, no 2-px stair-steps. This fits
  the bilinear filter predicted by the upscale page (inferred).
- **Defect in the bottom two rows.** The upscaled layer's **last two output rows (y 1078-1079)
  are wrong**. With bars they are near black, e.g. (2,25,0) under the white bar and (14,13,19)
  under cyan. With quadrants they are whitish (221,242,235) under the blue quadrant. The unscaled
  stills keep the source colour down to row 1079. The top row and the left and right columns are
  correct.
- **Cause of the bottom rows not known.** It may be the vertical filter reading past the source's
  last line; that is a guess, not checked against the driver or RM0457. camera-check does not see
  it, because its regions are away from the edges.

**Verdicts:**
- `VERDICT Q-05 plane 34 upscale 960x540 -> 1920x1080: PASS` (accepted, picture across the whole
  mode, colours equal to the unscaled XR24 through the same capture path, bilinear-looking 2-3 px
  edge ramps). **Defect seen: the last two output rows show a wrong colour** (dark with bars,
  whitish under blue with quadrants): observed 2026-12-26.
- Downscaling was not tried (refused by the driver per
  [`stm32mp257-ltdc-scale-check-source.md`](stm32mp257-ltdc-scale-check-source.md); not part of
  this item). The optional second factor `1280x720` and the plane-42 scaled reference of the
  runbook were **not run**: Q-05 asks for one upscale, and the 2x case answered it.

## What was not run, and why

- Q-01, Q-02 and A1-A6 belong to other items. `twoplane` was built but not run.
- **Q-04 under BT.709 or full range**: there is no option to set the properties without a code
  change (non-goal).
- **Only one still per case** (two for Q-04 pass 4), not three. The 20 s hold left room for two
  pairs, but the first of each pair is often a stale frame, so one fresh still per case was taken.
- **Bars versions of the Q-03 transforms**: the quadrants judge every flip, so they were not run.
- **The pass-3 still**: missed (see the pass table); pass 4 repeated pass 3 with stills.
- The console (`stm32mp257f-dk-console`) and the reset line were **not used**: the board came
  back after every pass.

## State after the session

- The runner printed **`RESTORE: OK`** after each of the four passes
  (`logs/pass2/session.txt`, `logs/pass4/session.txt`, both runner logs). Observed 2026-12-26.
- At 11:23:49 UTC (host), a read over ssh gave `systemctl is-active weston-graphical-session
  seatd-weston` → `active`, `active` (**weston active**), and no `/tmp/stm32-session.*`
  directory left on the board. Observed 2026-12-26.
- The KVM showed weston's launcher (`stills/end-weston.jpg`; the screenshot just before it,
  `end-stale-first.jpg`, still returned the last case's frame). Observed 2026-12-26.
- No flashing, module load, debugfs write, or DRM/udev/seat/U-Boot change was made. Plane 42's
  `alpha` read 32768 again after the run, as before.

## Summary

| Question | Result | Tag |
| --- | --- | --- |
| Q-03, planes 42 and 49: reflect-x, reflect-y, both | All six PASS; reflect-y is shown as flipped; one 2-row blip at the window centre with 42 both | observed 2026-12-26 |
| Q-04, NV12 on plane 42 at 1:1 | PASS under `COLOR_ENCODING` = BT.601 (0), `COLOR_RANGE` = limited (0), the driver defaults; within 2 of XR24 through the same capture path; 709/full not run | observed 2026-12-26 |
| Q-05, plane 34 upscale 2x | Accepted and shown (outcome a); bilinear-looking edges; no underrun counted; the last two output rows are wrong | observed 2026-12-26 |
| KVM capture colour path | XR24 white reads 235 and black 16; colours offset by 28-40 from the source | observed 2026-12-26 |

Portability evidence only, never M1, M2 or M3.
