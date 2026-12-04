# vc4 plane alpha, zpos and formats on BCM2711 and BCM2712, read from source

Date: 2026-11-29. Desk reading of kernel source for Raspberry Pi 4 / CM4 (BCM2711, HVS5) and Raspberry Pi 5 (BCM2712, HVS6). **This page says nothing about M1, M2 or M3, and it is not a board measurement**: nothing was run, no board was touched, and no figure here is observed. It predicts only whether the fixed two-layer scene of `crates/composition-drm/examples/m2scene.rs` should validate with `--profile generic`; the board sessions (`docs/platform-capabilities.md`) decide that. Flip-event timing is out of scope; see `docs/vc4-flip-event-timing-source.md`.

Tags as in `docs/platform-capabilities.md`: **read from source** (stated by the code at the pinned commit) and **inferred** (a conclusion drawn from the source, not stated by it).

## What was read

All files are `drivers/gpu/drm/vc4/` and were fetched as raw files at a pinned commit (no checkout, no build).

- Raspberry Pi tree `raspberrypi/linux`, branch `rpi-6.12.y`, commit `8f5f2e15840330091c7116b2ef9454108d4bc423`: `vc4_plane.c`, `vc4_hvs.c`, `vc4_crtc.c`, `vc4_drv.c`, `vc4_drv.h`, `vc4_txp.c`. Fetched from `https://raw.githubusercontent.com/raspberrypi/linux/8f5f2e15840330091c7116b2ef9454108d4bc423/drivers/gpu/drm/vc4/vc4_plane.c` (and the same path for the other files). `rpi-6.6.y` (tip `bba53a117a4a`) was not read; the kernel version a board runs may differ from 6.12 and is a board-session fact.
- Upstream mainline `torvalds/linux`, `master`, commit `946d9ed1aa021d572467a1cdcdc2991f89b788a1`: `vc4_plane.c`, `vc4_hvs.c`, `vc4_crtc.c`. Fetched from `https://raw.githubusercontent.com/torvalds/linux/946d9ed1aa021d572467a1cdcdc2991f89b788a1/drivers/gpu/drm/vc4/vc4_plane.c` (same path for the others). Upstream was only compared for the plane properties and the plane creation loop.

Line numbers below are in the Raspberry Pi `vc4_plane.c` unless another file is named.

## Plane count and types per CRTC

| Statement | Basis |
| --- | --- |
| One driver (`vc4`) serves the generations; the generation is picked by compatible: `brcm,bcm2711-vc5` is `VC4_GEN_5` (HVS5), `brcm,bcm2712-vc6` is `VC4_GEN_6_C` (HVS6), switched to `VC4_GEN_6_D` at run time when the `SCALER6_VERSION` register reads D0 (`vc4_drv.c:500-502`, `vc4_hvs.c:2083-2090`) | read from source |
| Each CRTC (pixelvalve) is created together with its own **primary** plane, `vc4_plane_init(drm, DRM_PLANE_TYPE_PRIMARY, 0)` (`vc4_crtc.c:1476`); the core then sets that plane's `possible_crtcs` to that CRTC | read from source |
| After all components bound, `vc4_plane_create_additional_planes()` adds **16 overlay planes** (`VC4_NUM_OVERLAY_PLANES`) shared by every non-writeback CRTC (`possible_crtcs` = all CRTCs except the one that feeds the TXP/MOP writeback), **32 overlay planes** for the writeback CRTC only (`VC4_NUM_TXP_OVERLAY_PLANES`), and **one cursor plane per CRTC** (`vc4_plane.c:2812-2889`; call site `vc4_drv.c:416`, skipped when `firmware_kms` is set, i.e. the old firmware-KMS path is a different driver mode) | read from source |
| So a display CRTC sees 1 primary + 16 overlays + 1 cursor = 18 planes; the same 16 overlays are visible to every display CRTC (they cannot be used by two CRTCs at once) | read from source (counts), inferred (the "cannot be used by two" consequence) |
| Upstream mainline creates 16 overlays with `possible_crtcs = GENMASK(num_crtc-1, 0)` and one cursor per CRTC; the separate 32-plane writeback group is a Raspberry Pi tree addition | read from source |
| BCM2711 has pixelvalve data for pv0..pv4 (`bcm2711_pv0..4_data`, `hvs_output` 0, 3, 4, 1, 5) and BCM2712 for pv0 and pv1 (`hvs_output` 0 and 1) (`vc4_crtc.c:1254-1350`). Which pixelvalves are enabled, and therefore how many CRTCs a given board exposes, is decided by the device tree, which was not read | read from source (the tables), inferred (nothing about a board's CRTC count) |

## `alpha`, `pixel blend mode`, `zpos`, rotation and others

`vc4_plane_init()` (`vc4_plane.c:2734-2807`) runs for every plane type, so the properties are the same on BCM2711 and BCM2712; only the register encoding differs by generation.

| Property | Finding | Basis |
| --- | --- | --- |
| `alpha` | `drm_plane_create_alpha_property()` on every plane (primary, overlay, cursor), range 0..65535 by the helper. The value is used as the fixed alpha: HVS4 writes `alpha >> 8`, HVS5/HVS6 write `alpha >> 4` into the plane control word (`:1643`, `:1696`, `:2166`) | read from source |
| Plane alpha mixing | `mix_plane_alpha = state->alpha != OPAQUE && fb->format->has_alpha` (`:1623`, `:2140`): alpha mixing is enabled only for a non-opaque plane alpha on a format with per-pixel alpha. For a format without alpha (XRGB8888) the plane alpha value is then not mixed in; whether the kernel rejects it is not stated, no `-EINVAL` is tied to it | read from source |
| `pixel blend mode` | `drm_plane_create_blend_mode_property()` with `None`, `Pre-multiplied` and `Coverage` on every plane. HVS5 and HVS6-C map them to pipeline alpha mode (premult flag for `Pre-multiplied`) or fixed alpha (`vc4_hvs5_get_alpha_blend_mode`, `:1297-1331`); HVS6-D0 sets only the premult flag in CTL2 and picks the fixed-alpha mask mode in CTL0 for `None` or alpha-less formats (`:1327-1329`, `:1333-1345`) | read from source |
| `zpos` | The primary plane gets `drm_plane_create_zpos_immutable_property(plane, 0)` (`:2803-2804`): immutable, value 0. Overlay *i* (0..15) gets `drm_plane_create_zpos_property(plane, i+1, 1, 17)`: mutable, range 1..17, default i+1 (`:2852`, `:2867`). The cursor plane gets zpos default 17, range 1..17 (`:2881`). Writeback-CRTC overlays use the same range | read from source |
| Rotation | `ROTATE_0 | ROTATE_180 | REFLECT_X | REFLECT_Y` only (`:2782-2786`); no 90/270 | read from source |
| Others | `COLOR_ENCODING` (BT.601, BT.709, BT.2020), `COLOR_RANGE`, `SCALING_FILTER` (Default, Nearest Neighbor), chroma siting (`:2788-2801`) | read from source |
| Same on BCM2711 and BCM2712? | The init function has no per-generation branch for these properties, so yes. Upstream mainline `vc4_plane.c` creates the same alpha, blend and zpos properties (`:2541-2562`) | read from source (the code), inferred (that a given board's kernel, which may be a different version, matches) |

## ARGB8888 and XRGB8888

| Statement | Basis |
| --- | --- |
| `hvs_formats[]` lists `DRM_FORMAT_XRGB8888` and `DRM_FORMAT_ARGB8888` first, both HVS `RGBA8888`, without `hvs5_only`/`hvs6_only`, so every plane of every generation advertises both (`:33-52`, filter loop `:2753-2762`) | read from source |
| `vc4_format_mod_supported()` accepts `DRM_FORMAT_MOD_LINEAR` and `VC4_T_TILED` for both formats (`:2655-2675`); the plane modifiers array also contains `DRM_FORMAT_MOD_LINEAR` (`:2742-2750`). So `IN_FORMATS` carries (AR24, linear) and (XR24, linear), which is what m2scene's dumb buffers use | read from source |
| ABGR8888, XBGR8888, RGBA/BGRA variants, RGB565, RGB888 and YUV formats are also listed; BCM2711 and BCM2712 add formats flagged `hvs5_only`/`hvs6_only` (e.g. XRGB2101010, P030) | read from source |
| Which of the extra formats appear on a given board depends on its kernel version and was not checked | inferred |

## Does the m2scene two-layer scene validate with `--profile generic`?

What m2scene asks for (`crates/composition-drm/examples/m2scene.rs`, `scene()` at line 209): `base` full output, z_order 0, ARGB8888 linear, blend `Premultiplied`, plane alpha opaque; `top` size W/3 x H/3, z_order 1, ARGB8888 linear, `Premultiplied`, plane alpha `0x8000`. Source size equals destination size on both layers (no scaling). The `generic` profile adds nothing: `DriverProfile::Generic => {}` (`crates/composition-drm/src/profile.rs:157`), so the capabilities come straight from the kernel properties as `DrmBackend` reads them (`crates/composition-drm/src/lib.rs:520-620`).

| Check in `static_reasons` (`crates/composition-core/src/planner.rs:593-648`) | Result for vc4 | Basis |
| --- | --- | --- |
| `ALPHA` (reason bit 0x10): needs `plane_alpha`, set when an `alpha` property with a nonzero max exists (`lib.rs:545-551`) | `alpha` exists on every vc4 plane, so `top` at 0x8000 is not refused | read from source (both sides), inferred (the conclusion) |
| `BLEND`: needs `Premultiplied` in `blend_modes`, built from the `pixel blend mode` enum entries (`lib.rs:553-585`) | the enum has `Pre-multiplied`, so accepted | read from source, inferred |
| `FORMAT`: (ARGB8888, linear) must be in the plane's formats | present via `IN_FORMATS` | read from source, inferred |
| `SCALING` | not scaled, not checked | read from source (m2scene) |
| `OUTPUT` | overlays are possible on all display CRTCs; the output index m2scene uses must be a display CRTC. If it were the writeback CRTC, the 16 shared overlays would not apply; a connected HDMI or DSI output is not that CRTC | inferred |
| zpos (z_order 0 and 1) | primary is `Zpos::Fixed(0)`, overlays are `Zpos::Range{1..17}` (`lib.rs:588-603`): base on the primary and top on an overlay matches the immutable/mutable layout. How the planner assigns planes to the z order was not re-read for this page | read from source (properties), inferred (planner outcome) |

Prediction, **inferred** from the above and not measured: on both BCM2711 and BCM2712 the scene should validate with `--profile generic` with no `--plane-alpha` variant, and `plan.no_plane ... reasons=0x10` is not expected. A refusal on a board would point at something outside this reading (a different kernel, the firmware-KMS path, or the planner), and the board session must report it as such and then run the documented `--plane-alpha` variant. The kernel's own `atomic_check` limits (HVS display-list space, line-buffer memory, scaler and clock limits) are not modelled by the backend and were not analysed here; `TEST_ONLY` on a board is the only check for them.

## Not covered

Plane scaling limits, display-list and LBM budgets, which pixelvalves the device trees of the Pi 4, CM4 and Pi 5 enable, `rpi-6.6.y` differences, flip-event timing, any run-time behaviour.
