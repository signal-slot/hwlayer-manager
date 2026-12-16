# AM62P DSS registers read from the `tidss` source: fields, offsets and expected values for the regdump board run, 2026-12-16

This page is a host-only source study, written on 2026-12-16. **Nothing on it was seen on hardware.** No board or device was used. It gives the board item of plan #464 (DSS register dumps during the overlay-only, scaling and two-plane holds) what it should expect to read, so that it can compare its own board readings against it. Each cell below carries one of two tags:

- **read from source**: read in the kernel files named in §0, with `file:line` where it helps.
- **inferred**: arithmetic on what was read, kernel general knowledge not read in these trees, or a premise taken from an earlier repository page (named in the cell).

The page makes no timing or hardware claim. What the silicon does with a value is not covered here, because the AM62P TRM was not read. It is not milestone evidence and makes no M3 claim.

It adds to these pages and does not repeat them: [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) (IRQ registers, the scaling formulas), [`am62p-dss-limits-source.md`](am62p-dss-limits-source.md) (plane and scaling limits) and [`scripts/am62p-dss-regdump-README.md`](../scripts/am62p-dss-regdump-README.md) (bases, offsets, plane naming). The 2026-12-15 board pages whose `REGDUMP SKIP` gaps this page prepares for are [`am62p-tidss-overlay-only-2026-12-15.md`](am62p-tidss-overlay-only-2026-12-15.md) §6, [`am62p-tidss-extreme-scaling-2026-12-15.md`](am62p-tidss-extreme-scaling-2026-12-15.md) §7.2 and [`am62p-tidss-rebind-2026-12-15.md`](am62p-tidss-rebind-2026-12-15.md). None of those pages, and neither `scripts/am62p-dss-regdump.sh` nor `scripts/am62p-dss-regs.py`, was edited.

## 0. Trees read

| Short name | Tree | Ref | Commit | Why |
| --- | --- | --- | --- | --- |
| **TDX** | Toradex `linux-toradex`, branch `toradex_ti-linux-6.6.y` | merge of tag `v6.6.138` | `81fb03d3794671a801d80fa78adfe4fb108af5a8` (committer date 2026-05-08) | The kernel line of the board's Torizon image, which reports `6.6.138-7.6.1`. This is the same commit [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) §0 matched to that version string. That the Torizon kernel is built from exactly this commit is **inferred**, as on that page. Only TDX has the AM62P feature tables (`dispc_am62p51_feats`, `dispc_am62p52_feats`). **All line numbers below are TDX unless marked ML.** |
| **ML** | Linux `torvalds/linux`, `master` | `v7.4-rc7` plus the merge of `drm-fixes-2026-12-16` (Makefile `7.4.0-rc7`) | `d74658b96e25068f71203c4be3d2c2c827f8b10c` (committer date 2026-12-15) | The upstream reference the item asked for. It has **no** AM62P compatible and no AM62P feature table (`tidss_drv.c:244-249` lists k2g, am625, am62a7, am62l, am65x, j721e). The AM62A7 table (`tidss_dispc.c:359-414`) and the AM625 table (`:303-357`) have the same `.scaling` values as TDX's AM62P tables. |

Only `drivers/gpu/drm/tidss/` was checked out, by sparse, blob-less clones into the machine's dependency cache. No kernel code was copied into this repository; only identifiers and short numbers are quoted.

**ML against TDX** (read from source, by `diff` of the function bodies): `dispc_vid_calc_scaling`, `dispc_vid_set_scaling`, `pixinc`, `dispc_plane_check` and `dispc_plane_setup` have the same logic in both trees. ML replaces the bit numbers with named `*_MASK` macros and reads `vid_info[].is_lite` instead of `vid_lite[]`, and its `dispc_plane_setup` gets the address from `drm_fb_dma_get_gem_addr` instead of a local helper. `tidss_scale_coefs.c` is byte-identical. So every expected value in §3 is the same under both trees.

## 1. Which DSS, video port and pipes the board uses

| Item | Value | Tag |
| --- | --- | --- |
| AM62P feature tables | `dispc_am62p51_feats` (`tidss_dispc.c:391-438`, DSS0) and `dispc_am62p52_feats` (`:440-487`, DSS1). They differ only in `.subrev` and `.vp_bus_type` (DSS0 `{ INTERNAL, DPI }`, DSS1 `{ INTERNAL, INTERNAL }`). Compatibles at `tidss_drv.c:383-384` | read from source |
| Planes per instance | `.num_planes = 2`, `.vid_name = { "vid", "vidl1" }` (hw plane 0 = `vid`, 1 = `vidl1`), `.vid_lite = { false, true, }`, `.vid_order = { 1, 0 }` (`:434-437`) | read from source |
| Primary and overlay | With one CRTC, `tidss_kms.c:188-198` (`hw_plane_id` at `:192`) creates the primary from `vid_order[0]` = hw plane 1 (`vidl1`, lite), and `:225-234` (`:227`) creates the overlay from `vid_order[1]` = hw plane 0 (`vid`, full, can scale) | read from source |
| DRM plane 31 / 41 | 31 = primary = `vidl1` = regdump `VID0`. 41 = overlay = `vid` = regdump `VID1`. The plane types come from the 2026-12-15 `props` files. The mapping to hw planes follows from the row above | inferred |
| Instance and port in use | The second DSS instance (`dispc_am62p52_feats`), second video port (`hw_videoport` 1 = `vp2`/`ovr2` = regdump `VP1`/`OVR1`). This is a premise taken from [`m3-03-am62p-report-2026-12-11.md`](m3-03-am62p-report-2026-12-11.md) (its `/proc/iomem` and register reading). So the dump must override the seven `DSS_BASE_*` variables with the second instance's regions, as that page did. The default bases are DSS0's | inferred |
| Scaling limits, both AM62P tables (`:397-413`) | `in_width_max_5tap_rgb = 1280`, `in_width_max_3tap_rgb = 2560`, `in_width_max_5tap_yuv = 2560`, `in_width_max_3tap_yuv = 4096`, `upscale_limit = 16`, `downscale_limit_5tap = 4`, `downscale_limit_3tap = 2`, `xinc_max = 32` (the table's comment says this is because `PIXEL_INC` is at most 255 and equals `1 + (xinc-1)*bpp`). The four `in_width_max_*` values are the line-buffer width limits the driver enforces. ML AM62A7 and AM625: the same numbers | read from source |

## 2. Register and field table

Offsets are relative to the block `tidss` maps for each region (`vid`/`vidl1`, `ovr1`/`ovr2`, `vp1`/`vp2`, `common`), as `tidss_dispc_regs.h` defines them. For the absolute bases, see the regdump README. This page adds none.

"Covered at `52cc6d8c`" means the regdump script on `main` at this page's base commit prints the register. Plan item regdump-fallback is adding the scaling and default-colour registers. Their output labels are that item's choice and are not assumed here.

### 2.1 VID block (one per pipe; `dispc_vid_write`/`VID_REG_FLD_MOD`)

| Register | Offset | Fields `tidss` writes (bits) | Written by | Covered at `52cc6d8c` | Tag |
| --- | --- | --- | --- | --- | --- |
| `DISPC_VID_ATTRIBUTES` | `0x20` (TDX `tidss_dispc_regs.h:104`; ML `:118`) | `ENABLE` 0; `FORMAT` 6:1 (DSS code from `dispc_color_formats[]`: XRGB8888 = `0x27`, ARGB8888 = `0x7`); `HRESIZEENABLE` 7; `VRESIZEENABLE` 8; `COLORCONVENABLE` 9 (CSC, YUV only); `BUFPRELOAD` 19 (cleared once at init); `VERTICALTAPS` 21 (1 = 5 taps, 0 = 3 taps); `PREMULTIPLYALPHA` 28. Mask names from ML `tidss_dispc_regs.h:119-126` | `dispc_plane_enable` `:2323-2326`; `dispc_plane_set_pixel_format` `:2130-2145`; `dispc_vid_set_scaling` `:2035-2049`; `dispc_vid_csc_enable` `:1777-1781`; `dispc_k3_plane_init` `:2442-2444`; blend mode in `dispc_plane_setup` `:2315-2320` | yes (`VIDn ATTRIBUTES`) | read from source |
| `DISPC_VID_ATTRIBUTES`: other bits | — | not written by `tidss`. They keep their reset value or whatever an earlier owner wrote | — | — | inferred |
| `DISPC_VID_PICTURE_SIZE` | `0x20c` (`:143`; ML `:176`) | `MEMSIZEX` 11:0 = `in_w - 1`, `MEMSIZEY` 27:16 = `in_h - 1`, the size **after** decimation (ML masks `:177-178`) | `dispc_plane_setup` `:2260-2261`, every plane, lite too | no | read from source |
| `DISPC_VID_SIZE` | `0x220` (`:148`; ML `:184`) | `SIZEX` 11:0 = `crtc_w - 1`, `SIZEY` 27:16 = `crtc_h - 1` (ML `:185-186`) | `dispc_plane_setup` `:2296-2299`, **non-lite pipes only** (never written for `vidl1`) | yes (`VIDn SIZE`) | read from source |
| `DISPC_VID_FIRH` | `0x5c` (`:114`; ML `:142`) | the whole word = `fir_xinc` = `0x200000 * in_w / crtc_w` (`dispc_calc_fir_inc` `:1785-1788`) | `dispc_vid_set_scaling` `:2068-2069`, only when `scale_x` | no | read from source |
| `DISPC_VID_FIRV` | `0x64` (`:116`; ML `:144`) | `fir_yinc` = `0x200000 * in_h / crtc_h` | `:2075-2076`, only when `scale_y` | no | read from source |
| `DISPC_VID_FIRH2` / `DISPC_VID_FIRV2` | `0x60` / `0x68` (`:115`, `:117`) | chroma increments `fir_xinc_uv` / `fir_yinc_uv` | `:2051-2065`, **YUV formats only**. Not written in any case of §3 (all XR24/AR24) | no | read from source |
| `DISPC_VID_PIXEL_INC` | `0x210` (`:144`; ML `:180`) | `pixinc(xinc, cpp)` = `1 + (xinc-1)*cpp` (`pixinc` `:2156-2167`; YUYV/UYVY use `cpp*2`) | `dispc_plane_setup` `:2263-2269`, every plane | no | read from source |
| `DISPC_VID_ROW_INC` | `0x21c` (`:147`; ML `:183`) | `pixinc(1 + yinc*fb_width - xinc*in_w, cpp)`, with `fb_width = pitches[0] / cpp` | `:2271-2274`, every plane | no | read from source |
| `DISPC_VID_GLOBAL_ALPHA` | `0x1fc` (`:139`) | 7:0 = `alpha >> 8` | `:2312-2313` | yes | read from source |
| FIR coefficient banks `DISPC_VID_FIR_COEF_H0`/`H12`/`V0`/`V12` (+`_C`) | `0x6c`, `0xb4`, `0x134`, `0x17c` (+ chroma `0x90`, `0xf4`, `0x158`, `0x1bc`) (`:119-137`) | 9 `c0` words and 16 `c1`/`c2` words per bank, from the table `tidss_get_scale_coefs` picks | `dispc_vid_write_fir_coefs` `:1797-1843`, only for a scaled axis | no (optional: one word, e.g. `H0` phase 0, is enough to tell two tables apart; compare it with the named table in `tidss_scale_coefs.c`) | read from source |

### 2.2 OVR block (one per video port; `dispc_ovr_write`/`OVR_REG_FLD_MOD`)

| Register | Offset | Fields | Written by | Covered at `52cc6d8c` | Tag |
| --- | --- | --- | --- | --- | --- |
| `DISPC_OVR_ATTRIBUTES(n)` | `0x20 + 4*n`, layers n = 0, 1 (`:175`; ML `:214`) | `ENABLE` 0; `CHANNELIN` 4:1 = the **hw plane id** (0 = `vid`, 1 = `vidl1`); `POSX` 17:6 = `crtc_x`; `POSY` 30:19 = `crtc_y` (ML `:215-218`). The register index `n` is the overlay layer = the plane's `normalized_zpos` | `dispc_am65x_ovr_set_plane` `:1500-1510` (AM62P51/52 are routed there, `:1524-1548`); `dispc_ovr_enable_layer` `:1550-1557`; the layer loop `tidss_crtc_position_planes` (`tidss_crtc.c:128-169`) | yes (`OVRn.Lk ATTRIBUTES`) | read from source |
| Layer loop condition | The loop runs only on a modeset, a `zpos` change, or `plane_pos_changed`. `tidss_kms.c:71-82` sets the last when a visible plane is new on the CRTC or moved. For a layer with no visible plane, it writes only `ENABLE = 0`, and `CHANNELIN`/`POSX`/`POSY` keep their last value | — | `tidss_crtc.c:138-140`, `:158-167` | — | read from source |
| `DISPC_OVR_DEFAULT_COLOR` | `0x8` (`:169`; ML `:208`) | low 32 bits of the ARGB12121212 colour (R 35:24, G 23:12, B 11:0 of the 48-bit value) | `dispc_vp_set_default_color` `:1330-1341` (conversion `argb8888_to_argb12121212` `:1314-1328`) with colour **0**, from `dispc_vp_setup` `:2948-2953`. That is called on every non-modeset flush (`tidss_crtc.c:202`) and on CRTC enable (`:283`) | no | read from source |
| `DISPC_OVR_DEFAULT_COLOR2` | `0xc` (`:170`; ML `:209`) | bits 47:32 of the same value (A and the top of R), masked to 16 bits | same | no | read from source |

### 2.3 VP block and common region

| Register | Offset | Fields | Covered at `52cc6d8c` | Tag |
| --- | --- | --- | --- | --- |
| `DISPC_VP_CONTROL` | VP block `0x4` (`:180`) | GO 5, ENABLE 0 (see the regdump README) | yes | read from source |
| `DISPC_VP_SIZE_SCREEN` | VP block `0x50` (`:192`) | 11:0 and 27:16 | yes | read from source |
| `DISPC_VP_IRQSTATUS(n)` | **common** block `0x7c + 4*n` (`tidss_dispc_regs.h:68`; `tidss_am65x_common_regs[DISPC_VP_IRQSTATUS_OFF] = 0x7c`, `tidss_dispc.c:124`; ML `:127`) | bit 0 FRAMEDONE, 1 VSYNC_EVEN, 2 VSYNC_ODD, **4 SYNC_LOST** (`dispc_vp_irq_from_raw` `:668-682`, bit 4 at `:678-679`; ML `:623-624`). For the board's port n = 1: common `0x80` | yes (`VPn IRQSTATUS`) | read from source |
| `DISPC_VID_IRQSTATUS(m)` | common `0x58 + 4*m` (`:122`) | bit 0 = FIFO underflow of hw plane m (see [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) §3) | no (not required by this plan; listed because it is the only underflow bit) | read from source |

## 3. How `tidss` turns src/dst into register values

### 3.1 The functions

- **`tidss_plane_atomic_check`** (`tidss_plane.c:30-114`) calls `drm_atomic_helper_check_plane_state` with `min_scale = 0` and `max_scale = INT_MAX` (no core scale limit), then **`dispc_plane_check`** (`tidss_dispc.c:2169-2206`). That function refuses any size change on a lite plane (`:2191-2199`) and otherwise runs **`dispc_vid_calc_scaling`** (`:1866-2028`). A non-zero return is `-EINVAL` at atomic check, which a `TEST_ONLY` commit would show. **read from source**
- At commit, **`tidss_plane_atomic_update`** (`tidss_plane.c:116-136`) calls **`dispc_plane_setup`** (`tidss_dispc.c:2240-2321`). That runs `dispc_vid_calc_scaling` again, ignores its return, and writes `PICTURE_SIZE`, `PIXEL_INC` and `ROW_INC`. For a non-lite pipe it also writes `SIZE` and calls **`dispc_vid_set_scaling`** (`:2030-2080`). **`dispc_plane_enable`** (`:2323-2326`) sets or clears `ATTRIBUTES` bit 0 from `tidss_plane_atomic_enable`/`_disable` (`tidss_plane.c:138-160`). **read from source**
- **`tidss_crtc_atomic_flush`** (`tidss_crtc.c:171-218`) calls `dispc_vp_setup` (default colour 0), then `tidss_crtc_position_planes` (OVR layers), then the GO bit. **read from source**

### 3.2 `dispc_vid_calc_scaling` step by step (read from source, `tidss_dispc.c:1866-2028`)

1. `in_w = src_w`, `in_h = src_h`, `xinc = yinc = 1`. `scale_x = (in_w != crtc_w)`, `scale_y = (in_h != crtc_h)`. YUV formats force `scale_x` (and NV12 also `scale_y`). If neither axis scales, or the plane is lite, it returns here: no tap choice and no FIR values (`:1878-1904`).
2. **Tap choice from the source width only, before decimation** (`:1906-1914`). If `in_w > in_width_max_5tap` (1280 for RGB), the result is `five_taps = false`, `in_width_max = 2560` and `downscale_limit = 2`. Otherwise it is `five_taps = true`, `in_width_max = 1280` and `downscale_limit = 4`.
3. Horizontal (`:1916-1965`): `fir_xinc = dispc_calc_fir_inc(in_w, crtc_w)`. The commit is **refused** if `fir_xinc < dispc_calc_fir_inc(1, 16)` = `0x20000` (upscale above 16). If `fir_xinc >= dispc_calc_fir_inc(downscale_limit, 1)` (`0x800000` for 5 taps, `0x400000` for 3 taps), then `xinc = DIV_ROUND_UP(DIV_ROUND_UP(in_w, crtc_w), downscale_limit)`. The commit is **refused** if `xinc > 32`; otherwise `in_w = src_w / xinc`. Next, `while (in_w > in_width_max) xinc++`, and the commit is **refused** again if `xinc > 32`. Finally `fir_xinc` is recomputed from the decimated `in_w`.
4. Vertical (`:1967-1987`): the same with `in_h`, `crtc_h` and the **same** `downscale_limit`, but **without** an `xinc_max`-style check on `yinc` and without a width loop.
5. Coefficients (`:2019-2025`): horizontal `tidss_get_scale_coefs(fir_xinc, true)`, so **always a 5-tap table**. Vertical `tidss_get_scale_coefs(fir_yinc, five_taps)`. `tidss_get_scale_coefs` (`tidss_scale_coefs.c:148-202`) computes `inc = firinc / 0x40000` (8 × in/out) and picks by range: `M32` 27-32, `M26` 23-26, `M22` 20-22, `M19` 17-19, `M16` 15-16, `M14` … `M9` one value each (14 … 9), `M8` 4-8, then `M11` for 3, `M16` for 2 and `M19` for 0-1 (the upscale sets, per the comment in that table). Each name has a `coef3_*` and a `coef5_*` table.
6. `dispc_vid_set_scaling` (`:2030-2080`) always writes `HRESIZEENABLE` = `scale_x` and `VRESIZEENABLE` = `scale_y`. When neither axis scales it **returns before** writing `VERTICALTAPS`, `FIRH`, `FIRV` or the coefficients, so those keep the values of the last scaled commit on that pipe. When only one axis scales, the other axis's `FIR*` register is likewise left as it was.

Consequences (**inferred**, arithmetic on the above):

- Largest upscale: exactly 16x passes (`fir_xinc == 0x20000` is not `<`). For a 25-wide source, `crtc_w = 401` is refused.
- Largest horizontal downscale: `downscale_limit * 32`, i.e. 128x for a source up to 1280 wide and 64x for a wider RGB source. A source wider than `2560 * 32` is refused whatever the ratio.
- Vertical downscale has no driver limit beyond the arithmetic. Whatever the hardware's `ROW_INC` range allows was not read.
- In a 1:1 commit the scaler bits 7 and 8 read 0, but `VERTICALTAPS`, `FIRH` and `FIRV` are **stale**: they show the last scaled commit on that pipe (or the reset value). A board reading must not take them as this commit's choice.

### 3.3 Inputs used below

| Input | Value | Tag |
| --- | --- | --- |
| Format, cpp | XR24 = `DRM_FORMAT_XRGB8888`, DSS code `0x27`; AR24 = `DRM_FORMAT_ARGB8888`, DSS code `0x7` (`tidss_dispc.c:2098`, `:2116`); `cpp = 4` for both | read from source |
| Source rectangle | the whole buffer, so `src = buffer size`, `src_x = src_y = 0` (the `plane_commit` doc comment, as the 2026-12-15 pages state) | inferred |
| `fb_width` | `pitches[0] / cpp` = the buffer width, taking the dumb-buffer pitch as `width * cpp` with no padding. `tidss` uses `DRM_GEM_DMA_DRIVER_OPS_VMAP` (`tidss_drv.c:134`), whose dumb-create helper was not read in these trees. If the pitch is padded, only `ROW_INC` changes | inferred |
| Blend mode | `Pre-multiplied` (enum 0), the DRM default and the value the 2026-12-15 `props` files list for plane 31. `plane_commit` sets it only when `blend=` is given, and none of these cases does. So `PREMULTIPLYALPHA` = 1 | inferred |
| `alpha` | 65535, so `GLOBAL_ALPHA` 7:0 = `0xff` | inferred |
| Layer order | With both planes visible, `zpos` 0 (31) and 1 (41) normalize to layers 0 and 1. With 31 off, 41 is the only plane on the CRTC and normalizes to layer 0 | inferred (DRM core `drm_atomic_normalize_zpos`, not read in these trees) |

## 4. Expected values per case

Cases and sizes are those of the 2026-12-15 pages: the overlay-only page §3.1 and §4-§5, and the extreme-scaling page §3.1 and §4-§6. The "plain two-plane reference" is the extreme-scaling page's 1:1 reference: primary 31 XR24 1024x600 at 0,0 under overlay 41 AR24 at 60,330, at 400x240, 200x120 and 100x60. All registers are on the board's video port (regdump `VP1`/`OVR1`) and DSS instance (§1).

**Every cell in §4 is inferred**: §3's source rules applied to the case's sizes, with the §3.3 inputs. "Stale" means the register is not written by this commit (§3.2 item 6). For `ATTRIBUTES` only the bits `tidss` writes are predicted. The mask of those bits is `0x102803ff` for the scaling pipe in a scaled commit and `0x100803ff` otherwise (bits 0-9, 19, 28, plus 21 when scaled). The value given is `register & mask`.

### 4.1 Atomic check: accepted or refused

| Case | Plane, format | src → dst | Taps | `xinc`, `yinc` | Check result | Margin to refusal |
| --- | --- | --- | --- | --- | --- | --- |
| A. Overlay-only 400x240 | 41 (`vid`) XR24; 31 off | 400x240 → 400x240 at 480,200 | none (no scaling) | 1, 1 | accepted | no scaling path; primary off is not checked by `tidss` ([`am62p-tidss-primary-off-source.md`](am62p-tidss-primary-off-source.md)) |
| B. Overlay-only full screen | 41 XR24; 31 off | 1024x600 → 1024x600 at 0,0 | none | 1, 1 | accepted | as A |
| C. 16x upscale | 41 AR24 over 31 XR24 1024x600 | 25x15 → 400x240 at 60,330 | 5 (25 ≤ 1280) | 1, 1 | accepted | `fir = 0x20000` on both axes, **exactly** the limit; 401 or 241 would be refused |
| D. 40x downscale | 41 AR24 over 31 | 8000x4800 → 200x120 at 60,330 | **3** (8000 > 1280) | **20, 20** | accepted | horizontal limit for this 3-tap source is 64x (`xinc` ≤ 32) |
| E. 64x downscale | 41 AR24 over 31 | 6400x3840 → 100x60 at 60,330 | **3** (6400 > 1280) | **32, 32** | accepted | `xinc = 32 = xinc_max`, **no margin**: 99 wide would be refused |
| F. Two-plane reference | 31 XR24 1024x600 at 0,0 + 41 AR24 1:1 | 400x240 / 200x120 / 100x60 at 60,330 | none | 1, 1 | accepted | — |

Case D corrects an earlier estimate. The extreme-scaling page §6 says "the 40x case would use `xinc = 10` or more", which carries the 5-tap worked example of the underflow page (a 1280-wide source). For the 8000-wide source actually used, the tap choice is made on 8000 (§3.2 step 2). That gives 3 taps, `downscale_limit = 2` and `xinc = ceil(40 / 2) = 20`. The decimated width 400 would fit 5 taps, but the choice is not revisited.

### 4.2 Plane 41 (`vid`, regdump `VID1`)

| Case | `ATTRIBUTES & mask` (bits) | `PICTURE_SIZE` | `SIZE` | `PIXEL_INC` | `ROW_INC` | `FIRH` | `FIRV` | Coefficient tables (H / V) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A | `0x1000004f` (EN 1, FORMAT `0x27`, H/V resize 0, CSC 0, PRELOAD 0, PREMULT 1; bit 21 stale) | `0x00ef018f` (400x240) | `0x00ef018f` | `1` | `1` | stale | stale | not written |
| B | `0x1000004f` | `0x025703ff` (1024x600) | `0x025703ff` | `1` | `1` | stale | stale | not written |
| C | `0x1020018f` (EN 1, FORMAT `0x7`, H 1, V 1, **VERTICALTAPS 1**, PREMULT 1) | `0x000e0018` (25x15) | `0x00ef018f` (400x240) | `1` | `1` | `0x00020000` (1/16) | `0x00020000` | `inc` 0 → `M19`: `coef5_m19` / `coef5_m19` |
| D | `0x1000018f` (H 1, V 1, **VERTICALTAPS 0**) | `0x00ef018f` (decimated 400x240) | `0x007700c7` (200x120) | `77` (`0x4d`) | `608001` (`0x00094701`) | `0x00400000` (2.0) | `0x00400000` | `inc` 16 → `M16`: `coef5_m16` / `coef3_m16` |
| E | `0x1000018f` (H 1, V 1, **VERTICALTAPS 0**) | `0x007700c7` (decimated 200x120) | `0x003b0063` (100x60) | `125` (`0x7d`) | `793601` (`0x000c1c01`) | `0x00400000` | `0x00400000` | `M16`: `coef5_m16` / `coef3_m16` |
| F 400x240 | `0x1000000f` (FORMAT `0x7`, no resize; bit 21 stale) | `0x00ef018f` | `0x00ef018f` | `1` | `1` | stale | stale | not written |
| F 200x120 | `0x1000000f` | `0x007700c7` | `0x007700c7` | `1` | `1` | stale | stale | not written |
| F 100x60 | `0x1000000f` | `0x003b0063` | `0x003b0063` | `1` | `1` | stale | stale | not written |

`FIRH2`/`FIRV2` are not written in any case (RGB only). `GLOBAL_ALPHA` is `0x000000ff` in every case where 41 is on. In cases D and E the decimation leaves a remaining FIR ratio of exactly 2.0 (`0x400000`) on both axes, which is the 3-tap `downscale_limit`. The arithmetic for D, as an example: `PIXEL_INC = 1 + (20-1)*4 = 77`, `ROW_INC = pixinc(1 + 20*8000 - 20*400, 4) = 1 + 152000*4 = 608001`.

### 4.3 Plane 31 (`vidl1`, lite, regdump `VID0`)

| Case | `ATTRIBUTES` bit 0 | Other `ATTRIBUTES` bits written | `PICTURE_SIZE`, `PIXEL_INC`, `ROW_INC` | `SIZE`, `FIR*`, bits 7/8/21 |
| --- | --- | --- | --- | --- |
| A, B (31 off) | **0** (`tidss_plane_atomic_disable` → `dispc_plane_enable(false)`) | none in this commit; FORMAT etc. keep the previous buffer's values | stale (previous buffer) | never written for a lite pipe |
| C, D, E, F (31 XR24 1024x600 at 0,0) | 1 | FORMAT `0x27`, CSC 0, PREMULT 1: `ATTRIBUTES & 0x100803ff` = `0x1000004f`. Bits 7/8 are not written for a lite pipe (`dispc_vid_set_scaling` is not called) | `0x025703ff`, `1`, `1` | not written |

### 4.4 Overlay manager (regdump `OVR1`) and default colour

`ATTRIBUTES` values are given for the four written fields (bits 0, 4:1, 17:6, 30:19). The mask is `0x7ffbffdf`.

| Case | `OVR ATTRIBUTES(0)` | `OVR ATTRIBUTES(1)` | `DEFAULT_COLOR` | `DEFAULT_COLOR2` |
| --- | --- | --- | --- | --- |
| A | `0x06407801`: EN 1, CHANNELIN 0 (`vid`), POSX 480, POSY 200 | EN **0**; CHANNELIN/POSX/POSY stale | `0x00000000` | `0x00000000` |
| B | `0x00000001`: EN 1, CHANNELIN 0, POSX 0, POSY 0 | EN **0**; rest stale | `0x00000000` | `0x00000000` |
| C, D, E, F | `0x00000003`: EN 1, CHANNELIN 1 (`vidl1`), POSX 0, POSY 0 | `0x0a500f01`: EN 1, CHANNELIN 0 (`vid`), POSX 60, POSY 330 | `0x00000000` | `0x00000000` |

In A and B the whole panel outside overlay 41 can only come from the default colour, because no other layer is enabled. Reading `DEFAULT_COLOR = DEFAULT_COLOR2 = 0` together with `OVR ATTRIBUTES(1)` EN 0 and `VID0 ATTRIBUTES` bit 0 = 0 is the register-level form of the overlay-only page's "black is the default colour" inference. `dispc_vp_setup` rewrites the colour on every flush, so 0 is expected in every case, including the two-plane ones.

### 4.5 `VP_IRQSTATUS` (regdump `VP1 IRQSTATUS`, common `0x80`)

| Case | Expected | Tag |
| --- | --- | --- |
| all | **bit 4 (SYNC_LOST) = 0** if no sync loss happened since the driver's last clear. FRAMEDONE (bit 0) and VSYNC (bits 1, 2) may show as set or clear depending on when the read falls relative to the IRQ handler. The handler reads and clears the status on every interrupt (`dispc_k3_read_and_clear_irqstatus`, see the regdump README), so a set bit means "since the last interrupt", not "during the hold" | inferred |
| all | A set bit 4 would normally be accompanied by a `CRTC%u SYNC LOST` line in `dmesg` (ratelimited), because `tidss` enables that interrupt. The 2026-12-15 pages saw none | inferred (from [`am62p-tidss-underflow-source.md`](am62p-tidss-underflow-source.md) §2 and §5) |

## 5. Notes for reading a dump

- **Stale fields are expected.** In 1:1 commits (A, B, F), `FIRH`, `FIRV` and `VERTICALTAPS` keep the last scaled commit's values. If the board run does F after D or E, it should read `FIRH = FIRV = 0x00400000` and bit 21 = 0 there, and that says nothing about F. **inferred**
- **Order of planes in the regdump.** `VID0` = `vidl1` = plane 31, `VID1` = `vid` = plane 41, and `CHANNELIN` uses the tidss numbering (0 = `vid`). See the regdump README. **read from source**
- **Shadow versus active copy.** Whether a read after GO returns the programmed (shadow) value or the active one is not settled ([`am62p-dss-gobit-source.md`](am62p-dss-gobit-source.md)). During a hold, both should be equal. **inferred**
- **A refused commit leaves no trace in the registers.** A refused commit does not reach `dispc_plane_setup`, so the dump shows the previous commit. None of the six cases is expected to be refused (§4.1). **read from source** (atomic check precedes commit) / **inferred** (for these cases)
- **What would disprove the source reading.** Any of these on the board points to a kernel that differs from TDX `81fb03d3`: `VERTICALTAPS = 1` in D or E, `xinc ≠ 20` in D (`PIXEL_INC ≠ 77`), `DEFAULT_COLOR ≠ 0`, or `CHANNELIN = 1` for plane 41. A `ROW_INC` that differs only in D/E/C, with everything else equal, points instead to a padded pitch (§3.3). **inferred**

## 6. Not covered

- The AM62P TRM: field widths beyond the ML masks, reset values, the meaning of the bits `tidss` does not write, and whether the hardware latches `FIR*` only when resize is enabled.
- The coefficient values themselves (only the table names are given). Neither tree's `tidss_scale_coefs.c` is quoted.
- `DISPC_VID_IRQSTATUS` (plane underflow) expectations beyond "bit 0 = 0 if no underflow".
- The DRM core helpers (`drm_atomic_normalize_zpos`, dumb-buffer pitch, plane state reset), which were not read in these trees. The cells that depend on them are tagged inferred.
