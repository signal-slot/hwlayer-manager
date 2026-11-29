# i.MX95 DPU fetch-unit pixel formats against the engine's formats

Written 2026-11-30. Source study only: **nothing here was run or measured on a board.**

Source used, one only: upstream Zephyr `drivers/display/display_socionext_dpu.c` at tag `v4.5.0`
(commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`),
https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/drivers/display/display_socionext_dpu.c .
The linux-imx dpu driver was **not** read for this file.

"DPU fetch support" means: the formats this driver programs into the DPU fetch unit
(`kDPU_FetchYuv0`, source buffer 0, `display_socionext_dpu.c:125-126`, `:286-297`).
`yes` = the driver programs it. `no` = the driver rejects it with `-ENOTSUP`
(`:165-168`, `:183-184`). `unknown` = the driver says nothing and the hardware can only be
judged from the HAL or the Linux driver, which were not read here. `no` therefore says what this
driver does, not what the silicon can do.

Engine formats are the named constants of `PixelFormat` in
`crates/composition-core/src/types.rs:97-117` (DRM FourCC wrappers), read at this repository's
tip (b94c2076a89a).

## Table

| Engine format (FourCC) | DPU fetch support | Source line and pin | Tag |
|---|---|---|---|
| `RGB565` (`RG16`, `types.rs:97`) | yes: `PIXEL_FORMAT_RGB_565` → `kDPU_PixelFormatRGB565`, 2 B/px | `display_socionext_dpu.c:171-174`, Zephyr `v4.5.0` | read from source |
| `XRGB8888` (`XR24`, `types.rs:99`) | no: not in `dpu_supported_fmts`; the nearest accepted format is ARGB8888 | `display_socionext_dpu.c:23-24`, Zephyr `v4.5.0` | read from source |
| `ARGB8888` (`AR24`, `types.rs:101`) | yes: `PIXEL_FORMAT_ARGB_8888` → `kDPU_PixelFormatARGB8888`, 4 B/px | `display_socionext_dpu.c:179-182`, Zephyr `v4.5.0` | read from source |
| `XBGR8888` (`XB24`, `types.rs:103`) | no: not in `dpu_supported_fmts` | `display_socionext_dpu.c:23-24`, Zephyr `v4.5.0` | read from source |
| `ABGR8888` (`AB24`, `types.rs:105`) | no: not in `dpu_supported_fmts` | `display_socionext_dpu.c:23-24`, Zephyr `v4.5.0` | read from source |
| `NV12` (`types.rs:107`) | no: not in `dpu_supported_fmts`; the driver programs one source buffer only | `display_socionext_dpu.c:23-24`, `:125-126`, Zephyr `v4.5.0` | read from source |
| `NV21` (`types.rs:109`) | no: as NV12 | `display_socionext_dpu.c:23-24`, Zephyr `v4.5.0` | read from source |
| `NV16` (`types.rs:111`) | no: as NV12 | `display_socionext_dpu.c:23-24`, Zephyr `v4.5.0` | read from source |
| `YUYV` (`types.rs:113`) | no: not in `dpu_supported_fmts`; the fetch unit is named FetchYUV0 but the driver uses it for RGB only | `display_socionext_dpu.c:23-24`, `:286-289`, Zephyr `v4.5.0` | read from source |
| `UYVY` (`types.rs:115`) | no: as YUYV | `display_socionext_dpu.c:23-24`, Zephyr `v4.5.0` | read from source |
| `YUV420` (`YU12`, `types.rs:117`) | no: as NV12 | `display_socionext_dpu.c:23-24`, Zephyr `v4.5.0` | read from source |
| (no engine constant) RGB888, 24 bpp | yes in the driver: `PIXEL_FORMAT_RGB_888` → `kDPU_PixelFormatRGB888`, 3 B/px. The engine has no named `PixelFormat` for it | `display_socionext_dpu.c:175-178`, Zephyr `v4.5.0` | read from source |

Whether the engine could build a RGB888 FourCC by hand is not part of this table.
The pitch rule the driver applies to all three accepted formats is
`ROUND_UP(width × bytes, 32)` (`:21`, `:190-191`).

## Not checked

- Fetch-unit formats the DPU **hardware** accepts: neither the linux-imx dpu driver (tag in
  `docs/imx95-source-pins.md`) nor the HAL `dpu_1/fsl_dpu.{h,c}` was read for this file. The
  `no` rows are the Zephyr driver's behaviour only. Compare `docs/imx95-m7-dpu-formats.md`,
  which also cites Linux and HAL material.
- The other fetch units (FetchLayer, FetchECO, FetchYUV1) and their format limits.
- Whether the HAL has an X-format (no alpha) value for XRGB8888, and its numeric format values.
- Byte order and channel order of `kDPU_PixelFormat*` against DRM FourCC memory layout.
- Modifiers (tiling, compression); the driver takes a raw linear pointer.
- Colour space, range and scaler/CSC settings for YUV sources.
- The `main` revision of the driver (commit named in `docs/imx95-source-pins.md`); it was not
  diffed against `v4.5.0`.
- Engine side: only the named constants were listed. Which formats a given `PlaneCaps`
  table (e.g. `backends/twoplane/src/imx95.rs`) accepts was not read.
