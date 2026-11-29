# i.MX95 DPU layerblend and constframe vs the engine's blend semantics

Date of this note: 2026-11-29. Stage: M2 overlay (after scanout). Host-only
source study. **No board was accessed and nothing here is a hardware result.**
Every row is **read from source** unless it says **inferred**. No register was
read on a device, so how the silicon rounds, saturates or orders operations is
**not measured**.

## 1. Pinned sources

| Id | Source | Pin | Files read |
|---|---|---|---|
| L | https://github.com/nxp-imx/linux-imx | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (the tag `docs/imx95-source-pins.md` pins) | `drivers/gpu/drm/imx/dpu95/dpu95-layerblend.c`, `dpu95-constframe.c`, `dpu95-fetchunit.c`, `dpu95-fetchunit.h`, `dpu95-plane.c`, `dpu95-kms.c`, `dpu95-drv.h` |
| Z | https://github.com/zephyrproject-rtos/zephyr | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` | `drivers/display/display_socionext_dpu.c` |
| H | https://github.com/zephyrproject-rtos/hal_nxp | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (`west.yml` of Zephyr `v4.5.0`) | `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.{h,c}` |
| E | this repository at `ac36553eac2a` | commit | `crates/composition-core/src/{types,caps,planner,advise}.rs`, `crates/composition-ffi/include/composition_engine.h`, `backends/twoplane/src/imx95.rs` (read only) |

The MCUXpresso SDK DPU driver (`mcuxsdk-core` `drivers/dpu_1`, commit
`19b4cd9c4151edd6165306c82e750b06a9a4c54b`, pinned in
`docs/imx95-source-pins.md`) is the upstream of H. It was **not re-read here**:
no copy of that commit was available on this machine, so rows cite H only.
Zephyr `main` (`e53873cb`) was not read for this note.

## 2. What the engine asks for

All of this is **read from source** (E).

- `BlendMode` is `Opaque` (pixel alpha ignored), `Premultiplied` (colour already
  times pixel alpha) or `Coverage` (colour not multiplied). The C header has the
  same three values (`CE_BLEND_*`).
- `Layer.alpha` is a 16-bit constant plane alpha, `0xFFFF` meaning none.
- `Layer.z_order` is an `i32`, larger on top, ties in frame order. The planner
  maps it to a plane `zpos` (`Zpos::Fixed` or `Zpos::Range`).
- `PlaneCaps` has `plane_alpha: bool` and a `blend_modes` mask. A layer with
  `alpha != 0xFFFF` needs `plane_alpha`. A layer with a blend other than
  `Opaque` needs that bit in `blend_modes`, unless the format is known opaque
  and the blend is `Opaque`.
- Compose targets carry a `blend` of the composed result against what is below.
  The model has no background colour, no alpha mask and no per-channel factors.

## 3. What the DPU has

### 3.1 LayerBlend

Each LayerBlend takes a primary input (what is below) and a secondary input (the
layer on top) and writes `BLENDCONTROL` with four functions. The function names
are `ZERO`, `ONE`, `PRIM_ALPHA`, `ONE_MINUS_PRIM_ALPHA`, `SEC_ALPHA`,
`ONE_MINUS_SEC_ALPHA`, `CONST_ALPHA`, `ONE_MINUS_CONST_ALPHA` (H `dpu_blend_mode_t`;
the numeric values 0x0, 0x5, 0x7, 0x4, 0x6 used by L agree with the H enum order).
`CONST_ALPHA` is an 8-bit value in `BLENDCONTROL` bits 23:16 (L, H `constAlpha` is
`uint8_t`). `POSITION` places the secondary input. An optional AlphaMask
(`CONTROL`, 8 modes) thresholds alpha at 128 (H `dpu_alpha_mask_mode_t`).
LayerBlend1..6 exist on the i.MX95 (H).

### 3.2 What Linux programs (L)

`dpu95_lb_blendcontrol(lb, zpos, pixel_blend_mode, alpha)` always sets both alpha
functions to `ZERO` and then:

| Case | Primary colour factor | Secondary colour factor | Constant alpha |
|---|---|---|---|
| `zpos == 0` (bottom) | ZERO | CONST_ALPHA | forced to opaque |
| `PIXEL_NONE` | ONE_MINUS_CONST_ALPHA | CONST_ALPHA | `alpha >> 8` |
| `PREMULTI` | ONE_MINUS_SEC_ALPHA | CONST_ALPHA | `alpha >> 8` |
| `COVERAGE` | ONE_MINUS_SEC_ALPHA | SEC_ALPHA | `alpha >> 8` |

The fetch unit (`dpu95_fu_set_pixel_blend_mode`) sets `ALPHACONSTENABLE` for
`PREMULTI` and `COVERAGE`, adds `ALPHASRCENABLE` if the format has alpha, clears
`PREMULCONSTRGB` and writes `CONSTANTALPHA = alpha >> 8`. For `PIXEL_NONE` it
clears the alpha enables. The plane exposes `zpos` 0..5 (`DPU95_HW_PLANES` is 6),
`alpha`, and the three blend modes (L `dpu95-plane.c`). The chain is built in
`dpu95-kms.c`: the plane with the lowest normalised zpos blends over a ConstFrame,
each next plane over the previous LayerBlend.

**Inferred:** `SEC_ALPHA` in the table is the pixel alpha combined with the
constant alpha by the fetch unit (the `ALPHASRCENABLE` and `ALPHACONSTENABLE`
bits together). Under that reading the three modes give, with `a` the plane alpha
and `Ap` the pixel alpha: none `out = a*S + (1-a)*D`; premultiplied
`out = a*S + (1-a*Ap)*D`; coverage `out = a*Ap*S + (1-a*Ap)*D`. These match the
engine's definitions. This was not checked against the DPU reference manual,
which is not in the pinned sources, and was not measured.

### 3.3 ConstFrame

A ConstFrame outputs a fixed-size frame of one `CONSTANTCOLOR` (RGBA, 8 bits per
channel) and has `FRAMEDIMENSIONS` (L `dpu95-constframe.c`, H
`DPU_SetConstFrameConfig`). Linux uses it only as the bottom stage, with colour
0 (`dpu95_cf_constantcolor_black`). ConstFrame0/1/4/5 exist (H).

### 3.4 What Zephyr programs today (Z, H)

`display_socionext_dpu.c` `dpu_init` wires ConstFrame0 (colour `0,0,0,0`) as
primary and FetchYUV0 as secondary of **LayerBlend1**, then ExtDst0 on
LayerBlend1. It uses `DPU_LayerBlendGetDefaultConfig` unchanged: secondary
colour `ONE`, primary colour `ZERO`, both alpha functions as `ONE`/`ZERO`
(secondary alpha `ONE`, primary alpha `ZERO`), constant alpha 0, AlphaMask off
(H code; the doc comment above the function says AlphaMask on, which the code
contradicts). The result is an opaque replace of the framebuffer. ARGB8888 is
accepted, but the secondary replaces, so its alpha does not blend. The driver has
one layer and no plane alpha, no z-order and no blend-mode input. The HAL calls
for all of the table 3.2 behaviour exist (`DPU_SetLayerBlendConfig`,
`DPU_InitLayerBlend`, `DPU_EnableLayerBlend`); the Zephyr display API has no way
to carry them (the `display_driver_api` here has `write`, `get_capabilities`,
`get_framebuffer`, `set_pixel_format`).

## 4. Mapping table

Status: **supported** = the hardware mechanism exists and a driver (Linux) uses
it. **partial** = exists with a limit or only by inference. **unsupported** = no
mechanism found in the sources. "Zephyr today" is v4.5.0 as pinned above.

| Engine feature | DPU mechanism | Status | Source pin | Tag |
|---|---|---|---|---|
| `BlendMode::Opaque`, no plane alpha | LayerBlend secondary `CONST_ALPHA`, primary `ONE_MINUS_CONST_ALPHA` at alpha 0xFF; fetch alpha enables cleared. Zephyr today: secondary `ONE`, primary `ZERO` | supported (Linux); Zephyr today only this mode | L `dpu95-layerblend.c:224-232`, `dpu95-fetchunit.c:214-234`; Z `dpu_init`; H `DPU_LayerBlendGetDefaultConfig` | read from source |
| `BlendMode::Premultiplied` | primary `ONE_MINUS_SEC_ALPHA`, secondary `CONST_ALPHA`, fetch `ALPHASRCENABLE\|ALPHACONSTENABLE` | supported in Linux; not reachable from Zephyr's display API | L `dpu95-layerblend.c:233-236` | read from source; the formula is inferred (3.2) |
| `BlendMode::Coverage` (straight alpha) | primary `ONE_MINUS_SEC_ALPHA`, secondary `SEC_ALPHA` | supported in Linux; not reachable from Zephyr's display API | L `dpu95-layerblend.c:237-240` | read from source; formula inferred |
| Pixel alpha on formats without alpha (XRGB8888, RGB565) | `ALPHASRCENABLE` set only if the format has alpha; otherwise the alpha is not taken from pixels | supported (Linux) | L `dpu95-fetchunit.c:224-226` | read from source |
| Constant plane alpha (`Layer.alpha`) | 8-bit `CONST_ALPHA` in `BLENDCONTROL` and in the fetch unit's `CONSTANTALPHA`, both from `alpha >> 8` | partial: 16 to 8 bit, so alpha values that differ only in the low byte give the same output; `0xFFFF` gives `0xFF`, whether `0xFF` is exactly 1.0 is not in the sources | L `dpu95-layerblend.c:244`, `dpu95-fetchunit.c:232-233`; H `constAlpha` | read from source; exactness of 0xFF inferred, not measured |
| Plane alpha on the bottom layer | Linux forces it opaque (`zpos == 0` case) | partial: the engine would need a lower stage; ConstFrame colour/alpha could supply one (not used by Linux) | L `dpu95-layerblend.c:224-226`, `dpu95-constframe.c` | read from source; the ConstFrame alternative is inferred |
| `Layer.z_order` (stacking, ties in frame order) | position in the LayerBlend chain; Linux sorts by `normalized_zpos` and wires prim/sec inputs. The tie rule is the planner's, before the hardware | supported: relative order only, 6 planes (`DPU95_HW_PLANES`); `zpos` is a position, not an arbitrary `i32` | L `dpu95-plane.c` (zpos 0..5), `dpu95-kms.c:33`, `dpu95-drv.h:21`; E `Zpos::Range` | read from source |
| `Zpos::Fixed` vs `Range` in `PlaneCaps` | Linux: mutable (`Range{0,5}`), a plane can take any stage. A Zephyr driver with fixed unit wiring is `Fixed` (as the twoplane i.MX95 tables model) | supported as `Range` only with a chain builder like Linux's; **Fixed** for a hand-wired M7 pipeline | L `dpu95-kms.c`; E `backends/twoplane/src/imx95.rs` | read from source; the M7 choice is inferred |
| Layer position inside the output | fetch-unit clip and offset; LayerBlend `POSITION` exists and Linux writes it (`dst.x1,y1`). H's `DPU_InitLayerBlend` zeroes it and its comment says not to use it (tearing, timing, not in the layer's shadow-load domain) | partial: Linux and H disagree on practice; the H comment is the vendor's | L `dpu95-plane.c:575`; H `DPU_InitLayerBlend` | read from source; which is safe on silicon not measured |
| Result alpha of a blend (compose target `blend`, layers over a non-opaque destination) | Linux sets both alpha functions to `ZERO`, so the result alpha is 0. H has alpha functions for every mode | partial: colour blending is expressible; preserving a result alpha needs the alpha functions and no one has programmed them here | L `dpu95-layerblend.c:222`; H `dpu_layer_blend_config_t` | read from source; behaviour of chained blends with alpha 0 inferred |
| Background / backdrop colour (not an engine feature) | ConstFrame `CONSTANTCOLOR`; Zephyr uses `0,0,0,0`, Linux black | n/a to the engine; an overlay step would show black behind a layer that does not cover the output | Z `dpu_init`; L `dpu95-constframe.c` | read from source |
| `Layer.alpha` with AlphaMask / threshold (not an engine feature) | LayerBlend AlphaMask (8 modes), Linux does not use it | unsupported by the engine; unused | H `dpu_alpha_mask_mode_t` | read from source |
| Per-layer factors beyond the three modes (e.g. `ONE` secondary with `ONE_MINUS_SEC_ALPHA`, true premultiplied without plane alpha) | any of the 8 functions per colour/alpha channel | partial: the hardware can; the engine has no such mode. The twoplane module's premultiplied choice (secondary `ONE`, primary `SecAlphaInv`) differs from Linux's (`CONST_ALPHA`) and is inferred there | H `dpu_blend_mode_t`; E `backends/twoplane/src/imx95.rs:516-531` | read from source; module formula inferred |
| Plane alpha / blend / z-order through Zephyr's display API | none in `display_driver_api` as used by Z | unsupported: needs a driver layer outside the stock driver (the M2 overlay item) | Z `dpu_api` | read from source |

## 5. Findings for the M2 overlay stage

1. The DPU can express all three engine blend modes and a constant alpha with
   the same four functions Linux uses; this is **read from source**. That the
   outputs match the engine's formulas is **inferred** (3.2) and has to be
   checked on a board with a known pattern, not assumed.
2. The stock Zephyr driver exposes only the opaque-replace mode. An overlay needs
   a second fetch unit, a second LayerBlend and a driver that calls
   `DPU_SetLayerBlendConfig` itself (see `docs/imx95-m7-overlay-design.md`).
3. Plane alpha is 8 bits on both Linux and the HAL. The engine's 16-bit alpha
   loses its low byte. A Linux-vs-Zephyr comparison of the same scene should use
   alphas that are multiples of 0x0101 so both paths are identical.
4. Linux forces the bottom plane opaque, so a bottom-layer alpha or non-opaque
   blend has no Linux reference to compare with. Keep the bottom layer opaque in
   the M2 scene.
5. Linux writes LayerBlend `POSITION`; the HAL comment says not to. The M7
   driver should place layers with the fetch unit and leave `POSITION` at 0
   until a board run says otherwise.

## 6. Not read, not claimed

- The DPU reference manual and any register-level rounding rule.
- The MCUXpresso SDK copy of `dpu_1` at the pinned commit (see section 1).
- Zephyr `main` and later HAL revisions.
- Fetch units' format limits (`docs/imx95-m7-dpu-formats.md` covers them).
- Anything about the board: no scene was rendered, no output measured.
