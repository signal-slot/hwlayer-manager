# i.MX8M Plus LCDIFv3 display path, read from source (SoW §5.3)

Date: 2026-11-28. **No claim here comes from a board run.** No device was used.
Every row is tagged `read from source` (the cited file and line say it) or
`inferred` (a conclusion drawn from what was read). Rows say what the code
does, not what a running i.MX8M Plus does.

## Trees

| Tree | Ref | Commit | Status |
|---|---|---|---|
| mainline Linux (`torvalds/linux`, shallow, blobless) | `Makefile` says 7.4-rc4 (`VERSION = 7`, `PATCHLEVEL = 4`, `EXTRAVERSION = -rc4`); no tag at the clone's HEAD | `f4585067150b85e33f60876149a6e742928da75e` (merge of thermal-7.4-rc5, 2026-11-27) | read: `drivers/gpu/drm/mxsfb/lcdif_*`, `arch/arm64/boot/dts/freescale/imx8mp.dtsi`, `Documentation/devicetree/bindings/display/fsl,lcdif.yaml`, `drivers/media/platform/nxp/imx-pxp.c` |
| NXP `linux-imx` | newest `lf-6.6` tag listed by `git ls-remote`: `lf-6.6.52-2.2.2` | tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943`, peeled commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (both from `ls-remote`) | **one file read**: `drivers/gpu/drm/imx/lcdifv3/lcdifv3-plane.c` at the tag, fetched raw; clone and every other file were refused, so the rest is unread |

Consequence: of the vendor tree only the plane file (section 9) was read; the
vendor CRTC code, DT nodes, `gpu-viv` and g2d nodes are open. They are listed in
"Open questions", with no claim made about them. Paths in the tables are
relative to the mainline root, which is the only tree read. The clone is
kept outside the repository.

## 1. Instances and outputs

| Fact | Where (mainline) | Tag |
|---|---|---|
| Three LCDIF nodes exist: `lcdif1`, `lcdif2`, `lcdif3`, all `compatible = "fsl,imx8mp-lcdif"`, all `status = "disabled"` in the SoC file | `arch/arm64/boot/dts/freescale/imx8mp.dtsi:1902`, `:1920`, `:2156` | read from source |
| `lcdif1` has one endpoint, to the MIPI DSI (DSIM) input port 0 | `imx8mp.dtsi:1914`, `:1888` | read from source |
| `lcdif2` has one endpoint, to the LDB (LVDS bridge) input port 0; the LDB has two LVDS channel output ports | `imx8mp.dtsi:1932`, `:2003`, `:2020`, `:2028`, `:2035` | read from source |
| `lcdif3` sits in the HDMI block and goes to `hdmi_pvi`, which goes on to `hdmi_tx` | `imx8mp.dtsi:2169`, `:2111`, `:2125`, `:2132`, `:2175` | read from source |
| Each LCDIF node has a single `port` with one endpoint, so a CRTC drives one fixed output | `imx8mp.dtsi:1913`, `:1931`, `:2168` | read from source |
| The driver binds each node as its own DRM device: `lcdif_probe` allocates one `drm_device` per platform device, and `lcdif_drm_private` holds one CRTC | `drivers/gpu/drm/mxsfb/lcdif_drv.c:257-274`; `lcdif_drv.h:18-31` | read from source |
| Mainline matches `fsl,imx8mp-lcdif` (and `fsl,imx93-lcdif`) in this driver | `lcdif_drv.c:250-254`; `fsl,lcdif.yaml` compatible list | read from source |
| LCDIF1/2 interrupts are GIC SPI 5 and 6; LCDIF3 goes through the HDMI IRQ steer block | `imx8mp.dtsi:1906`, `:1922`, `:2159-2160` | read from source |
| Which of the three can run at the same time, and which pixel clocks they can share, was not worked out | n/a | inferred (open) |

## 2. Planes per CRTC

| Fact | Where | Tag |
|---|---|---|
| The private struct holds exactly one plane, `primary`; the comment next to it says another SoC supports overlays, "add them here" | `lcdif_drv.h:27-30` | read from source |
| `lcdif_kms_init` registers one plane, of type `DRM_PLANE_TYPE_PRIMARY`, and one CRTC on it, with no cursor plane | `lcdif_kms.c:756-790` (`drm_universal_plane_init` at `:768`) | read from source |
| The CRTC check rejects an active CRTC without the primary plane | `lcdif_kms.c:441`, `:452` | read from source |
| Mainline therefore exposes 1 plane per CRTC (3 CRTCs on three DRM devices, if all enabled): a plane layout with no overlay | `lcdif_kms.c:756-790` | inferred |

## 3. Formats and modifiers

| Fact | Where | Tag |
|---|---|---|
| Primary plane formats: RGB565, RGB888, XBGR8888, XRGB1555, XRGB4444, XRGB8888, and packed YUYV, YVYU, UYVY, VYUY | `lcdif_kms.c:731-745` | read from source |
| No format with an alpha channel is advertised (only `X` variants of the 16/32-bit RGB formats) | `lcdif_kms.c:731-745` | read from source |
| The format-to-register mapping writes a BPP/format field in the layer register; 32-bit XRGB and XBGR map to the ARGB8888 and ABGR8888 codes, but the alpha is not exposed | `lcdif_kms.c:162-230`; `lcdif_regs.h:206-213` | read from source |
| Only the linear modifier is supported | `lcdif_kms.c:711-714`, `:747-750` | read from source |
| A built-in colour-space converter handles packed YCbCr to RGB, with BT.601/709/2020 and limited/full range as plane properties, and RGB to YCbCr for a UYVY bus format | `lcdif_kms.c:56-160`, `:240-292`, `:777-783` | read from source |
| No planar or semi-planar YUV (NV12, YUV420) format is listed | `lcdif_kms.c:731-745` | read from source |

## 4. Scaling, alpha, zpos

| Fact | Where | Tag |
|---|---|---|
| Plane check passes `DRM_PLANE_NO_SCALING` for both min and max scale, so source and destination must be the same size | `lcdif_kms.c:672-690` (`:687-688`) | read from source |
| The plane size must also fit the CRTC (the helper call sets "can position" false, "can update disabled" true) | `lcdif_kms.c:685-690` | read from source |
| No `alpha`, `pixel blend mode` or `zpos` property is created for the plane in `lcdif_kms_init`; the only plane properties added are the colour-encoding and colour-range ones | `lcdif_kms.c:756-790` | read from source |
| No scaler, blender or second layer register exists in the register map the driver uses: it names layer 0 only (`CTRLDESCL0_*`) and one CSC (`CSC0_*`) | `lcdif_regs.h:15-37` | read from source |
| The `DISP_PARA` register has background colour fields; the driver does not program them | `lcdif_regs.h:146-148`; no write in `lcdif_kms.c` | read from source |
| So mainline gives no per-plane scaling, alpha or zpos on this controller | `lcdif_kms.c`, `lcdif_regs.h` | inferred |

## 5. Vblank and latch semantics

| Fact | Where | Tag |
|---|---|---|
| The driver writes the new framebuffer address into `LCDC_V8_CTRLDESCL_LOW0_4` and the high bits (4 bits) into `..._HIGH0_4` in the plane update | `lcdif_kms.c:692-707`; `lcdif_regs.h:27-28`, `:201-202` | read from source |
| The CRTC flush sets `CTRLDESCL0_5_SHADOW_LOAD_EN` (bit 30 of `CTRLDESCL0_5`) after that write, so the address is a shadowed value that takes effect when the hardware loads it | `lcdif_kms.c:515-525`; `lcdif_regs.h:205` | read from source |
| The interrupt handler treats the `VS_BLANK` status bit as a real vblank only when the shadow-load enable bit has been cleared, i.e. the hardware consumed the load | `lcdif_drv.c:107-126` (`:117-120`) | read from source |
| Completion event: flush arms the DRM vblank event if `drm_crtc_vblank_get` succeeds, otherwise sends it at once | `lcdif_kms.c:527-538` | read from source |
| Vblank enable clears the status and enables `INT_ENABLE_D0_VS_BLANK_EN`; disable does the reverse | `lcdif_kms.c:632-652` | read from source |
| Disable sets the shadow-load bit and polls until the hardware clears it (200 µs steps, 50 ms limit) before turning the display off | `lcdif_kms.c:372-402` (`:386-391`) | read from source |
| Enable also writes the address before turning the controller on, "to avoid an initial corrupt frame" | `lcdif_kms.c:540-568` | read from source |
| The new buffer is shown at the next frame boundary after the flush, and the old buffer is free only after the event; this matches "scan-out latched at vblank, release on flip event" | `lcdif_kms.c:515-538`; `lcdif_drv.c:117-120` | inferred |
| No fence, out-fence or "frame done" register other than `VS_BLANK` is used | `lcdif_drv.c:107-126` | read from source |
| A FIFO-panic watermark is set (low 1/3, high 2/3) to raise bus priority; it raises no interrupt | `lcdif_kms.c:348-368` | read from source |

## 6. Framebuffer memory

| Fact | Where | Tag |
|---|---|---|
| Framebuffers come from the GEM DMA helpers: the driver uses `drm_gem_fb_create` and `DRM_GEM_DMA_DRIVER_OPS`, so buffers are physically contiguous | `lcdif_drv.c:36-40`, `:241` | read from source |
| The DMA mask is 36 bits, matching the 4-bit high address field | `lcdif_drv.c:161`; `lcdif_regs.h:201-202` | read from source |
| The layer pitch field is 16 bits wide; the driver writes the plane's pitch directly, with no alignment rounding in the driver | `lcdif_regs.h:198-199`; `lcdif_kms.c:340-344` | read from source |
| Maximum width and height are both 0xffff in the driver | `lcdif_regs.h:263-264`; `lcdif_drv.c:191-194` | read from source |
| The driver sets burst-size fields (P_SIZE, T_SIZE = 2) described in a comment as 256 B bursts; the comment says the fields are undocumented | `lcdif_kms.c:332-344` | read from source |
| No IOMMU or SMMU is referenced by the LCDIF nodes, only a power domain and interconnect names on the media block control | `imx8mp.dtsi:1902-1930`; `:1967` | read from source |
| So scan-out needs contiguous, linear, CMA-style memory with no address translation; buffers from a non-contiguous allocator would not work | `lcdif_drv.c:36-40`, `:161` | inferred |
| Alignment of the buffer address and of the pitch beyond the register widths is not stated in the driver | n/a | inferred (open) |

## 7. 2D blitter, PXP and GPUs

| Fact | Where | Tag |
|---|---|---|
| The mainline PXP mem2mem driver matches only `fsl,imx6ull-pxp` and `fsl,imx7d-pxp` | `drivers/media/platform/nxp/imx-pxp.c:1928-1929` | read from source |
| `imx8mp.dtsi` has no PXP node (the grep for `pxp` found none) | `imx8mp.dtsi` (no match) | read from source |
| `imx8mp.dtsi` has two Vivante `vivante,gc` nodes: `gpu3d` at 0x38000000 and `gpu2d` at 0x38008000 | `imx8mp.dtsi:2311`, `:2329` | read from source |
| `gpu2d` is a separate 2D core, so a 2D engine exists in hardware; whether it is GC520L and whether it can blit with blending is not stated in the file | `imx8mp.dtsi:2329-2342` | inferred (open) |
| ISP and dewarp nodes exist, a camera path, not a display compositor | `imx8mp.dtsi:1733`, `:1758`, `:1783` | read from source |
| No DRM driver in the display path uses `gpu2d` as an overlay; the display path in mainline is LCDIF only | `lcdif_drv.c`, `lcdif_kms.c` | inferred |

## 8. Consequences for a composition engine

| Consequence | Basis | Tag |
|---|---|---|
| With mainline LCDIFv3 a CRTC has one plane with no scaling, alpha or zpos; every layer must be composed into one buffer before scan-out, and an overlay assignment is never available | sections 2 and 4 | inferred |
| A planner that sees one primary plane and several layers must fall back to composition for all but one layer; the primary is a pre-composed frame | sections 2 and 4 | inferred |
| The pre-composed frame must be contiguous linear memory in one of the section 3 formats; a producer other than the CPU (a GPU, the 2D core, or another processor) has to write into such memory | sections 3 and 6 | inferred |
| Buffer release can only follow the flip event; there is no explicit scan-out fence | section 5 | inferred |
| Whether a blitter could do the composition (and under which driver) depends on the vendor tree, which was not read | section 7 | inferred (open) |

## 9. Vendor tree (`linux-imx` lf-6.6.52-2.2.2): plane file only

Paths relative to the linux-imx root. Line numbers are counted from the fetched
file and may be off by a few lines.

| Fact | Where (linux-imx) | Tag |
|---|---|---|
| Vendor plane formats: XRGB8888, ARGB8888, RGB565, XBGR8888, ABGR8888, ARGB1555, XRGB1555; unlike mainline this includes ARGB and ABGR 32-bit and has no YUV format | `drivers/gpu/drm/imx/lcdifv3/lcdifv3-plane.c:22-30` | read from source |
| Plane check uses `DRM_PLANE_NO_SCALING` both ways; no scaling in the vendor driver either | `lcdifv3-plane.c:~62-65` | read from source |
| The plane must sit at CRTC position (0,0); a nonzero `crtc_x` or `crtc_y` is rejected, and an invisible plane is rejected | `lcdifv3-plane.c:~55-57`, `~67-68` | read from source |
| A change of framebuffer pitch forces `mode_changed`, because the pitch registers cannot be changed while the controller runs (comment in the file) | `lcdifv3-plane.c:~70-77` | read from source |
| Only the primary plane type is handled in `atomic_update`; the default branch is a "TODO: add overlay later" return, so overlay planes are not implemented in this file | `lcdifv3-plane.c:~101-110` | read from source |
| The plane init refuses a nonzero `zpos` and creates an immutable zpos property of 0; no alpha or blend-mode property is created in this file | `lcdifv3-plane.c:~150-160`, `~172-177` | read from source |
| The vendor driver sets `fb_modifiers_not_supported`: linear only | `lcdifv3-plane.c:~147` | read from source |
| The scan-out address is source offset plus the buffer's DMA address, written through `lcdifv3_set_fb_addr`; the format is set through `lcdifv3_set_pix_fmt` for the primary plane | `lcdifv3-plane.c:~97-117` | read from source |
| Vendor ARGB formats are advertised but, with a single plane at zpos 0, there is nothing to blend with in this file | `lcdifv3-plane.c:22-30`, `~150-177` | inferred |
| The vendor tree adds no overlay or blending beyond mainline, as far as this plane file shows; the CRTC file, register layer, DT nodes and `gpu-viv` stay unread | section above | inferred (open) |

## 10. 6.12 Atmark tree (read from source)

Date: 2026-11-29. No board was used; nothing here is `observed`.

**Version.** Atmark's public repository `atmark-techno/linux-6.12-at`
(`github.com/atmark-techno/linux-6.12-at`), tag `6.12.105-r0`: tag object
`f407f2092fa6b493cbd5842b57317abd485df15d`, peeled commit
`c81457c34d65b452e985ff129784ba7b6ccc7d66` (both from `git ls-remote`). The
tag's `Makefile` starts `VERSION = 6`, `PATCHLEVEL = 12`, `SUBLEVEL = 105`,
`EXTRAVERSION =` (read from source). It is the closest tag to the X2's
`6.12.105-0-at`: same sublevel; the `-r0` tag is Atmark's release of it, and
that the running `-0-at` build is exactly this commit is `inferred`. The newest
tags listed are `6.12.119-r0` and below; `6.12.98-r1` precedes `6.12.105-r0`.

**How it was read, and the limits.** `git clone`/`fetch` and `curl` were
refused on this node, so the files were fetched as raw pages through a web
reader and read from its output; nothing was cloned into the dependency cache.
Line numbers are therefore **approximate**: about ±1 for `lcdifv3-plane.c`,
about ±10 for `lcdifv3-crtc.c`, about ±15 for `lcdifv3-common.c`. Re-count
before quoting them. Files read: `drivers/gpu/drm/imx/lcdifv3/{lcdifv3-plane.c,
lcdifv3-plane.h, lcdifv3-crtc.c, lcdifv3-kms.c}`,
`drivers/gpu/imx/lcdifv3/lcdifv3-common.c`, `include/video/imx-lcdifv3.h`
(declarations only). **Not read:** `lcdifv3-regs.h` (bit values), the DT nodes
of the X2, the HDMI/PVI bridge path, and DRM core. The plane file's licence
line is GPL-2.0+; nothing is copied here.

All paths below are relative to the Atmark root. "6.6" means section 9.

| Fact | Where (6.12.105-r0) | Tag |
|---|---|---|
| Plane format list: XRGB8888, ARGB8888, RGB565, XBGR8888, ABGR8888, ARGB1555, XRGB1555 (seven; no YUV, no XRGB4444). Same list as 6.6 | `drivers/gpu/drm/imx/lcdifv3/lcdifv3-plane.c:22-30` | read from source |
| The plane is created with a NULL modifier list and `fb_modifiers_not_supported` is set: linear only, same as 6.6 | `lcdifv3-plane.c:~166-186` | read from source |
| Scaling: `drm_atomic_helper_check_plane_state` with `DRM_PLANE_NO_SCALING` both ways, can-position false, can-update-disabled true. Same as 6.6 | `lcdifv3-plane.c:~55-63` | read from source |
| A nonzero `crtc_x` or `crtc_y` returns `-EINVAL` (comment: the CRTC can only show a plane from (0,0)); an invisible plane returns `-EINVAL`. Same as 6.6 | `lcdifv3-plane.c:~51-53`, `~65-66` | read from source |
| There is no check in the plane file that the plane is as large as the mode. Full-screen follows only from `NO_SCALING` with can-position false (the clipped destination must equal the unscaled source, and must cover the CRTC area; a destination smaller than the mode is, I expect, refused by the helper's "can position" rule) | `lcdifv3-plane.c:~55-66` | inferred |
| Pitch rule: if there is an old fb and the CRTC state does not already have `mode_changed`, a different `pitches[0]` sets `crtc_state->mode_changed = true`; the comment says the pitch registers cannot be configured while the controller runs. Same as 6.6 | `lcdifv3-plane.c:~68-75` | read from source |
| The pitch register (`CTRLDESCL0_3`, built from scratch: pitch plus fixed burst fields) is written by `lcdifv3_set_pitch`, whose only caller in the files read is the CRTC `atomic_enable`; the plane update never writes it | `drivers/gpu/imx/lcdifv3/lcdifv3-common.c:~347-372`; `lcdifv3-crtc.c:~170` | read from source |
| So a new pitch reaches hardware only through a modeset (disable, then enable) | the two rows above | inferred |
| The CRTC `atomic_check` does not look at `mode_changed`; it refuses an active CRTC with an empty plane mask and accepts bus formats RGB565_1X16, RGB666_1X18 and RGB888_1X24 only (`-EINVAL`) | `lcdifv3-crtc.c:~84-118` | read from source |
| How the forced modeset surfaces: the driver itself returns no error for a pitch change. Without `DRM_MODE_ATOMIC_ALLOW_MODESET`, the DRM core refuses a commit (including `TEST_ONLY`) that needs a modeset, with `-EINVAL`; with the flag, `TEST_ONLY` passes and a real commit does a full CRTC disable and enable. The tree read does not contain that code | DRM core, not read here | inferred |
| Plane `atomic_update` handles `DRM_PLANE_TYPE_PRIMARY` only (source offset plus fb DMA address, then `lcdifv3_set_pix_fmt`); the default branch is a "TODO: add overlay later" return. Still a TODO in 6.12 | `lcdifv3-plane.c:~95-113` | read from source |
| The CRTC holds `plane[2]` but `lcdifv3_crtc_init` creates only the primary (zpos 0) and a comment `/* TODO: Overlay plane */`; no cursor plane. `lcdifv3_set_fb_addr` ignores any id other than 0 ("TODO: add overlay support") | `lcdifv3-crtc.c:~28`, `~265-285`; `lcdifv3-common.c:~332-345` | read from source |
| zpos: `lcdifv3_plane_init` refuses nonzero zpos and creates an immutable zpos property (value 0). Same as 6.6 | `lcdifv3-plane.c:~169-192` | read from source |
| No alpha or pixel-blend-mode property is created, and no alpha, global-alpha or blend register is written in any file read | `lcdifv3-plane.c:~157-195`; `lcdifv3-common.c` (no match) | read from source |
| `lcdifv3_set_pix_fmt` writes one BPP code in `CTRLDESCL0_5`: RGB565 to the 16-bit RGB565 code; ARGB1555 and XRGB1555 to one ARGB1555 code; ARGB8888 and XRGB8888 to one ARGB8888 code; ABGR8888 and XBGR8888 to one ABGR8888 code; anything else is `-EINVAL` ("unsupported pixel format") | `lcdifv3-common.c:~267-300` | read from source |
| So AR24 and XR24 (also AB24/XB24, AR15/XR15) program identical registers. Whether the scanout then ignores or blends the alpha byte is a hardware property the code cannot show; with no blend source and nothing programmed, the picture is expected to equal the X variant | the two rows above | inferred |
| Mode config: `max_width` and `max_height` are 4096 (mainline: 0xffff) | `lcdifv3-crtc.c:~335-345` | read from source |
| The commit tail is custom: modeset disables, modeset enables, planes (active only), hw done, wait for vblanks, cleanup. The CRTC flush only sets shadow-load | `lcdifv3-kms.c`; `lcdifv3-crtc.c:~134-141` | read from source |
| `lcdifv3_disable_controller` clears the enable bit, waits 20-25 ms, then clears display-on; the comment says DMA configuration takes effect only at the end of a frame | `lcdifv3-common.c:~480-512` | read from source |
| The core driver compatibles seen are `fsl,imx93-lcdif`, `fsl,imx8mp-lcdif1` and `fsl,imx8mp-lcdif2`; which driver binds the HDMI LCDIF (`lcdif3`) on the X2 was not read | `lcdifv3-common.c:~70-76` | read from source (partial; open) |

### Differences from 6.6 (section 9)

| Item | Result | Tag |
|---|---|---|
| Format list, NO_SCALING, (0,0) position and visibility `-EINVAL`, pitch forces `mode_changed`, primary-only `atomic_update` with the overlay TODO, zpos 0 immutable, no modifiers | Identical in 6.12.105-r0; **no difference** found in the plane file | read from source |
| Overlay | Still a TODO in the plane file, the CRTC (`plane[2]` slot unused) and the register helper | read from source |
| Pitch to register | New in this section: written only at CRTC enable; the 6.6 note had read only the plane file | read from source |
| Maximum framebuffer size 4096 | New in this section; no 6.6 figure was recorded | read from source |

### What this changes for the profile and the board run

- `profile/imx8mp.rs`: nothing in 6.12 contradicts the proposal (scaling
  None, `full_output_only`, one plane, immutable zpos 0, no alpha or blend
  property, linear only). No format beyond the seven above should be listed;
  XRGB4444 and the YUV formats of mainline are not in this tree (read from source).
  A maximum size of 4096 may be recorded as read from source, not observed.
- Pitch case (proposal item 5): expect `TEST_ONLY` without `ALLOW_MODESET` to
  fail with `-EINVAL`, with the flag to pass, and the committed change to
  blank and re-light the output (inferred). A pitch change on the same fb with
  no old fb or an already-modeset CRTC takes no such path.
- Format case: RG16, XB24, AB24, AR15, XR15 without the modifier flag should
  all be in the list and pass `TEST_ONLY`; XR12 should not (read from source).
- Alpha case: AR24 and AB24 are expected to show the same KVM picture as XR24
  and XB24, since no register differs (inferred). A picture that does differ
  would point at the scanout or the HDMI bridge, not at this tree.
- Open: the HDMI LCDIF binding on the X2 and the bit values in
  `lcdifv3-regs.h` are unread.

## Open questions

1. **Vendor tree, mostly unread.** Only `lcdifv3-plane.c` was read. The
   vendor CRTC code, register layer and DT nodes of `lf-6.6.52-2.2.2`
   (commit `5a0a5e71d2bd`) are unread; does any of them add overlay or
   blending hardware use?
2. Does the vendor tree expose `gpu2d` through `drivers/mxc/gpu-viv` or a g2d
   node, and which blit operations (blend, scale, format convert) can it do?
   Mainline only shows two `vivante,gc` nodes.
3. The shadow-load behaviour: when exactly does the hardware clear
   `SHADOW_LOAD_EN`, at the start or at the end of the frame? The driver
   relies on it; the reference manual was not consulted.
4. Address and pitch alignment limits that the hardware needs, beyond the
   register field widths.
5. Which LCDIF/output combinations can run together, and what pixel-clock
   sharing applies; the LDB dual-channel mode and the HDMI path (PVI) drivers
   were not read.
6. Whether any IOMMU or address translation sits between the media block and
   memory on this SoC; the DT shows none for LCDIF, which is a statement
   about the node, not about the bus.
7. Everything above has to be checked on a board before it is reported as a
   capability.
