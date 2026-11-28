# Evidence index: HVS section 7 questions Q1, Q5, Q6, Q7 and Q10

Written 2026-11-29 (host UTC) on the host, from the docs merged on the integration tip. No board
was used and nothing was run. It maps the questions of [`hvs-backend-design.md`](hvs-backend-design.md)
section 7 that plan #467 names (Q1, Q5, Q6, Q7, Q10) to the merged docs that bear on them, per SoC:
BCM2712 HVS6 on the RPi5, BCM2711 HVS5 on the reTerminal CM4. It states no result of its own and
edits no existing doc; it feeds the later design-doc edit. Newer than
[`rk-hvs-evidence-index.md`](rk-hvs-evidence-index.md), which predates the session docs and the
kernel and HDMI source reads.

Tags in the answer column are the linked doc's own tag: **observed** (with the date the doc gives,
host UTC), **read from source**, or **inferred**. Status is **answered**, **partly answered** or
**still open**, with what is missing. Plan items still running or in review are named by
description, without a link.

Kernels (observed 2026-11-28): RPi5 `6.18.50+rpt-rpi-2712`, reTerminal `6.12.47+rpt-rpi-v8`
([`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md), "Running kernels"). The source docs pin
`rpi-6.18.y` at `16ae2649dcfadf9d81445b1177a3191efa3cb82e`, and some also read `rpi-6.12.y` at
`8f5f2e15840330091c7116b2ef9454108d4bc423`. That is the reason several rows are only partly
answered (see Q7).

## Q1: `ScaleLimits` (TEST_ONLY with growing ratios)

| SoC | Merged docs | Answer and tag | Status |
|---|---|---|---|
| BCM2712 HVS6 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md); [`vc4-scale-limits-source.md`](vc4-scale-limits-source.md); [`vc4-hvs-scaling-source.md`](vc4-hvs-scaling-source.md); [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) rows R1, R2, R12; [`observed/bcm2712.md`](observed/bcm2712.md) | Upscale: no ratio rejected on any of the 17 planes of the HDMI CRTC, up to the one-pixel source (1920x horizontal, 1080x vertical), XR24 only (observed 2026-11-28). Downscale: 0.5, 0.75 and 0.9 accepted on h, v and both; nothing smaller was tried, so no rejection was found (observed 2026-11-28). The source predicts a refusal beyond 31.99x horizontal (read from source), but the kernel compare says that check was added after the Pi 5 package date, so the board may not have it (inferred). | partly answered. Upscale is answered. The downscale limit is missing: needs a downscale ladder (the `downscale_probe` example is in review; the RPi5 downscale-ladder session is not yet run). YUV and tiled-modifier scaling and large-destination line-buffer limits are not measured. |
| BCM2711 HVS5 | [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md); [`vc4-scale-limits-source.md`](vc4-scale-limits-source.md) section 3; [`vc4-hvs-scaling-source.md`](vc4-hvs-scaling-source.md); [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) rows C1 to C4, C6 | Upscale: no rejection up to the one-pixel source (960x horizontal, 540x vertical at a 960x540 destination) on the primary and all 16 overlays of the CRTC used (observed 2026-11-28). Downscale 0.5, 0.75, 0.9 accepted; smaller not tried (observed 2026-11-28). Source: the 6.12 tree has no TPZ overflow check and no vertical line-skip refusal (read from source); the kernel compare finds the scale rows the same code as the running kernel by commit subject only (read from source, inferred). | partly answered. Same gaps as HVS6: no downscale ladder run, cursor, YUV and total scaler budget with several scaled planes not measured. The reTerminal downscale-ladder session is not yet run. |

## Q5: BCM2712 CRTC and plane arithmetic; are the extra per-CRTC planes cursors?

Applies to BCM2712. The BCM2711 row records the same question for the CM4 where a doc bears on it.

| SoC | Merged docs | Answer and tag | Status |
|---|---|---|---|
| BCM2712 HVS6 | [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md) Q5; [`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md); [`bcm2712-dt-source.md`](bcm2712-dt-source.md); [`observed/bcm2712-topology.md`](observed/bcm2712-topology.md); [`observed/bcm2712-recheck.md`](observed/bcm2712-recheck.md) | 4 CRTCs, 56 planes: 4 primaries (one per CRTC), 16 overlays shared by CRTCs 1 to 3, 32 overlays on CRTC 0 only, and 4 planes of type Cursor, one per CRTC. **The extra per-CRTC planes are cursors** (observed 2026-11-28, type read in the RPi5 session). CRTC 0 and 1 feed writeback connectors, 94 drives HDMI-A-1, 106 HDMI-A-2. Source: the driver creates one cursor per CRTC and the counts close at 56 (read from source; the 34 CRTC-0-only planes include its primary, inferred). | answered. Remaining gap, not a blocker: which of the CRTCs 94 and 106 is pixelvalve 0 is not stated by the observed files. The source doc has no `file:line` rows (a line-number item is running). |
| BCM2711 HVS5 | [`observed/bcm2711-cm4-topology.md`](observed/bcm2711-cm4-topology.md); [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md) | 6 CRTCs, 60 planes: 6 primaries, 48 overlays, 6 cursors; for the CRTC used: its primary, 16 overlays and a cursor (observed 2026-11-28). A BCM2711 plane-count source read is running and not merged. Q5 is a BCM2712 question in the design doc. | not asked for the CM4 by the design; the observed counts are recorded for reference. |

## Q6: `replace_pending` (can a commit that has not latched be replaced; what is reported)

| SoC | Merged docs | Answer and tag | Status |
|---|---|---|---|
| BCM2712 HVS6 | [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md); [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md); [`drm-pending-commit-source.md`](drm-pending-commit-source.md); [`kms-async-update-source.md`](kms-async-update-source.md); [`composition-drm-latch-path.md`](composition-drm-latch-path.md) | A second nonblocking commit before the first flip event returns `-EBUSY` at the ioctl and leaves the first unaffected, so `replace_pending` is `false` (read from source, `rpi-6.12.y` exact lines, `rpi-6.18.y` approximate lines, the DRM helper at 6.18 inferred from 6.12 and read separately at tag v6.18). A blocking second commit waits for the first to latch (read from source). The HVS6 difference is only the active-list comparison that decides when the event is sent (inferred, least certain). | partly answered, by source only. No `pending_probe` run exists on this tip for the RPi5: the RPi5 pending session is not yet run. The measured errno, event count and return time are missing. |
| BCM2711 HVS5 | [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md); [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md); [`kms-async-update-source.md`](kms-async-update-source.md); [`composition-drm-latch-path.md`](composition-drm-latch-path.md) | Same commit path as HVS6, `-EBUSY` on a second nonblocking commit (read from source, `rpi-6.12.y` `8f5f2e1`, the kernel line nearest the board's 6.12.47). | partly answered, by source only. The reTerminal `pending_probe` sessions (two are planned or running) have not merged; no measurement exists. |

## Q7: do the source rows at `rpi-6.18.y` `16ae2649` match the boards' running kernels?

| SoC | Merged docs | Answer and tag | Status |
|---|---|---|---|
| BCM2712 HVS6 | [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) (the Pi 5 table, rows R1 to R28); [`observed/bcm2712-recheck.md`](observed/bcm2712-recheck.md) | No, not row for row. The Pi 5 package is dated 2026-09-11 and about twenty `vc4_plane.c` commits, most of them 2026-11-17, are newer than it (read from source, history by commit subject; the package date is the build date, inferred). One difference is confirmed by the board: HVS6 no longer advertises T-tiled or SAND64 (row R15; the board lists T-tiled, observed 2026-11-28) (row R23 notes the TXP zpos range also changed, not board-checked). | answered in the sense "the rows do not all match" (the doc's own wording). Open rows remain (R7, R8, R17, R21, R25 to R28). The exact package commit is not recorded, so every "after the package date" stays inferred. No tree was fetched, so every "same" is by commit subject. |
| BCM2711 HVS5 | [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) (the CM4 table, rows C1 to C12); [`vc4-scale-limits-source.md`](vc4-scale-limits-source.md) section 3 | The scale rows are the same code as the running 6.12.47 kernel by commit subject; the LBM size (C6) and four linear formats RX24, RA24, BX24, BA24 (C7) differ. C7 is confirmed by the board: its list lacks those four (observed 2026-11-28, [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md)). The CM4 package is dated 2025-09-16. | answered in the same sense as HVS6, with open rows (C12 and others). The same inference limits apply. |

## Q10: BCM2712 HDMI limits (600 MHz)

Applies to BCM2712. BCM2711 appears only as the comparison in the source read.

| SoC | Merged docs | Answer and tag | Status |
|---|---|---|---|
| BCM2712 HVS6 | [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md); [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md) (listed-modes part); [`observed/bcm2712-recheck.md`](observed/bcm2712-recheck.md); [`observed/bcm2712-topology.md`](observed/bcm2712-topology.md) | Source: both HDMI ports carry `max_pixel_clock` 600 MHz; the refusal is `MODE_CLOCK_HIGH` from `vc4_hdmi_connector_clock_valid`; above 340 MHz and 4096x2160 at 50 Hz or more depend on the firmware core-clock maximum (at least 550 and 600 MHz) which the source does not give (read from source; the firmware dependence and the TEST_ONLY `-EINVAL` form are inferred). Observed: HDMI-A-1 lists 20 modes, the highest 1920x1080@60 at 148.5 MHz, so the sink cannot show anything near the limit (observed 2026-11-28). The 4096x2160@59.999 figure in the recheck is the writeback, not HDMI (observed 2026-11-28). | partly answered. The 600 MHz source value is read, not measured. Missing: a TEST_ONLY modeset of each listed mode and of any mode above the sink's list, and the firmware core-clock maximum. The RPi5 modes session is running and not merged. |
| BCM2711 HVS5 | [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md) section 1 row H4 | Not asked for BCM2711. For comparison only: HDMI0 600 MHz, HDMI1 340 MHz, in the source (read from source). | not applicable to the design question; no BCM2711 measurement exists. |

## Summary

| Q | BCM2712 HVS6 | BCM2711 HVS5 |
|---|---|---|
| Q1 | partly answered (upscale yes, downscale limit open) | partly answered (same) |
| Q5 | answered (extra planes are cursors) | not asked; counts recorded |
| Q6 | partly answered (source only) | partly answered (source only) |
| Q7 | answered: rows do not all match; open rows remain | answered: rows do not all match; open rows remain |
| Q10 | partly answered (source value read; no mode above the sink list) | not applicable |

## Not done here

No measurement and no edit of `hvs-backend-design.md`. No doc that is not merged on this tip is
linked. Wording of the design doc is left to the item that edits it.
