# Expected TEST_ONLY verdicts on vc4/HVS6 (BCM2712), from source

Written 2026-11-29 for item expect-bcm2712 of plan 490. **A prediction from kernel source. Nothing was run, no board was used, and no hardware claim is made.** The Raspberry Pi 5 board run (item board-rpi5) triages its results against this note. Every verdict below is a source expectation until that run says otherwise.

## 0. Provenance and tags

- **Pin P18**: `raspberrypi/linux`, branch `rpi-6.18.y`, commit `16ae2649dcfadf9d81445b1177a3191efa3cb82e`, `drivers/gpu/drm/vc4/`. Every driver rule below is at P18 unless it says P12.
- **Pin P12**: same repository, branch `rpi-6.12.y`, commit `8f5f2e15840330091c7116b2ef9454108d4bc423`. Used only where 6.12 differs.
- The Pi 5 ran `6.18.50+rpt-rpi-2712` on 2026-11-28 (observed, `docs/vc4-hvs-session-summary-2026-11-29.md`). Whether that build carries every commit of P18 is **not known**: `docs/vc4-rk-kernel-compare.md` row R1 says the TPZ overflow check probably came after the package date. Rules that depend on it are marked.
- **Existing notes** read `vc4_plane.c`, `vc4_hvs.c`, `vc4_regs.h` and `vc4_drv.h` as raw files at P18, so their line numbers are exact; where a note says its numbers are hand-counted (`vc4_plane.c` in `vc4-hvs-lbm-upm-source.md`, `vc4_crtc.c` and `vc4_kms.c` in `vc4-hvs-props-source.md`) I repeat that with `~`. Driver rows cite those notes.
- **New source reads in this revision (DRM core).** No earlier note read the DRM core. I read it now from local clones. The fetch of the P18 core files over the network was not permitted in this session, and the P18 clone is sparse (only `vc4_crtc.c` and `vc4_kms.c` of the driver), so the core is pinned as follows, and each core row names which pin it uses:
  - **C18**: the local mainline tree labelled `v6.18` (`linux-v6.18` in the dependency cache): `drivers/gpu/drm/drm_atomic.c`, `drm_atomic_helper.c`, `drm_atomic_uapi.c`. The clone does not record a commit id I could read, so the cite is "tag v6.18, file:line". The line numbers are the ones I read there.
  - **C12**: `raspberrypi/linux` `rpi-6.12.y` at P12 `8f5f2e15840330091c7116b2ef9454108d4bc423`: `drivers/gpu/drm/drm_blend.c`, `drm_property.c`, `drm_plane.c`, `drm_rect.c`. These four are not in the local v6.18 tree and not in the sparse P18 clone, so these three are read at the 6.12 pin only. They are old, small, generic files; a difference at 6.18 is possible and is not excluded (gap G1 now covers only this).
  - **K18**: `vc4_kms.c` at P18 in the sparse clone (`rpi-linux-6.18`): `vc4_kms.c:1216` sets `dev->mode_config.normalize_zpos = true`. At P12 it is `vc4_kms.c:1185` (copy `vc4-src/rpi-vc4_kms.c`).
  - **D12**: `vc4_plane.c` at P12 (copy `vc4-src/rpi-vc4_plane.c`, pin 8f5f2e15), used only for the absence searches of rows O4 and N4. The P18 `vc4_plane.c` was not available to search.
- Tags: **read from source** (file:line and commit or pin named) · **inferred** · **observed** (only to compare, date given; observed rows are not new evidence here). A core row is "read from source" at C18 or C12 only; whether the running 6.18.50 build has the same core code is inferred.
- Sources used, all at P18 unless stated: `docs/bcm2712-plane-count-source.md` (BP), `docs/vc4-hvs-props-source.md` (PR), `docs/vc4-scale-limits-source.md` (SL), `docs/vc4-hvs-scaling-source.md` (SC), `docs/vc4-hvs-lbm-upm-source.md` (LU), `docs/vc4-hvs-format-source.md` (FM), `docs/vc4-formats-source.md`, `docs/vc4-hvs-dlist-source.md` (DL), `docs/bcm2712-dlist-limits-source.md` (DX, P18 via DL and P12 8f5f2e15), `docs/vc4-transform-source.md`, `docs/vc4-mainline-source.md`, `docs/hvs-backend-design.md`, `docs/vc4-hvs-session-rpi5-scale-2026-11-28.md` (S5), `docs/vc4-hvs-session-summary-2026-11-29.md`.
- Model: `tools/liftoff-crosscheck/src/model.rs` and `notes/model-rules.md`, at tip `7306ed7`.

## 1. Where a verdict comes from

Under `DRM_MODE_ATOMIC_TEST_ONLY` the kernel runs property validation (DRM core), `drm_atomic_helper_check_plane_state` through `vc4_plane_setup_clipping_and_scaling`, `vc4_plane_atomic_check` (mode set, LBM, UPM) and `vc4_hvs_atomic_check` (dlist block). Nothing is written to hardware. The driver-side checks that can fail are therefore the whole vc4 contribution. read from source (`vc4_plane.c:593-621` setup; `:2452-2494` atomic_check; `vc4_hvs.c` `vc4_hvs_atomic_check`; SL §1, LU §4, DX §2).

Memory bandwidth and the HVS clock are not checked at TEST_ONLY on gen 5 and gen 6 (`docs/hvs-backend-design.md` row "Memory bandwidth and HVS clock", source; inferred). A verdict of "accept" therefore does not mean the frame can be shown.

## 2. Rules the vc4 driver applies, as they matter for a layer set

### 2.1 Plane count per CRTC

| # | Expectation | Tag | Where (P18) |
|---|---|---|---|
| P1 | The driver creates 56 planes: 4 primaries, 16 overlays shared by the non-TXP CRTCs, 32 overlays for the first TXP CRTC, 4 cursors (one per CRTC). | read from source | BP §1 S2, S4-S8; `vc4_plane.c:2924-3000` (PR §2) |
| P2 | A pixelvalve CRTC that drives HDMI reaches 18 planes: its primary, the 16 shared overlays, its cursor. The TXP CRTC reaches 34. | inferred (arithmetic on P1; BP §2) | BP §2 |
| P3 | There is **no constant that caps planes per CRTC or per commit**. The real bounds are UPM bytes and handles, LBM units and handles, and dlist space. | read from source | DX §3 (via DL, P18; `vc4_crtc.c` not re-read at P18) |
| P4 | Consequence for a 1920x1080 XR24 (pitch 7680) full-screen layer set on HVS6: UPM costs 15616 bytes per layer out of 262144, so **16 layers fit and the 17th fails**. Expected errno `-ENOSPC`. | inferred (formula in LU §3 and §5.2) | `vc4_plane.c:958-984` (`vc6_upm_size`), `:1189-1266`; `vc4_hvs.c:1693-1711` |
| P5 | This is the same split as the one recorded on 2026-11-28: 16 full-screen XR24 planes accepted, the 17th `ENOSPC` (S5 lines 104-116). The note S5 gave the cause as "dlist memory, inferred"; the UPM arithmetic above fits the count exactly and the dlist arithmetic does not (449 unscaled RGB planes fit in the dlist, DX §3). The UPM reading is **inferred** and is the board run's to confirm; the HDMI CRTC's 17 usable planes include the primary. | observed 2026-11-28 (count); inferred (cause) | S5; DX §3 |
| P6 | The primary plane of each CRTC is the only plane with `zpos` fixed. The cursor plane is typed Cursor and has its own CRTC only. A layer set that uses a cursor-type plane as an ordinary layer is not refused by the driver for the type itself. | read from source (creation); absence of a type check inferred | BP S8; PR §2 |

### 2.2 Formats and modifiers

| # | Expectation | Tag | Where (P18) |
|---|---|---|---|
| F1 | `vc4_format_mod_supported` accepts a linear pair for every format in the table, T_TILED on 8 RGB formats, SAND64 / SAND128 / SAND256 on NV12 and NV21, SAND128 on P030. | read from source | `vc4_plane.c:2761-2836`; FM §3, PR §5.3 |
| F2 | On gen 6 (C0 and D0) T_TILED and SAND64 are **refused**: the hook returns false and `vc6_plane_mode_set` returns `-EINVAL` ("Unsupported FB tiling flag"). | read from source | `vc4_plane.c:2767-2771`, `:2233-2239`; FM §4.1 |
| F3 | The recorded Pi 5 `IN_FORMATS` blob **lists** T_TILED on 8 RGB formats and SAND64 on NV12 and NV21. So the blob and the pin disagree on two modifiers. Either the running kernel predates the gen-6 rule (as P12 does: no generation test in the hook, rejection later in `vc6_plane_mode_set`) or the blob ignores the hook. Both give `-EINVAL` at TEST_ONLY on gen 6. | read from source (rule); observed 2026-11-27 (blob, via `docs/vc4-formats-source.md`); inferred (reconciliation) | `vc4_plane.c:2767-2771`; P12 `vc4_plane.c:2655`, `:2125`; FM lines 140-169 |
| F4 | A **linear** XR24, AR24, XB24 or AB24 buffer is accepted. NV12 linear is accepted. NV12 with SAND128 or SAND256 is accepted but not reachable by the harness (the planner sees at most 32 format/modifier pairs per plane and all 32 are linear pairs). | read from source; inferred (truncation) | FM §3; `docs/vc4-formats-source.md` line 99 |
| F5 | The core checks the framebuffer's format and modifier against the plane in `drm_atomic_plane_check`: `drm_plane_has_format()` fails with `-EINVAL`. `drm_plane_has_format` first looks the fourcc up in the plane's format list, then calls the driver's `format_mod_supported` (F1, F2) if the plane has one. So the T_TILED and SAND64 refusal of F2 arrives as the core's `-EINVAL`, before `vc4_plane_atomic_check` runs. | read from source (C18 `drm_atomic.c:634-641`; C12 `drm_plane.c:889-915`, call to `format_mod_supported` at `:901-903`) | C18, C12 |

### 2.3 Scaling limits and their direction

| # | Expectation | Tag | Where (P18) |
|---|---|---|---|
| S1 | The DRM helper adds **no ratio limit**: `drm_atomic_helper_check_plane_state(state, crtc_state, 1, INT_MAX, true, true)`. `can_position` is true, `can_update_disabled` is true. | read from source | `vc4_plane.c:593-594`; `docs/vc4-mainline-source.md` line 79; SL §1 |
| S2 | **Upscale**: no driver limit. Only the destination field bounds it (13 bits holding `crtc_w - 1`, 8192 wide on HVS6). Sources of one pixel upscaled to the full 1920x1080 output were accepted on 2026-11-28 (observed). | read from source (field); observed 2026-11-28 (S5 lines 41, 47) | `vc4_plane.c:707-713`; SL §2 |
| S3 | **Downscale**: mode per axis is NONE if sizes are equal, PPF if `3 * dst >= 2 * src` (so downscale up to 1.5x and every upscale), TPZ otherwise. | read from source | `vc4_plane.c:329-342`; SL §1 |
| S4 | A horizontal TPZ ratio above 31.99998x (`0x1FFFFF` in 16.16) is `-EINVAL`. A vertical one is `-EINVAL` above the same figure times the line-skip factor: `max_pitch` 131071 and `max_tile_skip` 8 on gen 6, 17 skips for a 7680-byte linear pitch, so about 544x. | read from source (P18 only) | `vc4_plane.c:686-690`, `:1421-1452`, `:2087-2088`; SL §2 |
| S5 | **At P12 neither check exists**: a ratio beyond 31.99998x is accepted and the field is truncated. Whether the Pi 5's 6.18.50 build has S4 is open (`docs/vc4-rk-kernel-compare.md` row R1: probably not). Direction summary: upscale unlimited to the destination field; downscale unlimited in practice for a frame set whose ratios are below 32. | read from source (P12 `vc4_plane.c:591`, `vc4_write_tpz`); inferred (which build) | SL §3 |
| S6 | Source width above 8191 has no check on gen 6; `width - 1` goes into a 13-bit field and wider values truncate. | read from source | `vc4_plane.c:2289-2296`; SL §2 |
| S7 | A fractional `src_x` or `src_y` with mode NONE is promoted to PPF, so the layer then needs LBM. A multi-plane YUV layer has chroma forced to PPF in both axes even at 1:1. | read from source | `vc4_plane.c:620-621`, `:626-665`; LU §2.1 |
| S8 | The observed recorded ladder: 32x upscale and downscale 0.5, 0.75, 0.9 accepted on all 17 planes for XR24 only. Not measured: downscale beyond 0.5, YUV, modifiers. | observed 2026-11-28 | S5; summary Q1 |

### 2.4 LBM and UPM capacity

| # | Expectation | Tag | Where (P18) |
|---|---|---|---|
| L1 | HVS6 LBM pool is 1024 units, hard-coded (the register is not read), 64 handles. UPM is `1024 * 256` = 262144 bytes, 32 handles. Both pools are global to the HVS, shared by all three channels. | read from source | `vc4_hvs.c:1693-1711`; `vc4_drv.h:304`, `:317`, `:397`; LU §1 |
| L2 | LBM is needed only when a y axis scales (PPF or TPZ), when `src_y` is fractional, or for any multi-plane YUV layer. A horizontal-only RGB scale takes none. Unscaled RGB takes none. | read from source | `vc4_plane.c:942-956`, `:1102-1104`, `:2348-2357`; LU §2.1 |
| L3 | LBM cost of a 1920-wide layer, vertical PPF, plane alpha opaque: ARGB 240, XRGB 180, NV12 120. TPZ ARGB 120. Layers that fit in 1024: ARGB 4, XRGB 5, NV12 8, TPZ ARGB 8. The cost depends on the format (alpha or not), the plane alpha value and PPF versus TPZ. | read from source (formula); inferred (numbers) | `vc4_plane.c:868-940`; LU §2.3, §5.1 |
| L4 | UPM is needed by **every enabled plane**, scaled or not. One handle per colour plane of the framebuffer (ARGB 1, NV12 2). Size depends on the **pitch**, not on the size of the layer: `ALIGN(((pitch + 62) / 32) * 32 * 2, 256)`. | read from source | `vc4_plane.c:958-984`, `:1189-1266`, `:2489-2493`; LU §3 |
| L5 | Exhaustion fails the `atomic_check` of the plane, so TEST_ONLY fails. The driver returns the allocator's error unchanged, **`-ENOSPC`** expected from `ida_alloc_range` and `drm_mm`. UPM handle exhaustion logs only at debug level. The errno comes from the allocator libraries (`lib/idr.c`, `drivers/gpu/drm/drm_mm.c`), which **were not read at any commit**: the `-ENOSPC` is inferred from the generic contract and the 2026-11-28 observation (S5, `ENOSPC` at the 17th plane). | read from source (call sites); inferred (errno; allocator code not read, gap G1b) | `vc4_plane.c:1138-1165`, `:1227-1252`, `:2485-2493`; LU §4 |
| L6 | The dlist block of a CRTC is sized as the sum over its planes plus one end word. On gen 6 the allocator spans 4064 words (4042 after two permanent filter kernels); the allocation error is `-ENOMEM` only if `kzalloc` fails, and `-ENOSPC` from `drm_mm` otherwise (`drm_mm.c` not read at any commit, gap G1b). A plane that is off-screen or has a zero source writes no words. | read from source (P18 via DL, P12 8f5f2e15 line numbers); errno inferred (`drm_mm` not read) | `vc4_hvs.c` `vc4_hvs_atomic_check`, `__vc4_hvs_alloc`; DX §2, §4; DL line 140 |
| L7 | A layer set can fail on LBM while a more strongly downscaled set passes: the TPZ size uses the destination width. | inferred | LU §2.3; SL §2 |

### 2.5 zpos

| # | Expectation | Tag | Where (P18) |
|---|---|---|---|
| Z1 | Primary: immutable zpos 0. Shared overlays: mutable, range 1..17, initial `i + 1`. Cursors: mutable, 1..17, initial 17. TXP overlays: range 1..33. | read from source | `vc4_plane.c:2918-2919`, `:2956-2968`, `:2971-3000`; PR §2 |
| Z2 | zpos is **writable on overlays**. libliftoff never writes it (design section 2 of `docs/libliftoff-crosscheck.md`), so a liftoff plane assignment keeps each plane's current zpos. The initial values give plane order the same as plane id order. | read from source (creation); design (libliftoff behaviour) | `vc4_plane.c:2956-2968` |
| Z3 | The driver sets `normalize_zpos = true` (K18 `vc4_kms.c:1216`; P12 `:1185`). The helper calls `drm_atomic_normalize_zpos` when the flag is set (C18 `drm_atomic_helper.c:1115-1116`). That sorts the CRTC's planes by `zpos`, then by plane id, and gives each a unique `normalized_zpos` 0..n-1 (C12 `drm_blend.c:464-472` comparator, `:509` sort, `:511-516` assignment, `:543-573`). A tie is broken by plane id and **is not rejected**: no return path of the comparator or the loop is an error. So two overlays at the same zpos are expected to be accepted. A value outside the property's range is refused when the property is set: `drm_property_change_valid_get` returns false for a range property outside `values[0]..values[1]` (C12 `drm_property.c:943-945`) and `drm_atomic_set_property` turns that into `-EINVAL` (C18 `drm_atomic_uapi.c:1021-1022`). Overlays are 1..17 (Z1). | read from source (K18, C18, C12 as cited); that the 6.18.50 build matches is inferred | PR §2 "Normalisation" |
| Z4 | Blend order is by `normalized_zpos`, lowest first in the dlist. A layer **below** the primary is impossible, because the primary is fixed at 0 and an overlay's lowest value is 1; an overlay at zpos 1 under a primary at 0 is above it. Whether the order of layers matches the order of zpos is not a kernel rule at all. | read from source (dlist order `vc4_hvs.c:1299`, `:1321-1349`); inferred (consequence) | PR §2 |
| Z5 | The cursor plane at zpos 17 is not topmost when an overlay uses zpos up to 17 as well: ties go by plane id and cursors have the highest ids in their group. | inferred | PR §2 "Cursor as top"; BP S8 |

### 2.6 Alpha and blend

| # | Expectation | Tag | Where (P18) |
|---|---|---|---|
| A1 | Every plane has `alpha` (0..0xffff, default opaque) and `pixel blend mode` with None, Pre-multiplied, Coverage (kernel values 2, 0, 1; default Pre-multiplied). | read from source (creation); observed 2026-11-28 (values) | `vc4_plane.c:2891-2895`; PR §1, §4.1 |
| A2 | The driver has **no refusal** on alpha, blend mode or their combination with the format. A plane alpha below opaque on an XRGB layer, or a Coverage mode on a format without alpha, is accepted. For formats with no alpha channel the blend mode is ignored. | read from source (absence in `vc4_plane.c:2452-2494`); behaviour read from `:1374-1376` | PR §4.1 |
| A3 | Plane alpha below opaque raises no resource other than the LBM component count: an ARGB layer with plane alpha below opaque costs 3 components instead of 4 (180 instead of 240 at 1920 wide, PPF). | read from source | `vc4_plane.c:866-886`; LU §2.3 |
| A4 | Gen 6 sets `ALPHA_MIX` only when the blend mode is not None; gen 5 does not test it. The effect of mix under a fixed-alpha mode is not read. This bears on the picture, not on TEST_ONLY. | read from source (expressions); effect not read | `vc4_plane.c:2252-2254`, `:1737-1738` |
| A5 | C0 and D0 differ in register encodings only; nothing is visible in properties. | read from source | PR §4.2 |

### 2.7 Odd positions and partly off-screen layers

| # | Expectation | Tag | Where |
|---|---|---|---|
| O1 | `can_position` is true: a destination partly or fully outside the CRTC mode is **not an error**. The helper has no position test; it clips: `clip` is the mode's `hdisplay x vdisplay` (`drm_mode_get_hv_timing`) and `drm_rect_clip_scaled(src, dst, &clip)` returns whether anything is visible, shrinking dst and the matching part of src. If nothing is visible it sets `visible = false` and the helper returns 0 (the comment says "some drivers can handle this so we just return success"). A disabled CRTC is not refused because `can_update_disabled` is true. | read from source (C18 `drm_atomic_helper.c:892-955`, clip at `:939-944`, `visible` at `:944-948`; call arguments `vc4_plane.c:593-594` at P18 via S1) | C18; `vc4_plane.c:593-594` |
| O2 | A clipped destination makes the source rectangle a **fractional** 16.16 rectangle in general. Fractional `src` with unscaled sizes gives PPF and so needs LBM (rule S7), so a partly off-screen unscaled layer can cost LBM units that an on-screen one does not. | inferred (helper clipping) and read from source (S7) | `vc4_plane.c:620-621` |
| O3 | A plane that is not visible (zero-size destination, or nothing left after clipping; a zero source with a non-zero destination is `-ERANGE` from the helper, see M7) returns from `vc4_plane_atomic_check` before the LBM and UPM allocators and writes no dlist words, so it consumes no pool. | read from source | `vc4_plane.c:2481-2483`; LU §2.1; DL line 140 |
| O4 | No notes record an alignment rule on `crtc_x`, `crtc_y`, `crtc_w` or `crtc_h`. The margin helper `vc4_plane_margins_adj` refuses margins that cover the mode and an empty destination (`-EINVAL`). **Searched result at D12 (P12 `8f5f2e15`, `rpi-vc4_plane.c`)**: no `% 2`, `& 1` or `IS_ALIGNED` test is applied to `crtc_x`, `crtc_y`, `crtc_w` or `crtc_h`; the uses of those fields are the margin scaling at `:545-558`, the copies at `:600-601`, the position register fields at `:1644-1645`, `:1686-1690`, `:2157-2159` and the covers-screen test at `:1832`, `:2302`. The only `& 1` and `% 2`-like hits are in tile and SAND address arithmetic (`:1455`, `:1487`, `:2095-2098`). The same search was **not** made at P18 (file not available here). | read from source (D12, search result); P18 search not made (gap G2) | `vc4_plane.c:593-621` (P18, via SL §1); D12 as cited |
| O5 | The source rectangle must lie inside the framebuffer: `drm_atomic_plane_check` refuses `src_w > fb_width<<16`, `src_x > fb_width - src_w` and the same for height with **`-ENOSPC`**. Overflowing CRTC coordinates (`crtc_w`, `crtc_h` above `INT_MAX`, or `crtc_x`/`crtc_y` plus size overflowing) give **`-ERANGE`**. The scale test of the helper also gives `-ERANGE` (rule S1 sets no limit, so it cannot fire for vc4). | read from source (C18 `drm_atomic.c:644-676`: ERANGE at `:652`, ENOSPC at `:676`; helper `drm_atomic_helper.c:925-934`) | C18 |

### 2.8 NV12

| # | Expectation | Tag | Where (P18) |
|---|---|---|---|
| N1 | Linear NV12 is accepted on every plane. SAND128 and SAND256 NV12 are accepted by the hook; SAND64 NV12 is refused on gen 6 (F2). | read from source | `vc4_plane.c:2790-2800`; FM §3, §4.1 |
| N2 | NV12 needs LBM **even at 1:1** (chroma y forced to PPF): 120 units at 1920x1080, so **8 NV12 layers** fit in 1024; 2 UPM handles each, so 16 by handles. The LBM pool binds first. | read from source (forcing); inferred (numbers) | `vc4_plane.c:626-665`; LU §5.1, §5.2 |
| N3 | The colour encoding and range properties (default BT.709 limited) affect only YUV layers and are not validated against the format. | read from source | `vc4_plane.c:2902-2909`, `:1975-2008`; PR §6 |
| N4 | No rule on odd widths, odd offsets or odd sizes for the chroma plane of NV12 was found. **Searched result at D12 (P12 `8f5f2e15`, `rpi-vc4_plane.c`)**: the chroma size comes from `fb->format->hsub` and `vsub` (`:579-580`, `:1362-1363`, `:1909-1910`) and the LBM width is `round_up(width / hsub, 4)` (`:853`); no `% 2`, `& 1` or `IS_ALIGNED` refusal on width, height or source offsets of a YUV plane appears. `drm_framebuffer.c` (the core's own framebuffer-size check at creation, not a TEST_ONLY rule) was not read. Not searched at P18. | read from source (D12 search result; absence at P18 not established, gap G2) | D12 |
| N5 | A rotated or reflected NV12 is not refused by the driver; SAND flips are neither forbidden nor handled. | read from source (absence) | `vc4_plane.c:1467-1790`, `:2028-2440`; PR §5 |

### 2.9 Rotation

Not a topic of the item list but it decides model rule M14/M15. Supported mask is `ROTATE_0 | ROTATE_180 | REFLECT_X | REFLECT_Y`. The rotation property is a bitmask created with that mask (`drm_plane_create_rotation_property`, C12 `drm_blend.c:284-300`), so setting 90 or 270 fails in `drm_property_change_valid_get`: a bitmask value with a bit outside the mask is invalid (C12 `drm_property.c:953-958`), `-EINVAL` at C18 `drm_atomic_uapi.c:1021-1022`. A value without exactly one `ROTATE_*` bit is `-EINVAL` in `drm_atomic_plane_set_property` (C18 `drm_atomic_uapi.c:529-535`, `is_power_of_2(val & DRM_MODE_ROTATE_MASK)`). No driver-side rotation refusal exists. read from source (`vc4_plane.c:2896-2900`, `:1467-1790`, `:2028-2440`, `:2452-2494`; PR §5.1; core as cited, C18 and C12).

## 3. Model rules in `model.rs` set against the source

"Model" is the code at tip `7306ed7`. "Same", "looser" and "stricter" mean the model against the **source expectation above**, not against any board. **All of this column is inferred, to be checked by the board run.** Model rule numbers M1 to M20 follow the order of `Model::check`; M21 comes from `Model::new`, not `check`; the `R` numbers are those of `notes/model-rules.md`.

| # | Model rule (`model.rs`) | R | Source expectation | Model vs source | Tag |
|---|---|---|---|---|---|
| M1 | Output id must exist in the file; else `EINVAL` | R1 | Output is the plane's `CRTC_ID` value. An id that is no object of the CRTC type fails the object-property check: `drm_property_change_valid_get` looks the object up and returns false (C12 `drm_property.c:970-976`), so `-EINVAL` (C18 `drm_atomic_uapi.c:1021-1022`). `-EACCES` arises only when the CRTC exists but is hidden from the caller (lease), at `drm_atomic_uapi.c:496-502` | same (model `EINVAL`) | read from source (C12, C18) |
| M2 | Plane id must exist in the file; else `EINVAL` | R1 | An object id in the ioctl that is not found is `-ENOENT` (C18 `drm_atomic_uapi.c:1466-1470`) | same in effect; the errno is `ENOENT`, outside the model's EINVAL | read from source (C18) |
| M3 | A plane listed twice is `EINVAL` | R10 | Not a kernel rule: the atomic ioctl accepts the same plane's properties set twice in one request, the last value wins (each set goes to the same `drm_plane_state`, C18 `drm_atomic_uapi.c:478-535`; the ioctl loop at `:1455-1510` has no duplicate test) | stricter, but it only models the harness's own state set; the kernel accepts it | read from source (C18; absence of a duplicate test in the loop read) |
| M4 | A plane's `outputs` mask must include the output; else `EINVAL` | R2 | P1, P2: shared overlays reach pv0, pv1 and moplet, not the TXP CRTC; `drm_atomic_plane_check` refuses a CRTC outside the plane's `possible_crtcs` with `-EINVAL` (C18 `drm_atomic.c:625-632`) | same, if the topology file records the real `possible_crtcs` | read from source (BP S5-S8; C18 `drm_atomic.c:625-632`) |
| M5 | Framebuffer id must be in the file; else `EINVAL` | R4 | Not a vc4 rule. `FB_ID` is an object property: an unknown framebuffer id fails `drm_property_change_valid_get` (C12 `drm_property.c:970-976`) and the ioctl returns `-EINVAL` (C18 `drm_atomic_uapi.c:1021-1022`) before `drm_framebuffer_lookup` at `:484` | same (`EINVAL`) | read from source (C12, C18) |
| M6 | (fourcc, modifier) must be one of the plane's listed pairs; else `EINVAL` | R5 | F1-F3: the kernel refuses T_TILED and SAND64 on gen 6 though the blob lists them | **looser** by those pairs if the topology came from the blob; **stricter** where the dump truncated to 32 pairs and dropped a pair the kernel accepts (SAND128, SAND256) | read from source; observed 2026-11-27 (blob) |
| M7 | Empty source or destination is `EINVAL` | R7 | Zero **destination** width or height: the helper accepts it (`drm_calc_scale` returns 0 for `dst == 0` and `drm_rect_calc_hscale` returns early when `dst_w == 0`, C12 `drm_rect.c:133-143`, `:170-182`; `clip_scaled` returns 0 for `dst == 0`, `:55-60`), the plane is invisible and `vc4_plane_atomic_check` returns before the allocators (`vc4_plane.c:2481-2483`): **stricter**. Zero **source** size with a non-zero destination: `drm_calc_scale` gives 0, which is below `min_scale` 1 (`vc4_plane.c:593-594`), so the helper returns **`-ERANGE`** (C12 `drm_rect.c:178-179`, C18 `drm_atomic_helper.c:930-939`): same refusal, different errno (`ERANGE`; the model says `EINVAL`). A zero source and a zero destination together: accepted, invisible | **stricter** for a zero destination, same refusal with another errno for a zero source | read from source (C12 `drm_rect.c`, C18 helper; the `min_scale` argument at P18 `vc4_plane.c:593-594`) |
| M8 | Destination must lie inside the output; else `EINVAL` | R7 | O1: partly or fully off-screen is accepted and clipped | **stricter**. It is a harness restriction (frames only inside the output, design section 7), not a kernel rule; frames with clipped layers never reach it | read from source (C18 `drm_atomic_helper.c:939-944`, clipping, no position test) |
| M9 | zpos must equal the plane's fixed value | R6 | Z1: primary fixed at 0 (immutable property, `drm_plane_create_zpos_immutable_property`, C12 `drm_blend.c:441-462`, a range property with `values[0] == values[1]`). Writing it at all, even to the same value, fails: `drm_property_change_valid_get` returns false for `DRM_MODE_PROP_IMMUTABLE` (C12 `drm_property.c:938-939`), `-EINVAL` (C18 `drm_atomic_uapi.c:1021-1022`). The model accepts a write equal to the fixed value; the kernel refuses any write | same for a harness that never writes it (libliftoff does not, Z2); **stricter in the kernel** for one that writes zpos on a primary | read from source (C12, C18, `vc4_plane.c:2918-2919`) |
| M10 | zpos must be in the plane's range; else `EINVAL` | R6 | Z1, Z3: overlays 1..17, cursors 1..17; an out-of-range value fails the range check of `drm_property_change_valid_get` (C12 `drm_property.c:943-945`), `-EINVAL` (C18 `drm_atomic_uapi.c:1021-1022`) | same, if the file records 1..17 | read from source (C12, C18, `vc4_plane.c:2956-2968`) |
| M11 | Two enabled planes with the same zpos are `EINVAL` | R6 | Z3: normalisation breaks ties by plane id, no refusal (C12 `drm_blend.c:464-472`, `:509-516`; K18 `vc4_kms.c:1216`) | **stricter**. The model refuses a frame the kernel is expected to accept. Contradiction candidate | read from source (K18, C12, C18 `drm_atomic_helper.c:1115-1116`) |
| M12 | Alpha other than opaque needs the plane's alpha property | R9 | A1: every plane has alpha | same, if the file says `alpha=1`; **stricter** if the topology lost the property (the composition-drm probe records the property) | read from source; inferred |
| M13 | Blend mode must be listed (an empty list accepts Opaque only) | R9 | A1, A2: all three modes on every plane; the driver does not refuse combinations | same, if the file lists all three; **stricter** if it lists none or the probe did not read the property | read from source |
| M14 | Rotation must be exactly one `ROTATE_*` bit plus reflect bits | R9 | Not a driver rule. `drm_atomic_plane_set_property` refuses a value whose `ROTATE_*` part is not a single bit with `-EINVAL` (C18 `drm_atomic_uapi.c:529-535`) | same | read from source (C18) |
| M15 | Rotation bits must be in the plane's `transforms` | R9 | Rotation: 0 / 180 / reflect X / Y supported; 90 and 270 refused by the core | same if the file lists the real mask (90 and 270 fail the bitmask check, §2.9: C12 `drm_property.c:953-958`, C18 `drm_atomic_uapi.c:1021-1022`); **stricter** if the file has `transforms 0x0`, as the composition-drm probe recorded on 2026-11-28 because it does not read the property (observed) | read from source (C12, C18); observed 2026-11-28 |
| M16 | Scaling (Full only): no `scaling` means equal sizes; with `scaling` per-axis limits compared in 16.16, inclusive; else `ERANGE` | R8 | S1-S6: no ratio limit up, 31.99998x down (6.18 build) or unchecked (6.12), vertical larger. The `Vc4Hvs6` profile sets 32x up and **2x down** (`crates/composition-drm/src/profile/vc4.rs`, via SL §4) | **stricter** than the kernel on downscale beyond 2x; **stricter** whenever the file has no `scaling` line (kernel accepts any ratio); on upscale the profile's 32x is also stricter, since the kernel accepts upscales above 32x (a one-pixel source was accepted to the full output, S2). Errno: kernel `-EINVAL` at the 31.99998x edge, model `ERANGE` | read from source (S1-S4); inferred |
| M17 | Source size must not exceed `max_source` (Full only); else `ERANGE` | R11 | S6: no check on gen 6, silent truncation above 8192; profile `max_source` 8192x8192 | model stricter above 8192; same below. A kernel acceptance of a wider source is a **wrong picture**, not a refusal | read from source |
| M18 | `full_output` plane must cover the output (Full only); else `EINVAL` | R12 | No such rule: a primary need not cover the screen (background fill handles it, PR §3) | same if no plane has `full_output`; **stricter** if the file sets it on the primary | read from source (PR §3); inferred |
| M19 | Resource groups: count of consumer planes per group must not exceed capacity; `ENOSPC` (Full only) | R13 | L1-L5: LBM and UPM are **byte or unit pools**, not counts. LBM weighted by format and width (ARGB 240, XRGB 180, NV12 120); UPM 15616 per 1920-wide ARGB layer. Kernel errno `-ENOSPC` | **same errno; different arithmetic**. A flat count of "scaled-v or YUV" is looser for ARGB (4 fit, a capacity of 8 would accept 8) and stricter for NV12 at capacity 4 (8 fit). **Looser** when the file has no group line: the 17th full-screen plane is accepted by the model and refused by the kernel (P4, P5). Contradiction candidate | inferred (formulas read from source) |
| M20 | A disabled plane (`fb == None`) only has to exist and be unique | — | A disabled plane releases LBM and UPM and writes no dlist words | same | read from source (`vc4_plane.c:2462-2472`) |
| M21 | `profile imx95dpu` constraints from `DriverProfile::Imx95Dpu.apply` (Full only) | — | i.MX95 only; not a BCM2712 rule | not applicable here | — |

Checks the **notes** list but `model.rs` does not implement (so nothing to compare, but the board run may show a kernel refusal the model cannot give):

| Notes rule | Status in code | Source expectation |
|---|---|---|
| R3 cursor-plane guard | not implemented | Cursor planes are legal for the kernel (P6) |
| R7(a) source inside the framebuffer | not implemented | O5: expected refusal; model **looser** |
| R14 per-CRTC plane count and bandwidth | not implemented | P3-P5: 17th full-screen plane refused with `ENOSPC` on HVS6; model **looser** |
| Alignment | not implemented | none found (O4, N4) |

## 4. Predicted verdicts for the frame kinds in the plan

All inferred; every row is a hypothesis for the board run to confirm or contradict, on 1920x1080 XR24 or AR24 linear buffers unless noted.

| Frame kind | Expected kernel verdict | Basis |
| --- | --- | --- |
| M1 two-layer scene: opaque primary plus one overlay, either full-screen or scaled up | accepted | S2, L2, P3 |
| Six-plane combo, six full-screen unscaled XR24 layers on the HDMI CRTC | accepted: 6 x 15616 UPM bytes, no LBM | L4, P4 |
| 16 full-screen unscaled XR24 layers | accepted (observed 2026-11-28) | P5 |
| 17 full-screen unscaled XR24 layers | `ENOSPC` expected (observed 2026-11-28) | P4, P5 |
| One scaled ARGB overlay (vertical PPF) plus more | binding limit LBM: 4 ARGB layers fit, a fifth fails `ENOSPC` | L3 |
| NV12 linear layers, unscaled | accepted up to 8 layers (LBM binds first) | N2 |
| Overlay with plane alpha below opaque on XR24 | accepted | A2 |
| Layer fully or partly off-screen | accepted; clipped | O1, O3 |
| Two layers with equal zpos | accepted; order by plane id | Z3 |
| Downscale 3x on one axis | accepted | S3, S4 |
| T_TILED or SAND64 buffer on gen 6 | `EINVAL` | F2 |
| Rotation 90 or 270 | refused by the core | §2.9 |

## 5. How to use this note

- A disagreement between the model and the real TEST_ONLY on a frame in section 4 is first a question for the rule rows M11, M16, M17, M19 and the missing checks of section 3. A disagreement between libliftoff, `advise` or `Engine::plan` and the kernel is a lead for the planner; one that traces to the model only is a model artefact.
- Record the kernel's `uname -r` and compare with section 0. If the TPZ overflow check (S4) is absent in the running build, mark S4 rows "6.12 behaviour" in the report.
- Do not read the table of section 3 as a result. It is a baseline for triage.

## 6. Gaps and findings for the planner (not done here, outside the contract)

- **G1 DRM core pins.** The core rows are now read from source, but not at P18: `drm_atomic.c`, `drm_atomic_helper.c`, `drm_atomic_uapi.c` at the local mainline tree labelled v6.18 (C18, commit id not recorded in the clone) and `drm_blend.c`, `drm_property.c`, `drm_plane.c`, `drm_rect.c` at P12 (C12). A later read of those files at `16ae2649dcfadf9d81445b1177a3191efa3cb82e` (the sparse P18 clone can be widened with a sparse-checkout of `drivers/gpu/drm`; the network fetch was not permitted here) would remove the pin difference. **G1b**: `lib/idr.c` and `drivers/gpu/drm/drm_mm.c` (allocator errnos, rows L5, L6) and `drm_framebuffer.c` were not read at any commit.
- **G2 Alignment.** O4 and N4 are searched results at P12 only (D12); repeat the search on `vc4_plane.c` at P18 to extend the statement.
- **G3 Hand-counted line numbers.** `vc4_plane.c` numbers in `vc4-hvs-lbm-upm-source.md` and `vc4_crtc.c` / `vc4_kms.c` numbers in `vc4-hvs-props-source.md` may be off by a few lines.
- **G4 P5 versus the observed cause.** `docs/vc4-hvs-session-rpi5-scale-2026-11-28.md` calls the 17th-plane `ENOSPC` dlist memory; the UPM arithmetic here fits better. The existing summary says the cause is "inferred"; it could be corrected when the board run measures it.
- **G5 Ambiguous sentence in an existing note.** `docs/vc4-hvs-session-summary-2026-11-29.md:67-71` can be read as saying the extra per-CRTC planes are not cursors, yet the same lines call the four per-CRTC planes cursors, which agrees with `docs/bcm2712-plane-count-source.md`. The board's `type` read decides; this note assumes the source reading (P6).
- Rows for the excluded files (platform-capabilities, open-issues, wp5-evidence): none are proposed from this note, because it records no measurement.
- No board address, host, user, serial path or credential is in this file.
