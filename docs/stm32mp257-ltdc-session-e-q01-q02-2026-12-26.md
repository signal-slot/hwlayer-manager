# STM32MP257F-DK (LTDC): session E part 1, Q-01 twoplane colours and Q-02 plane-34 transforms, 2026-12-26

Part 1 of the STM32MP257F-DK picture session E (plan #496, item `pictures-q01-q02`). It answers,
from KVM stills, open questions Q-01 and Q-02 of
[`stm32mp257-open-questions.md`](stm32mp257-open-questions.md) (runbook Q1 and the plane-34 rows of runbook Q6).
Q-01: `twoplane` default, both `--swap-z` phases, `--plane-alpha 32768`. Q-02: rotate-180 and
reflect-x on plane 34, with `plane_commit`'s `pattern=quadrants`.
Earlier sessions without pictures: [sessions A and B](stm32mp257-ltdc-session-2026-11-28.md),
[session C](stm32mp257-ltdc-session-c-2026-11-28.md), [session D](stm32mp257-ltdc-session-d-2026-11-30.md).
Procedure: the session-C runbook, which is not in the tree. It was read with
`git show 3ec4792b:docs/stm32mp257-session-c-runbook.md`; deviations are listed below.

**Portability evidence only.** Nothing here counts toward M1, M2 or M3.

Precondition: the newest `## KVM rehearsal` section of
[`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) (2026-12-26 06:13 UTC, thirteenth
overall) gives the verdict **capture works**.

## Short result

| Case | Verdict | Tag |
| --- | --- | --- |
| Q-01a `twoplane --swap-z`, normal phase | Blocks, background and the opaque overlay are right. Both translucent regions **FAIL** camera-check (distance 76.0 and 85.7 from the premultiplied EXPECT). Their measured colours match the straight-alpha prediction (`#407f40`, `#501050`) within 5.5 and 3.8 once the capture's colour transfer is applied. This is the outcome the runbook predicted | observed 2026-12-26 |
| Q-01a `twoplane --swap-z`, swapped phase | **PASS**, 8 of 8 regions. The overlay is hidden under the opaque background | observed 2026-12-26 |
| Q-01b `twoplane --plane-alpha 32768` | camera-check **PASS**, 8 of 8 regions (translucent regions at 28.0 and 38.3). The measured translucent colours still match the straight-alpha prediction (`#20bf20` at 13.3, `#381838` at 1.8), not the EXPECT (42.2, 39.2). The PASS comes from the capture's colour transfer and the tolerance of 40, not from premultiplied blending (inferred) | observed 2026-12-26 |
| Q-02 plane 34 rotate-180 | **Orientation right**: camera-check PASS on 2 of 2 stills (white top left, blue top right, green bottom left, red bottom right). One of the 2 stills has a small seam defect (see next row) | observed 2026-12-26 |
| Q-02 plane 34 reflect-x | **Orientation right**: camera-check PASS on 3 of 3 stills (green, red / white, blue). A small defect at the centre seam shows on **every** reflect-x still | observed 2026-12-26 |
| Does session A's unstable CRC show as a visible defect? | **Yes, as a small, intermittent defect.** On one line per fleck, 1 to 2 px of the left quadrant's colour run past the vertical seam at x = 960 into the right quadrant. The fleck sits on a different row in every still: 2 to 3 flecks per reflect-x still and 1 fleck on one of the two rotate-180 stills. There were none on the rotation-0 quadrant still and none on twoplane's unrotated edges | observed 2026-12-26 (the flecks); inferred (the link to the CRC, and "a line shifted by 1 to 2 px") |

## Tags, clock and conditions

- observed 2026-12-26: seen on the board, in its logs or in a KVM still in this session. Times are
  host UTC (`date -u` on the task machine), 2026-12-26 10:12:46 to 10:15:12.
- The board clock is not synchronised. It read `2026-12-25T16:02:21Z` at host `2026-12-26T10:13:05Z`,
  so it ran 18 h 10 min 44 s behind (`logs/clock.txt`). The board `DATE` lines in the logs are
  board clock; they are not used as times.
- inferred: a conclusion of this page, not seen directly.
- Build: commit `045ddc324681` (tip of `main` when the item started), with
  `scripts/cross-aarch64.sh --locked -p composition-drm --example twoplane --example plane_commit --example props`
  (aarch64 musl, static; `file` printed `ARM aarch64` for all three). No code was changed.
- Kernel `6.6.129` (ST OpenSTLinux), DRM driver `stm`, mode 1920x1080@60, connector 32, CRTC 41.
  Planes 34 (primary), 42 and 49 (overlays).
- KVM: the leased NanoKVM's own screenshot tool (`cube_screenshot`, default arguments, JPEG
  1920x1080). The first grab (host 10:12:48) worked.
- Runner: `scripts/stm32mp257-session-run.sh` with `BOARD_SSH` taken from the lease and typed at the
  terminal only. It stopped `weston-graphical-session` and `seatd-weston` once for the whole run
  (host 10:13:10 to 10:13:13; the copy came first) and started them again at the end:
  `# END 2026-12-26T10:14:51Z`, **`RESTORE: OK`** (`logs/session.txt`). Binaries went to a fresh
  `/tmp/stm32-session.*` directory, which the runner removed (`cleanup: board session directory removed`;
  `0` session directories left in `/tmp` afterwards, `logs/state-after.txt`).
- Device rules kept: ssh plus KVM only. The console and reset resources were not used. There was no
  reboot, no flashing, no module load, no debugfs write and no DRM, udev, seat or U-Boot change.
  The debugfs reads (`dri/0/state`) were read only.
- No board address, host name or credential is in any file. The `dmesg` tails in the logs held
  network-stack `icmp` lines with addresses. `scripts/redact-board-log.sh` replaced those addresses
  with `<ip>` before the files were committed. The runner's host scratch path is shown as `<out>`.

## Commands

All in one runner invocation (`logs/cmds.txt`; each command's output with host-UTC headers is
`logs/NN-cmd.txt`):

```sh
BOARD_SSH=<from the lease> scripts/stm32mp257-session-run.sh --out <out>/run --cmds <out>/cmds.txt \
  --bin target/aarch64-unknown-linux-musl/release/examples/twoplane \
  --bin target/aarch64-unknown-linux-musl/release/examples/plane_commit \
  --bin target/aarch64-unknown-linux-musl/release/examples/props
```

| Step | Host UTC start → end | Command | Result |
| --- | --- | --- | --- |
| 01 | 10:13:13 → 10:13:14 | `./props /dev/dri/card0` | read only. zpos 34/42/49 = 0/1/2. Plane 34 and plane 42 `COLOR_ENCODING` = BT.601, `COLOR_RANGE` = limited (not needed for this part) |
| 02, 04, 06, 11, 13, 15 | between the cases | `grep -E "transfer_error\|fifo_underrun" /sys/kernel/debug/dri/0/state; dmesg \| tail -5` | all counters 0 after every case (`transfer_error`, `fifo_underrun_error`, `fifo_underrun_warning`, `fifo_underrun_rotation`). The only new kernel lines were network `icmp` lines; there were no DRM or LTDC lines |
| 03 (Q-01a) | 10:13:14 → 10:13:34 | `./twoplane /dev/dri/card0 --frames 1200 --swap-z` | `VERDICT twoplane: PASS 1200 frames on two planes, 1200 latched, 2398 released, 0 late, driver stm mode 1920x1080@60.000Hz, swapz=ran` |
| 05 (Q-01b) | 10:13:35 → 10:13:55 | `./twoplane /dev/dri/card0 --frames 1200 --plane-alpha 32768` | `VERDICT twoplane: PASS 1200 frames ... swapz=off`, `elapsed_s=19.998` |
| 07–09 | 10:13:55 → 10:13:56 | `./plane_commit --device /dev/dri/card0 --test-only-only --layer Q[,rotation=180\|reflect-x]` | `TEST_ONLY ok` for rotation 0, `0x4` (180) and `0x11` (reflect-x); `CRTC active=1` |
| 10 (reference) | 10:13:56 → 10:14:11 | `./plane_commit --device /dev/dri/card0 --hold-ms 15000 --layer Q` | `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=34 ... rotation=0x1`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` |
| 12 (Q-02 180) | 10:14:12 → 10:14:27 | `./plane_commit --device /dev/dri/card0 --hold-ms 15000 --layer Q,rotation=180` | `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=34 ... rotation=0x4`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` |
| 14 (Q-02 reflect-x) | 10:14:27 → 10:14:43 | `./plane_commit --device /dev/dri/card0 --hold-ms 15000 --layer Q,rotation=reflect-x` | `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=34 ... rotation=0x11`, `CRTC active=1`, `RECOVER ok`, `RESTORE ok` |

`Q` = `plane=34,format=XR24,src=1920x1080,dst=0,0,1920x1080,pattern=quadrants`.

EXPECT files: `scripts/twoplane-expect.py logs/NN-cmd.txt --out expect/<case>` on each run's own
`EXPECT` lines (defaults: `--panel full`, `--rotation 0`, tolerance 40, region size 0.02):
`expect/q01a/expect-normal.json`, `expect/q01a/expect-swapped.json`, `expect/q01b/expect-normal.json`,
`expect/q02-ref0/expect-commit.json`, `expect/q02-p180/expect-commit.json` and
`expect/q02-prx/expect-commit.json`. Each still was judged with
`python3 scripts/camera-check.py STILL EXPECT --rotation 0 --panel full`, and the full output is in
`camera-check/<still>.txt`.

Stills: `stills/*.jpg`. `python3 -I scripts/strip-photo-meta.py` removed 1 metadata segment from each.
`--check` prints `CLEAN` for all 17 JPEGs and for the 5 PNG crops in `stills/crops/`.

### Deviations from the runbook

- **One stop window for both questions.** The runbook stops weston once per part. Here one runner
  call ran Q-01 and Q-02 back to back, which kept the stop window short (101 s, host 10:13:10 to
  10:14:51).
- **Longer runs.** twoplane ran with `--frames 1200`, the runbook's own fallback for a slow KVM, and
  plane_commit held for 15000 ms instead of 10000 ms.
- **Q-02 uses quadrants on the primary alone.** This is the runbook §4.1 form (`rotation=...` on
  plane 34, no overlay), plus one rotation-0 reference still. The bars cases `Q6-p180` and `Q6-pRX`
  (primary plus overlay `O`) were not run: quadrants judge both transforms, and the bars cannot tell
  180 from reflect-x.
- **JPEG, not PNG.** The KVM tool returns baseline JPEG, which camera-check decodes without Pillow
  (Pillow is not installed on this task machine).
- **Two grabs per case instead of three on rotate-180.** The first grab of each plane_commit case
  showed the previous picture (next section), so rotate-180 has 2 usable stills and reflect-x has 3.

## How the stills were timed, and how stale they can be

Each grab was started once the runner had written the step's header, which it does just before
the command starts, and again a few seconds later. Each grab took 2 to 4 s, and one took 20 s. The
NanoKVM served frames that were several seconds old (observed 2026-12-26):

- `q01a-0-stale-launcher.jpg` (returned 10:13:17, 3 s after twoplane started) still shows weston's
  launcher, as the kill-recovery page warned.
- twoplane draws a frame counter (8 squares, most significant bit left, `frame mod 256`) and a white
  bar that moves 16 px per frame (`x = 16·frame mod 1872`). Together these give the frame number of
  each normal-phase still exactly: g1 frame 139, g2 frame 325, g3 frame **593**, which is 7 frames
  before the swap at 600. g3 was returned at 10:13:34, which is about when the 1200-frame run ended,
  so the frame was about 9 s old. In Q-01b, g1 is frame 218 and g2 is frame 458.
- `q01a-swapped.jpg` was returned at 10:13:39, after step 03 had ended (10:13:34). Its content is
  the swapped phase: no overlay, no counter, and the bar at x = 1520, which fits frames 680, 797,
  914, 1031 or 1148, all after the swap. So it is a picture of the swapped phase as scanned out,
  served late by the KVM.
- `q02-p180-0-stale-ref.jpg` and `q02-prx-0-stale-p180.jpg` were taken during the 180 and reflect-x
  holds but show the previous case. camera-check FAILs them against their own EXPECT, as it should.
  They are kept as evidence of the lag and are not used for any verdict.
- `q02-prx-g3-after-run.jpg` was returned at 10:15:05. By then the reflect-x run had ended
  (10:14:43) and weston was active again (10:14:51), but the still still shows the reflect-x
  picture. It is counted as a reflect-x still, identified by its content; its time is not used.

So every still is identified by what it shows, not by when it was returned (inferred).

## Q-01: twoplane pixel colours

Pictures: `stills/q01a-normal-g1.jpg`, `-g2.jpg` and `-g3.jpg` (returned 10:13:20, 10:13:25 and
10:13:34; frames 139, 325 and 593), `stills/q01a-swapped.jpg` (10:13:39), and
`stills/q01b-alpha-g1.jpg` and `-g2.jpg` (10:13:43 and 10:14:03; frames 218 and 458). twoplane
placed the background on plane 34 (zpos 0) and the 384x540 overlay on plane 42 (zpos 1) at
960,270, with blend `premultiplied` (the default, which every LTDC plane offers).

camera-check lines, Q-01a normal (the same in all three stills; `camera-check/q01a-normal-g*.txt`):

```text
PASS  background       measured ( 44.0, 44.0, 44.0) expected ( 32.0, 32.0, 32.0) distance   20.8 tol  40.0
PASS  red block        measured (219.0,  1.0, 15.0) expected (255.0,  0.0,  0.0) distance   39.0 tol  40.0
PASS  blue block       measured ( 18.0,  1.0,230.0) expected (  0.0,  0.0,255.0) distance   30.8 tol  40.0
PASS  green block uncovered measured ( 28.0,254.0, 20.0) expected (  0.0,255.0,  0.0) distance   34.4 tol  40.0
PASS  overlay opaque over green measured (233.0,250.0, 21.0) expected (255.0,255.0,  0.0) distance   30.8 tol  40.0
PASS  overlay opaque over background measured (233.0,250.0, 21.0) expected (255.0,255.0,  0.0) distance   30.8 tol  40.0
FAIL  overlay translucent over green measured ( 76.0,134.0, 73.0) expected (128.0,127.0,128.0) distance   76.0 tol  40.0
FAIL  overlay translucent over background measured ( 81.0, 19.0, 86.0) expected (144.0, 16.0,144.0) distance   85.7 tol  40.0
VERDICT: FAIL
```

Q-01a swapped (`camera-check/q01a-swapped.txt`):

```text
PASS  background       measured ( 44.0, 44.0, 44.0) expected ( 32.0, 32.0, 32.0) distance   20.8 tol  40.0
PASS  red block        measured (219.0,  1.0, 15.0) expected (255.0,  0.0,  0.0) distance   39.0 tol  40.0
PASS  blue block       measured ( 18.0,  1.0,230.0) expected (  0.0,  0.0,255.0) distance   30.8 tol  40.0
PASS  green block uncovered measured ( 28.0,254.0, 20.0) expected (  0.0,255.0,  0.0) distance   34.4 tol  40.0
PASS  overlay opaque over green measured ( 28.0,254.0, 20.0) expected (  0.0,255.0,  0.0) distance   34.4 tol  40.0
PASS  overlay opaque over background measured ( 44.0, 44.0, 44.0) expected ( 32.0, 32.0, 32.0) distance   20.8 tol  40.0
PASS  overlay translucent over green measured ( 28.0,254.0, 20.0) expected (  0.0,255.0,  0.0) distance   34.4 tol  40.0
PASS  overlay translucent over background measured ( 44.0, 44.0, 44.0) expected ( 32.0, 32.0, 32.0) distance   20.8 tol  40.0
VERDICT: PASS
```

Q-01b `--plane-alpha 32768` (the same in both stills; `camera-check/q01b-alpha-g*.txt`):

```text
PASS  background       measured ( 44.0, 44.0, 44.0) expected ( 32.0, 32.0, 32.0) distance   20.8 tol  40.0
PASS  red block        measured (219.0,  1.0, 15.0) expected (255.0,  0.0,  0.0) distance   39.0 tol  40.0
PASS  blue block       measured ( 18.0,  1.0,230.0) expected (  0.0,  0.0,255.0) distance   30.8 tol  40.0
PASS  green block uncovered measured ( 28.0,254.0, 20.0) expected (  0.0,255.0,  0.0) distance   34.4 tol  40.0
PASS  overlay opaque over green measured (129.0,255.0, 21.0) expected (128.0,255.0,  0.0) distance   21.0 tol  40.0
PASS  overlay opaque over background measured (138.0,147.0, 32.0) expected (144.0,144.0, 16.0) distance   17.3 tol  40.0
PASS  overlay translucent over green measured ( 50.0,206.0, 45.0) expected ( 64.0,191.0, 64.0) distance   28.0 tol  40.0
PASS  overlay translucent over background measured ( 61.0, 32.0, 62.0) expected ( 88.0, 24.0, 88.0) distance   38.3 tol  40.0
VERDICT: PASS
```

### The capture's colour transfer, and which blend model the pictures fit

The KVM path changes the colours a lot: white reads 235, `#202020` reads 44, and pure red reads
(219,1,15). The red block's 39.0 is only just inside tolerance 40. The raw distances therefore
mix the capture's colour shift with the blend. To separate the two, the six opaque colour pairs
of these stills were fitted with a least-squares affine colour transfer: `#202020`, `#ff0000`,
`#00ff00`, `#0000ff`, the opaque `#ffff00` overlay and the quadrant white `#ffffff`. The residuals
were 0.1 to 3.3. Each prediction was then mapped through the fit
(`camera-check/q01-capture-fit.txt`; host analysis, inferred):

| Region | Measured | Premultiplied EXPECT through the fit | Distance | Straight-hardware prediction through the fit | Distance |
| --- | --- | --- | --- | --- | --- |
| Q-01a translucent over green | (76,134,73) | `#807f80` → (126,124,126) | 73.2 | `#407f40` → (74,129,72) | **5.5** |
| Q-01a translucent over background | (81,19,86) | `#901090` → (133,16,137) | 72.9 | `#501050` → (81,22,83) | **3.8** |
| Q-01b opaque over green | (129,255,21) | `#80ff00` → (131,252,21) | 3.6 | same | 3.6 |
| Q-01b opaque over background | (138,147,32) | `#909010` → (138,145,32) | 2.4 | `#8f8f0f` → (137,144,31) | 3.5 |
| Q-01b translucent over green | (50,206,45) | `#40bf40` → (77,190,73) | 42.2 | `#20bf20` → (51,193,46) | **13.3** |
| Q-01b translucent over background | (61,32,62) | `#581858` → (88,29,90) | 39.2 | `#381838` → (62,31,63) | **1.8** |

The predicted colours are the runbook's `scripts/alpha-mode-expect.py` rows (`mismatch
hw=straight buffer=premultiplied`).

VERDICT Q-01a normal: **FAIL as predicted**. The opaque regions and the blocks are right, and both
translucent regions measure the straight-alpha colours (about half the stored colour), not the
premultiplied EXPECT. — observed 2026-12-26 (picture); the blend-model attribution is inferred.

VERDICT Q-01a swapped: **PASS**. With the swapped zpos the overlay is hidden under the opaque
background, and all 8 regions show background and block colours. — observed 2026-12-26.

VERDICT Q-01b plane-alpha 32768: **camera-check PASS, but the colours fit straight alpha, not
the EXPECT.** The opaque overlay is visibly half-transparent (yellow over green reads `#80ff00`,
yellow over background reads `#909010`), so plane alpha works. The translucent regions sit 1.8 and
13.3 from the straight prediction and 39 to 42 from the EXPECT. The runbook's "FAIL, marginal" did
not appear only because the capture compresses colours toward each other at tolerance 40. —
observed 2026-12-26 (picture, plane alpha visible); inferred (blend model).

This agrees with the session-A CRC result (Q2, observed 2026-11-27): this LTDC blends straight
(`out = Cs·α + Cd·(1 − α)`) even when the plane's `pixel blend mode` says `Pre-multiplied`. This
is the first picture of that (observed 2026-12-26; the model is inferred from the fit).

## Q-02: plane-34 rotate-180 and reflect-x (quadrants)

`pattern=quadrants`: the source is red top left, green top right, blue bottom left and white bottom
right (read from source, `plane_commit.rs` header). plane_commit wrote its own `EXPECT` lines for
each rotation (phase `commit`).

| Case | TEST_ONLY | COMMIT | CRTC active | RECOVER / RESTORE | Usable stills | camera-check | Picture | Seam flecks |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| reference, rotation 0 | ok | ok | 1 | ok / ok | `q02-ref0-g1.jpg` (10:14:12) | PASS 4/4 regions | red, green / blue, white | 0 |
| rotate-180 (`0x4`) | ok | ok | 1 | ok / ok | `q02-p180-g1.jpg` (10:14:19), `q02-p180-g2.jpg` (10:14:24) | PASS, PASS | white, blue / green, red | 1 (g1, row 12), 0 (g2) |
| reflect-x (`0x11`) | ok | ok | 1 | ok / ok | `q02-prx-g1.jpg` (10:14:37), `q02-prx-g2.jpg` (10:14:42), `q02-prx-g3-after-run.jpg` (10:15:05) | PASS, PASS, PASS | green, red / white, blue | 3 (rows ~30, 813, 867), 2 (~200, 309), 2 (~84, 435) |

camera-check lines (each of the 2 rotate-180 and 3 reflect-x stills gave the same four lines with
its own EXPECT; `camera-check/q02-*.txt`):

```text
PASS  34-tl            measured (219.0,  1.0, 15.0) expected (255.0,  0.0,  0.0) distance   39.0 tol  40.0
PASS  34-tr            measured ( 28.0,254.0, 20.0) expected (  0.0,255.0,  0.0) distance   34.4 tol  40.0
PASS  34-bl            measured ( 18.0,  1.0,230.0) expected (  0.0,  0.0,255.0) distance   30.8 tol  40.0
PASS  34-br            measured (235.0,235.0,235.0) expected (255.0,255.0,255.0) distance   34.6 tol  40.0
VERDICT: PASS
```

The `34-tl` etc. names are the source quadrants. plane_commit's EXPECT moves their sample points
by the rotation (for 180, `34-tl` is sampled at 1440,810), so a PASS means each source quadrant
landed where the transform puts it.

### The seam defect

A fleck scan of the seam column (x = 960 ± 4) found thin horizontal flecks
(`camera-check/q02-seam-fleck-scan.txt`). A fleck is a pixel that differs strongly from the pixels
two rows above and below, which agree with each other. The flecks were on **every** reflect-x
still, on one of the two rotate-180 stills, and on **none** of the rotation-0 still or the two stale
stills. The same scan of twoplane's unrotated block and overlay edges found nothing except the frame
counter's own squares (row 288), which are picture content. Enlarged crops (8x, 64x32 px around the
seam; PNG):

- `stills/crops/q02-prx-g1-x960-y813-8x.png`: one line where the white of the bottom-left quadrant
  reaches 1 to 2 px into the blue quadrant;
- `stills/crops/q02-prx-g2-x960-y200-8x.png`: one line where the green of the top-left quadrant
  reaches into the red quadrant;
- `stills/crops/q02-prx-g1-x960-y30-8x.png` and `stills/crops/q02-p180-g1-x960-y12-8x.png`: the
  same at other rows;
- `stills/crops/q02-ref0-g1-x960-y200-8x.png`: the rotation-0 control, a clean seam.

The flecks are surrounded by JPEG ringing inside their 16x16 block, so their exact width is not
measurable from these stills. They are on a different row in every still.

VERDICT Q-02 rotate-180: **orientation right, small intermittent defect** (1 seam fleck in 2
stills). — observed 2026-12-26.

VERDICT Q-02 reflect-x: **orientation right, small intermittent defect** (2 to 3 seam flecks in
each of 3 stills, on different rows). — observed 2026-12-26.

Is the unstable CRC of session A a visible defect? **Yes, a small one.** Session A (observed
2026-11-27) saw a frame-to-frame changing CRC for reflect-x on the primary, alone or as part of
180. Here those two transforms, and only they, show single-line flecks at a colour edge that change
row from still to still. Picture and CRC agree: the mirrored scanout is not stable from frame to
frame, and on some lines the mirrored line seems to start 1 to 2 px off (inferred). The flecks are
too small to change any camera-check region. That they come from the board and not from the
capture is inferred from the controls: there were no flecks on the unrotated stills taken through
the same KVM. There were few controls (1 quadrant still at rotation 0 and 6 twoplane stills), and
the cause was not separated from the capture by any other means.

None of the plane_commit runs moved the LTDC counters (all 0), and no new kernel line came from
DRM or LTDC (observed 2026-12-26).

## Not run, and why

- Q-03 (reflections on planes 42 and 49), Q-04 (NV12), Q-05 (plane-34 upscale) and A1–A6 belong to
  other items of the plan (`pictures-q03-q05`, `scenarios-a1-a6`).
- The runbook's bars cases with the overlay (`Q6-p180`, `Q6-pRX` with `O`) were not run, because
  the quadrant cases answer Q-02 (see the deviations above).
- The prediction pages and EXPECT files of the plan for Q-01 and Q-02 (`twoplane-alpha-prediction`,
  `transform-prediction`, `expect-q01`, `expect-q02-q03`; `docs/stm32mp257-session-e-expect/`) were
  not in the tree when this ran. The EXPECT files here come from the examples' own `EXPECT` lines
  through `scripts/twoplane-expect.py`, and the blend predictions come from the runbook's
  `alpha-mode-expect.py` table.
- 90 and 270 were never committed or tried (runbook device rule).
- Console and reset were not needed: the board came back by itself.

## State after the session

```text
State after the session
Host 2026-12-26T10:15:01Z (observed 2026-12-26): Weston started again by the runner
(`# END 2026-12-26T10:14:51Z`, RESTORE: OK), plane 34 shows `allocated by = weston`, CRTC
`active=1`, counters `transfer_error=0 fifo_underrun_error=0 fifo_underrun_warning=0
fifo_underrun_rotation=0`, `dmesg` new lines: 4 since the state-before read (1061 -> 1065), all
network `icmp` lines, none from DRM or LTDC; /tmp session directories left: 0.

$ systemctl is-active weston-graphical-session seatd-weston
active
active
```

The KVM showed weston's launcher again at host 10:15:12 (`stills/99-after-weston.jpg`).
`stills/00-before-weston.jpg` (10:12:48) is the same launcher before the run. The board was left
with weston active.

One property was left changed: plane 42's `alpha` read 32768 in the later plane_commit runs (its
`PLANE` lines). That value was left over from `twoplane --plane-alpha 32768`, and plane 42 was not
on the CRTC at the time. A later item that uses plane 42 should set `alpha=65535` itself
(observed 2026-12-26).

## Summary

| Question | Answer | Tag |
| --- | --- | --- |
| Q-01 | Default normal phase: opaque regions right; translucent regions at the straight-alpha colours, so camera-check FAILs, as predicted. Swapped phase: PASS. `--plane-alpha 32768`: camera-check PASS, with colours that fit straight alpha | observed 2026-12-26 |
| Q-02 | Rotate-180 and reflect-x on plane 34 show the right orientation (camera-check PASS on every usable still). Both show small, intermittent single-line flecks at the vertical seam, the visible form of session A's unstable CRC | observed 2026-12-26 (pictures); inferred (link to the CRC) |

Portability evidence only; counts toward none of M1, M2 or M3.

## Artefacts

Under [`stm32mp257-ltdc-session-e-q01-q02-2026-12-26/`](stm32mp257-ltdc-session-e-q01-q02-2026-12-26/):

| Path | What |
| --- | --- |
| `stills/*.jpg` | the 17 KVM stills, metadata stripped (`CLEAN`) |
| `stills/crops/*.png` | 5 enlarged seam crops made on the host from the stripped stills (`CLEAN`) |
| `logs/NN-cmd.txt` | each runner step with host-UTC headers and `CMD-EXIT` (redacted) |
| `logs/session.txt`, `logs/runner.txt` | runner start/end and `RESTORE: OK` |
| `logs/cmds.txt` | the commands file given to the runner |
| `logs/clock.txt`, `logs/state-before.txt`, `logs/state-after.txt` | board clock against host clock; state with weston up before and after |
| `expect/*/expect-*.json` | camera-check EXPECT files from the run logs |
| `camera-check/*.txt` | camera-check output for every still, with the command line |
| `camera-check/q01-capture-fit.txt` | the capture-colour fit and the mapped predictions |
| `camera-check/q02-seam-fleck-scan.txt` | the seam fleck scan |
