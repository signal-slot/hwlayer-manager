# STM32MP257 LTDC: is there a writeback connector or another in-kernel frame readback? Read from source

Date of writing: 2026-11-29. **No board was touched and nothing here is a measurement.** Tags: **read from source** (stated by code or a file listing that was read), **observed** (a dated board record, cited), **inferred** (a conclusion), **not measured** (needs the board).

## Pins

- ST tree: `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (the commit of [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) and [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md)). ST `v6.18-stm32mp` is commit `3056405e0479330b0889c2a971452bfd10014b70` ([`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md)).
- Mainline: `torvalds/linux` tag `v6.12` (directory and file listing), and tag `v6.18` as read in the full-source note.

## Limit of this reading (kept honest)

Update 2026-11-29 (second pass): the pinned `ltdc.c` (2943 lines) was downloaded whole with `curl` and searched with `grep -n`, so all `ltdc.c` line numbers below are exact for commit `548f960c`. The first pass could not fetch it (HTTP 429), and rows that still rest on that pass say so. **Not done:** the same search over `ltdc.h`, `lvds.c`, `dw_mipi_dsi-stm.c` (a connector is more likely created in `lvds.c` or the DSI bridge, not in `ltdc.c`) and a read of `dcmipp-core.c`; `drv.c` (318 lines) was fetched whole on 2026-11-29 and read, see the row below. Mainline was not re-grepped; its rows rest on the first pass's partial read.

## 1. Does the driver register a writeback connector?

| Claim | Where, at which pin | Tag |
| --- | --- | --- |
| `drivers/gpu/drm/stm/` holds exactly `Kconfig`, `Makefile`, `drv.c`, `dw_mipi_dsi-stm.c`, `ltdc.c`, `ltdc.h`, `lvds.c`. No writeback, wb, crc or debugfs file | directory listing at commit `548f960c`; the same seven files at `v6.12` | read from source |
| `ltdc.c` includes no `<drm/drm_writeback.h>`; the list has `drm_atomic*`, `drm_bridge`, `drm_fb_dma_helper`, `drm_gem_dma_helper`, `drm_of`, `drm_panel`, `drm_simple_kms_helper`, `drm_vblank`, no `drm_debugfs.h` either | `ltdc.c` include block (about lines 12-48), commit `548f960c` | read from source |
| `grep -n -i "writeback\|debugfs\|drm_writeback\|debugfs_init\|register_connector\|drm_connector_init"` over the whole `ltdc.c` (2943 lines) finds **nothing**. `ltdc.c` creates no connector and has no debugfs init; the only debug output is the CRTC `atomic_print_state` (lines 1522-1534). The only near hit for "wb" is the register `LTDC_RB0AR`, "Rotation Buffer 0 address" (line 90) | `ltdc.c` at `548f960c`, whole file | read from source |
| Mainline `v6.12` `ltdc.c`: no `writeback` and no `drm_writeback_connector` in the part read verbatim; the rest was a tool summary that said none | `torvalds/linux` tag `v6.12` | read from source (partial, rest summarised) |
| `drv.c` (whole file read, 318 lines) includes no `drm_writeback.h` and no `drm_debugfs.h`, sets `driver_features = DRIVER_MODESET \| DRIVER_GEM \| DRIVER_ATOMIC` (line 65, no writeback feature flag exists but no `.debugfs_init` is set either), and `drv_load` (76-109) only calls `ltdc_load`. The only dumb-buffer hook is `stm_gem_dma_dumb_create` (46-60). Words "writeback", "debugfs", "connector_init" and "capture" do not appear | `drv.c` at `548f960c` | read from source |
| The only connectors the driver's graph yields come from bridges: `ltdc_encoder_init` creates a `DRM_MODE_ENCODER_DPI` encoder and attaches the DSI or LVDS bridge behind it. No code in the earlier readings creates a second connector | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) row "CRTCs", `ltdc.c` `ltdc_encoder_init`; [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) row "HDMI and LVDS path", ST `3056405e`, read 2026-11-28 | read from source |
| The board has no writeback connector in its connector list | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) row "Writeback: no writeback connector", 2026-11-27 | observed |

Answer: **no writeback connector** is registered by the STM32 LTDC driver. Basis: the file set, the include list, the whole-file search of `ltdc.c`, and the board record. The search of the other driver files is **not done** (limit above), so a connector created in `lvds.c` or the DSI glue is excluded only by the board record. Mainline has the same `drivers/gpu/drm/stm` file set, so there is no writeback in mainline either, by the same basis.

## 2. Does the LTDC IP have a writeback or dump path the driver uses?

| Claim | Where | Tag |
| --- | --- | --- |
| The only memory-write path in the driver is the **rotation buffer**: the registers `LTDC_RB0AR`, `LTDC_RB1AR`, `LTDC_RBPR`, `LTDC_RIFCR`, `GCR_ROTEN`, `GC2R_ROTA`. They hold the rotated scan-out of the primary layer for 90/270, which the driver fills from the reserved memory `ldev->rot_mem` and the controller reads back itself. User space has no handle on it | `ltdc.c` register block at `548f960c` (partial read); `rot_mem` used at `ltdc.c:1753`, `1762-1763`, written to `LTDC_RB0AR` at `1765`, `GCR_ROTEN` set at `1784` (whole-file grep); also in [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md) row 56, `ltdc.h:53-77` for the field | read from source |
| `rot_mem` is dereferenced at `ltdc.c:1753` with no null check; it is null without a `rotation-memory` DT entry (`ltdc.c:2820-2822`). 90/270 on the primary is therefore not a usable dump path and is a hazard. **Caveat from the second pass:** `ltdc_load` sets `caps.crtc_rotation = false` when `rot_mem` is null (`ltdc.c:2822-2826`), and the rotation property and the `GCR_ROTEN` path are tested against that flag (`ltdc.c:1313`, `1669`, `2264`). So the null dereference may be gated off on a board without `rotation-memory`; the code between 1669 and 1753 was not re-read, so the earlier hazard claim is neither confirmed nor withdrawn | [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md) rows at lines 48-50 | read from source |
| The `rot` firewall node (`&rifsc 121`) exists in the DT for the rotator; no other IP block for output capture appears in the LTDC node | `stm32mp251.dtsi:2148-2170` ([`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) row 130) | read from source |
| The one per-frame readback the driver exposes is the CRC: `ltdc_crtc_set_crc_source` (`ltdc.c:1476-1502`) accepts `"auto"` (sets `crc_active`, `IER_LIE`, `GCR_CRCEN`), a NULL source (clears them), and returns `-EINVAL` for anything else; `ltdc_crtc_verify_crc_source` (`1505-1519`) accepts `"auto"` or NULL and sets `*values_cnt = 1`. These hooks are in `ltdc_crtc_with_crc_support_funcs` (`1548-1560`), which is used only when `caps.crc` is true (`2280-2282`); otherwise `ltdc_crtc_funcs` (`1536-1546`) has no CRC hook. `caps.crc` is set true at `2566` and cleared at `2500`, `2526`, `2546`, `2590`. Both are the first-pass "to re-read" rows of [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md); `ltdc_irq_crc_handle` was not re-read. ST `548f960c` | read from source |
| Whether the LTDC hardware has an undocumented dump or capture feature the driver does not use | the reference manual, not the kernel | not measured, not read |

Answer: the driver uses **no writeback or dump path**. The rotator memory is internal; the CRC is a checksum, not pixels.

## 3. Other readback without a module load or a DT change

| Path | What the source says | Usable? | Tag |
| --- | --- | --- | --- |
| DRM debugfs CRC (`crtc-N/crc/control`, `crc/data`) | Value per frame, whole output, one 32-bit word; see the CRC note. Needs a debugfs write, which the device rules cover | a pixel *check*, not a picture | read from source (CRC note) |
| CRTC state dump in debugfs | `ltdc_crtc_atomic_print_state` (`ltdc.c:1522-1534`) prints `transfer_error`, `fifo_underrun_error`, `fifo_underrun_warning`, `fifo_underrun_rotation` and `fifo_underrun_threshold`. It prints no pixel data | no pixels | read from source |
| DRM `framebuffer` debugfs and `drm_info` style tools | they list framebuffer metadata (format, size, handles), not content. Not re-read in this session | no pixels | inferred |
| Mapping the framebuffer through a GEM handle | the DRM core can mmap a dumb buffer the **client** created. A buffer owned by Weston is not reachable without a second client and a prime export from the owner, and the lease or master rules block it. This is a generic DRM point, not an LTDC one | not for the composed frame | inferred |
| DCMIPP (V4L2) | The ST tree has `dcmipp-input.c`, `-isp.c`, `-isp-params.c`, `-byteproc.c`, `-bytecap.c`, `-pixelproc.c`, `-pixelcap.c`, `-statcap.c`, `-tpg.c`, `-core.c`, `-common.*` (commit `548f960c`); mainline `v6.12` has `-bytecap`, `-byteproc`, `-parallel`, `-core`, `-common`. The names point to a camera or test-pattern input, ISP and capture nodes. No file name suggests a display or LTDC input. File contents were **not** read, so an LTDC tap is not excluded by text | the entities are sensor-side; the LTDC output is not an input of them as far as the file set shows | read from source (file lists); inferred (no tap) |
| Writeback through a different DRM driver | not applicable: the LTDC is the only display controller on the SoC in the DRM graph | no | inferred |

Answer: there is **no in-kernel pixel readback** of the composed LTDC frame that works without a module load or a DT change. The CRC is the only per-frame readback. A writeback connector would need a driver change, so it is out of scope for the device rules.

## Consequence for session C pictures

1. **A picture-free pixel readback does not exist** on this board by this reading. The KVM (or a camera) stays the only way to get colours, quadrant order, NV12 colours and scaling quality. The picture items of session C remain "not run, no picture" until a capture works. This note does not unblock them.
2. **The CRC is the only picture-free substitute.** It answers *applied or not* and, with a host-mirrored twin buffer, *which direction* for Q6 transforms. It cannot give colours (Q1 pixel colours, NV12 BT.601 versus BT.709) or filter quality. The method and its limits are in [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) section 5; this note adds nothing to them.
3. **Do not use 90/270 on the primary as a way to get data out**; it risks a null `rot_mem` dereference (transform note).
4. **Writeback would need code.** A kernel change (add a `drm_writeback_connector` to `ltdc.c`, using the rotator buffer or a new capture path) breaks the device rules (no module load, no DRM change) and the project's no-kernel-change posture. Treat it as a later idea, not a session C step. Whether the IP can write the blended output to memory at all is **not measured** and not known from the kernel source; only the reference manual could say.
5. **Open checks** (host, no board): the same whole-file `grep -n -i 'writeback\|debugfs\|drm_writeback'` over `ltdc.h`, `lvds.c` and `dw_mipi_dsi-stm.c` at `548f960c` (`ltdc.c` and `drv.c` are done; the fetch of the other three was denied), and a read of `dcmipp-core.c` for an LTDC or display input.

## Related

- [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md): the CRC path, not re-read here.
- [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md): the rotator and `rot_mem` rows.
- [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md): the picture items left as "not run".
