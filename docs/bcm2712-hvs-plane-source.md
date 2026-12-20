# BCM2712 HVS plane limits from the vc4 driver: what the Raspberry Pi 5 xcheck does not state (read from source, 2026-12-20)

Read 2026-12-20 on a host. No board was used and no device was touched. This page is a
source-read note for the WP5 compositor trial of the Raspberry Pi 5
([`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md),
[`wp5-trial-advise.md`](wp5-trial-advise.md),
[`wp5-trial-scenes-rpi5.md`](wp5-trial-scenes-rpi5.md)). It answers one question: for each
limit the Pi 5 capability file [`bcm2712-rpi5.xcheck`](../crates/composition-fake/tests/data/trial-scenes/bcm2712-rpi5.xcheck)
(`XC` below) does **not** state, what does the Linux vc4 driver for the BCM2712 HVS actually
enforce, and which xcheck line would express it? §8 maps every gap to the kernel `TEST_ONLY`
refusal it could cause and to the line that would close it.

It is the BCM2712 counterpart of
[`rk3588-vop2-atomic-check-source.md`](rk3588-vop2-atomic-check-source.md) and
[`rk3572-vop2-atomic-check-source.md`](rk3572-vop2-atomic-check-source.md). It changes neither
the xcheck nor the scenes. It is portability evidence only and makes no M1, M2 or M3 claim.

Tags: **read from source** (a statement about a file at the pinned commit of §1, with line
numbers counted on that copy), **inferred** (reasoning across more than one source row, or a
source row plus an arithmetic step), **observed** (a dated board fact quoted from an existing
record; this page adds none), **not measured**.

## 1. Kernel and source pin

- Kernel the board reports: `6.18.50+rpt-rpi-2712` (observed 2026-12-19 in
  [`wp5-trial-rpi5-2026-12-19.md`](wp5-trial-rpi5-2026-12-19.md) §Conditions, and 2026-12-20 in
  [`wp5-trial-rpi5-testonly-2026-12-20.md`](wp5-trial-rpi5-testonly-2026-12-20.md) §Conditions,
  Kernel row; `uname -r` and the `# kernel:` header of every `test-only/*.result.txt`).
- Source read: `raspberrypi/linux`, branch `rpi-6.18.y`, commit
  `16ae2649dcfadf9d81445b1177a3191efa3cb82e` (2026-11-26),
  <https://github.com/raspberrypi/linux/tree/16ae2649dcfadf9d81445b1177a3191efa3cb82e>.
  This is the same pin the other BCM2712 notes use
  ([`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md),
  [`bcm2712-dlist-limits-source.md`](bcm2712-dlist-limits-source.md)), so line numbers here and
  the plane arithmetic of that note agree.
- Files read at that commit: `drivers/gpu/drm/vc4/vc4_plane.c`, `vc4_hvs.c`, `vc4_kms.c`, plus
  `vc4_drv.h` and `vc4_regs.h` for constants only, and `include/uapi/drm/drm_fourcc.h` for the
  four ASCII names of §5. Obtained by a shallow, blob-less sparse clone of `rpi-6.18.y` into
  `$CONNECTED_DEPS_DIR`, then `git fetch --depth 1` of the commit above and `git show` of each
  file. No kernel source is copied into this repository.
- **Line numbers.** Unlike the two BCM2712 notes above, this one has line numbers: the tree was
  cloned locally. `vc4_plane.c` and `vc4_kms.c` are unchanged between `16ae2649` and the current
  `rpi-6.18.y` tip `0ee8ea6879f3fb11df93ec906ccc37a7ef93fc1f`, so their numbers hold at both;
  `vc4_hvs.c` and `vc4_drv.h` **do** differ, so their numbers are pin-only.
- Not read: `vc4_crtc.c`, `vc4_hdmi.c`, `vc4_gem.c`, and the HVS4/HVS5 paths of `vc4_plane.c`
  (`vc4_plane_mode_set`, `__vc4_lbm_size`). BCM2712 is `VC4_GEN_6_C`, and every row below is on
  the `vc4->gen >= VC4_GEN_6_C` branch unless a row says otherwise.

## 2. The check path, in order

Where a `TEST_ONLY` refusal comes from, for one plane or one CRTC.

| Step | Function | Refuses | Where |
|---|---|---|---|
| 1 | `vc4_atomic_check` → `drm_atomic_helper_check` | CRTC and plane rules of the core, then steps 2-4 | `vc4_kms.c:1135-1156` |
| 2 | `vc4_plane_atomic_check` | dispatch to `vc6_plane_mode_set` on gen 6C | `vc4_plane.c:2452-2497`, dispatch at `:2475-2477` |
| 3 | `vc6_plane_mode_set` → `vc4_plane_setup_clipping_and_scaling` | clipping, scaling choice, YUV minimum source, TPZ ratio | `vc4_plane.c:2044-2047`, `:576-694` |
| 4 | `vc4_plane_allocate_lbm`, then `vc6_plane_allocate_upm` | LBM and UPM pool exhaustion | `vc4_plane.c:2486-2494` |
| 5 | `vc4_crtc_check` → `vc4_hvs_atomic_check` → `vc4_hvs_alloc_dlist_entry` | one connector per CRTC, dlist block exhaustion | `vc4_hvs.c:1144-1183`, `:622-674` |
| 6 | `vc4_load_tracker_atomic_check`, `vc4_core_clock_atomic_check` | nothing: both compute a clock rate and return 0 | `vc4_kms.c:700`, `:1063-1132` |

Step 4 runs only when the plane's rectangle is non-empty: `vc4_plane_atomic_check` returns 0
early when `src_w[0]`, `src_h[0]`, `crtc_w` or `crtc_h` is zero (`vc4_plane.c:2482-2484`), so an
off-screen plane consumes no LBM or UPM. Step 5 is a CRTC check, so its refusals name a CRTC, not
a plane.

## 3. Scaling ratio and filter limits

The xcheck says `scaling=none` on all 16 planes, which the engine reads as "only equal sizes"
(`XC` header comment; `tools/liftoff-crosscheck/src/model.rs:441-457`: no `scaling=` means
`src == dst`). The driver has no such rule; it picks a scaling *mode* from the ratio.

| # | Statement | Where (`16ae2649`) | Tag |
|---|---|---|---|
| SC1 | The generic geometry check is called with `min_src_w = 1`, `min_src_h = 1`, `can_scroll = true`, `plane_below = true`. It bounds the source at one pixel and the destination by the CRTC mode; it sets **no** scaling-ratio limit. | `vc4_plane.c:593-594` | read from source |
| SC2 | `vc4_get_scaling_mode(src, dst)`: `VC4_SCALING_NONE` when `dst << 16 == src`; `VC4_SCALING_TPZ` when `src <= (1 << 16)` (source at most one pixel); `VC4_SCALING_PPF` when `3 * dst >= 2 * (src >> 16)`, i.e. a downscale factor of at most 1.5; otherwise `VC4_SCALING_TPZ`. The mode is therefore **chosen by the driver from the ratio**, never by the client. | `vc4_plane.c:329-341` | read from source |
| SC3 | The scale factor `src_w[i] / crtc_w` must not exceed `FIELD_MAX(SCALER_TPZ0_SCALE_MASK)` whenever that axis uses TPZ, on both channels, or the plane is refused with `-EINVAL`. `SCALER_TPZ0_SCALE_MASK` is `VC4_MASK(28, 8)`, 21 bits, so the cap is 2097151; `src_w` is 16.16 fixed point, so the largest TPZ ratio is 2097151/65536 ≈ **32.0**. PPF has no ratio cap anywhere in the driver. | `vc4_plane.c:685-690`; mask at `vc4_regs.h:1333`, `VC4_MASK` at `:12` | read from source; the ≈32.0 figure is inferred |
| SC4 | The same TPZ cap is applied a second time after vertical downsampling, with `src_h[i] / vdownsample`, again `-EINVAL`. | `vc4_plane.c:1447-1452` (`vc4_plane_set_vdownsample`) | read from source |
| SC5 | A fractional source start promotes `NONE` to `PPF` on that axis, so a half-pixel `src_x` or `src_y` turns a nominally 1:1 plane into a scaled one and makes it need LBM. | `vc4_plane.c:619-622` | read from source |
| SC6 | The scaling **filter** is a KMS property on every plane of every type and every format: `BIT(DRM_SCALING_FILTER_DEFAULT) \| BIT(DRM_SCALING_FILTER_NEAREST_NEIGHBOR)`. `DEFAULT` selects the Mitchell-Netravali kernel, `NEAREST_NEIGHBOR` the nearest filter, both pre-uploaded into `hvs->` `drm_mm` nodes. No format changes this and no check refuses a filter value. | `vc4_plane.c:2911-2913`; kernel selection at `:2380-2398` | read from source |
| SC7 | Nothing in `vc4_plane_setup_clipping_and_scaling` branches on the fourcc. The format enters the scaling rules only through `is_yuv`, `hsub` and `vsub` (§6) and through the SAND stride rule of §4. | `vc4_plane.c:576-694` | read from source |
| SC8 | The driver sets no per-plane source-size cap. The only source-size bound in `vc4` is the generic framebuffer limit: `dev->mode_config.max_width = max_height = 8192` for `gen >= VC4_GEN_6_C` (7680 on gen 5, 2048 on gen 4). | `vc4_kms.c:1201-1209` | read from source |
| SC9 | With CRTC margins set, `vc4_plane_margins_adj` rescales `crtc_x/y/w/h` into the margin box and refuses `-EINVAL` when `left + right >= hdisplay` or `top + bottom >= vdisplay`, or when the adjusted size becomes zero. On the recorded 1920x1080 mode with no margins this path returns 0 at its second test. | `vc4_plane.c:530-574`; the early return at `:540-541`, the refusals at `:543-545` and `:570-571` | read from source |

**No filter limit differs per format.** The one per-format asymmetry in the whole scaling path is
the YUV branch of §6, which forces the chroma channel's scaling on and downgrades a 1-pixel TPZ
upscale to PPF.

## 4. LBM, UPM and dlist: what `atomic_check` can refuse

These three pools are the ones `XC` has no line for. The prior reads
[`vc4-hvs-lbm-upm-source.md`](vc4-hvs-lbm-upm-source.md) and
[`bcm2712-dlist-limits-source.md`](bcm2712-dlist-limits-source.md) cover the same ground with
function names and 6.12 line numbers; the rows below re-state them at the 6.18 pin with the line
numbers those two notes marked "still open".

### 4.1 Pools and their sizes

| Pool | Size on BCM2712 | Handles | Where |
|---|---|---|---|
| LBM (`hvs->lbm_mm`) | `1024` words, a constant; `SCALER6_LBM_SIZE` is never read | `VC4_NUM_LBM_HANDLES` = 64, ids 1..64 | `vc4_hvs.c:1703-1717`; `vc4_drv.h:304` |
| UPM (`hvs->upm_mm`) | `1024 * HVS_UBM_WORD_SIZE` = 1024 × 256 = 262144 bytes; `SCALER_UBM_SIZE` is not read either | `VC4_NUM_UPM_HANDLES` = 32, ids 1..32 | `vc4_hvs.c:1721-1730`; `vc4_drv.h:317`, `:397` |
| dlist (`hvs->dlist_mm`) | see D3 below: 4064 dwords | none: one block per CRTC per commit | `vc4_hvs.c:1670`, `:1682-1684` |

### 4.2 Who consumes them

| # | Statement | Where | Tag |
|---|---|---|---|
| LB1 | `vc4_plane_atomic_check` calls `vc6_plane_mode_set` first, then, if the rectangle is non-empty, `vc4_plane_allocate_lbm` and then `vc6_plane_allocate_upm`. Any of the three can return an error, and that error is the plane's `TEST_ONLY` verdict. | `vc4_plane.c:2475-2495` | read from source |
| LB2 | `vc4_lbm_size` returns 0 when both `y_scaling[0]` and `y_scaling[1]` are `VC4_SCALING_NONE`, and `vc4_plane_allocate_lbm` returns 0 immediately on a zero size. **An unscaled single-plane RGB plane takes no LBM handle at all.** | `vc4_plane.c:942-956` (the "LBM is not needed" test at `:947`); early return at `:1102-1104` | read from source |
| LB3 | For `num_planes > 1`, `x_scaling[1]` and `y_scaling[1]` are forced to `VC4_SCALING_PPF` when they came out `NONE`. Every multi-plane YUV therefore has `y_scaling[1] != NONE`, so **every NV12, NV21, YUV420, YUV422 or YUV444 plane takes an LBM handle even at 1:1**. | `vc4_plane.c:656-664` | read from source |
| LB4 | LBM handle exhaustion: `ida_alloc_range(&hvs->lbm_handles, 1, 64)`; on failure `drm_err` prints "Out of lbm_handles" and the negative `ida` value, `-ENOSPC`, is returned. | `vc4_plane.c:1138-1144` | read from source |
| LB5 | LBM space exhaustion: `drm_mm_insert_node_generic(&hvs->lbm_mm, ..., lbm_size, 1, 0, 0)`; on failure `drm_err` prints "Failed to allocate LBM entry: %d", the handle is released and `drm_mm`'s errno (`-ENOSPC` or `-ENOMEM`) is returned. | `vc4_plane.c:1151-1164` | read from source |
| LB6 | UPM is allocated **per framebuffer plane**: `vc6_plane_allocate_upm` loops `for (i = 0; i < info->num_planes; i++)` and takes one id per plane. One handle for an RGB buffer, two for NV12/NV21, three for YUV420 3-plane (S010/S012/S016). A plane whose size matches its previous user keeps its handle, so the count is of distinct live allocations, not of planes. | `vc4_plane.c:1203-1204`, `:1213-1224` | read from source |
| LB7 | UPM handle exhaustion: `ida_alloc_range(&hvs->upm_handles, 1, 32)`; `drm_dbg` prints "Out of upm_handles" and `-ENOSPC` is returned. Note the level: this one is `drm_dbg`, not `drm_err`, so it is silent unless `drm.debug` is raised. | `vc4_plane.c:1227-1233` | read from source |
| LB8 | UPM space exhaustion: `drm_mm_insert_node_generic(&hvs->upm_mm, ..., upm_size, HVS_UBM_WORD_SIZE, 0, 0)`; "Failed to allocate UPM entry: %d" and `drm_mm`'s errno. | `vc4_plane.c:1241-1251` | read from source |
| LB9 | The UPM size of one framebuffer plane depends on its stride, the modifier and the buffer lines: `words_per_line = (stride + 62) / 32`, `fetch_region_size = words_per_line * 32`, `buffer_lines = 2 << upm_buffer_lines` (two lines), `ALIGN(..., 256)`. A SAND128 buffer's stride is recomputed as `ALIGN(width, 128)`, and YUV444 doubles it. So the same plane id costs different UPM bytes for different scene buffers. | `vc4_plane.c:958-984` | read from source |
| D1 | `vc4_hvs_atomic_check` sums `vc4_plane_dlist_size()` over the CRTC's plane states, adds 1 for `SCALER_CTL0_END`, and asks for that many contiguous dwords. | `vc4_hvs.c:1160-1176` | read from source |
| D2 | Exhaustion returns the allocator's errno: `vc4_hvs_alloc_dlist_entry` `drm_err`s "Failed to allocate DLIST entry. Requested size=%zu. ret=%d. DISPCTRL is %08x", frees every stale entry, retries once, and returns `ERR_PTR(ret)` — `drm_mm`'s `-ENOSPC` or `-ENOMEM`. The CRTC check propagates it verbatim. | `vc4_hvs.c:644-671`, returned at `:1176-1178` | read from source |
| D3 | **The dlist pool is 4064 dwords on every generation, and the `SCALER6_CXM_SIZE` register read does not size it.** `__vc4_hvs_alloc` runs `drm_mm_init(&hvs->dlist_mm, dlist_start, dlist_size)` at `:1670` with the gen-6 register value, then runs `drm_mm_init(&hvs->dlist_mm, HVS_BOOTLOADER_DLIST_END, (SCALER_DLIST_SIZE >> 2) - HVS_BOOTLOADER_DLIST_END)` again at `:1682-1684`. `drm_mm_init` reinitialises the struct, so the second call wins: `(0x4000 >> 2) - 32` = 4096 − 32 = **4064** dwords. `hvs->dlist_mem_size` keeps the register value but only bounds the debugfs dumps. This upgrades the "second call wins" row of [`bcm2712-dlist-limits-source.md`](bcm2712-dlist-limits-source.md) §2 from *inferred* to *read from source* at this pin. | `vc4_hvs.c:1646-1672`, `:1682-1684`; `SCALER_DLIST_SIZE` = `0x4000` at `vc4_regs.h:549`, `HVS_BOOTLOADER_DLIST_END` = 32 at `:1079` | read from source; the 4064 arithmetic is inferred |
| D4 | A plane's own dword count is not a constant. An unscaled single-plane RGB plane writes 9 words: control word 0, position word 0, control word 2, position word 2, the context word, the three pointer words and `SCALER6_CTL0_END`. It grows by 3 per extra framebuffer plane and by the scaling-parameter blocks. | `vc4_plane.c:2255-2298` (5 words), `:2303-2333` (3 per fb plane), `:2411` (END); the scaling blocks at `:986-1031` | read from source; the count of 9 is inferred |
| D5 | With D3 and D4, 4064 dwords minus the two permanent filter kernels leave room for roughly 450 unscaled single-plane RGB planes on one channel. **The dlist pool cannot bind inside a 16-plane cut view.** | D3, D4 | inferred |
| D6 | A separate CRTC rule in the same check: `hweight32(crtc_state->connector_mask) > 1` returns `-EINVAL`. The pixelvalve feeds one encoder. | `vc4_hvs.c:1156-1159` | read from source |

## 5. Which modifiers each plane advertises

`XC` lists only `0x0` (`DRM_FORMAT_MOD_LINEAR`) for all 32 formats of all 16 planes, because the
2026-11-28 probe printed no modifiers. The driver is not uniform, and on BCM2712 the answer is
short.

| # | Statement | Where | Tag |
|---|---|---|---|
| M1 | `vc4_plane_init` hands **the same** modifier list to every plane of every type — primary, overlay and cursor alike: `T_TILED`, `SAND128(col 0)`, `SAND64(col 0)`, `SAND256(col 0)`, `LINEAR`. That list becomes the plane's `IN_FORMATS` blob together with the format table. | `vc4_plane.c:2858-2865`, passed at `:2877-2881` | read from source |
| M2 | On `gen >= VC4_GEN_6_C`, `vc4_format_mod_supported` refuses `DRM_FORMAT_MOD_BROADCOM_VC4_T_TILED` and `SAND64` for **every** format. The comment says `vc6_plane_mode_set` only handles linear, SAND128 and SAND256. | `vc4_plane.c:2767-2771` | read from source |
| M3 | `XRGB8888`, `ARGB8888`, `ABGR8888`, `XBGR8888`, `RGB565`, `BGR565`, `ARGB1555`, `XRGB1555` accept `LINEAR` or `T_TILED`; with M2 that leaves **`LINEAR` only** on BCM2712. | `vc4_plane.c:2773-2790` | read from source |
| M4 | `NV12` and `NV21` accept `LINEAR`, `SAND64`, `SAND128`, `SAND256`; with M2 that leaves **`LINEAR`, `SAND128`, `SAND256`**. They are the only formats of the xcheck's list that can take a non-linear modifier. | `vc4_plane.c:2791-2800` | read from source |
| M5 | `P030` accepts `SAND128` only. `P030` is marked `hvs5_only` in the table, which the filter reads as "not before gen 5", so it **is** advertised on BCM2712 — and `XC` does not list it at all. | `vc4_plane.c:2801-2807`; the table entry at `:189-194`, the filter at `:2866-2875` | read from source |
| M6 | Every other format falls to `default:` and accepts **`LINEAR` only**. That covers 22 of the 32 formats `XC` lists: `RX24`, `RA24`, `BX24`, `BA24`, `RG24`, `BG24`, `YU16`, `YV16`, `YU24`, `YV24`, `YU12`, `YV12`, `NV16`, `NV61`, `XR30`, `AR30`, `AB30`, `XB30`, `RGB8`, `BGR8`, `XR12`, `AR12`. | `vc4_plane.c:2808-2836` | read from source |
| M7 | The four ASCII names above are the driver's own `fourcc_code` characters (`XR24` = `DRM_FORMAT_XRGB8888`, `RG24` = `DRM_FORMAT_RGB888`, `YU12` = `DRM_FORMAT_YUV420`, and so on), read from `include/uapi/drm/drm_fourcc.h` at the pin. | `drm_fourcc.h`, e.g. `:332` for `NV12` | read from source |
| M8 | The format table `hvs_formats[]` has **45** entries at this pin and none is filtered out on gen 6C, so every plane advertises 45 formats. `composition_core::limits::MAX_FORMATS` is 32, which is why `XC` carries 32. The 13 the cut view drops include the three 3-plane YUV formats `S010`, `S012`, `S016` (§6) and `P010`, `P012`, `P016`. | `vc4_plane.c:42-315`, filter at `:2866-2875`; `crates/composition-core/src/limits.rs:15` | read from source |
| M9 | A SAND modifier carries a column height in its parameter field. `vc6_plane_mode_set` refuses `param > SCALER_TILE_HEIGHT_MASK` with `-EINVAL` and `DRM_DEBUG_KMS` "SAND height too large (%d)". The mask is `VC4_MASK(15, 0)` = 65535. | `vc4_plane.c:2139-2143`; `vc4_regs.h:1364` | read from source |
| M10 | The SAND path also fixes the address mode from the modifier: `SAND128` → `SCALER6_CTL0_ADDR_MODE_128B`, `SAND256` → `..._256B`, anything else `-EINVAL`; `P030` with SAND128 → `HVS_PIXEL_FORMAT_YCBCR_10BIT` at 128B. | `vc4_plane.c:2146-2163` | read from source |
| M11 | The modifier values themselves, from `fourcc_mod_code(BROADCOM, ...)` with `DRM_FORMAT_MOD_VENDOR_BROADCOM` = `0x07`: `LINEAR` `0x0`, `T_TILED` `0x0700000000000001`, `SAND64_COL_HEIGHT(0)` `0x0700000000000003`, `SAND128_COL_HEIGHT(0)` `0x0700000000000004`, `SAND256_COL_HEIGHT(0)` `0x0700000000000005`. These are the values a `format` line of `XC` would carry for the modifiers M1 lists. | `drm_fourcc.h:474`, `:491-492`, `:544`, `:1081-1082`, `:1109`, `:1143-1146`; the five macros as passed at `vc4_plane.c:2859-2863` | read from source; the hex values are inferred from those macros |

So the `XC` omission of `SAND128`/`SAND256` costs the model two things and no more: it cannot
place an NV12/NV21 buffer the kernel would have taken on a SAND plane, and it cannot place any
`P030` buffer at all. It does **not** hide a capability on any RGB or 3-plane YUV format, because
on BCM2712 those are linear-only anyway (M3, M6).

## 6. NV12 and 3-plane YUV handling

| # | Statement | Where | Tag |
|---|---|---|---|
| Y1 | The `num_planes > 1` branch of `vc4_plane_setup_clipping_and_scaling` refuses `-EINVAL` when the source is smaller than one chroma sample: `(src_w[0] >> 16) < h_subsample \|\| (src_h[0] >> 16) < v_subsample`. The comment says a source that narrow renders the wrong colour **and, on BCM2712, corrupts other planes**. | `vc4_plane.c:626-633` | read from source |
| Y2 | The chroma source rectangle is `src_w[0] / hsub` by `src_h[0] / vsub`, and its scaling mode is chosen by `vc4_get_scaling_mode` against the same `crtc_w`/`crtc_h`. | `vc4_plane.c:635-655` | read from source |
| Y3 | Both chroma axes are then forced to `VC4_SCALING_PPF` if they came out `NONE` — horizontally because the YCbCr conversion needs it, vertically because a 1:1 YUV422 plane otherwise does not render. This is what makes LB3 true. | `vc4_plane.c:656-664` | read from source |
| Y4 | A 1-pixel TPZ **upscale** is downgraded to PPF on any YUV channel, because TPZ renders YUV wrongly there and, with a fractional start, repeats the extra fetched pixel. | `vc4_plane.c:674-684` | read from source |
| Y5 | The pointer loop writes one three-word pointer block per framebuffer plane, and `vc6_get_plane_idx` maps the HVS channel index to the framebuffer plane index, swapping planes 1 and 2 for the formats marked `hvs6_swap_chroma_pointers` (`YVU420`, `YVU422`). | `vc4_plane.c:2303-2333`, `:2012-2018` | read from source |
| Y6 | 3-plane YUV on HVS6 means `S010`, `S012`, `S016`, marked `hvs6_only` in the table and mapped to `HVS_PIXEL_FORMAT_YCBCR_YUV420_9_0_3PLANE` / `_11_2_3PLANE` / `_15_6_3PLANE`. `YU12`/`YV12` (`DRM_FORMAT_YUV420`/`YVU420`) are the **3-plane** `YCBCR_YUV420_3PLANE` formats, not 2-plane. Each therefore costs three UPM handles (LB6) and, being multi-plane, one LBM handle even at 1:1 (LB3). | `vc4_plane.c:152-164` (YUV420/YVU420 table entries), `:298-314` (S010/S012/S016) | read from source |
| Y7 | `P010`, `P012`, `P016` are the 2-plane 10/12/16-bit YUV420 formats, also `hvs6_only`, and they fall to `default:` in M6: `LINEAR` only. None of the six is in `XC`. | `vc4_plane.c:279-296`; `:2808-2836` | read from source |
| Y8 | For SAND buffers the pitch word is written from the modifier's own pitch rather than `fb->pitches[i] * vdownsample`; for linear it is the latter. | `vc4_plane.c:2325-2333` | read from source |

`XC` lists `NV12` and `NV21` at `0x0` and `YU12`/`YV12` at `0x0`, all of which M4 and M6 confirm
for linear buffers, so the format side of the file is right for the buffers the trial scenes use.

## 7. How the cursor plane is typed

`XC` has no `kind=cursor` plane; its header says so and points at S8 of
[`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md).

| # | Statement | Where | Tag |
|---|---|---|---|
| C1 | The cursor **is** typed. `vc4_plane_create_additional_planes` creates one `DRM_PLANE_TYPE_CURSOR` plane per CRTC with `possible_crtcs = drm_crtc_mask(crtc)`, after the overlays, and assigns it to `crtc->cursor`. | `vc4_plane.c:2985-3000` | read from source |
| C2 | The cursor comes from the same `vc4_plane_init`, so it gets the same 45-format table, the same five-modifier list (M1), the alpha, blend, rotation, colour and scaling-filter properties (SC6). Nothing about it is cursor-specific in the driver. | `vc4_plane.c:2985-2993` calling `:2848-2924` | read from source |
| C3 | Only a `DRM_PLANE_TYPE_PRIMARY` gets an immutable zpos 0. The cursor gets an ordinary mutable zpos property with initial `VC4_NUM_OVERLAY_PLANES + 1` = 17 and range **1..17 — the same range as the 16 shared overlays**. | `vc4_plane.c:2918-2919`, `:2994-2998` | read from source |
| C4 | Because `crtc->cursor` is set, the legacy cursor ioctl path and the atomic cursor path both drive this plane, and a compositor that sets a hardware cursor will use it without any plane assignment `advise` could have made. | `vc4_plane.c:2991-2992` | read from source |
| C5 | The xcheck format has the type: `tools/liftoff-crosscheck/src/xcheck.rs:907` parses `kind=cursor` and `:1238` writes it back. So a `kind=cursor` line is expressible today; what is missing is the plane **id**, which the 2026-11-28 record does not name (S8 of the plane-count note says the cursor has the highest plane id of its group, but no id was recorded). | `xcheck.rs:905-907`, `:1236-1238` | read from source |

The practical consequence is a Weston-versus-`advise` difference, not a refusal: a compositor
with a hardware cursor uses a plane `advise` cannot see, and the model's zpos ordering has no
cursor to place above the overlays.

## 8. Which gaps could make `TEST_ONLY` refuse advice built from the current xcheck

`XC` as merged carries `scaling=none`, `max_source=none`, `full_output=0`, no `group` line, only
`0x0` modifiers, and no cursor plane. Six scenes were run through the kernel's `TEST_ONLY` on
2026-12-20 and **all six accepted the advice at its first check** — `advise_refusals=-` in every
scene ([`wp5-trial-rpi5-testonly-2026-12-20.md`](wp5-trial-rpi5-testonly-2026-12-20.md), observed
2026-12-20). So nothing below bit in that run. The table says what each gap *could* do, in the
direction it works.

| # | Gap in `XC` | Kernel rule that binds | errno the kernel returns | Direction | xcheck line that would express it |
|---|---|---|---|---|---|
| G1 | `scaling=none` on all 16 planes | none — the driver accepts any ratio up to the TPZ cap (SC2, SC3) | n/a | **Over-conservative**: the model refuses a scaled layer the kernel takes. This is what happened to `video-nv12`, which was composed instead of placed with `advise_blockers=1:Static(SCALING)` (observed 2026-12-20) | `scaling=up:<U>/down:<D>` on each plane line, e.g. `scaling=up:0xFFFFFFFF/down:0x1FFFFF`. `up` is effectively unbounded (PPF has no cap, SC6/SC2); `down` mirrors SC3's TPZ cap of 2097151/65536, so `0x1FFFFF` = 2097151 keeps the model just inside the kernel. The model has one pair per plane and no notion of PPF versus TPZ, so it can state the outer bound only |
| G2 | `max_source=none` | the framebuffer size, bounded by `mode_config.max_width/height` = 8192 (SC8) | `-EINVAL` from the core's framebuffer check | Over-conservative in principle; unreachable at trial buffer sizes | `max_source=8192x8192` on each plane line |
| G3 | no LBM budget | 64 handles (LB4) and a 1024-word pool (LB5); a multi-plane YUV needs one even at 1:1 (LB3) | `-ENOSPC` ("Out of lbm_handles") or `drm_mm`'s errno ("Failed to allocate LBM entry") | **Under-conservative**: the model can place more planes than the pool holds. With 16 planes the handle limit is out of reach (16 < 64); the 1024-word pool is the reachable half, and a scene of many small vertically scaled planes could exhaust it | `group consumers=scaled_v,yuv planes=<the 16 plane ids> capacity=64`. `scaled_v` covers an RGB plane with vertical scaling (LB2), `yuv` covers every multi-plane YUV (LB3). The pool-bytes half is not expressible: a group counts consumers, not words |
| G4 | no UPM budget | 32 handles, one per framebuffer plane (LB6), and 262144 bytes (LB8) | `-ENOSPC` ("Out of upm_handles", `drm_dbg` only — LB7) or `drm_mm`'s errno | **Under-conservative**, and the closest one to biting: 16 NV12 planes would ask for exactly 32 handles, and 16 3-plane buffers would ask for 48 | `group consumers=any planes=<the 16 plane ids> capacity=32`. This is an **approximation**: the model counts planes, the kernel counts framebuffer planes, so the line is exact only for single-plane buffers and under-counts NV12 by half and 3-plane YUV by a third |
| G5 | no dlist budget | 4064 dwords in the one pool all channels share (D3), 9 per unscaled RGB plane (D4, D5) | `drm_mm`'s errno ("Failed to allocate DLIST entry") | Not reachable: ~450 planes fit, the cut view has 16 | none. No xcheck line expresses dwords; a `group consumers=any capacity=N` would be a plane-count proxy, not a budget, and D5 says it is not needed |
| G6 | no `SAND128`/`SAND256` modifier, and no `P030` | NV12/NV21 take SAND128/SAND256 (M4); P030 takes SAND128 (M5) | n/a | **Over-conservative**: the model refuses a SAND buffer the kernel would take. It cannot cause a kernel refusal | `format NV12 0x0700000000000004` and `format NV12 0x0700000000000005` per plane (the M11 values for `SAND128_COL_HEIGHT(0)` and `SAND256_COL_HEIGHT(0)`), plus `format P030 0x0700000000000004` for the SAND128 case. Note `MAX_FORMATS` is 32 and the file is already full, so adding modifiers means replacing formats, not appending |
| G7 | no `kind=cursor` plane | one per CRTC, own CRTC only, mutable zpos 1..17 (C1, C3) | n/a | Not a refusal. A Weston-versus-`advise` difference: the compositor's hardware cursor is a plane the model cannot see | `plane <id> kind=cursor outputs=0x1 zpos=1..17 zpos_now=17 ...` — but `<id>` is not in the 2026-11-28 record and needs one more probe or a debugfs plane dump (C5) |
| G8 | the 13 formats outside the 32-entry cut view (M8) | all `LINEAR` only (M6), except the SAND rules of M4/M5 which none of them has | n/a | Over-conservative, and only for `P010`/`P012`/`P016`/`S010`/`S012`/`S016` if a scene used one | none available: `MAX_FORMATS` is 32 and the file is full. This gap can only be closed by a later item that re-picks which 32 formats the file carries |

Two of these (G3, G4) are the ones the plan calls findings for the engine's capability data: a
plane `advise` assigns and the kernel refuses for LBM or UPM reasons. On this board they need a
scene with 16 planes on one CRTC, or one with large NV12 buffers, to reach; the six merged scenes
do not (observed 2026-12-20, all accepted). G1 and G6 push the other way and show up as advice
that composes when the kernel would have placed, which the plan reports rather than grades.

## 9. Not covered

- No board was touched, so nothing here is measured. The pool sizes of §4.1 are constants in the
  driver; the `SCALER6_LBM_SIZE` and `SCALER_UBM_SIZE` registers the driver does **not** read were
  not read on a board either.
- `vc4_crtc.c`, `vc4_hdmi.c` and `vc4_gem.c` were not read. The pixelvalve, HDMI and GEM paths
  could refuse for reasons outside this note.
- The HVS4/HVS5 paths (`vc4_plane_mode_set`, `__vc4_lbm_size`) were not read; BCM2712 is
  `VC4_GEN_6_C`.
- The order of the `IN_FORMATS` blob is not derived here. `XC` says its 32 entries are the first 32
  linear pairs the 2026-11-28 probe printed; this note counts 45 table entries (M8) but does not
  re-derive the probe's ordering, and `P030` is absent from `XC` although M5 says the driver
  advertises it.
- Which of pv0 and pv1 output 94 is, as the scenes note says, not recorded.
- The two Weston notes of [`wp5-trial-source-notes.md`](wp5-trial-source-notes.md) §5 are still
  "none yet"; this note is about the kernel side only.