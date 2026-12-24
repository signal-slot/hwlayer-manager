# i.MX 8M Nano EVK — KMS probe and fence caps of `card1` (`imx-drm`, LCDIF), observed 2026-12-24

Second recorded session on the NXP i.MX 8M Nano EVK (plan #488, item `harness-session`). It records
what the `composition-drm` probe and `drm-harness fence-caps` read from the board's display card.
The board facts (OS, kernel, drivers, fence options) are on
[`imx8mn-board-facts-2026-12-24.md`](imx8mn-board-facts-2026-12-24.md); the board regression run of
the same session is [`../board-regression-imx8m-nano-evk-2026-12-24.md`](../board-regression-imx8m-nano-evk-2026-12-24.md).

Tags: `observed 2026-12-24` (read on the board this date), `read from source` (file named),
`inferred`, `not measured`. Board identifiers (host name, addresses, serial numbers, UART path) are
not quoted.

Raw output, unedited: [`imx8mn-probe-2026-12-24/probe-raw.txt`](imx8mn-probe-2026-12-24/probe-raw.txt)
(`probe --raw /dev/dri/card1`) and [`imx8mn-probe-2026-12-24/fence-caps.txt`](imx8mn-probe-2026-12-24/fence-caps.txt)
(`drm-harness fence-caps --device /dev/dri/card1`).

## Session

| Item | Value | Tag |
|---|---|---|
| Commit | `916a19b6b5ce` (tip of `main` the item started from) | observed 2026-12-24 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` and `-p composition-drm --example probe`, static aarch64-musl, with `CARGO_PROFILE_RELEASE_OPT_LEVEL=z`, `_LTO=true`, `_CODEGEN_UNITS=1`, `_STRIP=symbols` set in the environment (smaller binaries for the console transfer; panic stays `unwind`; no repository file changed). sha256 on the board: `drm-harness` `e0e26251…c338493` (1203048 bytes), `probe` `30fed925…4c38a68d` (399240 bytes), equal to the host builds | observed 2026-12-24 |
| Access | serial console only (no ssh is registered for this board). The binaries went to `/tmp` on the board as an xz/base64 stream over the console, checked by sha256 | observed 2026-12-24 |
| Kernel | `6.18.20-2.0.0-gb096ce610e95` (NXP vendor kernel), as on the board-facts page | observed 2026-12-24 |
| Time | probe and fence-caps at about 14:37 UTC, with Weston still running (both read only; no DRM master needed) | observed 2026-12-24 |
| Device | `/dev/dri/card1`, driver `imx-drm` 1.0.0, "i.MX DRM graphics" | observed 2026-12-24 |

## Driver caps

| Cap | Value | Tag |
|---|---|---|
| universal planes, atomic (client caps) | true, true | observed 2026-12-24 |
| `DRM_CAP_ADDFB2_MODIFIERS` | 0 (no modifier support advertised; no `IN_FORMATS` property on the plane) | observed 2026-12-24 |
| dumb buffers / prefer shadow | 1 / 0 | observed 2026-12-24 |
| cursor width × height | 64 × 64 (driver cap; there is no cursor plane, see below) | observed 2026-12-24 |
| async page flip / atomic async page flip | 0 / 0 | observed 2026-12-24 |
| resources | 1 connector, 1 CRTC, 1 encoder | observed 2026-12-24 |

## Connector and modes

- Connector 37, `HDMI-A-1` (type HDMIA), `Connected`, encoder 36, possible CRTCs `0b1` (CRTC 35).
  Properties: `EDID` (256 bytes), `DPMS`, `link-status`, `non-desktop`, `TILE`, `CRTC_ID`,
  `max bpc` (range 8..=8). observed 2026-12-24
- 14 modes: 1920x1080@60 (twice), 1920x1080@50, 1280x1024@75, 1280x1024@60, 1280x720@60 (twice),
  1280x720@50, 1024x768@75, 1024x768@60, 800x600@75, 800x600@60.316, 640x480@75, 640x480@60.
  The active mode is 1920x1080@60 (pixel clock 148500 kHz per the harness's `output` record).
  observed 2026-12-24
- The sink is the HDMI input of the NanoKVM, through the MIPI-DSI to HDMI adapter (ADV7535); the
  mode list is that sink's EDID as the bridge filters it. Which modes the ADV7535 path really drives
  was not tested (no modeset ran, see the regression page). not measured

## CRTC

| CRTC | State | Properties | Tag |
|---|---|---|---|
| 35 | active, 1920x1080@60 | `ACTIVE`, `MODE_ID`, **`OUT_FENCE_PTR`** (atomic range), `VRR_ENABLED` | observed 2026-12-24 |

No `GAMMA_LUT`, `DEGAMMA_LUT`, `CTM` or `background` property on the CRTC. observed 2026-12-24

## Planes

**One plane in total.** observed 2026-12-24

| Plane | Type | CRTCs | Formats (12) | Modifiers | zpos | Alpha / blend / rotation | Fence | Tag |
|---|---|---|---|---|---|---|---|---|
| 33 | primary | `0b1` (35) | `XR24 AR24 RG16 XB24 AB24 RX24 RA24 AR15 XR15 AB15 XB15 BG16` | linear only (no `IN_FORMATS`; driver cap modifiers 0) | `zpos` **immutable**, range 0..=0, value 0 | no `alpha`, no `pixel blend mode`, no `rotation` property | **`IN_FENCE_FD`** present (range -1..=2147483647) | observed 2026-12-24 |

- Plane properties, complete: `type`, `FB_ID`, `IN_FENCE_FD`, `CRTC_ID`, `CRTC_X`, `CRTC_Y`,
  `CRTC_W`, `CRTC_H`, `SRC_X`, `SRC_Y`, `SRC_W`, `SRC_H`, `zpos`. No `COLOR_ENCODING`,
  `COLOR_RANGE`, `FB_DAMAGE_CLIPS` or scaling filter property. observed 2026-12-24
- No overlay and no cursor plane. observed 2026-12-24
- As the backend reads it (probe's processed view): `plane 33 Primary: outputs 0b1, zpos fixed 0,
  plane alpha false, blend [premultiplied], scaling not claimed`, and
  `KEPT output=0 crtc=35 primary=33 overlay=- cursor=- dropped_reachable=-`. The harness's own
  `plane` record in every row log says the same: `kind=primary zpos=fixed:0 alpha=false
  blend_mask=2 scaling=false`. observed 2026-12-24. That `blend [premultiplied]` is the backend's
  default when the plane has no `pixel blend mode` property, not a property read from the kernel, is
  inferred (the raw view lists no such property).
- debugfs `dri/1/state` after Weston was restored showed plane 33 scanning out Weston's
  1920x1080 `XR24` framebuffer with `modifier=0x0` and the internal state fields `rotation=1`
  (`DRM_MODE_ROTATE_0`), `normalized-zpos=0`, `color-encoding=ITU-R BT.601 YCbCr` and
  `color-range=YCbCr limited range`. These are core state defaults, not properties userspace can
  set here. observed 2026-12-24 for the values; "not settable" is inferred from the property list above.

## Fence caps

```
plane 33: IN_FENCE_FD yes
crtc 35: OUT_FENCE_PTR yes
exit=0
```

observed 2026-12-24. Per plane: plane 33 `IN_FENCE_FD` yes (the only plane). Per CRTC: CRTC 35
`OUT_FENCE_PTR` yes (the only CRTC). Presence of the property does not say the driver honours a
fence (read from source: `tools/drm-harness/README.md`, "fence-caps"). Whether a commit on this card
waits for an `IN_FENCE_FD` or signals the `OUT_FENCE_PTR` fence was not exercised in this session.
not measured. The in-fence sources on this kernel are limited to galcore and KMS `OUT_FENCE_PTR`
(no `sw_sync`, no vgem; observed 2026-12-24 on the board-facts page).

## What it means for the harness rows (inferred)

- With one primary plane per CRTC and no overlay, any scene of two layers cannot be planned
  without pre-composition: the harness's planner reports `NoPlane { layer: 1 }`. This is what rows
  A1–A6 hit in the regression run of the same session (observed 2026-12-24, regression page).
- No driver profile was needed to run: the generic profile opened the card, read the plane and
  stopped at planning, as on the Armadillo-X2 (i.MX 8M Plus) page of 2026-12-20. Whether the
  primary accepts a window smaller than the mode (the reason a profile would be needed) was not
  tested, because no row reached a commit. not measured
- The fence scenarios' one-layer frames (`--frame-layers 1`) fit this card's single primary plane
  (inferred from the harness README, "One-layer frames"); they were not run (outside this item).
