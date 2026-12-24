# i.MX 8M Nano LCDIF under mainline `mxsfb`, read from source at v6.18

Date: 2026-12-24. **No claim here comes from a board run.** No device was used.

This page reads the mainline driver that binds `fsl,imx8mn-lcdif` at the pinned
tag. The kernel version that actually runs on the EVK is covered by
`docs/observed/imx8mn-mxsfb-source.md` (written by another item); where the two
differ, that page wins for the board. This page is not `docs/imx8mp-lcdif-source.md`:
that one covers the i.MX 8M Plus LCDIFv3 driver (`lcdif_*`), a different driver.

## Tree

| Tree | Ref | Commit |
|---|---|---|
| mainline Linux (`torvalds/linux`, shallow, blobless, sparse) | tag `v6.18` (tag object `f7b88edb52c8dd01b7e576390d658ae6eef0e134`) | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (peeled, from `git ls-remote`) |

Read at that commit: `drivers/gpu/drm/mxsfb/{mxsfb_drv.c,mxsfb_drv.h,mxsfb_kms.c,mxsfb_regs.h,lcdif_drv.c}`,
`drivers/gpu/drm/{drm_atomic_uapi.c,drm_atomic_helper.c,drm_gem_atomic_helper.c,drm_gem_framebuffer_helper.c,drm_plane.c,drm_crtc.c,drm_mode_config.c,drm_vblank.c}`,
`Documentation/devicetree/bindings/display/fsl,lcdif.yaml`,
`arch/arm64/boot/dts/freescale/imx8mn.dtsi`. Paths are relative to the tree root;
bare file names in the tables are in `drivers/gpu/drm/mxsfb/`.

Tags: `read from source (linux@v6.18 7d0a66e4bb90)` is spelled out on every row it applies to.
`inferred` is a conclusion drawn from what was read. `not measured` means only the
board can say. Rows say what the code does, not what a running i.MX 8M Nano does.

## 1. Which driver binds the imx8mn compatible

| Fact | Where | Tag |
|---|---|---|
| The SoC node is `lcdif: lcdif@32e00000` with `compatible = "fsl,imx8mn-lcdif", "fsl,imx6sx-lcdif"` | `arch/arm64/boot/dts/freescale/imx8mn.dtsi:1066-1067` | read from source (linux@v6.18 7d0a66e4bb90) |
| The binding lists `fsl,imx8mn-lcdif` only together with the fallback `fsl,imx6sx-lcdif` | `Documentation/devicetree/bindings/display/fsl,lcdif.yaml:32-34` | read from source (linux@v6.18 7d0a66e4bb90) |
| `mxsfb_dt_ids` has three entries (`fsl,imx23-lcdif`, `fsl,imx28-lcdif`, `fsl,imx6sx-lcdif`); **there is no `fsl,imx8mn-lcdif` entry** | `mxsfb_drv.c:337-342` | read from source (linux@v6.18 7d0a66e4bb90) |
| The other LCDIF driver in the directory (`lcdif_drv.c`) matches only `fsl,imx8mp-lcdif` and `fsl,imx93-lcdif`, not the imx8mn | `lcdif_drv.c:254-255` | read from source (linux@v6.18 7d0a66e4bb90) |
| So the imx8mn LCDIF binds to `mxsfb` through the `fsl,imx6sx-lcdif` fallback, with device data `mxsfb_devdata[MXSFB_V6]`; DRM driver name `mxsfb-drm` | `mxsfb_drv.c:340`, `:326-335` | inferred |
| Platform driver name `mxsfb`, probe allocates one `drm_device` per platform device | `mxsfb_drv.c:420-428`, `:345-356` | read from source (linux@v6.18 7d0a66e4bb90) |

## 2. Device-data flags (V6 entry, used by imx8mn)

| Fact | Where | Tag |
|---|---|---|
| `struct mxsfb_devdata` has `has_overlay`, `has_ctrl2`, `has_crc32` among its fields | `mxsfb_drv.h:18-27` | read from source (linux@v6.18 7d0a66e4bb90) |
| `MXSFB_V6` (comment: "Starting at i.MX6 the hardware version register is gone"): `has_overlay = true`, `has_ctrl2 = true`, `has_crc32 = true`; `transfer_count`/`cur_buf`/`next_buf` are the V4 registers; `hs_wdth_mask = 0x3fff`, `hs_wdth_shift = 18` | `mxsfb_drv.c:42-46`, `:70-79` | read from source (linux@v6.18 7d0a66e4bb90) |
| For comparison, `MXSFB_V3` (imx23) has no overlay and no CTRL2; `MXSFB_V4` (imx28) has CTRL2 and CRC but no overlay | `mxsfb_drv.c:50-69` | read from source (linux@v6.18 7d0a66e4bb90) |
| `has_ctrl2` makes the enable path set the outstanding-requests field of `LCDC_V4_CTRL2` to 16 | `mxsfb_kms.c:159-165` | read from source (linux@v6.18 7d0a66e4bb90) |
| `has_overlay` makes block reset write `0` to `LCDC_AS_CTRL`, and makes `mxsfb_kms_init` create the overlay plane | `mxsfb_kms.c:272-273`, `:691-703` | read from source (linux@v6.18 7d0a66e4bb90) |
| `has_crc32` selects CRTC funcs with `set_crc_source`/`verify_crc_source` (source `"auto"` only); the vblank IRQ then reads `LCDC_V4_CRC_STAT` | `mxsfb_kms.c:496-507`, `:706-715`, `:443-476`; `mxsfb_drv.c:166-170` | read from source (linux@v6.18 7d0a66e4bb90) |
| Conclusion: the imx8mn gets the overlay ("AS", alpha surface) plane, because the compatible falls back to `imx6sx-lcdif` | `mxsfb_drv.c:340`, `:76` | inferred |
| One CRTC, one encoder, up to two planes per DRM device; the private struct holds `planes.primary` and `planes.overlay` | `mxsfb_drv.h:29-50` | read from source (linux@v6.18 7d0a66e4bb90) |

## 3. Planes, formats, modifiers

| Fact | Where | Tag |
|---|---|---|
| Primary plane: type `DRM_PLANE_TYPE_PRIMARY`, `possible_crtcs = 1` | `mxsfb_kms.c:682-687` | read from source (linux@v6.18 7d0a66e4bb90) |
| Primary formats: `RGB565`, `XRGB8888` only | `mxsfb_kms.c:650-653` | read from source (linux@v6.18 7d0a66e4bb90) |
| Overlay plane (only if `has_overlay`): type `DRM_PLANE_TYPE_OVERLAY`, `possible_crtcs = 1` | `mxsfb_kms.c:691-703` | read from source (linux@v6.18 7d0a66e4bb90) |
| Overlay formats: `XRGB4444`, `ARGB4444`, `XRGB1555`, `ARGB1555`, `RGB565`, `XRGB8888`, `ARGB8888` | `mxsfb_kms.c:655-663` | read from source (linux@v6.18 7d0a66e4bb90) |
| ARGB formats exist only on the overlay; the primary has none with alpha | `mxsfb_kms.c:650-663` | read from source (linux@v6.18 7d0a66e4bb90) |
| No cursor plane: both `drm_crtc_init_with_planes` calls pass `NULL` for the cursor | `mxsfb_kms.c:707-714` | read from source (linux@v6.18 7d0a66e4bb90) |
| Modifier list is `DRM_FORMAT_MOD_LINEAR` plus the `DRM_FORMAT_MOD_INVALID` terminator, shared by both planes; `format_mod_supported` returns true only for linear | `mxsfb_kms.c:665-668`, `:622-627` | read from source (linux@v6.18 7d0a66e4bb90) |
| A card with the overlay therefore reports 2 planes (1 primary, 1 overlay) and one linear-only modifier set, so an `IN_FORMATS` blob with linear only is expected | `mxsfb_kms.c:682-703` and `drm_plane.c` (modifiers passed to `drm_universal_plane_init`) | inferred |
| The primary plane's format register setup handles only `RGB565` and `XRGB8888` (word length 16 / 24, byte packaging `0xf` / `0x7`); other values leave `ctrl` at its defaults | `mxsfb_kms.c:67-79` | read from source (linux@v6.18 7d0a66e4bb90) |
| Overlay format register mapping: `XRGB4444`->RGB444, `ARGB4444`, `XRGB1555`->RGB555, `ARGB1555`, `RGB565`, `XRGB8888`->RGB888, `ARGB8888`; X formats use `ALPHA_CTRL_OVERRIDE`, A formats use `ALPHA_CTRL_EMBEDDED`; the global alpha field is fixed to 255 | `mxsfb_kms.c:585-609` | read from source (linux@v6.18 7d0a66e4bb90) |
| The overlay start address is moved 64 bytes into the framebuffer, with a source comment that the hardware emits 64 bytes of unknown data first and the first line shows 16 invalid pixels | `mxsfb_kms.c:568-574` | read from source (linux@v6.18 7d0a66e4bb90) |
| Whether the 16 invalid pixels are visible on the imx8mn, and whether the overlay blends over the primary as the register names suggest, was not read from hardware documentation | n/a | not measured |

## 4. zpos, alpha, pixel blend mode, rotation, scaling

| Fact | Where | Tag |
|---|---|---|
| No `drm_plane_create_*_property` call exists in `mxsfb_kms.c` or `mxsfb_drv.c` (grep for `drm_plane_create`, `zpos`, `rotation`, `drm_plane_enable_fb_damage` finds nothing): no `zpos`, no `alpha`, no `pixel blend mode`, no `rotation`, no damage-clips property | `mxsfb_kms.c` (whole file), `mxsfb_drv.c` (whole file) | read from source (linux@v6.18 7d0a66e4bb90) |
| Consequence: the plane objects carry the core properties only (`type`, `FB_ID`, `IN_FENCE_FD`, `CRTC_ID`, source and destination rectangle); any ordering of the two planes is fixed by hardware and not visible to userspace | `drm_plane.c:462-468` | inferred |
| Scaling is refused: `drm_atomic_helper_check_plane_state(..., DRM_PLANE_NO_SCALING, DRM_PLANE_NO_SCALING, false, true)` for both planes | `mxsfb_kms.c:521-536`, `:629-638` | read from source (linux@v6.18 7d0a66e4bb90) |
| The fourth/fifth arguments are `can_position = false` and `can_update_disabled = true`, so by the helper's contract the destination rectangle has to cover the whole CRTC; a smaller or offset overlay is refused. (Helper body not read in this tree; contract taken from the argument names and kernel-doc convention.) | `mxsfb_kms.c:532-535` | inferred |
| Hence the overlay is full-screen and not scaled: it cannot be used as a small window | `mxsfb_kms.c:532-535` | inferred |
| Whether the helper really rejects a positioned overlay on this kernel: `not measured` | n/a | not measured |

## 5. atomic_check limits

| Fact | Where | Tag |
|---|---|---|
| Framebuffer creation requires `width * cpp[0] == pitches[0]`: the pitch must equal the tight line size; padded pitch is refused with `-EINVAL` | `mxsfb_drv.c:92-103` | read from source (linux@v6.18 7d0a66e4bb90) |
| Then `drm_gem_fb_create`: the format and modifier must be supported by some plane; each GEM object must be at least `(height-1)*pitch + min_pitch(width) + offsets[i]` bytes | `mxsfb_drv.c:102`; `drm_gem_framebuffer_helper.c:165-171`, `:185-196` | read from source (linux@v6.18 7d0a66e4bb90) |
| Non-zero `offsets[0]` is not rejected by the driver; the size check counts it. The scanout address comes from `drm_fb_dma_get_gem_addr` (helper not read here) | `mxsfb_kms.c:546`, `:562`; `drm_gem_framebuffer_helper.c:187` | inferred |
| Mode config limits: min 120x120, max 0xffff x 0xffff | `mxsfb_drv.c:274-277`; `mxsfb_regs.h:125-128` | read from source (linux@v6.18 7d0a66e4bb90) |
| CRTC check: an active CRTC must have the primary plane in its `plane_mask` (`-EINVAL` otherwise), then `drm_atomic_add_affected_planes` | `mxsfb_kms.c:311-325` | read from source (linux@v6.18 7d0a66e4bb90) |
| So an overlay can only be shown together with the primary; the overlay alone on an active CRTC is refused | `mxsfb_kms.c:316-321` | inferred |
| There is no overlay-specific size, alignment or format-pairing rule in `atomic_check`; overlay and primary share one function | `mxsfb_kms.c:521-536`, `:634-638` | read from source (linux@v6.18 7d0a66e4bb90) |
| Overlay disable (`fb == NULL`) writes `0` to `LCDC_AS_CTRL` in both `atomic_update` and `atomic_disable` | `mxsfb_kms.c:562-566`, `:614-620` | read from source (linux@v6.18 7d0a66e4bb90) |
| Whether the hardware accepts overlay and primary in different pixel formats at once: `not measured` | n/a | not measured |

## 6. Vblank and the flip event

| Fact | Where | Tag |
|---|---|---|
| Vblank source is the LCDIF `CUR_FRAME_DONE` interrupt: the handler calls `drm_crtc_handle_vblank` when `CTRL1_CUR_FRAME_DONE_IRQ` is set, and clears the bit | `mxsfb_drv.c:155-176` | read from source (linux@v6.18 7d0a66e4bb90) |
| `enable_vblank` clears then sets `CTRL1_CUR_FRAME_DONE_IRQ_EN`; `disable_vblank` clears the enable and status bits | `mxsfb_kms.c:423-441` | read from source (linux@v6.18 7d0a66e4bb90) |
| The CRTC funcs define no `get_vblank_counter` or timestamp hook, so the core's software counter is used | `mxsfb_kms.c:485-494`, `:496-507` | inferred |
| Flip: `atomic_update` of the primary writes the new buffer address into `next_buf`; the overlay writes `LCDC_AS_NEXT_BUF` (and `LCDC_AS_BUF` too when it was off) | `mxsfb_kms.c:538-549`, `:576-583` | read from source (linux@v6.18 7d0a66e4bb90) |
| Event: `atomic_flush` takes `crtc->state->event`; with a pending event it calls `drm_crtc_vblank_get`; on success `drm_crtc_arm_vblank_event` (event is delivered by the next vblank IRQ), otherwise `drm_crtc_send_vblank_event` at once | `mxsfb_kms.c:327-344` | read from source (linux@v6.18 7d0a66e4bb90) |
| Consequence: with vblank running, the event (and an `OUT_FENCE_PTR` fence tied to it) completes at the next `CUR_FRAME_DONE` after the commit; with vblank unavailable it completes immediately | `mxsfb_kms.c:338-343`; `drm_vblank.c:1058` | inferred |
| `atomic_disable` sends a still-pending event at once, then `drm_crtc_vblank_off` | `mxsfb_kms.c:400-421` | read from source (linux@v6.18 7d0a66e4bb90) |
| `atomic_enable` calls `drm_crtc_vblank_on`, programs the mode, writes both `cur_buf` and `next_buf` (to avoid a corrupt first frame), then enables the controller | `mxsfb_kms.c:346-398` | read from source (linux@v6.18 7d0a66e4bb90) |
| The commit tail is `drm_atomic_helper_commit_tail_rpm` (runtime-PM variant) | `mxsfb_drv.c:111-113` | read from source (linux@v6.18 7d0a66e4bb90) |
| Flip latch timing (whether `next_buf` is latched at frame end) is not stated in the code; the real flip-to-event delay and refresh rate: `not measured` | n/a | not measured |

## 7. IN_FENCE_FD and OUT_FENCE_PTR

Both come from the DRM core, not from `mxsfb`. The driver never mentions fences.

| Fact | Where | Tag |
|---|---|---|
| `IN_FENCE_FD` is created as a signed range property (-1..INT_MAX) in the mode-config init, flagged `DRM_MODE_PROP_ATOMIC` | `drm_mode_config.c:299-303` | read from source (linux@v6.18 7d0a66e4bb90) |
| It is attached to every plane of a driver with `DRIVER_ATOMIC`, default `-1` (in `drm_universal_plane_init`); `mxsfb_driver` sets `DRIVER_GEM \| DRIVER_MODESET \| DRIVER_ATOMIC` | `drm_plane.c:465-467`; `mxsfb_drv.c:326-327` | read from source (linux@v6.18 7d0a66e4bb90) |
| `OUT_FENCE_PTR` (range 0..U64_MAX) is created next to it and attached to every CRTC of an atomic driver | `drm_mode_config.c:305-309`; `drm_crtc.c:299-303` | read from source (linux@v6.18 7d0a66e4bb90) |
| Conclusion: both overlay and primary plane expose `IN_FENCE_FD`, and the one CRTC exposes `OUT_FENCE_PTR` | the rows above | inferred |
| Setting `IN_FENCE_FD` turns the fd into a `dma_fence` via `sync_file_get_fence` and stores it in the plane state; a second set returns `-EINVAL`; `-1` means none; reading it back always gives `-1` | `drm_atomic_uapi.c:488-497`, `:593-594` | read from source (linux@v6.18 7d0a66e4bb90) |
| Setting `OUT_FENCE_PTR` stores the user pointer (after writing `-1` to it) for the CRTC | `drm_atomic_uapi.c:410-419` | read from source (linux@v6.18 7d0a66e4bb90) |
| At commit (not test-only) a vblank event is created when the page-flip-event flag or an out-fence pointer is present; for an out-fence a CRTC fence is created with `drm_crtc_create_fence` and its fd is written back to the user pointer | `drm_atomic_uapi.c:1210-1260`, `:1187` | read from source (linux@v6.18 7d0a66e4bb90) |
| The fence rides on the CRTC's flip event: the event is sent through `drm_send_event_timestamp_locked` with the vblank timestamp | `drm_vblank.c:1050-1058` | read from source (linux@v6.18 7d0a66e4bb90) |
| So on this driver the out-fence signals when `mxsfb_crtc_atomic_flush` arms the event and the `CUR_FRAME_DONE` IRQ delivers it (see section 6) | `mxsfb_kms.c:338-343`; `drm_vblank.c:1058` | inferred |
| The fence is the flip-complete signal of the event, not a hardware scanout-done fence; its exact timing relative to the real scanout: `not measured` | n/a | not measured |
| `TEST_ONLY` commits create no out-fence or event | `drm_atomic_uapi.c:1210-1211` | read from source (linux@v6.18 7d0a66e4bb90) |

## 8. Implicit sync

| Fact | Where | Tag |
|---|---|---|
| The planes' helper funcs set no `prepare_fb` (nor `cleanup_fb`) | `mxsfb_kms.c:629-638` | read from source (linux@v6.18 7d0a66e4bb90) |
| In that case `drm_atomic_helper_prepare_planes` calls `drm_gem_plane_helper_prepare_fb` itself, provided the driver has `DRIVER_GEM` (which `mxsfb` has) | `drm_atomic_helper.c:2759-2772`; `mxsfb_drv.c:327` | read from source (linux@v6.18 7d0a66e4bb90) |
| `drm_gem_plane_helper_prepare_fb` collects the fences of the GEM buffer's reservation object into `state->fence`: write fences when no explicit fence was given; only kernel-usage fences when `IN_FENCE_FD` set one (explicit overrides implicit), chained with the explicit fence | `drm_gem_atomic_helper.c:136-199` (usage at `:147-160`) | read from source (linux@v6.18 7d0a66e4bb90) |
| The commit waits on `state->fence` with `drm_atomic_helper_wait_for_fences` (which calls `dma_fence_wait` and then clears the fence) | `drm_atomic_helper.c:1757-1788`, call sites `:1979`, `:2194` | read from source (linux@v6.18 7d0a66e4bb90) |
| Conclusion: implicit sync is on for GEM-DMA buffers (kernel-usage and write fences from the dma-buf are waited before the flip), and an explicit `IN_FENCE_FD` is honoured the same way | the rows above | inferred |
| The fence wait is in the core commit path; the driver adds no further wait. Whether the wait happens before or in the commit work on this kernel build: `not measured` | `drm_atomic_helper.c:1979`, `:2194` | not measured |

## 9. Bridge chain

| Fact | Where | Tag |
|---|---|---|
| `mxsfb_attach_bridge` calls `drm_of_find_panel_or_bridge(of_node, 0, 0, ...)`: port 0, endpoint 0 of the LCDIF node | `mxsfb_drv.c:115-126` | read from source (linux@v6.18 7d0a66e4bb90) |
| A panel is wrapped with `devm_drm_panel_bridge_add_typed(..., DRM_MODE_CONNECTOR_DPI)`; no panel and no bridge gives `-ENODEV` | `mxsfb_drv.c:128-136` | read from source (linux@v6.18 7d0a66e4bb90) |
| `drm_bridge_attach(&mxsfb->encoder, bridge, NULL, 0)`: flags `0`, so the attach does not request `DRM_BRIDGE_ATTACH_NO_CONNECTOR` and the bridge creates the connector | `mxsfb_drv.c:138` | read from source (linux@v6.18 7d0a66e4bb90) |
| The connector is then fetched as the first one on the connector list ("a bit of a hack") | `mxsfb_drv.c:144-150` | read from source (linux@v6.18 7d0a66e4bb90) |
| The encoder is created with `DRM_MODE_ENCODER_NONE` and `possible_crtcs` = the one CRTC | `mxsfb_kms.c:719-721` | read from source (linux@v6.18 7d0a66e4bb90) |
| In the imx8mn SoC file the LCDIF output endpoint goes to the MIPI-DSIM host (`lcdif_to_dsim` / `dsim_from_lcdif`) | `arch/arm64/boot/dts/freescale/imx8mn.dtsi:1078-1079`, `:1101-1102` | read from source (linux@v6.18 7d0a66e4bb90) |
| Bus format at enable: the bridge's `input_bus_cfg.format`; if that is `MEDIA_BUS_FMT_FIXED` a warning is printed once and `RGB888_1X24` is assumed; with no bridge, the connector's first bus format; else `RGB888_1X24`. Bus flags come from the bridge timings or bridge state | `mxsfb_kms.c:362-386`, `:287-290` | read from source (linux@v6.18 7d0a66e4bb90) |
| What follows the DSIM (HDMI bridge, panel) is another item's subject and is not read here | n/a | not measured |
| The probe fails if the bridge is not yet there (`dev_err_probe` "Cannot connect bridge"); whether the imx8mn EVK probes late or fails: `not measured` | `mxsfb_drv.c:268-272` | not measured |

## 10. What the board probe should confirm

1. The DRM driver name is `mxsfb-drm` (not an `lcdif` or vendor driver) and the kernel is close enough to v6.18 for this page; otherwise use `imx8mn-mxsfb-source.md`.
2. The card has exactly 2 planes: one primary (RGB565, XRGB8888) and one overlay (the seven formats of section 3), no cursor, and `IN_FORMATS` shows linear only.
3. No `zpos`, `alpha`, `pixel blend mode`, `rotation` or damage-clips property on either plane; `IN_FENCE_FD` on both planes, `OUT_FENCE_PTR` on the CRTC (`fence-caps`).
4. A positioned or scaled overlay is refused in a test-only commit (section 4); a padded pitch framebuffer is refused at `ADDFB2` (section 5).
5. Overlay alone on an active CRTC is refused; overlay plus primary is accepted.
6. Whether the first-line 64-byte artefact is visible on the overlay, and how the overlay blends over the primary (global alpha 255, embedded alpha for ARGB).
7. Event and out-fence timing at the refresh rate: the flip event and fence arrive at `CUR_FRAME_DONE`, and the CRC source `auto` exists on the CRTC.
8. Implicit sync: a dma-buf with a pending write fence delays the flip; an explicit `IN_FENCE_FD` overrides it.
9. Which bridge sits behind the LCDIF in the board's device tree and what bus format it reports (no `MEDIA_BUS_FMT_FIXED` warning in dmesg).
