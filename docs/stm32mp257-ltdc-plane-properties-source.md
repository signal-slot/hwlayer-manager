# STM32MP257 LTDC: plane alpha, zpos and formats, read from kernel source

Date: 2026-11-29. Desk reading of driver source only.

**Scope.** This page says nothing about M1, M2 or M3. It is not a board measurement: nothing was run on a board, and no statement here is *observed*. Tags used, as in [platform-capabilities.md](platform-capabilities.md):

- **read from source**: stated by the driver or example code named in the row.
- **inferred**: a conclusion drawn from the source, not stated by it.

## How the sources were read (caveat)

- ST vendor tree: `https://github.com/STMicroelectronics/linux`, tag `v6.18-stm32mp-r1`, file `drivers/gpu/drm/stm/ltdc.c`. The commit the tag resolves to was not verified (the ref list shows `be90d5b55df4a6060abf4fbfecc1557a93958e06` for that tag name, not cross-checked against the file).
- Mainline: `https://github.com/torvalds/linux`, tag v6.18, commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`, files `drivers/gpu/drm/stm/ltdc.c`, `drv.c`, `ltdc.h`.
- The files were read through a web-fetch tool that truncates large pages and re-reads them in parts, not from a local checkout, and no line numbers were available. Statements cite function names. The local kernel directories in the dependency cache were empty, and a direct `curl` of the files was refused, so this is weaker evidence than a `grep` on a checkout. Re-check with a shallow clone before relying on a row.
- Update 2026-11-29: mainline v6.18 `ltdc.c` (commit `7d0a66e4bb90`) was afterwards downloaded and checked with `grep`. Confirmed there: `drm_plane_create_alpha_property()` at line 1642; no `drm_plane_create_blend_mode_property()` anywhere; zpos creation at lines 1664 to 1701 (mutable or immutable); `nb_layers = clamp(lcr, 1, LTDC_MAX_LAYER)` at line 1799; scaling rejection in `atomic_check` at line 1254; blend factors at lines 1335 to 1345; MP25 compatibles `st,stm32mp251-ltdc` and `st,stm32mp255-ltdc` at lines 1954 and 1955; `HWVER_*` defines at lines 51 to 55. The ST vendor tree was not re-read locally.
- The ST `v6.6-stm32mp-r3.1` tag and the binding YAML were not read (the YAML fetch returned HTTP 429).

## LTDC driver, STM32MP25 (read from source)

| Item | Finding | Basis |
| --- | --- | --- |
| Compatibles | Mainline `drv.c`: `st,stm32mp251-ltdc` and `st,stm32mp255-ltdc` (plat data `pad_max_freq_hz` 150 MHz), plus `st,stm32-ltdc`. No `mp257` compatible | read from source (mainline v6.18 `drv.c`) |
| Which compatible the MP257 uses | The MP257 device tree was not read; the MP257 presumably uses the `mp255` or `mp251` compatible | inferred |
| Hardware version | Capabilities come from the `LTDC_IDR` register, not the compatible. Cases: `HWVER_10200`, `10300`, `20101`, `40100`/`40101`. The file ties no compatible to a version; the MP25 code (scaler registers, `l3` firewall, SoC-MP25 comment) sits with the `40100`/`40101` case | read from source (ST tag; mainline `ltdc_get_caps()`); the MP25 to 4010x link is inferred |
| Number of planes | `nb_layers = clamp(LTDC_LCR, 1, LTDC_MAX_LAYER)`; mainline `LTDC_MAX_LAYER` is 4. The count is read from the hardware register, so the source does not fix it. On `mp251`/`mp255` the ST tag decrements it when the firewall denies access to layer `l3` (that layer is then marked secured) | read from source |
| Exact count on the MP257 | Not determinable from source (register value). The firewall handling of `l3` implies at least 3 layers exist in hardware; a count of 2 to 3 non-secured planes on a normal board is a guess | inferred |
| Plane types | `ltdc_crtc_init()`: layer 0 is the primary plane; layers `1 .. nb_layers-1` are overlays. No cursor plane (cursor argument to `drmm_crtc_init_with_planes()` is NULL) | read from source (both trees) |
| `alpha` property | `ltdc_plane_create()` calls `drm_plane_create_alpha_property()` for every plane unconditionally | read from source (both trees) |
| `pixel blend mode` property | `drm_plane_create_blend_mode_property()` is never called: no such property on any plane. Blending is fixed in the plane update: `BF1_PAXCA`/`BF2_1PAXCA` (pixel alpha times constant alpha) when the format has alpha, `BF1_CA`/`BF2_1CA` otherwise. The `a0` hardware also forces the first form on overlays | read from source (both trees) |
| `zpos` property | Set in `ltdc_crtc_init()`. With `caps.dynamic_zorder`: `drm_plane_create_zpos_property(plane, index, 0, nb_layers - 1)`, mutable, default equal to the layer index. Without it: `drm_plane_create_zpos_immutable_property(plane, index)`. `dynamic_zorder` is true in the `40100`/`40101` case. `drv.c` sets `normalize_zpos = true` | read from source |
| zpos on MP257 | Mutable range `0..nb_layers-1` on every plane | inferred (MP25 assumed to report `40100`/`40101`) |
| Scaling | `ltdc_plane_atomic_check()` returns `-EINVAL` when source and destination sizes differ, except layers with `plane_scaling` (4010x, per-layer `LXCR_C1R_SCA` bit): those reject YUV scaling and downscaling, and accept RGB upscaling | read from source (ST tag; mainline tree rejects any scaling in its `atomic_check`) |
| Other rejections | None for format, zpos, bounds or alpha in `atomic_check`. An unsupported format only logs and falls back to ARGB8888 in the update | read from source (mainline v6.18) |
| Rotation, colour | `plane_rotation` true on 4010x: `rotation` property (ROTATE_0, REFLECT_X, REFLECT_Y). `COLOR_ENCODING`/`COLOR_RANGE` (BT601/BT709, limited/full) on planes with YCbCr input | read from source |

### Pixel formats (read from source)

For `HWVER_40100`/`40101` the driver uses `ltdc_drm_fmt_a2`:

`ARGB8888 XRGB8888 ABGR8888 XBGR8888 RGBA8888 RGBX8888 BGRA8888 BGRX8888 RGB565 BGR565 RGB888 BGR888 ARGB1555 XRGB1555 ARGB4444 XRGB4444 C8`

- Both `ARGB8888` and `XRGB8888` are listed. `non_alpha_only_l1` is false for this case, so the "X formats not on overlays" filter (hardware `a0` only) does not apply.
- YCbCr lists are added per plane when `ycbcr_input` is set and the layer's capability bit is set: interleaved (YUYV, YVYU, UYVY, VYUY); semi-planar and planar (NV12, NV21, YUV420, YVU420) with the comment that the MP25 does not support them on layer 1.
- Modifiers: the driver advertises no format modifiers, so KMS exposes linear only (inferred from the absence of modifier code in the reading).
- Which version the MP257 reports is not stated in the source, so "the MP257 offers the `a2` list" is **inferred**.

## What the scene needs (read from source: m2scene and composition-drm)

- `crates/composition-drm/examples/m2scene.rs`: two layers of `ARGB8888` (`FORMAT`). `base` is full output, z_order 0, blend `Premultiplied`, alpha opaque. `top` is one third of the output in each dimension, at x = width*500/1280, y = height*300/800, z_order 1, blend `Premultiplied`, plane alpha `0x8000` by default (`--plane-alpha A` changes it). The top layer's source size equals its destination size, so nothing is scaled. (read from source)
- `crates/composition-drm/src/lib.rs`: the plane's `plane_alpha` capability is true when an `alpha` property with a nonzero range exists. Without a `pixel blend mode` property the plane is reported as supporting `Premultiplied` only. A mutable `zpos` range becomes `Zpos::Range`; otherwise `Zpos::Fixed(value)`. (read from source)
- `crates/composition-core/src/planner.rs`: a layer with alpha other than opaque on a plane without `plane_alpha` gets `RejectReasons::ALPHA` (bit 4, `1 << 4`); a blend mode not in the plane's mask gets `BLEND` (bit 5). So `plan.no_plane ... reasons=0x10` means "no alpha property". (read from source)

## Verdict for the fixed two-layer scene (inferred)

All of the following combine the LTDC reading above with the m2scene/planner reading; none is tested.

1. **Should validate, not be refused with `reasons=0x10`.** Every LTDC plane has `alpha`, so `plane_alpha` is true and the `ALPHA` reason does not arise. (inferred)
2. **Blend**: no `pixel blend mode` property, so the generic profile reports `Premultiplied` and the scene's `Premultiplied` layers fit; the hardware blend (`PAXCA` for alpha formats) is premultiplied-style. (inferred)
3. **Format**: `ARGB8888` is in the format list on every plane. (inferred for the MP257 version assumption)
4. **No scaling** in the scene, matching the driver's refusal of scaling on layers without a scaler. (inferred)
5. **zpos**: needs two planes; the base on layer 0 and top on layer 1 match the default zpos (0 and 1) even if zpos turns out immutable. Which of the two planes the planner picks depends on the plane list. (inferred)
6. **Plane count**: the scene needs two non-secured planes on the output. If a secure-world firewall hides layers, or the count is lower than 2, the scene is refused for another reason (`reasons` other than `0x10`, e.g. no free plane). Not decidable from source. (inferred)
7. **`--plane-alpha` variant**: the option exists for drivers without plane alpha (vkms). LTDC has plane alpha, so the default alpha `0x8000` should apply unchanged and the variant (for example `--plane-alpha 0xffff`) should not be needed. It remains a fallback if a board refuses the scene. (inferred)
8. **Compositor**: the driver clamps `nb_layers` from the register, so another process holding DRM master (m2scene exits 2) is not a source question.

## Not covered

- Hardware version and layer count of the MP257 as shipped; the MP257 device tree.
- Whether the KMS plane and format list matches the table; that needs a board probe (not done here).
- The `v6.6-stm32mp-r3.1` ST tag, other kernels, and the binding document.
