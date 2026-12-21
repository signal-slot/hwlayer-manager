# vc4 HVS session summary (2026-12-08): HVS6 Q1, Q5, Q6, Q10 and HVS5 Q1, Q6

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-08 (host UTC) on the host from the merged session docs. **No board was used for
this page and it records no new measurement.** It collects, per board and question, what those
docs hold for [`hvs-backend-design.md`](hvs-backend-design.md) section 7. It replaces nothing: the
earlier draft `vc4-hvs-session-summary-2026-11-29.md` was
written before the downscale, pending and modes sessions and is out of date on Q1, Q5 and Q6. All
runs are portability evidence and never count toward M1, M2 or M3.

Tags keep the source's own meaning. **observed (date, host UTC)** carries the date of the board
session, not of this page. **read from source** is a statement from a source doc at the pin that
doc names. **inferred** is reasoning, not a measurement.

Boards and kernels: Raspberry Pi 5 (BCM2712, HVS6) `6.18.50+rpt-rpi-2712`; reTerminal CM4
(BCM2711, HVS5) `6.12.47+rpt-rpi-v8` (observed 2026-11-30, host UTC,
[`vc4-hvs-session-rpi5-downscale-2026-11-30.md`](vc4-hvs-session-rpi5-downscale-2026-11-30.md),
[`vc4-hvs-session-cm4-downscale-2026-11-30.md`](vc4-hvs-session-cm4-downscale-2026-11-30.md)).

## Status table

| Board | Question | Status |
|---|---|---|
| RPi5 HVS6 | Q1 ScaleLimits | answered (observed 2026-11-30): no `TEST_ONLY` refusal found; kernel warns from ratio 32 |
| RPi5 HVS6 | Q5 CRTC/plane arithmetic | answered for counts and extra-plane types (observed 2026-11-30); planes per frame partly open |
| RPi5 HVS6 | Q6 `replace_pending` | answered (observed 2026-11-29): `false`, `EBUSY`; legacy cursor ioctl not measured |
| RPi5 HVS6 | Q10 HDMI limits | partly answered: listed modes accepted (observed 2026-11-28); the SoC limit is open |
| CM4 HVS5 | Q1 ScaleLimits | answered (observed 2026-11-30): no `TEST_ONLY` refusal found up to 1/128 |
| CM4 HVS5 | Q6 `replace_pending` | answered (observed 2026-11-29): `false`, `EBUSY`; legacy cursor ioctl not measured |

## RPi5 (HVS6), Q1: ScaleLimits

- **Status.** Answered by measurement.
- **Answer.** `TEST_ONLY` refused no downscale on the primary (83) or any of the 16 overlays of the
  HDMI CRTC: up to 1/1920 horizontal and 1/1080 vertical from a 1920x1080 source (a one-pixel
  destination, the tool's end, not a rejection), and 1/128 with a 64x64 destination. Primary and
  overlay did not differ. (observed 2026-11-30)
- **Caveat.** From horizontal ratio 32 the kernel accepts but logs a `WARNING` per check
  (`vc4_write_tpz`, `vc4_plane.c:681`), and vertically (`vc6_plane_mode_set`, `:2254`) only with
  the 1920-wide source from ratio 63.5294; 31.7647 vertical and 1/31 horizontal were silent. The
  doc concludes a profile should claim below 32 per axis, not unlimited (that conclusion is
  inferred). The warning sets taint `W`, already set before that session. (observed 2026-11-30)
- **Source versus board.** The source pin returns `-EINVAL` above 31.99998x (read from source,
  [`vc4-scale-limits-source.md`](vc4-scale-limits-source.md)); this kernel accepts, consistent
  with a build older than that check (read from source, history by subject, inferred,
  [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) row R1).
- **Upscale and mild downscale.** No rejection up to a one-pixel source at 32x and beyond;
  0.5, 0.75 and 0.9 accepted (observed 2026-11-28,
  [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md)).
- **Not measured.** The picture past ratio 32 (nothing was committed), cursor planes (tools skip
  them), a fixed-destination ladder on the primary (`downscale_ladder` tests overlays only), and
  formats other than XR24.
- **Links.** [`vc4-hvs-session-rpi5-downscale-2026-11-30.md`](vc4-hvs-session-rpi5-downscale-2026-11-30.md),
  [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md).

## RPi5 (HVS6), Q5: CRTC and plane arithmetic, extra planes

- **Status.** Answered for the counts and the extra planes' type; the planes-per-frame
  predictions D1 to D9 were not run.
- **Answer.** 4 CRTCs and 56 planes: 4 primary, 48 overlay, 4 cursor. Reach per CRTC 34, 18, 18,
  18 (CRTC 59: 1 + 32 + 1; the other three: 1 + 16 shared overlays + 1). **The one plane each CRTC
  reaches beyond its primary and overlays is a Cursor**, typed `Cursor`, reaching only its own CRTC,
  zpos 17 in range 1..17. `scripts/plane-count-expect.py` printed `extra planes are cursors: yes,
  on every crtc`. (observed 2026-11-30)
- **Engine view.** 18 planes reach the HDMI CRTC; `MAX_PLANES` 16 keeps 16 (two overlays cut).
  Raising it is a composition-core decision, not made here. (observed 2026-11-30)
- **Odd fact.** The 32 overlays of CRTC 59 carry zpos 1 to 32 while their range reads 1..17;
  the kernel compare says that range changed after this kernel's package (read from source,
  [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) row R23). They cannot drive HDMI
  (inferred).
- **Per frame.** A 17-plane full-screen XR24 request gave `ENOSPC` while 16 were accepted
  (observed 2026-11-28, scale session). The cause is not measured here; the source doc names
  dlist and LBM limits ([`bcm2712-dlist-limits-source.md`](bcm2712-dlist-limits-source.md), read
  from source).
- **Source agreement.** One primary, 16 shared and 32 CRTC-0 overlays and a cursor per CRTC (read
  from source, [`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md)).
- **Links.** [`vc4-hvs-session-rpi5-downscale-2026-11-30.md`](vc4-hvs-session-rpi5-downscale-2026-11-30.md)
  (types), [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md)
  (counts, `ENOSPC`).

## RPi5 (HVS6), Q6: `replace_pending`

- **Status.** Answered by measurement; one path unmeasured.
- **Answer.** `replace_pending` is `false`. With overlay 107 on CRTC 94, a second nonblocking
  commit B before commit A's flip event returned `EBUSY` at the ioctl in 5 to 8 us, three runs of (observed 2026-11-29)
  three; `B_TEST_ONLY` passed. A's event arrived once, the plane kept A's framebuffer, B left no
  trace. (observed 2026-11-29)
- **Blocking B.** Accepted after 33280 us (about two vblank periods); both commits latched in (observed 2026-11-29)
  order, one event each. (observed 2026-11-29)
- **Cursor-only atomic commit** while A is pending: `EBUSY` as well. (observed 2026-11-29)
- **Flip/latch counts.** 8 commits, 8 events, no missed event, sequence gaps 0, mean interval
  16666 us. (observed 2026-11-29)
- **For the engine.** A refused commit is a retry-later condition and is not `Latched`
  (inferred, the doc's own reading).
- **Source.** The predictions held (read from source,
  [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md),
  [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md)).
- **Not measured.** The legacy `DRM_IOCTL_MODE_CURSOR` path (the probe's cursor case is atomic); one
  sample each of the blocking and cursor cases.
- **Link.** [`vc4-hvs-session-rpi5-pending-basic-2026-11-29.md`](vc4-hvs-session-rpi5-pending-basic-2026-11-29.md).

## RPi5 (HVS6), Q10: HDMI limits

- **Status.** Partly answered. The SoC limit is **open**.
- **Answer (listed modes).** All 20 modes of the attached sink on connector 35 / CRTC 94 were
  accepted by `TEST_ONLY | ALLOW_MODESET`, highest 148500 kHz, including 1080i@50; a second run of (observed 2026-11-28)
  the six modes at or above 100 MHz agreed. (observed 2026-11-28)
- **Open.** Every tested mode comes from the sink's EDID and none exceeds 148.5 MHz: no 4K mode, (observed 2026-11-28)
  no mode beyond the EDID, HDMI-A-2 disconnected. Where the HDMI path stops was not measured
  (inferred, the session doc's own conclusion). Closing it needs a 4K-capable sink or a custom mode.
- **Source side.** Both BCM2712 HDMI variants carry `max_pixel_clock` 600 MHz; clocks above (read from source)
  340 MHz depend on the firmware's maximum core clock, at least 550 MHz, and 4096x2160 at 50 Hz or (read from source)
  more on at least 600 MHz; the Pi 5's firmware value is not determined from source (read from source,
  [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md)).
- **Links.** [`vc4-hvs-session-rpi5-modes-2026-11-28.md`](vc4-hvs-session-rpi5-modes-2026-11-28.md),
  [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md).

## CM4 (HVS5), Q1: ScaleLimits

- **Status.** Answered by measurement.
- **Answer.** `TEST_ONLY` refused no downscale on the primary (91) or the 16 overlays
  (127 to 292) of CRTC 102: up to 1/1920 horizontal and 1/1080 vertical from a 1920x1080 source,
  and 1/128 on both axes with a 16x16 destination; 1/31, 1/32, 1/33, 1/40, 1/64, 1/96, 1/127 and
  1/128 all accepted. (observed 2026-11-30)
- **Source versus board.** At the 6.18 pin the source refuses above 31.99998x; at 6.12 there is no
  such check and the field is truncated (read from source,
  [`vc4-scale-limits-source.md`](vc4-scale-limits-source.md)). The 6.12 prediction held; the board
  runs 6.12. "Accepted" past 32x must not be read as "usable" (inferred, the doc's own reading).
- **Upscale and mild downscale.** No rejection up to a one-pixel source, 0.5, 0.75 and 0.9 accepted
  (observed 2026-11-28,
  [`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md)).
- **Not measured.** Pictures (no camera, `TEST_ONLY` only), cursor plane 688, formats other than
  XR24, other destination sizes. With a 64x64 destination the ladder could not pass 1/32: the
  framebuffer was refused at about 2048 wide (cause inferred by that doc). Kernel warnings were not
  counted in that session, so the doc says nothing on whether this board warns past 32x.
- **Link.** [`vc4-hvs-session-cm4-downscale-2026-11-30.md`](vc4-hvs-session-cm4-downscale-2026-11-30.md).

## CM4 (HVS5), Q6: `replace_pending`

- **Status.** Answered by measurement; one path unmeasured.
- **Answer.** `replace_pending` is `false`. On the DSI output (connector 47, CRTC 90, overlay 127)
  a second nonblocking commit B before A's event returned `EBUSY` (errno 16) at once, three of three
  runs (20 to 23 us in the 2026-11-29 session); `B_TEST_ONLY` passed; A's event arrived once and the
  plane stayed on A. (observed 2026-11-28 and 2026-11-29)
- **Blocking B.** Accepted after 33349 us, two events, plane on B. (observed 2026-11-29)
- **Cursor-plane-only commit** while A is pending: `EBUSY` in 24 us. (observed 2026-11-29)
- **Flip/latch counts.** 30 commits, 30 events, no missed event and no sequence gap, mean interval
  16733 us (observed 2026-11-28); 10 flips, 10 events (observed 2026-11-29).
- **Source.** Matches the prediction (read from source,
  [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md)).
- **Not measured.** The legacy cursor ioctl; the board has no camera, and `PLANE_FB` is the
  kernel's committed state, not what the panel shows.
- **Links.** [`vc4-hvs-session-cm4-pending-basic-2026-11-28.md`](vc4-hvs-session-cm4-pending-basic-2026-11-28.md),
  [`vc4-hvs-session-cm4-pending-2026-11-29.md`](vc4-hvs-session-cm4-pending-2026-11-29.md).
