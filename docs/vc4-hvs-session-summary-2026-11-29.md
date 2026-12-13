# vc4 HVS session summary (draft, 2026-11-29): answers to the HVS section 7 questions

Drafted 2026-11-29 (host UTC) on the host from evidence that is already merged. **No board was
used for this page and it records no new measurement.** It collects, per question and per board,
what the merged session docs and source reads say about
[`hvs-backend-design.md`](hvs-backend-design.md) section 7: Q1, Q5, Q6, Q7 and Q10, for BCM2712
HVS6 (Raspberry Pi 5) and BCM2711 HVS5 (reTerminal CM4). Everything is portability evidence and
never counts toward M1, M2 or M3.

Tags: **observed (YYYY-MM-DD, host UTC)** carries the date of the original board session, not of
this page. **read from source** is a statement from the linked source read at the pin that doc
names. **inferred** is reasoning, not a measurement. "Not measured yet (waits for <session>)"
means no merged doc records a result.

Boards and kernels (observed 2026-11-28): HVS6 `6.18.50+rpt-rpi-2712`; HVS5 `6.12.47+rpt-rpi-v8`
([`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md),
[`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md)).

## Status table

| Question | HVS6 (RPi5) | HVS5 (CM4) |
|---|---|---|
| Q1 ScaleLimits | upscale and 0.5/0.75/0.9 downscale measured; rest of the downscale ladder not measured yet | same |
| Q5 CRTC/plane arithmetic | answered (measured) | not asked of HVS5 here; not measured yet as a Q5 answer |
| Q6 replace_pending | source prediction only; not measured yet | source prediction only; not measured yet |
| Q7 source rows vs running kernel | answered: rows do not all match | answered: rows mostly match, two differ |
| Q10 HDMI limits | listed modes measured; the limit itself is open | not asked (BCM2711 HDMI is not this question) |

## Q1: ScaleLimits (TEST_ONLY with growing ratios)

### HVS6 (RPi5)

- **Answer.** No upscale ratio was rejected on any of the 17 planes that can drive the HDMI CRTC
  (1 primary, 16 overlays): 32x on both axes, and up to the one-pixel source (1920x horizontal,
  1080x vertical and both at a 1920x1080 destination). Downscale 0.5, 0.75 and 0.9 were accepted
  on h, v and both. The smallest rejected downscale was **not found**: `scale_probe` stops at 0.5.
  Only XR24 was tested.
- **Open.** The rest of the downscale ladder, and YUV or modifier planes: not measured yet (waits
  for `rpi5-hvs6-session` with `downscale_probe`).
- **Tag.** observed (2026-11-28, host UTC).
- **Link.** [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md).
- **Source prediction, not confirmed.** The source predicts a horizontal TPZ downscale refusal
  beyond 31.99998x on the 6.18 pin (read from source,
  [`vc4-scale-limits-source.md`](vc4-scale-limits-source.md)). The kernel comparison finds that
  check was added after the Pi 5's package date, so the running kernel likely lacks it (inferred,
  [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) row R1). The ladder decides.

### HVS5 (CM4)

- **Answer.** No upscale limit was found on the primary (91) or any of the 16 overlays: all
  `32.0000+` at `--max-factor 32`, and no rejection up to the one-pixel source at a 960x540
  destination (also a 64x step accepted). Downscale 0.5, 0.75 and 0.9 were accepted on every
  plane. The smallest accepted downscale was not found. Only XR24 was tested, one destination
  size.
- **Open.** The downscale ladder below 0.5, other destination sizes, YUV: not measured yet
  (waits for `cm4-hvs5-session` with `downscale_probe`).
- **Tag.** observed (2026-11-28, host UTC); the ~1/31.99 lower bound is read from source and not
  confirmed.
- **Link.** [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md),
  [`vc4-hvs-scaling-source.md`](vc4-hvs-scaling-source.md).

## Q5: BCM2712 CRTC/plane arithmetic and the extra planes

### HVS6 (RPi5)

- **Answer.** 4 CRTCs and 56 planes: 4 primaries (one per CRTC), 16 overlays shared by CRTCs 1
  to 3, 32 overlays bound to CRTC 0 only, and 4 cursors (one per CRTC): 4 + 16 + 32 + 4 = 56.
  **The extra per-CRTC planes are not cursors**; the cursors are the four per-CRTC planes. The
  HDMI CRTC sees 1 primary + 16 overlays (+ 1 cursor). CRTC 0 and 1 feed writeback connectors.
- **Tag.** observed (2026-11-28, host UTC). The source arithmetic agrees: one primary per
  CRTC, 16 shared overlays, 32 TXP overlays and a cursor per CRTC (read from source,
  [`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md)).
- **Link.** [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md),
  [`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5).
- **Open.** The per-plane `type` of the 32 CRTC-0 overlays is only partly recorded; the plane
  count per frame is bounded by memory, not by the 17 planes: a 17-plane full-screen XR24 request
  gave `ENOSPC` while 16 were accepted (observed 2026-11-28, same session doc). The cause
  (dlist memory) is inferred. The extra-plane type re-check is not measured yet (waits for
  `rpi5-hvs6-session`).

### HVS5 (CM4)

- **Answer.** Not a Q5 question in the design (BCM2712 only). The scale session recorded 60
  planes: 6 primaries, 48 overlays, 6 cursors, of which 1 primary, 16 overlays and 1 cursor can
  drive the probed CRTC.
- **Tag.** observed (2026-11-28, host UTC).
- **Link.** [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md).

## Q6: replace_pending (can a commit that has not latched be replaced, and what is reported)

### HVS6 (RPi5)

- **Answer.** Not measured yet (waits for the RPi5 `pending_probe` session,
  `rpi5-hvs6-pending-basic-session`). No merged session doc records a flip/latch count or a
  replace attempt.
- **Prediction only.** A second nonblocking atomic commit before the first one's event returns
  `-EBUSY` from the ioctl, so `replace_pending` stays `false`; a blocking second commit waits
  for the first. The same code serves HVS5 and HVS6.
- **Tag.** read from source (the generic helper is read at v6.18; the vc4 hooks at the 6.12
  and 6.18 pins, with the 6.18 helper and plane async check inferred from 6.12).
- **Link.** [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md),
  [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md),
  [`kms-async-update-source.md`](kms-async-update-source.md).

### HVS5 (CM4)

- **Answer.** Not measured yet (waits for the reTerminal `pending_probe` session,
  `cm4-hvs5-pending-basic-session`).
- **Prediction only.** The same `-EBUSY` result (inferred from the shared commit path).
- **Tag.** read from source, as above; no observed tag applies.
- **Link.** [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md).

## Q7: do the source rows (rpi-6.18.y 16ae2649) match the boards' running kernels

### HVS6 (RPi5)

- **Answer.** No, not row for row. The pin dates from 2026-11-26; the Pi 5's package is dated
  2026-09-11, and about twenty `vc4_plane.c` commits sit between them. Rows R1 to R5, R9, R18,
  R19 and R23 differ by commit history (the TPZ downscale refusal, line-skip limits and LBM
  sizing came later). One is confirmed by the board: the IN_FORMATS blob holds T-tiled modifiers
  that the pin no longer advertises on gen 6 (59 pairs observed, 49 in the pin). The format
  table (R13), rotation mask (R16) and plane counts (R22) match the board. Rows R7, R17, R21, R25
  and R26 to R28 stay open (no tree was fetched; history was read by subject only).
- **Tag.** read from source (commit history by subject) and observed (2026-11-28, host UTC) for
  the board strings and the modifier, format and plane counts; the verdicts are inferred.
- **Link.** [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md).

### HVS5 (CM4)

- **Answer.** Mostly yes for the scale rows: the six `vc4_plane.c` commits between the CM4's
  package (2025-09-16) and the 6.12 tip do not concern TPZ scaling (C1 to C4 same). Two differ:
  the LBM size choice (C6) and the format list (C7), confirmed by the board (the first 32
  formats lack RX24 RA24 BX24 BA24; likely 41 formats, count inferred). The async path (C10) and
  Cb/Cr order for YVU (C11) also differ. The 6.12 tip is not the CM4's exact kernel, and the
  package's commit is not recorded.
- **Tag.** read from source (history by subject) and observed (2026-11-28, host UTC); verdicts
  inferred.
- **Link.** [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md).

## Q10: BCM2712 HDMI limits

### HVS6 (RPi5)

- **Answer (partial).** Every one of the 20 modes the attached sink lists was accepted by a
  `TEST_ONLY | ALLOW_MODESET` request, up to 148.5 MHz, including the interlaced 1080i. This (observed 2026-11-28)
  does not show where the HDMI path stops: the sink offers no 4K mode, and no mode beyond the
  sink's EDID was tried, so the 600 MHz figure is **not measured yet** (waits for a session with
  a 4K-capable sink or a custom mode).
- **Source side.** Both BCM2712 HDMI variants carry `max_pixel_clock` = 600 MHz; clocks above (read from source)
  340 MHz and 4096x2160 at 50 Hz or more additionally depend on the firmware's maximum core (read from source)
  clock (at least 550 and 600 MHz, read from source). The value on a Pi 5 is not determined from source. The
  refusal form is `MODE_CLOCK_HIGH` (the mode drops from the list); a TEST_ONLY commit of such
  a mode is predicted `-EINVAL` (inferred).
- **Tag.** observed (2026-11-28, host UTC) for the 20 accepted modes; read from source for the
  600 MHz (read from source) and firmware gating; the TXP writeback figure 4096x2160@59.999 is the writeback, not
  HDMI.
- **Link.** [`vc4-hvs-session-rpi5-modes-2026-11-28.md`](vc4-hvs-session-rpi5-modes-2026-11-28.md),
  [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md),
  [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md),
  [`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5).

### HVS5 (CM4)

- **Answer.** Not applicable: Q10 asks about BCM2712. The source read notes only that on
  BCM2711 HDMI0 may exceed 340 MHz and HDMI1 may not (read from source, same
  `bcm2712-hdmi-limits-source.md`, row H4). No BCM2711 mode test is merged: not measured yet.
- **Tag.** read from source.
- **Link.** [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md).

## What is still open

- Q1: the downscale ladder below 0.5 on both boards, YUV and tiled-modifier planes.
- Q5: the `type` of the extra planes read directly on the board (the counts are measured).
- Q6: all of it; only the source prediction exists.
- Q10: the HDMI limit above 148.5 MHz. (not measured)
- Q7: rows that need a source checkout (R7, R17, R21, R25, R26 to R28, C12).
- The `MAX_PLANES` and `MAX_FORMATS` effect (45 formats on HVS6, 60 and 56 planes) is a
  composition-core decision and is only recorded here.
