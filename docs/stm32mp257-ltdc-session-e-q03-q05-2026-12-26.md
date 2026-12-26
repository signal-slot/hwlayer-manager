# STM32MP257F-DK (LTDC): session E part 2, Q-03 reflections, Q-04 NV12, Q-05 plane-34 upscale, 2026-12-26

This is a board session on the STM32MP257F-DK (ST OpenSTLinux, kernel 6.6.129, driver `stm`).
The screen was observed with the board's NanoKVM. The cases are:

- **Q-03**: reflect-x, reflect-y and both on planes 42 and 49.
- **Q-04**: NV12 on plane 42 at 1:1, with `COLOR_ENCODING` and `COLOR_RANGE`.
- **Q-05**: a smaller source on plane 34, upscaled to the mode.

Everything here is **portability evidence only, never M1, M2 or M3**.

Tags:

- **observed 2026-12-26**: read from board output, or from a KVM still taken today.
- **inferred**: a conclusion drawn from those.
- **read from source**: a file read today.

Artefacts are in [`stm32mp257-ltdc-session-e-q03-q05-2026-12-26/`](stm32mp257-ltdc-session-e-q03-q05-2026-12-26/):

| Path | Content |
| --- | --- |
| `stills/` | KVM stills (JPEG 1920x1080, metadata stripped) |
| `logs/pass1/`, `logs/pass2/` | `stm32mp257-session-run.sh` output: `runner.txt`, `session.txt`, and `NN-cmd.txt` per command (board stdout and stderr, exit code, host UTC start and end) |
| `logs/pass1.cmds`, `logs/pass2.cmds` | the commands files given to the runner |
| `expect/` | camera-check EXPECT files written for this page |
| `camera-check/` | camera-check output per still and EXPECT, plus `strip-check.txt` |

The logs are as the runner wrote them, with nothing redacted or edited. They contain no network
lines, because no `dmesg` text was kept, only a count of lines.

This page replaces an earlier run of the same item, made on the same day against an older base. That
run was not merged, so its results do not count here. Everything below was run again for this
change. Its EXPECT files were reused only after a check: they were regenerated from today's logs and
compared (see Judging).

## Precondition, build, procedure

- **KVM precondition**: the newest `## KVM rehearsal` section of
  [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) (2026-12-26 06:13 UTC, thirteenth
  attempt) has the verdict **capture works**. That held again today, because every case below has a
  still.
- **Commit built**: `9436d2a3` (the `main` tip this change is based on). The command was
  `scripts/cross-aarch64.sh --locked -p composition-drm --example twoplane --example plane_commit --example props`.
  It printed three static `ARM aarch64` executables (target `aarch64-unknown-linux-musl`). Only
  `plane_commit` and `props` were copied to the board. `twoplane` belongs to Q-01 and was not run.
- **Procedure**: sections 4 and 4.1 of the session-C runbook
  (`git show 3ec4792b:docs/stm32mp257-session-c-runbook.md`). It was read but not put back into the
  tree. The differences from the runbook are these:
  - **Quadrants instead of bars for Q-03.** Following
    [`stm32mp257-transform-prediction.md`](stm32mp257-transform-prediction.md), Q-03 uses
    `pattern=quadrants`, so that reflect-y can be judged as *flipped*.
  - **Plane 49 alone, without plane 42 under it.** The plane-49 requests have only the primary and
    plane 49. With plane 42 present, the centres of its quadrants would lie exactly on plane 49's
    window edges.
  - **Explicit `zpos` and `alpha`.** Every layer has `zpos` set from `props` (34=0, 42=1, 49=2).
    The overlays also have `alpha=65535`, because `props` read plane 42's `alpha` as **32768**
    before the session (observed 2026-12-26, `logs/pass2/01-cmd.txt`). `plane_commit` restores it
    after each case, and `props` read 32768 again after the run (`16-cmd.txt`).
  - **One still per case, not three.** Each case has one still, taken as the second of a pair
    8-9 s into a 20 s hold. The first screenshot of a pair returned the previous picture every time
    today. The pairs were timed by the runner's `step NN:` lines: the hold of step N starts when
    step N-1 is logged.
  - **An extra Q-04 case.** Besides the runbook's 640x480 NV12 window, a full-screen
    1920x1080 NV12 layer on plane 42 was shown. That layout lets the stills be judged with the four
    prediction files in [`stm32mp257-session-e-expect/`](stm32mp257-session-e-expect/), which
    assume quadrants across the whole picture.
- **Board commands**: run through `scripts/stm32mp257-session-run.sh`, with `BOARD_SSH` taken from
  the lease and not written anywhere. The runner does the following:
  1. stops `weston-graphical-session` and `seatd-weston`;
  2. runs the commands from a `/tmp/stm32-session.*` directory;
  3. starts the services again;
  4. removes the directory.

| Pass | Host UTC | Content | Runner result |
| --- | --- | --- | --- |
| 1 | 14:06:02-14:06:14 | `props`, then `--test-only-only` of all 11 picture requests | 11 × `TEST_ONLY ok`, every step exit 0, `RESTORE: OK` |
| 2 | 14:06:29-14:10:25 | `props`, LTDC counters, the 11 picture cases, counters twice more, `props` | 16 steps exit 0, `RESTORE: OK` |

Every picture command of pass 2 starts with `./plane_commit --device /dev/dri/card0 --hold-ms 20000`.
Each one printed `TEST_ONLY ok`, `COMMIT ok`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` and
`VERDICT plane_commit: DONE` (observed 2026-12-26).

**Judging.** Each still was judged on the host with
`python3 scripts/camera-check.py STILL EXPECT --rotation 0 --panel full`, against two EXPECT files.

1. **Source EXPECT, tolerance 40.** It holds the colour as it is in the buffer.
   - For quadrants, `scripts/twoplane-expect.py` writes it from `plane_commit`'s `EXPECT` lines.
   - For bars, it is the runbook's bar layout (`expect/bars-*.json`).
2. **KVM-calibrated EXPECT, tolerance 15** (`expect/*-kvmcal.json`). It has the same regions, with
   each source colour replaced by what the KVM shows for that colour on the **XR24 primary at 1:1**.
   The table is below. The XR24 primary regions of today's stills read exactly these values. Examples
   are `camera-check/q03-42-reflect-x.txt` for the quadrants and `q04-nv12-bars-primary.txt` for
   the bars.

The `expect/` files were carried over from the earlier run of this item. Before use they were
checked against today's logs: `twoplane-expect.py --tolerance 40 --rotation 0 --panel full` on
`logs/pass2/{03..09,14}-cmd.txt` gives the same regions and colours for all eight quadrant files.
The only difference is that `tolerance` is written `40.0` rather than `40`. The bar files depend
only on the bar geometry, which is unchanged.

| Source colour | KVM showed (XR24, 1:1) |
| --- | --- |
| red | (219, 1, 15) |
| green | (28, 254, 20) |
| blue | (18, 1, 230) |
| white | (235, 235, 235) |
| yellow | (233, 250, 21) |
| cyan | (32, 255, 232) |
| magenta | (222, 0, 232) |
| black | (16, 16, 16) |

Why the second file is needed (observed 2026-12-26): the HDMI-to-KVM path itself moves every colour
by 28-40.

- White reads 235 and black reads 16 on XR24, which looks like a limited-range conversion somewhere
  in the capture chain. That is inferred, not measured.
- So the source EXPECT measures mostly the capture path. Bar magenta fails it on XR24 too (40.2
  against 40).
- For an XR24 layer at 1:1, the calibrated check compares the capture with itself (distance 0). It
  means something for the **NV12** and **scaled** layers, which are compared with the XR24 colour
  through the same capture path.
- The tolerance of 15 is the one of the NV12 handoff.

**Strip**: `python3 -I scripts/strip-photo-meta.py` removed one metadata segment from each still.
That was done after camera-check, and the image data is not re-encoded. `--check` prints `CLEAN`
for all 13 stills (`camera-check/strip-check.txt`).

**Pillow** is not installed in this machine's image (`import PIL` fails). camera-check and the scan
below used the repository's pure-Python baseline-JPEG decoder (`scripts/jpeg_decode.py`).

**Pixel scan.** Besides camera-check, every case still was decoded with `scripts/jpeg_decode.py`,
and two things were read:

- the colours of rows 0, 1 and 1076-1079 at the eight bar centres;
- isolated pixels at the vertical seam, x 955-965. An isolated pixel is one that differs by more
  than 60 in a channel from both neighbours 3 px away.

The scan was a scratch script, not kept. Its findings are under each case.

## Q-03: reflections on planes 42 and 49

Primary of every Q-03 request: `P=plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080,zpos=0,pattern=quadrants`.

| Case | Command (after the prefix) | Host UTC step start / still | Still |
| --- | --- | --- | --- |
| 42 reflect-x | `--layer P --layer plane=42,format=XR24,src=640x480,dst=640,300,640x480,zpos=1,alpha=65535,pattern=quadrants,rotation=reflect-x` | 14:06:32 / 14:06:41 | `stills/q03-42-reflect-x.jpg` |
| 42 reflect-y | same, `rotation=reflect-y` | 14:06:53 / 14:07:00 | `stills/q03-42-reflect-y.jpg` |
| 42 both | same, `rotation=reflect-x+reflect-y` | 14:07:13 / 14:07:21 | `stills/q03-42-reflect-xy.jpg` |
| 49 reflect-x | `--layer P --layer plane=49,format=XR24,src=320x240,dst=800,420,320x240,zpos=2,alpha=65535,pattern=quadrants,rotation=reflect-x` | 14:07:34 / 14:07:41 | `stills/q03-49-reflect-x.jpg` |
| 49 reflect-y | same, `rotation=reflect-y` | 14:07:54 / 14:08:02 | `stills/q03-49-reflect-y.jpg` |
| 49 both | same, `rotation=reflect-x+reflect-y` | 14:08:14 / 14:08:22 | `stills/q03-49-reflect-xy.jpg` |

The logs are `logs/pass2/03-cmd.txt` to `08-cmd.txt`. After the hold, `STATE` read back the rotation
that was set on the plane under test (0x11, 0x21, 0x31), with the primary at 0x1 (observed
2026-12-26).

camera-check verdict lines (full output in `camera-check/<case>.txt` and `<case>-kvmcal.txt`):

| Case | Source EXPECT (tol 40) | KVM-calibrated (tol 15) | Window corners seen, TL TR / BL BR |
| --- | --- | --- | --- |
| 42 reflect-x | `VERDICT: PASS`, 8/8, max distance 39.0 | `VERDICT: PASS`, 8/8, max 0.0 | green red / white blue |
| 42 reflect-y | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, max 0.0 | blue white / red green |
| 42 both | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, max 0.0 | white blue / green red |
| 49 reflect-x | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, max 0.0 | green red / white blue |
| 49 reflect-y | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, max 0.0 | blue white / red green |
| 49 both | `VERDICT: PASS`, 8/8, max 39.0 | `VERDICT: PASS`, 8/8, max 0.0 | white blue / green red |

In all four corners, each window matches the prediction of the transform-prediction page (E3, E4,
E5). The primary stays unmirrored (red green / blue white) in every still (observed 2026-12-26).

What the pixel scan found (observed 2026-12-26):

- **No shifted or torn window edge** in any of the six stills.
- **One isolated pixel in the 42-both still**, at (961, 374). That is plane 42's centre column,
  where its white and blue quadrants meet. The four reflect-x and reflect-y stills and the 49-both
  still have none.

**Verdicts:**

- `VERDICT Q-03 plane 42 reflect-x: PASS` (flipped left/right): observed 2026-12-26.
- `VERDICT Q-03 plane 42 reflect-y: PASS` (**flipped** top/bottom, judged with quadrants): observed 2026-12-26.
- `VERDICT Q-03 plane 42 reflect-x+reflect-y: PASS` (both flips). There is one isolated pixel on the window's centre column; its cause was not separated: observed 2026-12-26.
- `VERDICT Q-03 plane 49 reflect-x: PASS`: observed 2026-12-26.
- `VERDICT Q-03 plane 49 reflect-y: PASS` (flipped): observed 2026-12-26.
- `VERDICT Q-03 plane 49 reflect-x+reflect-y: PASS`: observed 2026-12-26.

## Q-04: NV12 on plane 42 at 1:1

**COLOR_ENCODING and COLOR_RANGE**, read by `props`:

- Plane 42, the NV12 plane, has property ids 44/45.
- Plane 34 has ids 36/37 and the same values.
- Plane 49 has neither property.

The values were the same before and after the pass (`logs/pass2/01-cmd.txt`, `16-cmd.txt`).
`plane_commit` sets neither property. Observed 2026-12-26:

```text
COLOR_ENCODING (id 44): enum {ITU-R BT.601 YCbCr=0, ITU-R BT.709 YCbCr=1} = 0 (ITU-R BT.601 YCbCr)
COLOR_RANGE (id 45): enum {YCbCr limited range=0, YCbCr full range=1} = 0 (YCbCr limited range)
```

So every NV12 case used **BT.601, limited range**. That is the driver default, and the encoding in
which `plane_commit` writes its NV12 data
([`stm32mp257-nv12-colour-prediction.md`](stm32mp257-nv12-colour-prediction.md)). The board offers
only BT.601/BT.709 and limited/full, with no BT.2020. That matches the prediction page's source
reading (observed 2026-12-26).

The other three combinations were **not run**. Setting the properties needs a commit that sets
them, and `plane_commit` has no option for that. Adding one would be a code change, which is outside
this item.

| Case | Command (after the prefix) | Host UTC step start / still | Still |
| --- | --- | --- | --- |
| NV12 window, quadrants | `--layer plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080,zpos=0,pattern=quadrants,rotation=reflect-x+reflect-y --layer plane=42,format=NV12,src=640x480,dst=640,300,640x480,zpos=1,alpha=65535,pattern=quadrants` | 14:08:35 / 14:08:43 | `stills/q04-nv12-quadrants.jpg` |
| NV12 window, bars | `--layer plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080,zpos=0 --layer plane=42,format=NV12,src=640x480,dst=640,300,640x480,zpos=1,alpha=65535` | 14:08:55 / 14:09:03 | `stills/q04-nv12-bars.jpg` |
| NV12 full screen, quadrants | `--layer plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080,zpos=0 --layer plane=42,format=NV12,src=1920x1080,dst=0,0,1920x1080,zpos=1,alpha=65535,pattern=quadrants` | 14:09:16 / 14:09:23 | `stills/q04-nv12-full.jpg` |

The logs are `logs/pass2/09-cmd.txt` to `11-cmd.txt`.

Why the primary is at reflect-x+reflect-y in the window case (inferred, from the earlier run): an
unrotated primary is split at x 960, y 540, just like the overlay at `640,300 640x480`. Each overlay
quadrant would then lie on the primary quadrant of the same colour, and the still could not show
where the overlay is. With the primary flipped both ways, every overlay quadrant lies on a different
colour. The still shows red green / blue white inside a white-blue / green-red primary.

camera-check verdict lines (full output in `camera-check/q04-*.txt`):

| Still, EXPECT | Verdict | NV12 regions measured, distance |
| --- | --- | --- |
| window quadrants, `expect/q04-nv12-quadrants.json` (tol 40) | `VERDICT: PASS`, 8/8 | 42-tl (219,1,15) 39.0; 42-tr (30,254,20) 36.1; 42-bl (18,1,230) 30.8; 42-br (235,235,235) 34.6 |
| window quadrants, `-kvmcal` (tol 15) | `VERDICT: PASS`, 8/8 | 0.0, **2.0**, 0.0, 0.0 |
| window bars, `bars-overlay42.json` (tol 40) | `VERDICT: FAIL`: `FAIL  bar4 magenta     measured (222.0,  0.0,232.0) expected (255.0,  0.0,255.0) distance   40.2 tol  40.0` | the other 7 bars PASS, 27.7-39.4 |
| window bars, primary strip `bars-primary-strip.json` (tol 40), XR24 reference | `VERDICT: FAIL`, the **same** magenta line, 40.2 | identical to the overlay except green (28 against 30) |
| window bars, `bars-overlay42-kvmcal.json` (tol 15) | `VERDICT: PASS`, 8/8, max 2.0 (green) | |
| full screen, `expect/q04-nv12-full-kvmcal.json` (tol 15) | `VERDICT: PASS`, 4/4 | 0.0, **2.0**, 0.0, 0.0 |

**Full screen against the four prediction files.** The still was checked against the four files of
[`stm32mp257-session-e-expect/`](stm32mp257-session-e-expect/) (tolerance 15, the command of its
README; `camera-check/q04-nv12-full-session-e-expect.txt`):

| File | Verdict | red / green / blue / white distance |
| --- | --- | --- |
| `q04-bt601-limited.expect` | `VERDICT: FAIL` | 39.0 / 36.1 / 30.8 / 34.6 |
| `q04-bt601-full.expect` | `VERDICT: FAIL` | 24.4 / 25.7 / 17.3 / 0.0 |
| `q04-bt709-limited.expect` | `VERDICT: FAIL` | 45.8 / 53.1 / 33.8 / 34.6 |
| `q04-bt709-full.expect` | `VERDICT: FAIL` | 51.1 / 61.4 / 33.4 / 0.0 |

**No prediction file passes**, and the tolerance was not widened, as that README requires. The
measured colours are red (219,1,15), green (30,254,20), blue (18,1,230) and white (235,235,235).

The same four files were run on the **XR24** primary quadrants of `q03-49-reflect-x.jpg`. In that
still, plane 49's window lies outside all four regions
(`camera-check/q03-49-reflect-x-session-e-expect.txt`). The XR24 still also fails all four, with the
same distances except green (28 against 30, at most 1.3 nearer). So the files' miss is the capture
path's offset, not an NV12 error (inferred 2026-12-26).

The capture path's white of 235 also makes the full-range files look nearer: their white
reference passes with 0.0. That is the XR24 white too, so it says nothing about `COLOR_RANGE`
(inferred). Through this KVM, the prediction files cannot separate the four combinations without
calibration. The calibrated check is the one that carries information.

What the stills show (inferred 2026-12-26):

- Through the same capture path, the NV12 layer shows the XR24 colours to within 2, in one green
  channel.
- That holds in all four quadrants of the window, all eight bars and all four full-screen quadrants.
- The bars' tolerance-40 `FAIL` is the capture path's offset on magenta. The XR24 primary fails in
  exactly the same way, so it is not an NV12 error.
- The prediction page puts the other combinations 15-52 away from BT.601 limited before the capture
  path. So a mis-decode under another combination would likely have shown at tolerance 15. How much
  the capture path's range compression shrinks those gaps was not measured.

What the pixel scan found (observed 2026-12-26):

- The NV12 window edges are clean in the window stills.
- The full-screen NV12 still has no isolated pixel at its seam.
- The window-quadrants still has **one isolated pixel on the primary's vertical seam** at
  (961, 15). That primary is at reflect-x+reflect-y. The same kind of pixel is in the plane-42
  reflect-x+reflect-y still of Q-03, while the unrotated and single-flip seams of the other stills
  are clean.
- Whether these come from the primary transform (Q-02 territory) or from the capture was not
  separated here.

**Verdicts:**

- `VERDICT Q-04 NV12 colours (plane 42, 1:1, COLOR_ENCODING=ITU-R BT.601 YCbCr (0), COLOR_RANGE=YCbCr limited range (0)): PASS`.
  - The window and the full screen are within 2.0 of the XR24 reference through the same capture
    path (green).
  - Against the source colours at tolerance 40, the quadrants pass and the bars fail only on magenta
    (40.2), exactly as the XR24 primary does.
  - Against the four session-E prediction files at tolerance 15, all fail, the same as XR24.
  - Observed 2026-12-26.
- BT.709 and full range: **NOT RUN**, because no tool sets the properties without a code change.

## Q-05: plane 34 upscaled

| Case | Command (after the prefix) | Host UTC step start / still | Still |
| --- | --- | --- | --- |
| 2x, bars | `--layer plane=34,format=XR24,src=960x540,dst=0,0,1920x1080` | 14:09:36 / 14:09:44 | `stills/q05-scale34-bars.jpg` |
| 2x, quadrants | `--layer plane=34,format=XR24,src=960x540,dst=0,0,1920x1080,pattern=quadrants` | 14:09:57 / 14:10:05 | `stills/q05-scale34-quadrants.jpg` |

The logs are `logs/pass2/12-cmd.txt` and `14-cmd.txt`. Both gave `TEST_ONLY ok`, `COMMIT ok` and
`CRTC active=1`. This is outcome **(a)** of
[`stm32mp257-upscale-prediction.md`](stm32mp257-upscale-prediction.md): plane 34 has a scaler and
the upscale is accepted. Observed 2026-12-26.

**LTDC counters.** They were read from the debugfs `state` file, read only, at three points:

- before the cases (`logs/pass2/02-cmd.txt`);
- after the scaled bars (`13-cmd.txt`);
- after the scaled quadrants (`15-cmd.txt`).

Each time they read `transfer_error=0`, `fifo_underrun_error=0`, `fifo_underrun_warning=0` and
`fifo_underrun_rotation=0` (threshold 128). So no underrun was counted while the scaled layer was
shown (observed 2026-12-26). `dmesg | grep -ciE "ltdc|drm|underrun"` printed **2** after the pass.
The lines themselves were not kept, so whether they are boot-time lines was not read.

camera-check verdict lines:

| Still, EXPECT | Verdict |
| --- | --- |
| bars, `bars-full.json` (tol 40) | `VERDICT: FAIL`, only on `FAIL  bar4 magenta     measured (222.0,  0.0,232.0) expected (255.0,  0.0,255.0) distance   40.2 tol  40.0`. That is the capture-path offset the unscaled XR24 primary also has. The other 7 bars PASS |
| bars, `bars-full-kvmcal.json` (tol 15) | `VERDICT: PASS`, 8/8, max 0.0 |
| quadrants, `expect/q05-scale34-quadrants.json` (tol 40) | `VERDICT: PASS`, 4/4, max 39.0 |
| quadrants, `-kvmcal` (tol 15) | `VERDICT: PASS`, 4/4, max 0.0 |

What the pixel scan found (observed 2026-12-26):

- **Bar edges.** Each bar boundary has a 2-3 px ramp of blended colours. At row 540, white to
  yellow at x 238-239 passes through (232,239,197) and (229,236,194). Red to blue at x 1440-1441
  passes through (107,10,126) and (98,1,117).
- **The ramp comes from the scaler, not from the capture.** The unscaled 1:1 bars of
  `q04-nv12-bars.jpg` change in one pixel at the same x. There is no ringing. This fits the bilinear
  filter predicted by the upscale page (inferred).
- **The quadrant seam ramp.** In the scaled quadrants, column 960 differs from both neighbours
  3 px away on every row: it is the blended seam column. The unscaled quadrant stills have no such
  column.
- **The bottom two rows are wrong.** The upscaled layer's **last two output rows (y 1078-1079)**
  have the wrong colour:
  - with bars they are near black, e.g. (2,25,0) under the white bar and (14,13,19) under cyan;
  - with quadrants they are whitish, (221,242,235), under the blue quadrant.

  The unscaled stills keep the source colour down to row 1079, for example (14,2,232) under blue
  in `q03-42-reflect-x.jpg`. In the scaled stills, rows 0 and 1 hold the source colour. Rows
  1076-1077 are near it but moved by up to about 25 (e.g. red (234,0,40)), which fits JPEG ringing
  next to the dark rows (inferred). The earlier run of this item saw the same two bad rows.
- **The cause of the bottom rows is not known.** It may be the vertical filter reading past the
  source's last line. That is a guess, not checked against the driver or RM0457. camera-check does
  not see it, because its regions are away from the edges.

**Verdicts:**

- `VERDICT Q-05 plane 34 upscale 960x540 -> 1920x1080: PASS`. The upscale is accepted and the
  picture covers the whole mode. Colours equal the unscaled XR24 through the same capture path, and
  the edges have bilinear-looking 2-3 px ramps. **Defect seen: the last two output rows show a wrong
  colour** (dark with bars, whitish under blue with quadrants): observed 2026-12-26.
- Downscaling was not tried. The driver refuses it per
  [`stm32mp257-ltdc-scale-check-source.md`](stm32mp257-ltdc-scale-check-source.md), and it is not
  part of this item.
- The runbook's optional second factor `1280x720` and its plane-42 scaled reference were **not
  run**. Q-05 asks for one upscale, and the 2x case answered it.

## What was not run, and why

- Q-01, Q-02 and A1-A6 belong to other items. `twoplane` was built but not run.
- **Q-04 under BT.709 or full range**: no option sets the properties without a code change, which is
  a non-goal.
- **Only one still per case**, not three. The first screenshot of each pair returned the previous
  frame, so one fresh still per case was taken.
- **Bars versions of the Q-03 transforms**: not run, because the quadrants judge every flip.
- The console (`stm32mp257f-dk-console`) and the reset line were **not used**: the board came back
  after both passes.

## State after the session

- The runner printed **`RESTORE: OK`** after both passes (`logs/pass1/session.txt`,
  `logs/pass2/session.txt`, both `runner.txt`). Observed 2026-12-26.
- At 14:10:31 UTC (host), a read over ssh of `systemctl is-active weston-graphical-session
  seatd-weston` gave `active`, `active` (**weston active**). No `/tmp/stm32-session.*` directory
  was left on the board. Observed 2026-12-26.
- At 14:10:37 the KVM showed weston's desktop with its task bar (`stills/end-weston.jpg`). The
  screenshot just before it, at 14:10:31 (`end-stale-first.jpg`), still returned the last case's
  frame. Observed 2026-12-26.
- No flashing, module load, debugfs write, or DRM/udev/seat/U-Boot change was made. Plane 42's
  `alpha` read 32768 after the run, as before it.

## Summary

| Question | Result | Tag |
| --- | --- | --- |
| Q-03, planes 42 and 49: reflect-x, reflect-y, both | All six PASS. Reflect-y shows as flipped. One isolated pixel at the window centre with 42 both | observed 2026-12-26 |
| Q-04, NV12 on plane 42 at 1:1 | PASS under `COLOR_ENCODING` = BT.601 (0) and `COLOR_RANGE` = limited (0), the driver defaults. Within 2 of XR24 through the same capture path, in a window and full screen. The session-E prediction files all fail, as XR24 does. 709/full not run | observed 2026-12-26 |
| Q-05, plane 34 upscale 2x | Accepted and shown (outcome a). Bilinear-looking edges, no underrun counted. The last two output rows are wrong | observed 2026-12-26 |
| KVM capture colour path | XR24 white reads 235 and black 16. Colours are offset by 28-40 from the source | observed 2026-12-26 |

Portability evidence only, never M1, M2 or M3.
