# i.MX95 DPU fetch units: pixel formats and limits against the engine's formats

Source study, written 2026-11-29. **Nothing here was observed, run or measured
on hardware, and no board was touched.** Each finding is tagged:

- **read from source**: the cited file says it, at the pinned revision.
- **inferred**: a conclusion drawn from the cited sources. No source or
  hardware states it directly.

Scope: the fetch units that feed the **display** layers (KMS planes under
Linux, the layer path of the Zephyr driver). The blit pipeline's fetch units
(FetchDecode9, FetchRot9, FetchEco9 as used by Store9) are covered in
[imx95-dpu-blit.md](imx95-dpu-blit.md) and are not repeated here. Layer count,
blend, z-order and the planner's view of the stock Zephyr driver are in
[imx95-m7-dpu-formats.md](imx95-m7-dpu-formats.md). This note goes one level
lower: which formats each fetch unit decodes, and the per-unit limits that
matter when an overlay plane is assigned.

## 1. Sources and pins

| Short | Source | Pin | Where it was read |
| --- | --- | --- | --- |
| `L` | NXP linux-imx, `drivers/gpu/drm/imx/dpu95/` | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`, https://github.com/nxp-imx/linux-imx/tree/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/drivers/gpu/drm/imx/dpu95. This is the tag [imx95-dpu-blit.md](imx95-dpu-blit.md) and [imx95-m7-overlay-design.md](imx95-m7-overlay-design.md) pin | local checkout whose `HEAD` is that commit, real line numbers |
| `Z` | Upstream Zephyr: `drivers/display/display_socionext_dpu.c`, `include/zephyr/drivers/display.h` | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0. `scripts/prepare-zephyr.sh` pins this tag (`ZEPHYR_TAG=v4.5.0`, line 17) | local west workspace at that commit |
| `H` | NXP MCUXpresso SDK DPU driver `dpu_1` (`fsl_dpu.h`, `fsl_dpu.c`, driver version 2.5.1) as shipped in the `hal_nxp` module at `mcux/mcux-sdk-ng/drivers/dpu_1/`, plus `devices/i.MX/i.MX95/MIMX9596/MIMX9596_cm7_features.h` | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the revision Zephyr `v4.5.0` pins (`west.yml:215-216`), https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b/mcux/mcux-sdk-ng/drivers/dpu_1 | local checkout at that commit |
| `E` | This repository: `crates/composition-core/src/types.rs`, `crates/composition-ffi/include/composition_engine.h` | the tree this file is committed in | working tree |

Not re-read, stated once:

- [imx95-mcux-display.md](imx95-mcux-display.md) cites the standalone
  `mcuxsdk-core` repository (commit `19b4cd9c4151edd6165306c82e750b06a9a4c54b`,
  https://github.com/nxp-mcuxpresso/mcuxsdk-core/tree/19b4cd9c4151edd6165306c82e750b06a9a4c54b/drivers/dpu_1).
  That copy was **not** fetched for this note. `H` is the `dpu_1` copy that the
  Zephyr build actually compiles. Whether the two copies are the same is not
  checked.
- The board runs the Toradex kernel `6.6.157-7.8.0`
  (`64f85d65c112c45ceb6c7e0566885afc62b1a551`, see
  [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md)), not `L`. The format
  list and limits in that doc's rows match `L` where both cover them. That they
  match everywhere is **inferred**.

Path prefixes used below: `L:` = `drivers/gpu/drm/imx/dpu95/` in `L`; `Z:` =
the Zephyr tree; `H:` = `mcux/mcux-sdk-ng/drivers/dpu_1/` in `H`.

## 2. Which fetch units feed display layers on the i.MX95

| Unit | Linux `L` | MCUX `H` | Zephyr `Z` | Tag |
| --- | --- | --- | --- | --- |
| FetchLayer0, FetchLayer1 | Two display fetch units, `fl_ids = {0, 1}` (`L:dpu95-core.c:181-196`). Added to every plane group's unit list (`L:dpu95-core.c:1001-1007`) | `kDPU_FetchLayer0/1`, attributes `IsFetch \| SubLayer` (`H:fsl_dpu.h:298-301`) | not used | read from source |
| FetchYUV0-3 | Four display fetch units, `fy_ids = {0, 1, 2, 3}` (`L:dpu95-core.c:198-214`) | `kDPU_FetchYuv0..3`, attributes `IsFetch \| HasSrc`, no `SubLayer` (`H:fsl_dpu.h:302-304, 314`). FetchYuv2 exists only when `FSL_FEATURE_DISPLAY_SEERIS_MDR7` is unset (`H:fsl_dpu.h:312-316`). The MIMX9596 M7 feature file sets `FSL_FEATURE_DISPLAY_SEERIS_MDR5` instead (`MIMX9596_cm7_features.h:262`) | **FetchYUV0 only**, sublayer 0 (`Z:drivers/display/display_socionext_dpu.c:282-297`, `:125-126`) | read from source |
| FetchECO0, 1, 2, 9 | Not layers of their own. FetchYUV*n* uses FetchECO*n* (FetchYUV3 uses FetchECO9) for the chroma plane of a 2-plane format (`L:dpu95-fetchyuv.c:32-46, 179-181`; `L:dpu95-core.c:148-164`) | `kDPU_FetchEco0/1/2/9` (`H:fsl_dpu.h:276, 296-297, 315`) | not used | read from source |
| FetchWarp | No such unit in `L` (`grep -i warp` over `L:` finds nothing) | No `kDPU_FetchWarp` in the unit enum (`H:fsl_dpu.h:265-320`). The header has warp configuration types (`H:fsl_dpu.h:595-611`) and `DPU_InitFetchUnitWarp` (`H:fsl_dpu.h:1653`). Which unit those apply to on the i.MX95 was not followed | not used | read from source |
| FetchDecode | Display path: none. FetchDecode9 belongs to the blit pipeline; see [imx95-dpu-blit.md](imx95-dpu-blit.md) | `kDPU_FetchDecode9` only (`H:fsl_dpu.h:274-275`) | not used | read from source |

So the i.MX95 has **six fetch units that can carry a display layer: FetchLayer0,
FetchLayer1 and FetchYUV0-3**. That matches Linux's `DPU95_HW_PLANES 6`
(`L:dpu95-drv.h:21`) (read from source). The match between the unit count and
the plane count is **inferred**.

## 3. Formats per fetch unit

### 3.1 What each driver lets each unit decode

The DPU describes a packed format by bits per pixel plus per-component bit
widths and shifts (`COLORCOMPONENTBITS` / `COLORCOMPONENTSHIFT`). YUV adds a
raster mode and a YUV-to-RGB conversion mode (read from source:
`L:dpu95-fetchunit.c:18-86`, `L:dpu95-fetchyuv.c:73-148`;
`H:fsl_dpu.c:802-871`).

| Format (DRM name) | Linux plane list (`L:dpu95-plane.c:29-44`) | Linux bits/shift table (`L:dpu95-fetchunit.c:24-86`) | Linux FetchLayer | Linux FetchYUV | MCUX `dpu_1` (`H:fsl_dpu.h:555-562`, `H:fsl_dpu.c:845-871`) | Zephyr driver (`Z:…/display_socionext_dpu.c:23-24, 170-185`) | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ARGB8888 | yes | yes (`:25-28`) | yes | yes | `kDPU_PixelFormatARGB8888` (`H:fsl_dpu.c:856-860`): same bits and shifts as Linux | `PIXEL_FORMAT_ARGB_8888` → `kDPU_PixelFormatARGB8888`, 4 B/px | read from source |
| XRGB8888 | yes | yes (`:29-32`) | yes | yes | no enum value. The `kDPU_PixelFormatRGB888` row (`H:fsl_dpu.c:861-865`) has the same bits and shifts as Linux's XRGB8888 row, and bits per pixel is a separate field (`H:fsl_dpu.h:796-797`). So `RGB888` + `bitsPerPixel = 32` would program XRGB8888 (**inferred**) | no | read from source; HAL route inferred |
| ABGR8888, XBGR8888 | yes | yes (`:33-40`) | yes | yes | no: no row has R at shift 0 and B at 16 | no | read from source |
| RGBA8888, RGBX8888, BGRA8888, BGRX8888 | yes | yes (`:41-56`) | yes | yes | no | no | read from source |
| RGB888 (24 bpp), BGR888 | **no** | yes (`:57-64`) | no plane offers it. Programming the unit with it is **inferred** to work from the table row | same as FetchLayer | `kDPU_PixelFormatRGB888` (RGB888 only) | `PIXEL_FORMAT_RGB_888` → `kDPU_PixelFormatRGB888`, 3 B/px | read from source; hardware decode inferred |
| RGB565 | yes | yes (`:65-68`) | yes | yes | `kDPU_PixelFormatRGB565` (`H:fsl_dpu.c:851-855`), same bits and shifts as Linux | `PIXEL_FORMAT_RGB_565` → `kDPU_PixelFormatRGB565`, 2 B/px | read from source |
| ARGB1555 | no | no | no | no | `kDPU_PixelFormatARGB1555` (`H:fsl_dpu.c:866-870`) | no | read from source |
| Gray8 | no | no | no | no | `kDPU_PixelFormatGray8` (`H:fsl_dpu.c:846-850`) | no | read from source |
| YUYV, UYVY | yes | yes (`:69-76`) | **no**: `set_fmt` forces YUV conversion off (`L:dpu95-fetchlayer.c:43-44`), and FetchLayer has no capability bits, so the `PACKED_YUV422` request (`L:dpu95-kms.c:178-180, 208-209, 223`) never matches it. Its `cap_mask` is only zeroed by `devm_kzalloc` (`L:dpu95-fetchlayer.c:99`) | yes: raster mode YUV422, interpolated upsampling, 16 bpp (`L:dpu95-fetchyuv.c:85-90, 117-118`); capability `PACKED_YUV422` (`:16-25`) | no: `DPU_InitFetchUnit` always writes raster mode Normal with input select Inactive (`H:fsl_dpu.c:1972-1980`), and the HAL has no YUV conversion-mode setter (no `YUVCONVERSION` in `H:`) | no | read from source |
| NV12, NV21 | yes | yes (`:77-84`) | **no**: needs `USE_FETCHECO` (`L:dpu95-kms.c:181, 202-203`), which FetchLayer lacks | yes: luma on FetchYUV*n*, chroma on FetchECO (`L:dpu95-fetchyuv.c:91-96, 113-114`; `L:dpu95-plane.c:459-460, 497-505`) | no (same reason as YUYV) | no | read from source |
| BT.601/BT.709 conversion | — | — | — | BT.709 limited, BT.601 limited, BT.601 full (`L:dpu95-fetchyuv.c:123-136`). BT.709 full range is refused (`L:dpu95-plane.c:238-248`) | — | — | read from source |
| Modifiers | linear only (`L:dpu95-plane.c:108-112`) | — | linear | linear | linear (raw base address) | linear (raw pointer) | read from source |

The memory layouts agree. Zephyr's `PIXEL_FORMAT_ARGB_8888`, `RGB_565` and
`RGB_888` byte orders (`Z:include/zephyr/drivers/display.h:50-62, 80-92,
94-107`) are the layouts of DRM `AR24`, `RG16` and `RG24`. The HAL rows and the
Linux rows for those formats program the same shifts (read from source for the
three definitions; that they describe the same bytes in memory is **inferred**).

### 3.2 Per-unit limits that matter for an overlay plane

| Limit | FetchLayer0/1 | FetchYUV0-3 | Source and tag |
| --- | --- | --- | --- |
| Sublayers | Hardware has sublayers ("fractional" unit). `H` documents sublayer index 0-7 (`H:fsl_dpu.h:1306-1340`) and `SHDLDREQSTICKY` has an 8-bit mask (`L:dpu95-fetchlayer.c:14-15, 90`). **Linux uses only sublayer 0** (`fu->sub_id = 0`, `L:dpu95-fetchlayer.c:117`; the register stride per sublayer is `L:dpu95-fetchunit.h:16`). Zephyr does not use FetchLayer | No sublayers: the HAL maps any index to 0 for units without `SubLayer` (`H:fsl_dpu.c:1001-1005`) | read from source. Whether 8 sublayers of one FetchLayer could act as 8 independent overlays (each with its own position and format) is **inferred** from the per-sublayer register blocks and was not checked further |
| Scaling | **None**: no `USE_HSCALER`/`USE_VSCALER` capability, so a plane with `src != dst` is never placed on it (`L:dpu95-kms.c:201-207, 223`) | HScaler4 always; VScaler4 only when `use_vs4` (`L:dpu95-fetchyuv.c:16-25, 183-191, 236-237`). Linux turns `use_vs4` off on i.MX95 silicon rev 1.0 and 1.1 (`L:dpu95-core.c:35-38, 1084-1087`). Upscale only, up to 2048× (`L:dpu95-plane.c:364-367, 531, 553`). There is **one** display HScaler/VScaler (id 4; id 9 is blit, `L:dpu95-core.c:217-219, 255-281`), so only one display layer can be scaled at a time (allocation per plane: `L:dpu95-kms.c:231-240`) | read from source; "one scaled layer at a time" inferred from the single unit id |
| Maximum source width/height | 8192 per axis unscaled, 2048 per axis scaled (`L:dpu95-plane.c:26-27, 178-204`). Register fields are 14 bits, so 16384 (`L:dpu95-fetchunit.h:55-56, 140`). HAL dimension macro has no mask (`H:fsl_dpu.c:501`); width and height are `uint16_t` (`H:fsl_dpu.h:798-799`) | same | read from source |
| Stride | `STRIDE` field 16 bits, value − 1 (`L:dpu95-fetchunit.h:51-52`); Linux refuses `pitch > 0x10000` (`L:dpu95-plane.c:25, 291-295`). HAL `strideBytes` is `uint16_t` (`H:fsl_dpu.h:795`) | same; chroma pitch also ≤ 0x10000 and even (`L:dpu95-plane.c:320-330`) | read from source |
| Stride / base alignment | Linux: 32 bpp base and pitch multiple of 4; 16 bpp pitch multiple of 2 and **base multiple of 8** (the second check, `L:dpu95-plane.c:271-302`). HAL: 32 bpp multiple of 4, 16 bpp multiple of 2, other bpp none (`H:fsl_dpu.c:754-791`; `H:fsl_dpu.h:782-785`). Zephyr driver: pitch rounded up to 32 bytes, zero-copy buffer 32-byte aligned (`Z:…/display_socionext_dpu.c:21, 74, 82-84, 190-191`) | same, plus chroma base multiple of 8 (`L:dpu95-plane.c:314-318`) and even width, height and offsets for subsampled formats (`L:dpu95-plane.c:206-236`) | read from source |
| Base address width | Linux writes 64-bit (`BASEADDRESS` + `BASEADDRESSMSB`, `L:dpu95-fetchunit.c:174-179`) | same | read from source. HAL `baseAddr` is `uint32_t` (`H:fsl_dpu.h:794`) and Zephyr casts to 32 bits (`Z:…/display_socionext_dpu.c:126, 294`) |
| Rotation / flip | No rotation property on any plane (no `rotation` in `L:dpu95-plane.c` or `L:dpu95-kms.c`). Zephyr reports `DISPLAY_ORIENTATION_NORMAL` only (`Z:…/display_socionext_dpu.c:149`) | same | read from source |
| Position on screen | Layer offset per sublayer (`L:dpu95-fetchunit.c:194-198`; `H:fsl_dpu.c:2064-2070`). Linux refuses a destination partly off screen (`L:dpu95-plane.c:155-166`) | same (offset of sublayer 0) | read from source |
| Interlaced buffers | refused (`L:dpu95-plane.c:168-176`) | refused | read from source |

## 4. The engine's formats against the DPU and the Zephyr driver

The engine names eleven formats as `PixelFormat` constants
(`crates/composition-core/src/types.rs:96-117`). The C header names four of
them, `CE_FORMAT_RGB565`, `CE_FORMAT_XRGB8888`, `CE_FORMAT_ARGB8888` and
`CE_FORMAT_NV12` (`crates/composition-ffi/include/composition_engine.h:40-43`).
Any other FourCC can still be passed as a raw `uint32_t` (`ce_format.format`,
`composition_engine.h:159-162`) (read from source).

Columns: **DPU fetch unit**, whether a display fetch unit decodes it per `L`
(plane list) and which units. **Zephyr driver**, whether the stock `v4.5.0`
driver accepts it. **Zephyr API**, whether `display.h` has a `PIXEL_FORMAT_*`
for it at all (`Z:include/zephyr/drivers/display.h:49-268`; no NV12, NV21,
NV16, UYVY or YUV420 member exists).

| Engine `PixelFormat` | FourCC | C header macro | DPU fetch unit (`L`) | MCUX `dpu_1` (`H`) | Zephyr API | Zephyr driver | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `RGB565` | `RG16` | `CE_FORMAT_RGB565` | **yes**: FetchLayer and FetchYUV | yes | `PIXEL_FORMAT_RGB_565` | **yes** | read from source |
| `XRGB8888` | `XR24` | `CE_FORMAT_XRGB8888` | **yes**: FetchLayer and FetchYUV | no enum value; reachable as `RGB888` row + 32 bpp (**inferred**, §3.1) | `PIXEL_FORMAT_XRGB_8888` | **no** | read from source; HAL route inferred |
| `ARGB8888` | `AR24` | `CE_FORMAT_ARGB8888` | **yes**: FetchLayer and FetchYUV | yes | `PIXEL_FORMAT_ARGB_8888` | **yes** (alpha is not blended by the stock pipeline, see [imx95-m7-dpu-formats.md](imx95-m7-dpu-formats.md) §4) | read from source |
| `XBGR8888` | `XB24` | — | **yes**: FetchLayer and FetchYUV | no row | none (`PIXEL_FORMAT_ABGR_8888` exists, no XBGR) | **no** | read from source |
| `ABGR8888` | `AB24` | — | **yes**: FetchLayer and FetchYUV | no row | `PIXEL_FORMAT_ABGR_8888` | **no** | read from source |
| `NV12` | `NV12` | `CE_FORMAT_NV12` | **FetchYUV + FetchECO only** | no YUV path | none | **no** | read from source |
| `NV21` | `NV21` | — | **FetchYUV + FetchECO only** | no YUV path | none | **no** | read from source |
| `NV16` | `NV16` | — | **no** (not in plane list or bits/shift table) | no | none | **no** | read from source |
| `YUYV` | `YUYV` | — | **FetchYUV only** | no YUV path | `PIXEL_FORMAT_YUYV` | **no** | read from source |
| `UYVY` | `UYVY` | — | **FetchYUV only** | no YUV path | none | **no** | read from source |
| `YUV420` | `YU12` | — | **no** (3-plane; not in either Linux table) | no | none | **no** | read from source |

The DPU also decodes formats the engine has no constant for: RGBA8888,
RGBX8888, BGRA8888 and BGRX8888 in Linux's plane list, and RGB888/BGR888 in
the bits/shift table only (read from source, §3.1). Adding constants for them
is an engine decision outside this note.

## 5. Implications for M2 overlay

All of this section is **inferred** from §2-§4. None of it was tried.

1. **Hardware plane on the M7 path today (stock Zephyr driver):** `RGB565` and
   `ARGB8888`, on one plane (FetchYUV0, full panel, no position, no blend). No
   other engine format reaches the DPU through the stock driver.
2. **Hardware plane after a small driver change, no pixel conversion:**
   - `XRGB8888`: the DPU decodes it on every display fetch unit. In the HAL,
     program the `kDPU_PixelFormatRGB888` row with `bitsPerPixel = 32`, or write
     Linux's XRGB8888 bits and shifts directly. Zephyr's API already has
     `PIXEL_FORMAT_XRGB_8888`. With the stock opaque blend, an XRGB8888 buffer
     declared as ARGB8888 would also scan out correctly, because the alpha
     byte is never used. This is a stop-gap only: it breaks as soon as pixel
     alpha blending is enabled for an overlay.
   - `ABGR8888`, `XBGR8888`: the DPU decodes them, but the HAL table has no
     row with these shifts. A driver would write `COLORCOMPONENTSHIFT`
     itself (Linux's values: `L:dpu95-fetchunit.c:33-40`). `XBGR8888` has no
     Zephyr `PIXEL_FORMAT_*` member, so it also needs a display-API addition
     or a private interface.
3. **Hardware plane only with a large driver extension (YUV):** `NV12`, `NV21`,
   `YUYV`, `UYVY` decode only on **FetchYUV** units (plus FetchECO for the
   2-plane ones). Neither the HAL nor the Zephyr driver programs YUV raster
   mode or YUV-to-RGB conversion, and Zephyr's display API has no member for
   2-plane formats or UYVY. An M7 driver would have to program these
   registers itself, following `L:dpu95-fetchyuv.c:73-148`. Until then these
   layers need conversion to an RGB format (CPU, or the blit unit if it were
   available to the M7, which [imx95-dpu-blit.md](imx95-dpu-blit.md) finds it
   is not on this board as configured).
4. **Always conversion:** `NV16` and `YUV420` (`YU12`). No i.MX95 display
   fetch unit takes them per `L`, on either path.
5. **Unit choice for an overlay plane.** If the overlay of the
   [overlay design](imx95-m7-overlay-design.md) uses a **FetchLayer**, it is
   RGB-only and cannot scale. In the engine's terms that is a plane with
   `scaling: None` and no YUV formats. A **FetchYUV** overlay can take YUV
   (once a driver does it) and is the only kind that can scale. There is only
   one display scaler pair, though, and its vertical half is absent on rev
   1.0/1.1 silicon per Linux. The silicon revision of the board's SoC is not
   established by these sources. The stock driver already holds FetchYUV0 for
   the base layer, which leaves FetchYUV1-3 and FetchLayer0-1 for overlays.
   Under Linux the same six units are shared by both display streams.
   [imx95-m7-overlay-design.md](imx95-m7-overlay-design.md) and
   [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) cover who may
   own them.
6. **Buffer rules for an M7 plane** are the strictest of the three sources.
   Zephyr requires a 32-byte pitch and 32-byte-aligned base for zero copy.
   Linux additionally requires an 8-byte base for 16 bpp formats, and the
   FetchLayer and FetchYUV fields require pitch ≤ 65536 and width ≤ 8192
   (2048 when scaled). The engine's buffer checks for an M7 backend should use
   these values. The 32-bit address cast in the HAL and in Zephyr means the
   M7's view of the buffer must be below 4 GiB.
7. **Engine formats for the M2 Linux-vs-Zephyr scene:** only `RGB565` and
   `ARGB8888` are hardware formats on both paths today. With the XRGB8888
   change in item 2, `XRGB8888` joins them.

## 6. Limits of this note

- Source reading only. No row was compiled into a driver, run or checked on a
  board. Nothing is measured.
- The board's kernel (`6.6.157-7.8.0`) and the standalone `mcuxsdk-core` copy
  of `dpu_1` were not re-read here (§1).
- Whether the DPU hardware decodes RGB888/BGR888, XRGB8888 via the HAL's
  RGB888 row, or uses FetchLayer sublayers 1-7 as independent layers is
  **inferred** from register descriptions in the drivers, not from a reference
  manual, which was not read.
- No parity with another SoC is claimed. The older `drivers/gpu/drm/imx/dpu`
  driver for i.MX8 parts was not used.
