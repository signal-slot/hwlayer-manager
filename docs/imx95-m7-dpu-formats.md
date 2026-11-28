# i.MX95 M7: Zephyr DPU driver formats and layer limits against the engine's planner model

Source study, written 2026-11-29. **Nothing here was run, measured or tried on a board, and nothing is a hardware claim.** Every row is tagged:

- **read from source**: the cited file says it, at the pinned revision.
- **inferred**: a conclusion drawn from sources; no source or hardware states it.

The last column of each table is the verdict for the engine on the M7 **today** (stock upstream driver, no change):

- **can plan**: the engine can express it and the stock driver can carry it.
- **needs driver extension**: the DPU hardware can do it (per the Linux driver or the HAL) but the Zephyr driver or the Zephyr display API does not expose it.
- **blocked**: the engine cannot express it, or no source shows the hardware or the owner allows it.

## 1. Sources and pins

| Short | What | Pin |
|---|---|---|
| ZD | Upstream Zephyr: `drivers/display/display_socionext_dpu.c`, `drivers/display/Kconfig.socionext_dpu`, `dts/bindings/display/socionext,dpu.yaml`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0. The tag is the one `scripts/prepare-zephyr.sh` pins (`ZEPHYR_TAG=v4.5.0`). Files were read as fetched from that tag. |
| ZB | Zephyr `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts` | not re-read here; taken from `docs/imx95-m7-dpu-driver.md` (read from source there, at commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7`, https://github.com/zephyrproject-rtos/zephyr/tree/e53873cbd0ef45d63ef9ded1a45d10717e7c71d7) |
| ZH | `hal_nxp` `dpu_1/fsl_dpu.{h,c}` (the HAL the driver calls) | not re-read here; taken from `docs/imx95-m7-dpu-driver.md` and `docs/imx95-m7-overlay-design.md`, commit `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650`, https://github.com/zephyrproject-rtos/hal_nxp/tree/1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650 |
| NL | NXP Linux `drivers/gpu/drm/imx/dpu95/`, as tabulated in `docs/imx95-dpu-source-6.6.md` | Toradex kernel commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (6.6.157), git://git.toradex.com/linux-toradex.git, as that doc pins it; `docs/imx95-m7-overlay-design.md` cross-reads tag `lf-6.6.52-2.2.2` = `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`, https://github.com/nxp-imx/linux-imx/tree/lf-6.6.52-2.2.2 |
| MC | NXP MCUXpresso display examples, as tabulated in `docs/imx95-mcux-display.md` (read only) | pins in that doc |
| EN | This repository at the tip of this task, commit `f16fb63ca7c82da2231c7da3ca778d9531341561`: `crates/composition-core/src/{types.rs,caps.rs,limits.rs}`, `backends/twoplane/src/imx95.rs` | https://github.com/signal-slot/hwlayer-manager/tree/f16fb63ca7c82da2231c7da3ca778d9531341561 |

Caveats, stated once:

- ZD was read at `v4.5.0`. `docs/imx95-m7-dpu-driver.md` read the driver at a later `main` commit. The two files were not diffed here, so the ZD rows are for `v4.5.0` and the ZH/ZB rows are for the older-or-newer revisions named above. Whether the HAL revision `v4.5.0`'s `west.yml` pins equals `1a8937f…` was not checked (**inferred**).
- Zephyr's `include/zephyr/drivers/display.h` was **not** read for this note. What the driver exposes through the display API is read from the driver's own `dpu_api` table and functions.
- The `PIXEL_FORMAT_*` and HAL names below are as the driver source spells them; the HAL's numeric values are not recorded.
- Whether the Verdin iMX95's SoC is the MIMX9596 variant the Zephyr DT is for, and its silicon revision, are not established by these sources.

## 2. What the Zephyr display API exposes (read from source, ZD)

| Item | What the driver does | Tag |
|---|---|---|
| API table | `dpu_api` sets `set_pixel_format`, `write`, `get_capabilities`, `get_framebuffer` and nothing else (`display_socionext_dpu.c:332-337`). No blanking, brightness, contrast, orientation or read | read from source |
| Capabilities report | Resolution from DT timings, `supported_pixel_formats` = RGB565 \| RGB888 \| ARGB8888, `current_pixel_format`, orientation fixed `NORMAL` (`:139-150`) | read from source |
| Layers | One. The API has one buffer per `write()`; the driver programs one fetch unit, FetchYUV0, sublayer 0 (`:125-126`, `:286-297`) | read from source |
| Completion | `write()` blocks on a semaphore given by the ExtDst0 shadow-load interrupt (`:127`, `:134`, `:197-207`) | read from source |
| Framebuffer count | `CONFIG_DPU_FB_NUM`, 0 to 2, default 2; with 0 the application's buffer must be panel-sized, 32-byte aligned and have the driver's stride (`Kconfig.socionext_dpu:11-18`, `:73-88` of the driver) | read from source |
| DT node | `socionext,dpu` at `0x4b400000`, `interrupts = <215 0>`, `width`/`height` 0, `status = "disabled"` (`nxp_imx95_m7.dtsi:1054-1061`); the binding requires `reg` and `interrupts` | read from source |

## 3. Formats

Engine side: `PixelFormat` is a DRM FourCC wrapper (`crates/composition-core/src/types.rs`), with named constants `PixelFormat::RGB565`, `XRGB8888`, `ARGB8888`, `XBGR8888`, `ABGR8888`, `NV12`, `NV21`, `NV16`, `YUYV`, `UYVY`, `YUV420`. A plane lists accepted `FormatModifier` pairs (`PlaneCaps::formats`, at most `MAX_FORMATS`); `Modifier::LINEAR` is the only layout the DPU sources show. The two-plane i.MX95 tables (`backends/twoplane/src/imx95.rs`) have `APP_FORMATS` for RGB565, XRGB8888, ARGB8888, with `DpuFormat::{Rgb565, Rgb888, Argb8888, Open}`.

| Format | Zephyr driver (ZD) | DPU hardware: Linux (NL) | Engine type | Verdict on the M7 today | Tags |
|---|---|---|---|---|---|
| RGB565 | `PIXEL_FORMAT_RGB_565` → `kDPU_PixelFormatRGB565`, 2 B/px (`:171-174`) | listed | `PixelFormat::RGB565`; `APP_FORMATS` row, `DpuFormat::Rgb565` | can plan | read from source |
| RGB888 (24 bpp) | `PIXEL_FORMAT_RGB_888` → `kDPU_PixelFormatRGB888`, 3 B/px (`:175-178`) | **not** in Linux's list of 13 | No named constant in `PixelFormat`; a FourCC could be built by hand, but no `CE_FORMAT_*` maps to it (`DpuFormat::Rgb888` has no `APP_FORMATS` row) | blocked for the engine as named; **needs engine change** (a constant and a plane format row), not a driver change | read from source; engine gap: read from source |
| ARGB8888 | `PIXEL_FORMAT_ARGB_8888` → `kDPU_PixelFormatARGB8888`, 4 B/px (`:179-182`) | listed | `PixelFormat::ARGB8888`; `DpuFormat::Argb8888` | can plan as a format; its alpha is **not usable** until blend is exposed (section 5) | read from source |
| XRGB8888 | Not in `dpu_supported_fmts` (`:23-24`) | listed | `PixelFormat::XRGB8888`; `XRGB8888_DPU_FORMAT_OPEN` (`Tag::Open`); `app_format_ok` refuses it | needs driver extension (or an `ARGB8888` buffer with alpha forced to 0xFF by the application, **inferred**); whether `dpu_1` has an X-format value is not checked | read from source; workaround inferred |
| ABGR8888, XBGR8888, RGBA8888, RGBX8888, BGRA8888, BGRX8888 | Not supported | listed | `PixelFormat::ABGR8888`, `XBGR8888` exist; the other four have no named constant | needs driver extension (HAL names not checked) | read from source (Linux list); HAL support not checked |
| NV12, NV21 | Not supported | listed; need FetchECO and a FetchYUV (`dpu95-kms.c`, `num_planes > 1`) | `PixelFormat::NV12`, `NV21`; `LayerTraits::YUV` | needs driver extension (FetchECO, second plane address, colour encoding); no Zephyr API field for a second plane | read from source |
| YUYV, UYVY | Not supported | listed; need `PACKED_YUV422` on a FetchYUV | `PixelFormat::YUYV`, `UYVY` | needs driver extension | read from source |
| NV16, YUV420 | Not supported | not in Linux's list | named in `PixelFormat` only | blocked (no source shows the hardware path) | read from source |
| Modifiers (tiling, compression) | None; the driver takes a raw pointer to a linear buffer | linear only (`format_mod_supported`) | `Modifier::LINEAR` | can plan (linear) | read from source |

Buffer rules that bound every row above (ZD): stride is `ROUND_UP(width × bytes, 32)` (`:21`, `:190-191`); the zero-copy path needs x = y = 0, full panel size, stride equal to the driver's, and a 32-byte-aligned pointer (`:74-85`); otherwise the driver copies (`memcpy`) into its own framebuffers, which needs `DPU_FB_NUM > 0` (`:89-116`). The base address is cast to 32 bits (`:126`, `:294`). The engine's `check_app_buffer` in `backends/twoplane/src/imx95.rs` carries the same checks (`FB_PITCH_ALIGN`, `FB_ADDR_ALIGN`, `Refusal::AddrWidth`). Linux's rules differ (alignment 4/8 per bpp, source up to 8192; NL).

## 4. Layers, scaling, alpha, z-order

Engine side: `PlaneCaps` has `kind` (`PlaneKind::{Primary, Overlay, Cursor}`), `scaling: Option<ScaleLimits>` (16.16 `max_upscale`, `max_downscale`), `max_source: Option<Size>`, `plane_alpha`, `blend_modes` (mask of `BlendMode::{Opaque, Premultiplied, Coverage}`), `transforms` (mask of `Transform`), `zpos: Zpos::{Fixed, Range}`, `full_output_only`. Shared units are `ResourceGroup` with `LayerTraits::{ANY, SCALED_H, SCALED_V, YUV}`. `MAX_PLANES` and `MAX_LAYERS` are 16 (`limits.rs`). The twoplane i.MX95 module models two planes: plane 0 on FetchYUV0 → LayerBlend1 over ConstFrame0, plane 1 (the "safety" plane) on a second fetch unit → LayerBlend2 → ExtDst0 (`PIPELINE`; the safety fetch unit is `SAFETY_FETCH_OPEN`).

| Capability | Zephyr driver (ZD / ZH) | DPU hardware (NL, ZH) | Engine | Verdict on the M7 today | Tags |
|---|---|---|---|---|---|
| Plane / layer count | **1**: ConstFrame0 + FetchYUV0 → LayerBlend1 → ExtDst0 (`:259-270`, `:286-297`). The pipeline is fixed in `dpu_init`; no API to add a layer | Six hardware planes shared by both CRTCs under Linux (`lb[6]`); one CRTC sees 1 primary + 5 overlays. HAL has FetchLayer0-1, FetchYuv0-3, LayerBlend1-6 (HAL list per `imx95-mcux-display.md`) | `PlaneCaps` per plane; one plane is expressible (one primary, `Zpos::Fixed(0)`) | **can plan** one full-output layer. Two or more layers: **needs driver extension** (a second fetch unit and LayerBlend, programmed outside the display API) | read from source |
| Overlay plane with position | None: `x`, `y` of `write()` only select a copy destination in the driver's own buffer (`:104-110`); the on-screen layer is always full panel | LayerBlend `POSITION` (Linux) or `LAYEROFFSET` (HAL); the two sources disagree (`imx95-m7-overlay-design.md`) | `Layer` destination `Rect`; `PlaneKind::Overlay` | needs driver extension; the position register is an open question there | read from source |
| Scaling | None: the fetch unit gets the panel size as frame size and source size; scalers are never initialised in `dpu_init` | HScaler and VScaler, **one pair shared by both Linux CRTCs**; upscale only up to 2048× per axis, no downscale; source ≤ 2048 per axis when scaled; no VScaler on silicon rev 1.0/1.1 (NL, `imx95-dpu-source-6.6.md` rows "Scaling limits", "Source size", "Silicon rev") | `scaling: None` for a plane that cannot scale; `ScaleLimits`; `ResourceGroup` with `SCALED_H`/`SCALED_V` capacity 1 | can plan only unscaled; scaled layers **need driver extension**. Vertical scaling may be unavailable depending on a silicon revision this study does not know | read from source; revision effect inferred for the M7 |
| Constant (plane) alpha | None; the driver keeps `DPU_LayerBlendGetDefaultConfig` unchanged (`:268-269`) and sets `sbConfig.constColor` to 0 (`:290`) | per-layer constant alpha via the fetch unit and LayerBlend (NL) | `plane_alpha: bool`, `ALPHA_OPAQUE` | needs driver extension | read from source |
| Pixel alpha / blend modes | Fixed default blend; the twoplane module records it as the stock "opaque replace" `STOCK_BLEND` (secondary One, primary Zero), a **read from source** value in that module, not re-derived here. ARGB8888 is accepted but its alpha does not blend | None / Pre-multiplied / Coverage on every plane; the bottom plane is forced opaque (NL) | `blend_modes` mask of `BlendMode::{Opaque, Premultiplied, Coverage}`; the module's own `BlendMode` and `safety_blend(premultiplied)` build the factors for LayerBlend2 (the formula is **inferred** there) | `Opaque` can plan; `Premultiplied`/`Coverage` need driver extension | read from source; factors inferred |
| z-order | None: one layer. Stacking comes from which LayerBlend a unit feeds (`:263-267`) | mutable zpos 0..5 per plane; planes sorted, bottom plane takes the ConstFrame stage (NL) | `Zpos::{Fixed, Range}`; `Layer::z_order` | one layer: can plan with `Zpos::Fixed(0)`. Two layers with a fixed order (plane 1 above plane 0, as `PIPELINE` has it): needs driver extension. A movable order: blocked, no source shows the HAL re-wiring at run time (**inferred**; the HAL accepts source selects per `docs/imx95-m7-dpu-driver.md`) | read from source; the conclusion inferred |
| Transforms (rotation, flip) | None; orientation fixed `NORMAL` in `get_capabilities` | No rotation property in Linux (`imx95-dpu-source-6.6.md` "Rotation") | `transforms` mask | engine plans `Transform::Normal` only; others blocked | read from source |
| Cursor plane | None | None (no cursor plane in Linux's 7) | `PlaneKind::Cursor` | blocked (nothing to plan onto) | read from source |
| Atomic update of two layers | Not applicable (one layer). One ExtDst0 trigger per `write()` (`:63`, `:127`) | one ExtDst shadow-load trigger covers the pipeline's units (`imx95-m7-overlay-design.md`, inferred there) | `LayerTraits::ANY` group limits enabled planes; backend `commit` is the latch | can plan one layer; the two-layer claim is inferred in the overlay design and not tried | read from source / inferred |
| Source size limits | Panel size only | 8192 unscaled, 2048 scaled (NL) | `max_source: Option<Size>` | can plan (panel-sized); larger blocked by the zero-copy rule above | read from source |
| Second output / stream | None (display index 0 only, `DPU_InitDisplayTiming(base, 0, …)`, `:318`) | two CRTCs under Linux; ExtDst0/4/1/5 in the HAL | `OutputCaps`, `MAX_OUTPUTS` = 4 | one output only | read from source |

## 5. What the planner would see on the M7 today

**Inferred**, from the two tables: with the stock driver the engine could be given exactly one `PlaneCaps`: `PlaneKind::Primary`, `Zpos::Fixed(0)`, `full_output_only: true`, `scaling: None`, `plane_alpha: false`, `blend_modes` `Opaque` only, `transforms` `Normal` only, formats RGB565 and ARGB8888 (linear). A frame with one panel-sized layer in one of those formats is plannable. Anything else the engine's planner asks for (second layer, alpha, scaling, XRGB8888, NV12, rotation) is refused by the capability model, not by the driver, which is the correct behaviour: the planner "never assumes anything that is not stated" (`caps.rs` module comment).

## 6. What to do next (proposals, not done)

All **inferred** from the rows above; each is a driver or engine change outside this note.

1. **XRGB8888** (smallest): resolve `XRGB8888_DPU_FORMAT_OPEN` by reading `dpu_1/fsl_dpu.h` for an X-format value, or let the M7 backend report ARGB8888 only and have the application fill alpha with 0xFF.
2. **RGB888**: add a `PixelFormat` constant and an `APP_FORMATS` row only if a use appears; the engine's formats are DRM FourCCs and Linux's list has no 24-bpp format, so a Linux-vs-Zephyr comparison scene cannot use it.
3. **Second layer** (the overlay step of SoW §5.1): needs a driver extension below the display API: second fetch unit, LayerBlend2, position, and the blend factors of `safety_blend`. The overlay design (`docs/imx95-m7-overlay-design.md`) is the plan; this note adds the finding that the display API has no field for any of it.
4. **Scaling and YUV**: shared units with Linux (one scaler pair); only meaningful once the owner question in `docs/imx95-zephyr-feasibility.md` allows the M7 to hold the DPU at all.

## 7. Limits of this note

- No row was checked on a board or compiled. Nothing is measured.
- ZH/ZB/NL/MC rows are carried from the repository's own earlier source studies at the pins named in section 1, not re-read.
- `include/zephyr/drivers/display.h` and the HAL were not read here.
- Nothing is claimed for parity with another SoC: the AM62P and Linux rows are only comparisons of what each source says.
