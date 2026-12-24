# i.MX 8M Nano display driver on the EVK kernel (NXP `imx8mm-lcdif`), read from source at `lf-6.18.20-2.0.0`

Date: 2026-12-24. **No claim here comes from a board run.** No device was used; the
board facts quoted are those already recorded in
[`imx8mn-board-facts-2026-12-24.md`](imx8mn-board-facts-2026-12-24.md).

**File name.** The board does not run mainline `mxsfb`. Its LCDIF is bound to the NXP
vendor platform driver `imx8mm-lcdif` (CRTC driver `imx-lcdif-crtc`). The name
`imx8mn-mxsfb-source.md` was given by the plan for the mainline case; this page is
the "vendor driver" case of the plan, so every topic is covered in full here and not
as a delta. The name `imx8mn-lcdif-source.md` was not used because the plan fixed
the delivery file name; mainline is compared in section 11. Mainline `mxsfb` at
v6.18 is in [`imx8mn-mxsfb-mainline-source.md`](imx8mn-mxsfb-mainline-source.md). It is
**not** what the board runs. It is a different driver, and only section 11 compares
the two. This page is not [`../imx8mp-lcdif-source.md`](../imx8mp-lcdif-source.md)
(the i.MX 8M Plus LCDIFv3).

## Tree

| Tree | Ref | Commit |
|---|---|---|
| NXP `linux-imx` (`github.com/nxp-imx/linux-imx`, shallow, blobless, sparse) | tag `lf-6.18.20-2.0.0` (tag object `744a0c6ff0116a61a2a53b106dd66c6e4e348256`) | `b096ce610e956cc2596006343df8a2a26ed6e019` (peeled; `git ls-remote` and `git rev-parse HEAD` of the clone agree) |

Why this tree: the board's `uname -r` is `6.18.20-2.0.0-gb096ce610e95`, and the
`-g` suffix is the first twelve hex digits of the commit above. The match of
version and commit is `inferred` from the suffix (a build with local changes on top
would also show that suffix only if the commit were the same; no `-dirty` was
recorded). Kernel and driver names on the board are `observed 2026-12-24` in the
board-facts page.

Read at that commit (paths relative to the tree root):
`drivers/gpu/imx/lcdif/{lcdif-common.c,lcdif-regs.h}` (the `imx8mm-lcdif` platform driver),
`drivers/gpu/drm/imx/lcdif/{lcdif-crtc.c,lcdif-plane.c,lcdif-kms.c,lcdif-kms.h,Makefile,Kconfig}`
(the `imx-lcdif-crtc` DRM component), `drivers/gpu/drm/imx/imx-drm-core.c`,
`drivers/gpu/drm/imx/sec_mipi_dsim-imx.c`, `drivers/gpu/drm/bridge/sec-dsim.c`,
`drivers/gpu/drm/bridge/adv7511/{adv7511_drv.c,adv7533.c}`,
`drivers/gpu/drm/{drm_atomic_helper.c,drm_atomic_uapi.c,drm_plane.c,drm_crtc.c,drm_mode_config.c,drm_framebuffer.c,drm_blend.c}`
(the DRM core **of this tree**, not v6.18),
`arch/arm64/boot/dts/freescale/{imx8mn.dtsi,imx8mn-nxp-display.dtsi}`. Not read: the
register-level details of `lcdif-regs.h` beyond what is cited, `lcdif-common.c` timing
code (`lcdif_set_mode`), the NXP `gpu-viv` tree, `drivers/gpu/drm/imx/lcdifv3`.

Tags: `read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95)` is spelled out on
every row it applies to. `inferred` is a conclusion drawn from what was read.
`not measured` means only the board can say. Rows say what the code does, not what a
running board does. No `docs/observed/imx8mn-probe-*.md` existed on the tip when
this was written, so nothing is compared with a probe (section 12).

In the tables, `crtc.c` is `drivers/gpu/drm/imx/lcdif/lcdif-crtc.c`, `plane.c` is
`.../lcdif-plane.c`, `kms.c` is `.../lcdif-kms.c`, `common.c` is
`drivers/gpu/imx/lcdif/lcdif-common.c`, `core.c` is `drivers/gpu/drm/imx/imx-drm-core.c`.

## 1. Which driver binds the i.MX 8M Nano LCDIF

| Fact | Where | Tag |
|---|---|---|
| The SoC file has `lcdif: lcdif@32e00000` with `compatible = "fsl,imx8mn-lcdif", "fsl,imx6sx-lcdif"` (the mainline form) | `imx8mn.dtsi:1125-1126` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The NXP display include deletes that node and re-creates it as `lcd-controller@32e00000` with `compatible = "fsl,imx8mn-lcdif"` **alone** (no `imx6sx` fallback), one `port` (`lcdif_disp0`) with one endpoint to the DSIM, and a `display-subsystem` node (`fsl,imx-display-subsystem`) with `ports = <&lcdif_disp0>` | `imx8mn-nxp-display.dtsi:6-7`, `:9-14`, `:17-18`, `:37-39` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `imx_lcdif_dt_ids` lists `fsl,imx8mm-lcdif` and `fsl,imx8mn-lcdif`, both with `imx8mm_pdata` (hsync/vsync/DE invert all true); platform driver name `imx8mm-lcdif` | `common.c:35`, `:69-79`, `:840-847` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| So the key mainline fact (imx8mn falls back to imx6sx and gets `MXSFB_V6`) **does not apply**: the vendor driver matches `fsl,imx8mn-lcdif` by its own entry and no `mxsfb` entry is involved | `common.c:77`; `imx8mn-nxp-display.dtsi:18` | inferred |
| Whether the board's device tree is the NXP display include (not the mainline-shaped one) is `inferred` from the observed bound driver `imx8mm-lcdif` and the single compatible read from `/proc/device-tree` (board facts section 3); the DTB file name used by U-Boot was not read | board-facts §3 | inferred |
| The platform driver's probe registers one child platform device named `imx-lcdif-crtc` (`client_reg[]` has one entry, port 0), with the DT port as platform data | `common.c:62-67`, `:613-649` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| That child is a **component** of the `imx-drm` master (`component_add`); `compare_of` matches it by driver name `imx-lcdif-crtc` against the display-subsystem's `ports` | `crtc.c:442-443` (`lcdif_crtc_probe` `component_add`), `core.c:141-153` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The DRM device is created in `imx_drm_bind` from `imx_drm_driver` (name `"imx-drm"`, desc `"i.MX DRM graphics"`, major 1) when the master has no IPU and no DPU | `core.c:83-92`, `:281-287` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `driver_features` is `DRIVER_MODESET \| DRIVER_GEM \| DRIVER_ATOMIC`: **no `DRIVER_RENDER`**, so `imx-drm` itself exposes no render node (the board's `renderD128` belongs to the galcore `vivante` node) | `core.c:84` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| GEM is the DMA helper (`DRM_GEM_DMA_DRIVER_OPS`), fbdev emulation is `DRM_FBDEV_DMA_DRIVER_OPS` | `core.c:85-86` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Agrees with the board: `imx-drm` bound, CRTC `imx-lcdif-crtc.0` with `lcdif_crtc_ops`, driver name `imx-drm` on `card1` | board-facts §3 | observed 2026-12-24 |
| Probe order: the master's `drm_vblank_init(drm, MAX_CRTC)` runs before `component_bind_all`; a bridge that is not yet probed defers the whole bind (the board saw `-517` once, then success) | `core.c:307-312`; board-facts §3 | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |

## 2. Planes per CRTC

| Fact | Where | Tag |
|---|---|---|
| `struct lcdif_crtc` has room for two planes (`plane[2]`), but only `plane[0]` is created | `crtc.c:35-43` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `lcdif_crtc_init` creates one plane of type `DRM_PLANE_TYPE_PRIMARY` and then the comment `/* TODO: Overlay plane */`; the CRTC is created with that plane as primary and `NULL` as cursor | `crtc.c:331`, `:336`, `:340` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `lcdif_plane_init` returns `-EINVAL` for any non-zero `zpos`, so a second plane cannot be created by this code | `plane.c:221-222` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `lcdif_plane_atomic_update` ignores any plane type except primary (`default: /* TODO: add overlay later */ return;`), and `lcdif_set_fb_addr` handles only id 0 | `plane.c:132-144`; `common.c:365-379` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Conclusion: **1 plane** (primary) and no cursor plane per CRTC, one CRTC per DRM device. Mainline `mxsfb` on the same SoC would have 2; this vendor driver has 1. | the rows above | inferred |
| Board debugfs showed one CRTC and one encoder on `card1`; plane count `not measured` there | board-facts §3 | observed 2026-12-24 (CRTC, encoder); plane count not measured |
| The CRTC check rejects an active CRTC without any plane in its `plane_mask` (`-EINVAL`) | `crtc.c:116-117` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |

## 3. Formats and modifiers

| Fact | Where | Tag |
|---|---|---|
| Primary plane formats, 12 in this order: `XRGB8888`, `ARGB8888`, `RGB565`, `XBGR8888`, `ABGR8888`, `RGBX8888`, `RGBA8888`, `ARGB1555`, `XRGB1555`, `ABGR1555`, `XBGR1555`, `BGR565` | `plane.c:32-45` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Unlike mainline, the primary has ARGB formats (`ARGB8888`, `ABGR8888`, `RGBA8888`, `ARGB1555`, `ABGR1555`) | `plane.c:34-43` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The alpha channel is not used: `lcdif_set_pix_fmt` handles `ARGB8888` and `XRGB8888` (likewise the A/X pairs of ABGR8888, RGBA8888/RGBX8888 and the 1555 formats) in the same `case` branch, writing the same register setting, and no blend or alpha register is touched | `common.c:277-337` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Hence an ARGB buffer is displayed as if opaque: A is ignored (there is nothing to blend with, as the only plane is the bottom one) | `common.c:304-337` | inferred |
| Register mapping: 16-bit formats set word length 0, byte packaging `0xf`; `RGB565`/`BGR565` clear `CTRL_DF16` and the 1555 formats set it; 32-bit formats set word length 3 and byte packaging `0x7`; `RGBA8888`/`RGBX8888` add a shift (dir 1, num 8); BGR-ordered formats (`BGR565`, `ABGR1555`, `XBGR1555`, `ABGR8888`, `XBGR8888`) write the swizzle pattern `0x5` into `CTRL2` | `common.c:277-337` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `lcdif_get_bpp_from_fmt` knows 16 and 32 bit only; any other fourcc is "unsupported" (`-EINVAL`, error message) | `common.c:205-229`, `:330-333` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Output bus formats accepted by the CRTC check: `RGB565_1X16`, `RGB666_1X18`, `RGB888_1X24`; anything else is `-EINVAL` with a log line | `crtc.c:122-132` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| **No modifiers at all**: `lcdif_plane_init` sets `dev->mode_config.fb_modifiers_not_supported = true` and passes `NULL` as modifier list | `plane.c:218-219`, `:231-234` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Core effect: with that flag and no modifier list, `drm_universal_plane_init` uses no default modifier list (so no linear modifier is advertised); `ADDFB2` with `DRM_MODE_FB_MODIFIERS` is refused with `-EINVAL` ("driver does not support fb modifiers") | `drm_plane.c:410-423`; `drm_framebuffer.c:286-289` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Expected consequence for the probe: no `IN_FORMATS` property on the plane, and `DRM_CAP_ADDFB2_MODIFIERS` reported as 0; a harness that insists on a modifier list or creates framebuffers with `DRM_MODE_FB_MODIFIERS` must fall back to the plain `ADDFB2` | the rows above | inferred |
| The `IN_FORMATS` property and `DRM_CAP_ADDFB2_MODIFIERS` value on the board | n/a | not measured |

## 4. zpos, alpha, pixel blend mode, rotation, scaling

| Fact | Where | Tag |
|---|---|---|
| `drm_plane_create_zpos_immutable_property(plane, 0)` is called on the primary: **an immutable `zpos` property with value 0** exists | `plane.c:240` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The master sets `mode_config.normalize_zpos = true` | `core.c:301` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| No `alpha`, no `pixel blend mode`, no rotation, no colour-encoding or damage-clips property is created: `drm_plane_create_` has one hit in the whole `lcdif/` directory (the zpos call above) and none in `imx-drm-core.c` | `grep -n drm_plane_create` over `lcdif/*.c` and `imx-drm-core.c` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Scaling is refused: `drm_atomic_helper_check_plane_state(..., DRM_PLANE_NO_SCALING, DRM_PLANE_NO_SCALING, false, true)`, so `can_position = false`, `can_update_disabled = true` | `plane.c:74-77` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The helper returns `-EINVAL` when `can_position` is false and the clipped destination differs from the clip rectangle (the whole mode), i.e. the destination must cover the whole CRTC (this resolves the `inferred` point of the mainline page for this tree's core) | `drm_atomic_helper.c:892-968` (the `!can_position && !drm_rect_equals(dst, &clip)` test is at `:958-962`) | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| In addition the driver itself returns `-EINVAL` if `crtc_x` or `crtc_y` is non-zero ("can only display from (0,0)"), and `-EINVAL` for a plane that is not visible | `plane.c:67-69`, `:82-83` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Source cropping **is** supported (a source rectangle narrower than the framebuffer): the source offset is added to the scanout address, and a horizontal crop is configured when `src_w != stride` through transfer count, `VDCTRL4` valid-data count and the pigeon registers; in i80 (self-refresh-aware) mode cropping is refused (`-EINVAL` when `src_w` is not the framebuffer width) | `plane.c:135-138`, `:156-163`; `common.c:382-427`; `plane.c:104-106` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Whether the vertical or horizontal crop really displays correctly on the panel/HDMI path | n/a | not measured |

## 5. atomic_check limits

| Fact | Where | Tag |
|---|---|---|
| `fb_create` is the plain `drm_gem_fb_create`: **no tight-pitch rule** (mainline `mxsfb` requires `pitch == width * cpp`; this driver does not) | `kms.c:39-43`; compare `imx8mn-mxsfb-mainline-source.md` §5 | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| A pitch or pixel-format change relative to the old framebuffer forces `crtc_state->mode_changed = true`, i.e. a **full modeset** (the comment says the registers cannot be changed while the LCDIF runs) | `plane.c:85-95` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Consequence: an atomic commit that changes the format or the pitch is not a plain flip; with `DRM_MODE_ATOMIC_ALLOW_MODESET` missing it is refused by the core; a harness that alternates formats must allow modesets, one that alternates buffers of equal format and pitch needs none | `plane.c:91-95` plus the core's modeset rule | inferred |
| Mode config limits: the master sets min 1x1, max 4096x4096 first, then the CRTC component's `bind` (run inside `component_bind_all`, after those assignments) overwrites them to **max 1920 x 2340** | `core.c:297-300`, `:312`; `crtc.c:398-399` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The order of those writes (so which maximum is final) is `inferred` from the call order in `imx_drm_bind` | `core.c:297-312` | inferred |
| Pixel clock check in `mode_valid`: for a mode that matches a CEA-861 mode (`drm_match_cea_mode`) or a DMT mode, `lcdif_pix_clk_round_rate` must return exactly `mode->clock * 1000`, else `MODE_BAD`; other modes return `MODE_OK` unchecked | `crtc.c:230-264` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The DSIM encoder adds a second filter for an HDMI-bridge chain (section 9): modes whose pixel clock the pixel clock tree cannot reproduce exactly are removed | `sec_mipi_dsim-imx.c:213-241` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Plane `atomic_disable` is a stub that only `WARN_ON(fb)`; disabling happens through the CRTC | `plane.c:171-184` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `atomic_check` does a `drm_atomic_add_affected_connectors` and queries whether any connector is "self-refresh aware" (i80 command mode); with a DSI video-mode peripheral, `use_i80` is false | `plane.c:97-102`; `kms.h:22-38`; `sec-dsim.c:1558-1559` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |

## 6. Vblank and the flip event

| Fact | Where | Tag |
|---|---|---|
| Vblank source: the LCDIF `CUR_FRAME_DONE` interrupt; the handler calls `drm_crtc_handle_vblank` and then clears the status bit | `crtc.c:306-316`; `common.c:185-203` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `enable_vblank` clears the status, sets `CTRL1_CUR_FRAME_DONE_IRQ_EN`, and enables the IRQ line; `disable_vblank` does the reverse | `crtc.c:275-293`; `common.c:185-197` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The CRTC funcs have `page_flip = drm_atomic_helper_page_flip`, `set_config = drm_atomic_helper_set_config`, and **no** `get_vblank_counter`, no CRC source | `crtc.c:295-304` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The vblank IRQ is requested with `disable_irq` right after (it is off until a vblank reference is taken) | `crtc.c:351-360` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| **Flip event timing differs from mainline.** `atomic_begin` (not `atomic_flush`) calls `drm_crtc_vblank_on`, then, if `crtc->state->event` exists, `WARN_ON(drm_crtc_vblank_get(crtc))` and `drm_crtc_arm_vblank_event`; there is **no** fallback of sending the event at once: the event always waits for the next `CUR_FRAME_DONE` | `crtc.c:148-160` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `atomic_flush` does nothing ("LCDIF doesn't have command buffer") | `crtc.c:162-167` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The flip itself: the primary's `atomic_update` writes the new address into `NEXT_BUF` (or `CUR_BUF` in i80 mode) | `plane.c:135-146`; `common.c:365-374` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Hence a normal flip is an `atomic_update` of one register, with the event armed before the plane update; the core `commit_tail` of this driver is `lcdif_drm_atomic_commit_tail` (disables, enables, planes active-only, `hw_done`, `wait_for_vblanks`, cleanup), not the generic `commit_tail_rpm` | `kms.c:22-37`, `:45-47` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| After `hw_done` the tail waits for a vblank on each CRTC that changed (`drm_atomic_helper_wait_for_vblanks`), so a blocking commit returns after one frame period at the earliest | `kms.c:34` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `atomic_disable` sends a still-pending event at once, then `drm_crtc_vblank_off`, then disables the controller | `crtc.c:204-228` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `atomic_enable` programs the video mode and the bus format, and **defers enabling the controller** to the plane's `atomic_update` (which calls `lcdif_enable_controller` on a modeset) | `crtc.c:169-202`, `:195-201`; `plane.c:152-165` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Display self-refresh helper is initialised on the CRTC (`drm_self_refresh_helper_init`); it is only relevant to command-mode DSI peripherals | `crtc.c:362-367` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Async page flips: no `async_page_flip` is set in `imx-drm-core.c` or `lcdif/` (grep finds none), so the capability is expected off | `grep -n async_page_flip` over both | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Refresh rate, true flip-to-event delay, latching of `NEXT_BUF` relative to the frame end | n/a | not measured |

## 7. IN_FENCE_FD and OUT_FENCE_PTR

Both are DRM-core properties of this tree; the vendor driver never mentions fences
(grep for `fence` over `lcdif/` and `common.c` has no hit).

| Fact | Where | Tag |
|---|---|---|
| `IN_FENCE_FD` and `OUT_FENCE_PTR` are created in the mode-config init | `drm_mode_config.c:299-309` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| `IN_FENCE_FD` is attached (default -1) to every plane of a `DRIVER_ATOMIC` device; `OUT_FENCE_PTR` to every CRTC. `imx_drm_driver` has `DRIVER_ATOMIC` | `drm_plane.c:465-467`; `drm_crtc.c:299-303`; `core.c:84` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Conclusion: the one primary plane exposes `IN_FENCE_FD`, the one CRTC `OUT_FENCE_PTR` | the rows above | inferred |
| Setting `IN_FENCE_FD` stores a `dma_fence` in the plane state (`sync_file_get_fence`), a second set is `-EINVAL`, `-1` means none | `drm_atomic_uapi.c:488-497` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Setting `OUT_FENCE_PTR` records the user pointer (and writes -1 to it) | `drm_atomic_uapi.c:410-419`, `:321-325` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| At commit, with an out-fence pointer (or the page-flip-event flag) the core creates a vblank event; for an out-fence it creates a CRTC fence (`drm_crtc_create_fence`) and writes its fd to the user pointer | `drm_atomic_uapi.c:1216-1262` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| As in mainline, the fence rides on the CRTC's flip event. In this driver the event is armed in `atomic_begin` (section 6), so the out-fence signals at the next `CUR_FRAME_DONE` after the commit, **never at once** | `crtc.c:153-159`; `drm_atomic_uapi.c:1216-1262` | inferred |
| Also: a disabled CRTC sends the event (and so signals the fence) at once from `atomic_disable` | `crtc.c:216-221` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Board facts record this as `OUT_FENCE_PTR` plus galcore as the only fence sources: no `sw_sync`, no `vgem` | board-facts §5 | observed 2026-12-24 |
| The fence is a flip-complete signal, not a scanout-done fence; its timing against real scanout | n/a | not measured |

## 8. Implicit sync

| Fact | Where | Tag |
|---|---|---|
| The primary plane's helper funcs set no `prepare_fb` and no `cleanup_fb` | `plane.c:186-190` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| In that case this tree's `drm_atomic_helper_prepare_planes` calls `drm_gem_plane_helper_prepare_fb` for every plane of a `DRIVER_GEM` device (which `imx_drm_driver` is) | `drm_atomic_helper.c:2835-2845`; `core.c:84` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The plane state's `fence` is waited in `commit_tail` (`drm_atomic_helper_wait_for_fences(..., false)`) and, for a non-blocking commit, before the swap in the commit path (`pre_swap = true`) | `drm_atomic_helper.c:2055`, `:2270` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| The driver's own `lcdif_drm_atomic_commit_tail` replaces only the part after that wait (`commit_tail` calls the driver hook after the fence wait) | `kms.c:22-37`; `drm_atomic_helper.c:2031-2060` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Conclusion: implicit sync is the generic one for GEM-DMA buffers (write fences from the dma-buf wait before the flip), and an explicit `IN_FENCE_FD` is honoured; this matches mainline | the rows above | inferred |
| Implicit sync for buffers rendered by galcore: whether galcore attaches a fence to its dma-buf reservation object at all is not read here | n/a | not measured |

## 9. DSI host and bridge: differences against the mainline page

The pipeline order is LCDIF (CRTC) -> `imx_sec_dsim_drv` (encoder, DSI) -> `adv7511`
(ADV7535) -> HDMI connector, as the board's dmesg shows (`imx_sec_dsim_ops`, `adv7511 1-003d`). The
mainline page is [`imx8mn-dsi-bridge-source.md`](imx8mn-dsi-bridge-source.md)
(`samsung-dsim`, v6.18). Differences:

| Topic | Vendor tree (this page) | Mainline page | Tag |
|---|---|---|---|
| DSI host driver | NXP `imx_sec_dsim_drv`: encoder glue `sec_mipi_dsim-imx.c` plus bridge `sec-dsim.c` (a separate bridge+encoder pair, not `samsung-dsim`); compatibles `fsl,imx8mm-mipi-dsim`, `fsl,imx8mn-mipi-dsim`, `fsl,imx8mp-mipi-dsim`, one shared data struct, version `0x1060200`, max 4 lanes, max data rate 1.5 Gbit/s | `samsung-dsim`, no `imx8mn` entry (fallback to imx8mm) | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `sec_mipi_dsim-imx.c:286-312` |
| The board's DSI version number `0x1060200` | equals `.version` in the platform data | n/a | board-facts §3 is observed 2026-12-24; the source value is `sec_mipi_dsim-imx.c:287` read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Encoder | `drm_simple_encoder_init(..., DRM_MODE_ENCODER_DSI)` plus `imx_drm_encoder_parse_of`; the DSI bridge is attached with flags 0 | encoder from the LCDIF (type NONE), `drm_bridge_attach` flags 0 | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `sec_mipi_dsim-imx.c:391-398`, `sec-dsim.c:2039` |
| Bus format to the CRTC | the encoder `atomic_check` copies the bridge state's `input_bus_cfg.format/flags` into the CRTC state (`imx_crtc_state`), which the CRTC check then restricts to RGB565/666/888 | mxsfb reads the bridge `input_bus_cfg.format` at enable and falls back to `RGB888_1X24` on `MEDIA_BUS_FMT_FIXED` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `sec_mipi_dsim-imx.c:176-205`; `crtc.c:122-132` |
| Lane count | forced from 3 to 2 ("DSIM 3 lanes has some display issue") | 3 lanes allowed | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `sec-dsim.c:492-497` |
| PLL and mode filtering | `sec_mipi_dsim_check_pll_out`: bit clock = pixel clock * bpp / lanes (kHz), refused above `max_data_rate`; PMS search; with an HDMI converter at the end of the chain (detect + EDID ops) a mode whose PMS result is not exact (`pms_delta != 0`) is dropped with `MODE_CLOCK_RANGE`; plus the encoder-level check that the pixel clock root can reproduce the rate exactly | PLL VCO window 1050-2100 MHz, no exactness filter in `mode_valid` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `sec-dsim.c:1248-1311`, `:1638-1668`; `sec_mipi_dsim-imx.c:213-241` |
| Effect on the harness | The 891 MHz bit clock of 1080p60 with 4 lanes (148.5 MHz * 24 / 4) is under the 1.5 Gbit/s limit (arithmetic is ours); which 1080p modes survive the exactness filters on the EVK is not known | n/a | inferred; mode list `not measured` |
| Sync polarity | the bridge `atomic_check` rewrites NHSYNC/NVSYNC to positive and forces DE high / sample on rising edge (the DSIM accepts only that); the LCDIF platform data says hsync, vsync and DE are inverted | `samsung_dsim_atomic_check` does the sync rewrite for imx8mm | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `sec-dsim.c:1572-1596`; `common.c:69-73` |
| Video mode | video-mode peripheral (flags `VIDEO \| VIDEO_SYNC_PULSE \| NO_EOT_PACKET \| VIDEO_HSE`) so `self_refresh_aware` stays false and the LCDIF runs the normal dot-clock path, not i80 | same flags in mainline `adv7533.c` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `adv7533.c:188-189`; `sec-dsim.c:1558-1559` |
| ADV7535 bridge | `adv7511_drv.c` with compatible `adi,adv7535`, bridge type `DRM_MODE_CONNECTOR_HDMIA`; when the previous bridge does not pass `DRM_BRIDGE_ATTACH_NO_CONNECTOR` the ADV7511 creates the connector itself. The DSIM here attaches the next bridge with `flags` it was given (0), so the **ADV7511 makes the HDMI connector** | the same attach logic | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `adv7511_drv.c:859-871`, `:1406`, `:1539`; `sec-dsim.c:826` |
| Not read for this tree | ADV7535 hot-plug, EDID, I2C power-up sequence differences versus mainline, the DT overlay of the adapter | see mainline page | not measured / not read |

## 10. Mode of operation summary (what the code lets userspace do)

1. One CRTC, one primary plane (zpos 0, immutable), formats from section 3, no
   cursor, no overlay, no modifiers, no `IN_FORMATS`. `inferred` from sections 2-4.
2. The plane must cover the whole CRTC at (0,0) without scaling; a smaller source
   rectangle (crop) is allowed. `read from source` (`plane.c:67-77`), see section 4.
3. A format or pitch change is a full modeset; padded pitches are allowed.
   `read from source` (`plane.c:85-95`, `kms.c:39-43`).
4. Flip: one register write; event and `OUT_FENCE_PTR` fence at the next frame done.
   `read from source` / `inferred` (section 6, 7).
5. Fences: `IN_FENCE_FD` on the plane and `OUT_FENCE_PTR` on the CRTC through the
   core; implicit sync through `drm_gem_plane_helper_prepare_fb`. `read from source`.

## 11. Delta against the v6.18 mainline `mxsfb` page

Everything in [`imx8mn-mxsfb-mainline-source.md`](imx8mn-mxsfb-mainline-source.md)
that is **not** in this table is not applicable to the board, because that page
describes another driver (`mxsfb_drv.c`/`mxsfb_kms.c`). Unchanged **in effect** (same
core, different code): `IN_FENCE_FD`/`OUT_FENCE_PTR` come from the core and ride on the flip event (§7
of that page), implicit sync via `drm_gem_plane_helper_prepare_fb` (§8 of that
page), vblank from the LCDIF `CUR_FRAME_DONE` interrupt, a bridge chain starting
at port 0 to the DSIM.

| Topic | Mainline `mxsfb` v6.18 | Vendor `imx8mm-lcdif` `lf-6.18.20-2.0.0` | Tag |
|---|---|---|---|
| Binding | `fsl,imx6sx-lcdif` fallback to `MXSFB_V6` | own `fsl,imx8mn-lcdif` entry, platform driver `imx8mm-lcdif` + component `imx-lcdif-crtc` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `common.c:75-79` |
| DRM driver name | `mxsfb-drm` | `imx-drm` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `core.c:90` |
| Planes | primary + overlay (2) | primary only (1) | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `crtc.c:331-340` |
| Primary formats | `RGB565`, `XRGB8888` | 12 formats incl. ARGB variants (alpha ignored) | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `plane.c:32-45` |
| Modifiers / `IN_FORMATS` | linear modifier listed | none, `fb_modifiers_not_supported` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `plane.c:219` |
| zpos | none | immutable zpos 0 | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `plane.c:240` |
| Alpha / blend mode | none (embedded alpha only on overlay hardware) | none | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |
| Pitch rule | tight pitch only | any pitch (pitch change = full modeset) | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `kms.c:40`, `plane.c:91-95` |
| Positioned plane | refused (helper) | refused (helper + explicit `crtc_x/y` check); crop of the source allowed | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `plane.c:67-77` |
| Max size | 0xffff x 0xffff | 1920 x 2340 | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `crtc.c:398-399` |
| Event arming | `atomic_flush`, immediate send if vblank cannot be taken | `atomic_begin`, `WARN_ON` if vblank cannot be taken, never immediate | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `crtc.c:148-160` |
| Commit tail | `commit_tail_rpm` | custom tail with `wait_for_vblanks` | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `kms.c:22-37` |
| CRC source | `auto` (with `has_crc32`) | none | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `crtc.c:295-304` |
| Render node | n/a (the mainline page names none) | none from `imx-drm` (no `DRIVER_RENDER`) | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95): `core.c:84` |
| DSI host / bridge | `samsung-dsim` | `imx_sec_dsim_drv` + `adv7511` (section 9) | read from source (linux-imx@lf-6.18.20-2.0.0 b096ce610e95) |

The board-facts statement "plane count `not measured`" stays open; the expectation in
this page is 1 plane (section 2).

## 12. Probe versus source

No `docs/observed/imx8mn-probe-*.md` was on the integration tip. Only the board
facts exist, and they agree with this page on: DRM driver `imx-drm`, LCDIF bound to
`imx8mm-lcdif`, CRTC `imx-lcdif-crtc.0`, DSI `imx_sec_dsim_drv` version `0x1060200`,
bridge `adv7511`, one CRTC, one encoder, one connector `HDMI-A-1`. When the harness
session writes its probe, compare these expectations (all `inferred` here):

1. The card has exactly 1 plane, type primary, with the 12 formats of section 3 in that order (ignoring the driver's ordering in the property blob).
2. No `IN_FORMATS` property on it, `DRM_CAP_ADDFB2_MODIFIERS = 0`; ADDFB2 with a modifier is refused.
3. `zpos` is present, immutable, value 0; no `alpha`, `pixel blend mode`, `rotation`.
4. `IN_FENCE_FD` on the plane, `OUT_FENCE_PTR` on the CRTC. No `sw_sync` or `vgem` source (board facts).
5. A test-only commit with a smaller or offset destination is refused; one with a cropped source is accepted (but `not measured` for display).
6. A framebuffer with a padded pitch is accepted at `ADDFB2`; switching format or pitch needs `ALLOW_MODESET`.
7. Max framebuffer size is 1920 x 2340 (`DRM_IOCTL_MODE_GETRESOURCES`).
8. The out-fence signals one frame period after a non-test commit, never at once while the CRTC is on.
9. The 1920x1080 mode listed by the board (three entries) is one that survives the exact-pixel-clock filters of section 5 and 9.

## 13. Open points (not read)

- `lcdif_set_mode` (timing registers) and LCDIF register layout: only cited functions were read.
- The galcore (`gpu-viv`) tree and whether it writes fences into dma-buf reservation objects.
- ADV7511 EDID/HPD behaviour on this tree, the display adapter's device-tree overlay.
- Whether the DTB the board boots is the NXP display include shown in section 1.
- All runtime values (plane count, formats, caps, mode list, flip timing): `not measured`.
