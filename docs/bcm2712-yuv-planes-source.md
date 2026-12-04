# BCM2712 vc4 planes and NV12: what the driver source says

Source half of the question "which BCM2712 planes take NV12, and with what limits" for the WP0
Video + UI scenario (`docs/wp0-later-scenarios.md`, planned). Nothing in this
document is observed: no board was used. The recorded plane list is in
[`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5) (observed on 2026-11-28 by that
page); this page only compares against it. Companion notes:
[`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md),
[`docs/platform-capabilities.md` (BCM2712/BCM2711 HVS section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5).

Source: raspberrypi/linux, branch `rpi-6.18.y`, commit
`16ae2649dcfadf9d81445b1177a3191efa3cb82e`
(https://github.com/raspberrypi/linux/tree/16ae2649dcfadf9d81445b1177a3191efa3cb82e), the same
pin the other BCM2712 source notes use. Files are under `drivers/gpu/drm/vc4/`.

**Deviation from the task.** The item suggested `rpi-6.6.y` or `rpi-6.12.y`. Those were not used:
a shallow clone was refused by the sandbox, and the 6.18 commit above is the pin the
repository's other BCM2712 notes already use, so this note stays comparable with them. The
Pi 5 board kernel recorded in `profile/vc4.rs` is `6.18.50+rpt-rpi-2712`, also 6.18. Whether
`vc4_plane.c` differs between 6.12.y and 6.18.y was not checked (not measured).

Tags: **read from source** (branch, commit, file, function) · **inferred**. No **observed** tag
is used.

**Caveat on line numbers.** The file was read as raw text through a web fetch
(`raw.githubusercontent.com/.../16ae2649.../drivers/gpu/drm/vc4/vc4_plane.c`) with no line
numbers and no commit date. Every row names file and function at the commit; find the code with
`grep -n` on the function name. **Not read:** `vc4_hvs.c`, `vc4_regs.h`, `vc4_drv.h`,
`vc4_kms.c`. Statements that would need them are marked inferred or left out.

## 1. Which planes advertise YUV formats — read from source

| # | Statement | Where | Tag |
|---|---|---|---|
| Y1 | One format table `hvs_formats[]` serves every generation; there is no separate HVS6 table. Entries carry `hvs5_only` / `hvs6_only` flags; `vc4_plane_init` skips `hvs5_only` entries when `gen < VC4_GEN_5` and `hvs6_only` entries when `gen < VC4_GEN_6_C` | `vc4_plane.c`, `hvs_formats[]`, `vc4_plane_init` | read from source |
| Y2 | `vc4_plane_init` is the only place formats are set, and it is called with the same code for Primary, Overlay and Cursor types. Nothing in it selects formats by plane type | `vc4_plane.c`, `vc4_plane_init` | read from source |
| Y3 | So every vc4 plane the driver creates on BCM2712, cursors included, advertises the same format list; the source has no YUV-only or RGB-only plane class | follows from Y1, Y2 | inferred |
| Y4 | Two-plane YUV formats, HVS6: NV12 (`YUV420_2PLANE`), NV21 (same, chroma order swapped), NV16 (`YUV422_2PLANE`), NV61 | `hvs_formats[]` | read from source |
| Y5 | Three-plane YUV formats, HVS6: YUV420, YVU420, YUV422, YVU422, YUV444, YVU444. YUV444 reuses the 4:2:2 HVS format with the fetch width doubled. The YVU variants set `hvs6_swap_chroma_pointers`, applied by `vc6_get_plane_idx` | `hvs_formats[]`, `vc6_get_plane_idx`, `vc4_plane_mode_set` | read from source |
| Y6 | HVS6-only high-bit-depth formats: P010, P012, P016 (2 planes) and S010, S012, S016 (3 planes). P030 is flagged `hvs5_only`, but the skip test is `gen < VC4_GEN_5`, so it is also offered on HVS6 | `hvs_formats[]`, `vc4_plane_init` | read from source |
| Y7 | Modifiers offered by `vc4_plane_init`: T_TILED, SAND128, SAND64, SAND256 (column height 0), LINEAR | `vc4_plane_init` | read from source |
| Y8 | `vc4_format_mod_supported` on `gen >= VC4_GEN_6_C` returns false for T_TILED and SAND64. NV12 and NV21: LINEAR, SAND64, SAND128, SAND256 allowed by the switch (SAND64 and T_TILED removed by the gen-6 test above). P030: SAND128 only. Every other format named or unnamed (NV16, NV61, YUV420, YUV422, YUV444, P010..S016): LINEAR only | `vc4_plane.c`, `vc4_format_mod_supported` | read from source |
| Y9 | `vc6_plane_mode_set` accepts LINEAR, SAND128 and SAND256 only; any other modifier returns `-EINVAL` ("Unsupported FB tiling flag") | `vc6_plane_mode_set` | read from source |
| Y10 | NV12 on a plane is therefore available linear, and as SAND128 or SAND256 with a Broadcom column-height parameter not above `SCALER_TILE_HEIGHT_MASK` (larger returns `-EINVAL`) | `vc6_plane_mode_set` | read from source |

## 2. Scaling and LBM for NV12 at 1:1 — read from source

| # | Statement | Where | Tag |
|---|---|---|---|
| S1 | `drm_atomic_helper_check_plane_state(state, crtc_state, 1, INT_MAX, true, true)`: minimum scale 1 (no 16.16 downscale beyond what the helper allows is added by the driver), no maximum, positioning allowed | `vc4_plane_setup_clipping_and_scaling` | read from source |
| S2 | For `num_planes > 1` the function rejects a source smaller than one chroma sample (`src_w >> 16 < h_subsample` or `src_h >> 16 < v_subsample`) with `-EINVAL`. It sets `is_yuv`, derives the chroma source size by dividing by the subsampling, and computes the chroma scaling modes separately | same | read from source |
| S3 | **Chroma scaling is forced on even at 1:1**: the code comment says YUV conversion needs horizontal scaling enabled on the UV plane and that a 1:1 YUV422 plane is otherwise not rendered, so `x_scaling[1]` and `y_scaling[1]` change from NONE to PPF | same | read from source |
| S4 | `vc4_lbm_size` returns 0 only when both `y_scaling[0]` and `y_scaling[1]` are NONE. Because `y_scaling[1]` is forced to PPF (S3), a multi-plane YUV layer always needs an LBM allocation, at 1:1 and for 4:4:4 too | `vc4_lbm_size`, `vc4_plane_setup_clipping_and_scaling` | read from source |
| S5 | On HVS6 the vc6 path is used: `__vc6_lbm_size` takes the larger of the luma and chroma channel sizes from `vc4_lbm_channel_size`. In the channel size, chroma (`hsub > 1`) uses the source width, luma uses the TPZ `crtc_w` or `min(src_w, crtc_w)`; YUV444 and YVU444 double the width; width is then rounded `round_up(DIV_ROUND_UP(width, hsub), 4)`, and `lines = DIV_ROUND_UP(words, 128 / hsub)` | `__vc6_lbm_size`, `vc4_lbm_channel_size` | read from source |
| S6 | `vc4_plane_allocate_lbm` is one function for all generations (no `vc6_` variant). It returns 0 for size 0, aligns to 64 on GEN_5 and 32 on GEN_4, and applies no alignment on GEN_6; it reuses the handle if the size is unchanged. The size unit on HVS6 versus the 1024-line LBM of `bcm2712-plane-count-source.md` S13 was not reconciled here | `vc4_plane_allocate_lbm` | read from source |
| S7 | `vc6_plane_mode_set` reserves the LBM slot when `!is_unity || fb->format->is_yuv`, i.e. an NV12 layer always reserves one even though unity is detected on the luma | `vc6_plane_mode_set` | read from source |
| S8 | HVS6 also needs UPM handles: `vc6_upm_size` computes per-colour-plane sizes; NV12 takes two. The 32-handle budget is in `vc4_hvs.c`, not read here; see `profile/vc4.rs` | `vc6_upm_size`; `vc4_hvs.c` not read | read from source (budget not read) |
| S9 | Consequence for the planner: an NV12 layer costs one LBM group slot and two UPM handles even when unscaled; an RGB layer at 1:1 costs no LBM | S3, S4, S7, S8 | inferred |
| S10 | YUV444 at unity is special: horizontal (and on HVS6 vertical) NONE is forced to PPF and `is_yuv444_unity` is set, which selects the nearest-neighbour filter. Not NV12-relevant | `vc4_plane_mode_set`, `vc6_plane_mode_set` | read from source |

## 3. Colour encoding and range — read from source

| # | Statement | Where | Tag |
|---|---|---|---|
| C1 | `vc4_plane_init` calls `drm_plane_create_color_properties` on every plane with encodings BT601, BT709, BT2020, ranges LIMITED and FULL, default **BT709, limited** | `vc4_plane_init` | read from source |
| C2 | An application that does not set `COLOR_ENCODING` or `COLOR_RANGE` therefore gets BT.709 limited from the DRM core default | follows from C1 | inferred |
| C3 | HVS6 CSC: `vc6_plane_get_csc_mode` acts only if the layer is YUV; it selects one of six preloaded matrices (601, 709, 2020 limited; 601, 709, 2020 full) as `color_encoding + 3 * color_range`, writes it with CSC_ENABLE into control word 2 (`SCALER6C_CTL2_*` on GEN_6_C, `SCALER6D_CTL2_*` on GEN_6_D) | `vc6_plane_get_csc_mode`, `vc6_plane_mode_set` | read from source |
| C4 | Out-of-range encoding falls back to BT601, out-of-range range to limited. The driver fallback differs from the property default, but only an invalid value reaches it | same | read from source |
| C5 | Chroma siting properties are created on every plane: `drm_plane_create_chroma_siting_properties(plane, 0, 0x8000)` with the comment "MPEG-2 / H.264 / HEVC 4:2:0 siting: H cosited, V interstitial" | `vc4_plane_init` | read from source |
| C6 | The default colour space for the harness NV12 layer is thus BT.709 limited; a producer that writes full-range or BT.601 data needs the properties set, or the picture is mis-tinted (hue and contrast shift, not a failed commit) | C1, C3 | inferred |
| C7 | `vc4_plane_init` also creates the scaling-filter property (DEFAULT, NEAREST_NEIGHBOR), alpha, pixel blend (NONE, PREMULTI, COVERAGE) and rotation (0, 180, reflect X and Y) on every plane. Rotation applies to NV12 as to other formats; combined SAND and rotation limits were not read | `vc4_plane_init` | read from source |

## 4. Alignment and pitch — read from source

| # | Statement | Where | Tag |
|---|---|---|---|
| A1 | No explicit check that x, y, width or height is even for a subsampled format was found. The only subsampling guards are the "source smaller than one chroma sample" `-EINVAL` (S2) and the scaling limits of the DRM helper | `vc4_plane_setup_clipping_and_scaling` | read from source (absence in this one file) |
| A2 | `vc4_src_span` takes the fetch width and height as the whole pixels covered by the 16.16 source rectangle, partial pixels included. A fractional `src_x` or `src_y` turns NONE into PPF on that axis | `vc4_src_span`, `vc4_plane_setup_clipping_and_scaling` | read from source |
| A3 | Fetch width is rejected above `FIELD_MAX(SCALER5_POS2_WIDTH_MASK)` for GEN_5 and later. That check is in `vc4_plane_mode_set` only; `vc6_plane_mode_set` has none here (matches `profile/vc4.rs` note on 8192) | `vc4_plane_mode_set` | read from source |
| A4 | Linear pitch: HVS6 writes `fb->pitches[i] * vdownsample` into `SCALER6_PTR2_PITCH` per colour plane; the chroma pitch is the framebuffer's own `pitches[1]`, no driver-imposed alignment value was found in this file | `vc6_plane_mode_set` | read from source |
| A5 | Plane offsets: `offsets[i] += src_y / (i ? v_subsample : 1) * pitches[i]` and `src_x / (i ? h_subsample : 1) * cpp[i]`; pointers are `dma_addr + fb->offsets[i] + offsets[i]`, with the code comment "the pointers may be any byte address" | `vc6_plane_mode_set` | read from source |
| A6 | The stride and size rules of the buffer allocator (dumb buffer pitch alignment, chroma offset) belong to `vc4_bo.c` / the GEM layer, not read | — | not read |
| A7 | SAND: `param = fourcc_mod_broadcom_param(modifier)`; `param > SCALER_TILE_HEIGHT_MASK` returns `-EINVAL`. GEN6 packs tile height, fetch count and left skip into pitch word 2; `vc6_upm_size` uses stride `ALIGN(width, 128)` for SAND128 and `ALIGN(width, 96) * 4 / 3` for P030 | `vc6_plane_mode_set`, `vc6_upm_size` | read from source |
| A8 | For a linear NV12 buffer made by a producer, even width and height and `pitch >= width` are the natural layout (UV plane is half height, same pitch), and the source reads no stricter rule, so a tight-pitch buffer should pass; whether the kernel's `drm_framebuffer` creation or the vc4 BO import adds an alignment demand was not read | A1, A4, A6 | inferred |

## 5. Cross-check with the repository

Statements about the repository and its other docs are compared to the source rows above.
"Their tag" is the tag that other file gives, not a measurement made for this page.

| # | Repository statement | Compared with source | Tag |
|---|---|---|---|
| X1 | `docs/platform-capabilities.md` (BCM2712 section): the `IN_FORMATS` blob is identical on all five planes read, with NV12, NV21, NV16, NV61, YU12, YV12, YU16, YV16, YU24, YV24, P010, P012, P016, S010, S012, S016 in the linear list (their tag: observed 2026-11-28). It also lists P030 | Agrees with Y1 to Y6: one list for all plane types, P030 present on HVS6 as Y6 predicts | inferred (agreement) |
| X2 | The same page lists NV12 and NV21 with Broadcom codes 3, 4 and 5, plus P030 under code 4 (observed 2026-11-28 by that page) | Source Y8 and Y9: NV12 SAND128 (code 3) and SAND256 (code 5?) are plausible; code 4 (SAND64 or the P030 variant) is the pair `profile/vc4.rs` removes. The code-to-name mapping in this note's source reading was not verified | inferred |
| X3 | The same page shows `COLOR_ENCODING` BT.601/709/2020 default BT.709 and `COLOR_RANGE` limited/full default limited (their tag: observed 2026-11-28) | Matches C1 exactly | inferred (agreement) |
| X4 | `crates/composition-drm/src/profile/vc4.rs`: NV12 at 1:1 needs LBM because chroma vertical filtering is forced to polyphase; HVS6 UPM costs one handle per colour plane; HVS6 removes T-tiled and SAND64 pairs | Matches S3, S4, S8, Y8 | inferred (agreement) |
| X5 | `profile/vc4.rs` says the YUV trait covers NV12, NV21, NV16 and YUV420 only | Source offers also YVU420, YUV422/YVU422, YUV444/YVU444, P010-P016, S010-S016 (Y5, Y6); these would not get LBM/UPM accounting from the planner and are left to `TEST_ONLY` | inferred |
| X6 | `docs/platform-capabilities.md` (BCM2712 section): probe lists 32 formats because `MAX_FORMATS` is 32; the dropped ones are the XB12... and P010..S016 tail | Not a driver fact. NV12 is within the first 32 (position 21) so the harness sees it | inferred |

## 6. What this means for the Video + UI scenario

All inferred from the rows above.

1. Any of the 16 shared overlays (and the primary) can in principle carry NV12. Y3 gives no
   reason to put the video on a particular plane. The UI ARGB layer can sit on the primary and
   the video on a higher-zpos overlay, or the reverse; z-order is the planner's.
2. The cost is an LBM slot and two UPM handles for the video layer (S9). With one video layer
   this is far below any budget in `profile/vc4.rs`.
3. Set `COLOR_ENCODING` and `COLOR_RANGE` explicitly to what the NV12 data holds, or accept
   BT.709 limited (C2, C6).
4. Use a linear NV12 buffer with even dimensions to avoid unread alignment rules (A8). SAND
   NV12 would need a Broadcom-modifier buffer the harness does not produce.
5. HVS6 handling of a source rectangle smaller than 2 pixels is `-EINVAL` (S2); a crop should
   keep at least one chroma sample.

## 7. Not read, so open

- `vc4_hvs.c` (LBM and UPM allocator sizes, dlist), `vc4_regs.h` field widths, `vc4_bo.c`
  allocation alignment, `vc4_kms.c`.
- Differences between `rpi-6.12.y` and the pinned 6.18 commit.
- Whether SAND64 is the code-4 modifier in the topology page (X2).
- The behaviour of `TEST_ONLY` for NV12 with a scaled or cropped source. Nothing on a board
  was run for this page.
