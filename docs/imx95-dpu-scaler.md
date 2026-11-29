# i.MX95 DPU scaling resources vs the engine's layer scaling

Source reading, 2026-11-29. **Nothing here is observed on a board and no
board was touched.** Every finding is tagged *read from source* or
*inferred*. Nothing is taken from an i.MX8 part: the NXP kernel tree also
holds an older `drivers/gpu/drm/imx/dpu` driver for other SoCs, and it is not
used as evidence anywhere below.

Question for the M2 overlay stage: can the i.MX95 DPU scale a layer in
hardware on the M7 path, or must the engine pre-scale on the CPU?

## 1. Short answer

| Question | Answer | Tag |
| --- | --- | --- |
| Does the i.MX95 DPU have scaler units? | **Yes.** One HScaler and one VScaler in the display engine (instance 4 of each) and a second pair in the blit engine (instance 9). | read from source (3.1) |
| Does the fetch unit scale? | Not in the Linux driver. FetchYUV has no scaling register in use; it only takes source and frame size. FetchLayer has no scaler binding and a zero capability mask. `dpu_1` defines fetch-unit filter modes, affine and warp raster modes, but no caller sets them. | read from source (3.2, 3.4) |
| Is there a FetchWarp unit in the NXP Linux driver? | **No.** The directory has no `fetchwarp` or `fetchdecode` file. | read from source (3.2) |
| Does NXP linux-imx use the scalers? | **Yes, with limits:** upscale only, up to 2048 per axis; no downscale; one HScaler and one VScaler shared by both CRTCs; no display VScaler on silicon rev 1.0 and 1.1. | read from source (3.1, 3.2) |
| Does Zephyr v4.5.0 support them? | **No.** The driver builds one unscaled path and never touches a scaler. The HAL under it has `DPU_InitScaler` and `DPU_SetScalerConfig`, so a driver extension is possible. | read from source (3.3) |
| Can the M7 use them today? | Not on this board: the display resources belong to Linux under the shipped System Manager configuration, see [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md). The scalers sit in the same DPU. | read from that doc; the conclusion for scalers is inferred |

Planner consequence (inferred): until a Zephyr driver extension and an owner
decision exist, an M7 scene must be planned with `scaling: None`. A layer
whose source and destination sizes differ is then rejected for
`CE_REJECT_SCALING` and has to be pre-scaled by the CPU, or not drawn.

## 2. Sources and pins

| Short name | Source | Pin |
| --- | --- | --- |
| `NXP` | NXP linux-imx, `drivers/gpu/drm/imx/dpu95/` | tag `lf-6.6.52-2.2.2` (tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943`) = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`, as recorded in [imx95-source-pins.md](imx95-source-pins.md). https://github.com/nxp-imx/linux-imx/tree/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/drivers/gpu/drm/imx/dpu95 |
| `ZEPH` | Zephyr `drivers/display/display_socionext_dpu.c` | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`. https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/drivers/display/display_socionext_dpu.c |
| `MCUX` | `hal_nxp` module, `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.h` and `fsl_dpu.c` | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the revision of Zephyr `v4.5.0` `west.yml`. https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b/mcux/mcux-sdk-ng/drivers/dpu_1 |
| `ENG` | this repository: `crates/composition-core/src/caps.rs`, `crates/composition-core/src/planner.rs`, `crates/composition-ffi/include/composition_engine.h` | the tip this document is committed on (read only) |

How the sources were read, and what that limits:

- `NXP`, `ZEPH` and `MCUX` were read as raw text through a web fetch on
  2026-11-29. The fetch returns no line numbers. **Line numbers below are
  counted from the returned text and are accurate to about 3 lines**; they
  are marked `~`. Function and macro names are exact. Afterwards, on
  2026-11-29, the `NXP` files `dpu95-plane.c`, `dpu95-kms.c`,
  `dpu95-core.c`, `dpu95-fetchyuv.c`, `dpu95-hscaler.c` were downloaded and
  grepped: the values and rules quoted from them were confirmed (for example
  `dpu95-plane.c:26-27`, `185`, `364-366`, `463-466`, `527-553`;
  `dpu95-kms.c:182-183`, `201-209`, `223`; `dpu95-fetchyuv.c:236-237`;
  `dpu95-core.c:219`, `257`, `1084-1087`; `dpu95-hscaler.c:154`). Citations
  still marked `~` were not re-counted.
- `fsl_dpu.h` was read verbatim. For `fsl_dpu.c` only the first 39,848 of
  186,658 characters were read verbatim. The bodies of `DPU_InitScaler` and
  `DPU_SetScalerConfig` came back as a model summary, **not verbatim**, so
  rows that depend on them say so. The last 46,810 characters of the file
  were not read.
- `dpu95-fetcheco.c` was not read.
- The board kernel is a Toradex tree ([imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md)),
  not the NXP tag above. That it behaves the same for scaling is **inferred**:
  that document records the same limits at the Toradex commit.
- No reference-manual text was available. Ratio, tap count, coefficient and
  line-buffer limits of the hardware that the code does not state are
  **not established** here.

## 3. What the sources show

### 3.1 Linux (`NXP`): the scaler units and how the plane code drives them

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Instances | HScaler `4` and `9`, VScaler `4` and `9`. Offsets in the DPU window: HScaler4 `0x270000`, HScaler9 `0xb0000`, VScaler4 `0x280000`, VScaler9 `0xc0000`; their PixEngCFG blocks are at `+0x1000` | `NXP` `dpu95-core.c` unit tables (`hs_ofss`, `vs_ofss`, ~216-285) | read from source |
| Which are display scalers | Instance 4 (type DISP) is on the display path; instance 9 (type BLIT) belongs to the blit engine, see [imx95-dpu-blit.md](imx95-dpu-blit.md). Only the type-DISP pair is bound to the display FetchYUV units | `NXP` `dpu95-core.c` (`hs_types`, `vs_types`); `dpu95-fetchyuv.c` `dpu95_fy_get` (~165-200) | read from source |
| Inputs of the display scalers | HScaler4 accepts FetchYUV0-3, Matrix4 or VScaler4; VScaler4 accepts FetchYUV0-3, HScaler4 or Matrix4. Both can be chained | `NXP` `dpu95-hscaler.c` `src_sels` (~40-54); `dpu95-vscaler.c` (~40-53) | read from source |
| Where they sit in the stream | `fetch unit -> VScaler -> HScaler -> LayerBlend`. The plane code programs the VScaler first and feeds the HScaler from it when both are needed. Matrix4 can sit before either scaler, but the plane code does not use it | `NXP` `dpu95-plane.c` `dpu95_plane_atomic_update` (~520-562) | read from source |
| Order against the MCUX note | The `MCUX` header says the path should be HScaler then VScaler for horizontal downscaling and VScaler then HScaler for horizontal upscaling. Linux always uses VScaler then HScaler, and never downscales | `MCUX` `fsl_dpu.h` (`dpu_scaler_config_t` comment); `NXP` as above | read from source |
| Scale factor | `SETUP1` holds a 1.19 fixed-point factor, `0x80000` = 1.0. It is `min(src,dst)/max(src,dst)`, so it is never above 1.0. A value above `0x80000` is rejected with an error message and not written. The factor field is 20 bits | `NXP` `dpu95-hscaler.c` `dpu95_hs_setup1` (~133-164); `dpu95.h` `SCALE_FACTOR_MASK 0xfffff` (~57-67) | read from source |
| Output size | 14-bit field `OUTPUT_SIZE(n) = (n-1)<<16`, so at most 16384 per axis by field width. This is a register-field bound, not a stated hardware limit | `NXP` `dpu95.h` `OUTPUT_SIZE_MASK 0x3fff0000` (~57-67) | read from source (limit meaning: inferred) |
| Phase | `SETUP2` phase offset exists (21-bit field); the plane code always writes 0 | `NXP` `dpu95-hscaler.c` `dpu95_hs_setup2`, `hw_init` (~166-224); `dpu95-vscaler.c` `dpu95_vs_setup2` | read from source |
| Filter | `FILTER_MODE` bit: `SCALER_LINEAR` (the header comment calls it a "box filter") or `SCALER_NEAREST` ("pointer-sampling"). The plane property `scaling_filter` offers `DEFAULT` (linear) and `NEAREST_NEIGHBOR`, applied to both scalers. No coefficient table, tap count or other filter shape appears in the code | `NXP` `dpu95.h` enum `dpu95_scaler_filter_mode`; `dpu95-plane.c` (~75, ~636-638); `dpu95-hscaler.c` (~176-182) | read from source |
| Scale mode | `SCALE_MODE` bit with `SCALER_DOWNSCALE` and `SCALER_UPSCALE`. The plane code **always writes `SCALER_UPSCALE`** for both scalers, `SCALER_DOWNSCALE` is never used | `NXP` `dpu95-plane.c` (~520-562); `dpu95.h` enum `dpu95_scaler_scale_mode` | read from source |
| Bypass | `CONTROL` mode bit `SCALER_NEUTRAL` passes pixels through and ignores all other settings; `SCALER_ACTIVE` scales. Unbinding a fetch unit sets both scalers back to neutral | `NXP` `dpu95.h` enum `dpu95_scaler_mode`; `dpu95-fetchunit.c` `dpu95_fu_disable_src_buf` | read from source |
| Ratio limit in the plane check | `drm_atomic_helper_check_plane_state(..., min_scale = (1<<16)/2048, max_scale = DRM_PLANE_NO_SCALING, can_position = true, can_update_disabled = false)`. In DRM terms the scale is source over destination: **upscale up to 2048x per axis, no downscale** | `NXP` `dpu95-plane.c` `dpu95_plane_atomic_check` (~364-367) | read from source (DRM meaning of min/max scale: DRM core convention) |
| Source size limit | Unscaled: source width and height each at most 8192 (`DPU95_PLANE_MAX_PIX_CNT`). Scaled: each at most 2048 (`DPU95_PLANE_MAX_PIX_CNT_WITH_SCALER`). The test is `src_w == dst_w \|\| src_h == dst_h`, so a layer scaled on **one** axis only gets the 8192 limit | `NXP` `dpu95-plane.c` (lines 23-27; check ~178-204, branch ~185) | read from source |
| Formats while scaled | The plane format list has 13 entries (ARGB8888, XRGB8888, ABGR8888, XBGR8888, RGBA8888, RGBX8888, BGRA8888, BGRX8888, RGB565, YUYV, UYVY, NV12, NV21), all linear. The code does not restrict the list when a scaler is active; it only restricts which fetch unit may carry the scaler (3.2). Whether the scalers accept every format at the hardware level is **not established** | `NXP` `dpu95-plane.c` `dpu95_plane_formats` (~29-44) | read from source |
| Sharing | The plane group holds one `hs` and one `vs`, with `hs_used` and `vs_used`; the comment says the resources are shared by the two CRTCs. A second plane that needs a scaler gets `-EINVAL`; a scaler bound to the other stream is not migrated | `NXP` `dpu95-kms.c` `dpu95_plane_alloc_hscaler`, `dpu95_plane_alloc_vscaler` (~69-133); `dpu95.h` `struct dpu95_plane_grp` | read from source |
| Silicon rev 1.0 and 1.1 | On `i.MX95` rev `1.0` and `1.1` `use_vs4` stays false, VScaler4 is not instantiated, FetchYUV loses `CAP_USE_VSCALER4`, and a layer with `src_h != dst_h` is refused. Horizontal scaling still works. The VScaler9 of the blit engine stays | `NXP` `dpu95-core.c` (`imx95_rev_1_x_soc_devices`, lines 35-39; `use_vs4` set at 1084-1087); `dpu95-fetchyuv.c` (~16-25, ~236-237) | read from source; the revision of the board's SoC: not known here |

### 3.2 Linux (`NXP`): fetch units

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Fetch units present | FetchYUV 0-3, FetchLayer 0-1, FetchEco 0-2 and 9. **No FetchWarp and no FetchDecode file** in the directory (the blit engine's FetchDecode9 is driven by raw command lists, see [imx95-dpu-blit.md](imx95-dpu-blit.md)) | `NXP` directory listing at the pinned commit | read from source |
| FetchYUV capability mask | `FETCHECO \| HSCALER \| VSCALER4 \| VSCALER9 \| PACKED_YUV422`; on rev 1.x the same without `VSCALER4`. **Only FetchYUV can carry a scaler** | `NXP` `dpu95-fetchyuv.c` (~16-25, ~236-237); `dpu95.h` `DPU95_FETCHUNIT_CAP_*` (~72-76) | read from source |
| FetchLayer capability mask | Never assigned, so 0. `dpu95_fl_get` sets no `fe`, `hs` or `vs`. A FetchLayer cannot take a scaled layer | `NXP` `dpu95-fetchlayer.c` `dpu95_fl_init`, `dpu95_fl_get` (~68-125) | read from source (mask 0: inferred from absence of any assignment) |
| Fetch-unit rule for a layer | Per layer: `HSCALER` needed if `src_w != dst_w`, `VSCALER4` if `src_h != dst_h`, `FETCHECO` for multi-plane YUV, `PACKED_YUV422` for YUYV and UYVY. A unit is used only if `(needs & caps) == needs`; otherwise `-EINVAL` | `NXP` `dpu95-kms.c` `dpu95_atomic_assign_plane_source_per_crtc` (~136-278, mask ~201-209, check ~222-224) | read from source |
| Size registers | The fetch unit is always given the **source** size in `SOURCEBUFFERDIMENSION` and `FRAMEDIMENSIONS`; the scaler produces the destination size. The layer-offset and clip-window helpers exist but the plane code does not call them, and `hw_init` zeroes them | `NXP` `dpu95-fetchyuv.c` (~65-71, ~150-154); `dpu95-plane.c` (~480-510); `dpu95-fetchunit.c` | read from source |
| Fetch-unit resampling | No resampling, affine or warp register is written anywhere in the files read | `NXP` as listed | read from source (`dpu95-fetcheco.c` not read) |
| Frame limits | `mode_config` min 60x60, max 8192x8192 | `NXP` `dpu95_kms_prepare` | read from source |

### 3.3 Zephyr `v4.5.0` and the MCUX driver beneath it

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Zephyr driver scaling | **None.** The driver never calls `DPU_InitScaler`, `DPU_SetScalerConfig` or any scaler function. The path is `FetchYUV0 -> LayerBlend1 -> ExtDst0`, with ConstFrame0 as the other LayerBlend input | `ZEPH` `display_socionext_dpu.c` (~256-299) | read from source |
| Source equals destination | Always. Fetch-unit frame size, source-buffer size and ConstFrame size all come from the devicetree `width` and `height`. The partial-update path in `dpu_write` copies into the driver framebuffer and never scales | `ZEPH` `display_socionext_dpu.c` (~66, ~278-296) | read from source |
| Formats | RGB565, RGB888, ARGB8888, carried through FetchYUV0 | `ZEPH` `display_socionext_dpu.c` (~23-24) | read from source |
| MCUX scaler API | `DPU_InitScaler(base, unit)`, `DPU_ScalerGetDefaultConfig()` and `DPU_SetScalerConfig(base, unit, config)`. They take either scaler type. Units: Hscaler9 `0xb0000`, Vscaler9 `0xc0000`; Hscaler4 `0x270000` and Vscaler4 `0x280000` in the layout Zephyr's i.MX95 uses (the other `0x240000` and `0x250000` is for a different display block, `FSL_FEATURE_DISPLAY_SEERIS_MDR7`) | `MCUX` `fsl_dpu.h` (`DPU_H_SCALER*_OFFSET`, `DPU_V_SCALER*_OFFSET`) | read from source (which layout i.MX95 selects: not checked here) |
| MCUX config struct | `dpu_scaler_config_t { srcReg, inputSize, outputSize }`. There is no phase, filter or scale-mode field | `MCUX` `fsl_dpu.h` | read from source |
| MCUX behaviour | By the summary of `DPU_SetScalerConfig`: it forces the linear filter and active mode; sets the scale-mode bit only when upscaling (`inputSize <= outputSize`); computes the factor as 1.19 fixed point with min 1 and max `0x80000`; writes `SETUP1`, `CONTROL` and the source. So **the MCUX driver does support downscale**, which the Linux plane code does not use. It writes no `SETUP2` phase | `MCUX` `fsl_dpu.c` `DPU_SetScalerConfig` | read from source, **summarised, not verbatim**; downscale quality and ratio limit of the hardware: not established |
| Fetch-unit resampling in MCUX | `fsl_dpu.h` defines fetch-unit filter modes (nearest, bilinear, FIR2, FIR4, horizontal linear), the raster modes Arbitrary, Perspective, YUV422 and Affine, a `FRAMERESAMPLING` packing macro, and warp and coordinate config types with `DPU_InitFetchUnitWarp` and `DPU_InitWarpCoordinates`. None of these is called by the Zephyr driver or the Linux driver at the pins | `MCUX` `fsl_dpu.h`, `fsl_dpu.c` (macros in the part read verbatim) | read from source (that the hardware does what the names suggest: inferred) |
| Zephyr API | `display_driver_api` has `write`, `get_capabilities`, `get_framebuffer`. The display API carries no source or destination rectangle for scaling, so scaled output would be a driver-private extension | `ZEPH` `display_socionext_dpu.c` (ops struct ~335-338) | read from source (conclusion: inferred) |

## 4. How the engine expresses scaling

All read from `ENG`, no hardware claim.

| Engine element | Meaning | Where |
| --- | --- | --- |
| `Layer.source`, `Layer.destination` | Source rectangle in buffer pixels; destination rectangle in output pixels, clipped to the output. A layer is scaled when the (rotation-oriented) source width or height differs from the destination | `composition_engine.h` `ce_layer`; `planner.rs` `is_scaled`, `oriented_source` |
| `ScaleLimits { max_upscale, max_downscale }` | Per plane, 16.16 fixed point. Upscale is destination over source, downscale is source over destination, **per axis**. `0x1_0000` is 1.0. A plane without `ScaleLimits` (`scaling: None`, C `can_scale = 0`) cannot scale at all | `caps.rs` `ScaleLimits`; `composition_engine.h` `ce_plane_caps` |
| `max_source` | Largest source size, one value per plane, **not conditioned on scaling** | `caps.rs` `PlaneCaps`; `planner.rs` `static_reasons` (`SOURCE_SIZE`) |
| Traits `SCALED_H`, `SCALED_V` | Set per layer when width or height differs; these are what a `ResourceGroup` counts | `planner.rs` `traits_of`; `composition_engine.h` `CE_TRAIT_*` |
| `ResourceGroup { consumers, planes, capacity }` | A pool of units shared by a set of planes; a layer with a consumer trait on a member plane takes one unit | `caps.rs` `ResourceGroup` |
| `RejectReasons::SCALING` | Set when the plane has no limits or the ratio is outside them; the C mask is `CE_REJECT_SCALING` | `planner.rs` (`axis_within`, `static_reasons`); `composition_engine.h` |
| Not expressed | Filter choice, phase, scale mode, a scale limit that depends on a format, on a fetch unit or on a silicon revision, and a source limit that depends on whether the layer is scaled | absence in the files above |

## 5. Mapping table

Tag column: *read from source* means both sides of the row were read at the
pins; *inferred* means the mapping is a conclusion of this document. "Linux
uses" is the NXP tag's plane code, not an assertion about the board kernel
(2).

| Engine feature | DPU mechanism | Linux uses | Zephyr supports | Source pin | Tag |
| --- | --- | --- | --- | --- | --- |
| Horizontal upscale (`SCALED_H`, `max_upscale`) | HScaler4 on the display path, after the VScaler. Factor in 1.19 fixed point, upscale mode | **yes**, up to 2048x per axis | **no** (driver never calls it; MCUX API exists) | `NXP` `dpu95-plane.c` ~364-367, ~543-562; `ZEPH` `display_socionext_dpu.c` ~256-299; `MCUX` `fsl_dpu.h` | read from source |
| Vertical upscale (`SCALED_V`, `max_upscale`) | VScaler4 on the display path, before the HScaler | **yes** on silicon other than rev 1.0 and 1.1; **refused** on rev 1.0 and 1.1 | **no** | `NXP` `dpu95-core.c` 35-39, `dpu95-fetchyuv.c` ~236-237; `ZEPH` as above | read from source |
| Downscale (`max_downscale` above 1.0) | Scaler `SCALE_MODE` = downscale and a factor of `dst/src`; HScaler before VScaler per the MCUX note | **no** (`max_scale = DRM_PLANE_NO_SCALING`; the scale mode is always upscale) | **no** (driver); the MCUX API has a downscale branch (summary of `DPU_SetScalerConfig`) | `NXP` `dpu95-plane.c` ~364-367, ~520-562; `MCUX` `fsl_dpu.h`, `fsl_dpu.c` | read from source (hardware ratio limit: not established) |
| Plane `max_upscale` value | Linux profile value is `2048 << 16`; `max_downscale` is `1 << 16` | yes (this is the Linux limit) | n/a | `NXP` `dpu95-plane.c` ~364-367 | read from source (value to put in a profile: inferred) |
| `max_source` | 8192 per axis unscaled; 2048 per axis scaled; one-axis scaling is judged unscaled | yes | no check; panel size only | `NXP` `dpu95-plane.c` ~178-204 | read from source; engine can express only the 8192 value, a gap (inferred) |
| `ResourceGroup` for scaled layers (`SCALED_H`, `SCALED_V`) | One HScaler and one VScaler in the plane group, shared by both CRTCs | yes, capacity 1 each; a second user gets `-EINVAL` | n/a | `NXP` `dpu95-kms.c` ~69-133, `dpu95.h` `struct dpu95_plane_grp` | read from source; capacity 0 for `SCALED_V` on rev 1.x: inferred |
| Which planes can carry a scaled layer | Only FetchYUV units (cap mask), not FetchLayer | yes | no (only FetchYUV0, unscaled) | `NXP` `dpu95-fetchyuv.c` ~16-25, `dpu95-fetchlayer.c` ~68-125 | read from source; a `ResourceGroup` over the FetchYUV planes only: inferred |
| Scaling of YUV layers (`YUV` trait) | FetchYUV with FetchEco; scaler after it | yes (the same FetchYUV carries it) | no | `NXP` `dpu95-fetchyuv.c`, `dpu95-kms.c` | read from source; scaler acceptance of every format: not established |
| Filter choice | `FILTER_MODE`: linear ("box") or nearest, both scalers | yes, through the `scaling_filter` property | no | `NXP` `dpu95-plane.c` ~636-638 | read from source; **not expressible** in the engine (inferred) |
| Cropping before scaling (`source` rectangle inside the buffer) | Fetch-unit clip window and layer offset registers exist; the plane code does not call them | no | no (offset call with 0, 0) | `NXP` `dpu95-fetchunit.c`; `ZEPH` ~297-299 | read from source; how Linux handles a sub-rectangle source: **not read here** |
| Fetch-unit resampling, affine and warp | MCUX types and register macros exist (`Affine`, `Arbitrary`, `Perspective`, FIR filter modes) | no | no | `MCUX` `fsl_dpu.h` | read from source; the engine has no such feature, so no mapping (inferred) |
| Pre-scaling by the CPU | Software, into the M7's own scanout buffer | n/a | the only option today | `ENG` | inferred |
| Pre-scaling by the blit engine | HScaler9, VScaler9, FetchDecode9 into Store9 (memory to memory) | render node, raw command lists, not KMS | no | [imx95-dpu-blit.md](imx95-dpu-blit.md) (its own pins) | read from source in that doc; not re-read here |

## 6. What this means for the M2 overlay stage

1. **Hardware scaling exists** and is a shared, limited resource: one
   HScaler and one VScaler on the display path, reachable only through
   FetchYUV (read from source).
2. **Zephyr at `v4.5.0` cannot scale** a layer. A Zephyr driver would need new
   code: bind a scaler to the fetch unit, set source and destination sizes
   separately, and give the display API a way to say so (inferred). The
   `MCUX` calls are a starting point, and its configuration struct has no
   filter or phase field.
3. **The M7 path has one fetch unit and one plane today**, so the first
   overlay stage plans with `scaling: None` and pre-scales on the CPU
   (inferred). A scaled layer that the planner rejects then costs CPU time on
   the M7; no figure is given because nothing was measured.
4. **If the M7 ever gets a scaler,** match the Linux limits, not wider ones,
   unless a board run proves more: upscale up to 2048x, no downscale, source
   at most 2048 per axis when scaled, one scaler pair (inferred). A downscale
   run would be a new measurement, because the Linux driver never exercises
   that mode.
5. **A comparison of the same scene on Linux and Zephyr** (WP3) must not
   contain a scaled layer unless the M7 side has the driver extension of
   point 2; otherwise the two sides do different work (inferred).
6. The silicon revision of the board's SoC decides whether vertical scaling
   exists on Linux at all. It is not known from source; a read-only board
   check would settle it (not done here).

## 7. Not established

- Hardware limits the code does not state: maximum ratios of the scaler,
  tap count, line-buffer width, coefficient shape. No reference manual was
  available.
- The behaviour of the Toradex 6.6.157 kernel itself (read only through the
  NXP tag).
- `dpu95-fetcheco.c`, and the part of `fsl_dpu.c` beyond the first 39,848
  characters read verbatim.
- Whether the Zephyr i.MX95 M7 devicetree selects the `0x270000` or the
  `0x240000` scaler layout.
- How Linux handles a source rectangle that is smaller than the buffer.
- Any timing, bandwidth or quality figure: none was measured.
