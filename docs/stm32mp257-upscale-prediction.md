# STM32MP257F-DK session E, Q-05: predicted picture for the plane-34 upscale, 2026-12-26

Date: 2026-12-26 (host UTC date when written). **Portability evidence only**; it
counts toward neither M1, M2 nor M3. **No board was touched**: this page is a
prediction written before the run, to be compared with the camera-check verdicts
on the session page. Nothing here is an observation.

Tags: **read from source** (a file read on the date given), **inferred**
(reasoning from the read text), **observed** (an earlier board run, quoted).

## The case

The session-C runbook (`git show 3ec4792b:docs/stm32mp257-session-c-runbook.md`,
not restored) names it `Scale34`: plane 34 alone, a smaller source upscaled 2x to
the mode, `plane_commit` command

```sh
plane_commit --device /dev/dri/card0 --hold-ms 10000 \
  --layer plane=34,format=XR24,src=960x540,dst=0,0,1920x1080
```

(optional second factor `src=1280x720`, same `dst`). Mode 1920x1080@60Hz, kernel
6.6.129 (observed 2026-11-27, `stm32mp257-ltdc-board.md`). `plane_commit` prints
`TEST_ONLY ok|<errno>`, then `COMMIT ok|<errno>`, `HOLD`, `CRTC active=N`, then
`RECOVER` and `RESTORE` lines (`plane_commit.rs`, header and `main` flow, read
2026-12-26). The runbook's EXPECT is `e-full.json`: the bars across the whole
screen, checked with
`python3 scripts/camera-check.py GRAB e-full.json --rotation 0 --panel full`.

The source buffer is the default `pattern=bars`: eight equal vertical bars
(`bar_at(x, w) = x * 8 / w`), left to right white, yellow, cyan, green, magenta,
red, blue, black, identical in every row (`plane_commit.rs` `BARS`, `bar_at`,
read 2026-12-26). In a 960-wide source each bar is 120 px; scaled 2x each is 240
screen px, with boundaries at x = 240, 480, ... 1680.

## Which driver

The board runs the ST tree (`st,stm32mp25-ltdc`, kernel 6.6.129). Read
2026-12-26, fetched with `curl` into a scratch directory outside the repository:

| File | Pinned to | Used for |
|---|---|---|
| ST `STMicroelectronics/linux`, tag `v6.6-stm32mp`, `drivers/gpu/drm/stm/ltdc.c` (2943 lines), commit `548f960c059bc4b9165cb69895fd67551f6061ca` | the board's series | outcomes (a), (c) and the refusal in (b) |
| mainline `torvalds/linux`, tag `v6.18`, `drivers/gpu/drm/stm/ltdc.c` (2113 lines), commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` | upstream today | the contrast in (b) |

The tag-to-commit mapping was taken from the GitHub API on the same date. Line
numbers below are of those files.

## Outcome (a): the plane has a scaler and it works

Prediction: `TEST_ONLY ok`, `COMMIT ok`, `CRTC active=1`; the picture is the eight
bars across the full 1920 px, each 240 px wide.

Read from source (2026-12-26, ST `v6.6-stm32mp`):

- `ltdc_plane_atomic_check`, `ltdc.c:1566-1605`: with
  `ldev->caps.plane_scaling[plane->index]` true, a non-YUV format passes unless
  `src_w > crtc_w` or `src_h > crtc_h` (`1585-1602`). XR24 960x540 to 1920x1080
  passes.
- `ltdc_plane_atomic_update`, `ltdc.c:1979-2005`: `LXCR_SCEN` is set when the
  layer can scale and the sizes differ; the input size goes to `LTDC_L1SISR`, the
  output size to `LTDC_L1SOSR`, the factors come from `calculateScalingFactor`
  (`1611-1618`, `((in - 1) << 12) / (out - 1)`).
- `plane_scaling[i]` is bit 31 (`LXCR_C1R_SCA`, `ltdc.c:241`) of `LTDC_L1C1R + i *
  LAY_OFS`, read at probe (`2575-2583`).

What the filtering should look like on this pattern (**inferred** from RM0457 rev
5, 53.5.10, p. 2864, "bilinear", "very good results for ratios 1x to 2x", read
2026-12-26 in `stm32mp257-rm0457-ltdc-scaling.md`; 2x is at the top of the good
range):

- The bars are constant down every column, so vertical filtering changes nothing
  visible. Only horizontal filtering shows.
- Each bar boundary is a hard step in the source (for example white to yellow:
  blue 255 to 0). Bilinear interpolation turns it into a ramp of about one
  source pixel, so about 2 screen px: one or two intermediate columns whose
  colour is a blend of the two neighbours (white|yellow gives a pale yellow
  column; blue|black a dark blue one; red|blue a dark magenta one). Inside a bar
  the colour stays flat and exact.
- No ringing or overshoot (bilinear has none). A bar-edge ramp wider than about
  4 px, or stair-steps of 2 px with no intermediate colour, would mean nearest
  neighbour or a wrong factor. Camera or HDMI capture will soften the ramp
  further, so judge by eye on the PNG, not only by the verdict.
- Bar widths: 240 px each, boundaries within 1 to 2 px of x = 240k. The driver's
  factor `((in - 1) << 12) / (out - 1)` differs in form from the manual's worked
  formula `65536 * in / out` (see the RM0457 page), so a sub-pixel to few-pixel
  shift of the last bars is possible. Inferred, not a failure.

camera-check: `e-full.json` passes on bar centres. Its regions average 16x16
samples inside a bar, so the 2 px edge ramps are invisible to it (the runbook
says to keep regions away from edges). Filtering is judged only by looking at the
grab.

## Outcome (b): the plane has no scaler and the atomic commit is refused

Prediction: `TEST_ONLY EINVAL` and `COMMIT EINVAL` (errno 22). `plane_commit`
maps errno 22 to `EINVAL` (`plane_commit.rs:798`, read 2026-12-26). The refusal is
in the plane's `atomic_check`:

- ST `v6.6-stm32mp`: `ltdc.c:1598-1601`, the `else` branch of
  `if (ldev->caps.plane_scaling[plane->index])`: `src_w != crtc_w || src_h !=
  crtc_h` gives `DRM_DEBUG_DRIVER("Scaling is not supported on layer %d")` and
  `return -EINVAL`. This is the case where bit 31 of `LTDC_LxC1R` read 0 at
  probe. Read from source 2026-12-26. The message is `DRM_DEBUG_DRIVER`, so it
  reaches dmesg only with the `drm.debug` driver bit; the errno is the evidence.
- Mainline `v6.18`: `ltdc.c:1237-1260`, the check "Reject scaling" returns
  `-EINVAL` with "Scaling is not supported" (`drm_dbg_driver`, near line 1256)
  for any size difference on every plane, because mainline has no scaler code
  (it defines `LXCR_C1R_SCA` at `ltdc.c:219` and never uses it). Read from
  source 2026-12-26. It matters only if the board ran a mainline kernel, which it
  does not (6.6.129 ST tree); under mainline every plane would refuse, planes 42
  and 34 included.

The core turns the plane callback's -EINVAL into the errno of `drmModeAtomicCommit`
(inferred, standard `drm_atomic_helper_check_planes` behaviour; not read here).
A refused real commit leaves the CRTC off until `RECOVER` (runbook, session B
note), so the grab during the hold may show no signal or black, and the
`RECOVER ok` line and the `CRTC active` line must be recorded.

## Outcome (c): the commit is accepted but the picture is not scaled

Prediction: low likelihood on this driver. The ST code that accepts a size
difference (`plane_scaling` true) is the same code that sets `LXCR_SCEN` and the
scaler registers (`1979-2005`), so an accepted scaled commit with no scaling
would need a hardware or programming fault, not a different driver branch
(inferred). Candidate faults, all inferred:

- the scaler registers are not shadowed ("assumed static", RM0457 rev 5, p. 2875)
  yet the driver writes them with `SCEN` in the same update; a latch ordering
  problem could leave `SCEN` effective with stale factors, or the opposite;
- the driver writes `val`, the output-size word it just built for `LTDC_L1SOSR`, to
  the horizontal phase register `LTDC_L1SHSPR` (`ltdc.c:1997`, whose comment says
  "vertical scaling phase") and `val + (1 << 12)` to the vertical phase register
  `LTDC_L1SVSPR` (`2004`). These are phase registers, not sizes, so the phases
  look wrong in the source. Expect at worst an offset or a shift of the picture;
  whether it matters on hardware is unknown (inferred);
- factors above the 16-bit field (not reached at 2x).

What an accepted-but-unscaled picture would look like: the layer window is the
`dst` rectangle (1920x1080) but the framebuffer is 960x540. Without `SCEN` the
hardware reads the buffer at 1:1 with the line pitch of the 960-wide buffer, so
the visible result is undefined from the page's point of view: most likely the
bars at 1:1 in the top-left (bar width 120 px, eight bars spanning 960 px) with
garbage, repeated or black content beyond the buffer's 960 columns and 540 rows,
or the buffer read past its end. Inferred; no source says which.

## Telling the three apart

First the log, because the picture alone cannot separate (b) from a black (c):

| | `TEST_ONLY` | `COMMIT` | picture during hold |
|---|---|---|---|
| (a) scaler works | ok | ok | bars fill the screen, bar boundaries at x = 240k |
| (b) no scaler | `EINVAL` | `EINVAL` | no new picture: no signal, black, or whatever the previous state left; `CRTC active` may be 0 until `RECOVER` |
| (c) accepted, not scaled | ok | ok | bars at 1:1 or garbage, content confined to the top-left 960x540 area or wrong elsewhere |

With `camera-check.py` (use `--rotation 0 --panel full`, as in the runbook):

1. `e-full.json` (bars across 0 0 1920 1080, from `bars-expect.py`). PASS only in
   (a). In (c) the centres of bars 2 to 7 (x = 360 ... 1680) fall outside the
   960-px content or in the wrong bar, so most regions FAIL. In (b) all regions
   FAIL as well (black or the previous picture).
2. To split (b) from (c) by picture, a second EXPECT for the unscaled layout:
   `bars-expect.py e-unscaled.json 0 0 960 540`. PASS means (c). Also a black
   expectation, or the absence of any bar colours, for the (b) picture: camera
   check's `absent` list can assert that the bar colours are not present
   (`"absent": [{"colour": [255, 0, 0], ...}]`, see `camera-check-README.md`).
   The log lines (`TEST_ONLY`/`COMMIT` errno) decide (b); the picture only
   confirms it.
3. Filtering is not measurable by `camera-check.py` (region means, 16x16 grid
   inside a region, tolerance 40). Open the PNG and look at the edge columns; write
   the width of the ramp in pixels on the session page.
4. Optional: the 1280x720 second factor (1.5x, inside the manual's 1x to 2x good
   range) should give bars of 240 px each too (1920 / 8), with ramps of about
   1.5 px: a different ramp, same bar centres, so the same `e-full.json`.

## What each outcome says about plane 34 being layer 1

The mapping layer 1, 2, 3 = plane 34, 42, 49 is **inferred** (session C; RM0457 does
not name planes). Facts it is tested against: RM0457 rev 5 gives `SCA` reset 1 on
layers 1 and 2 and 0 on layer 3 (`LTDC_LxC1R`, 53.8.32, pp. 2900-2901, read
2026-12-26); observed 2026-11-27: plane 42 scales, plane 49 does not.

- **(a)**: plane 34 has `SCA` = 1. That fits the mapping 34 = layer 1 (or layer 2,
  but 42 is already the second layer). It confirms the mapping only together with
  the manual: layers with a scaler are 1 and 2, and 42 is layer 2, so the third
  scaling plane must be layer 1. A single picture cannot say more.
- **(b)**: plane 34 reads `SCA` = 0, as only layer 3 does per the manual, which
  would make plane 34 layer 3, contradicting plane 49 (observed not scaling) being
  the third layer. So (b) says the mapping or one of the earlier observations is
  wrong: recheck `plane->index` against plane id, and the 2026-11-27 note that
  planes 34 and 42 accepted a 32x upscale in TEST_ONLY (documents disagree on
  that point, see `stm32mp257-ltdc-q4-manual-short.md`). Plane 34 is not layer 1
  with a scaler in that case.
- **(c)**: the check passed, so `plane_scaling[34's index]` is true: plane 34 has
  `SCA` = 1 and fits layer 1 as in (a); the failure is in the scaler programming
  or hardware, not in the mapping. Record the registers if a register read is
  possible; do not call plane 34 non-scaling.

Neither picture proves the plane-to-layer mapping, only whether the plane's
`SCA` bit reads 1. Reading `plane->index` and the probe order from the device is
a separate source check.

## Not read, not done

- No board run, no picture, no `drm.debug` log. Every row above is a prediction.
- `drm_atomic_helper_check_planes` and the DRM core's errno path: not read; the
  EINVAL carry-through is inferred from standard behaviour.
- The bilinear ramp width is inferred from the filter type in the manual; the
  figure was not viewed and the hardware filter was not measured.
- No statement about reflection or rotation together with the scaler (none in
  RM0457 as read, nor in the ST check); this case uses neither.
