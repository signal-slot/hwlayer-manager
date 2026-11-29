# i.MX95 DPU: which planes take NV12, and with what limits (read from source)

Date: 2026-11-29. **Nothing here is observed.** No board was used and no
KMS property was read from a device. Every row is tagged `read from source`
(the cited file and function say it) or `inferred` (a conclusion drawn from
what was read, or from DRM core). Scope: the YUV question for the WP0 "Video +
UI" scenario (an NV12 layer on an overlay under an ARGB UI plane). It adds to,
and does not replace, `docs/imx95-dpu-source-6.6.md` (the Toradex 6.6.157
board kernel) and `docs/imx95-board.md`.

## Trees

| Tree | Ref | Commit | What was read |
|---|---|---|---|
| NXP `linux-imx` (`https://github.com/nxp-imx/linux-imx`) | branch `lf-6.12.y`, `Makefile` says `VERSION = 6`, `PATCHLEVEL = 12`, `SUBLEVEL = 49` | `df24f9428e38740256a410b983003a478e72a7c0` (`git ls-remote` on 2026-11-29) | `drivers/gpu/drm/imx/dpu95/`: `dpu95-plane.c`, `dpu95-kms.c`, `dpu95-fetchyuv.c`, `dpu95-fetchlayer.c`, `dpu95.h`, fetched raw at that commit |
| Toradex `linux-toradex` | `toradex_6.6-2.2.x-imx` | `64f85d65c112c45ceb6c7e0566885afc62b1a551` (6.6.157, the board kernel) | not re-read here; its rows are taken from `docs/imx95-dpu-source-6.6.md` and marked as such |

Paths below are relative to `drivers/gpu/drm/imx/dpu95/`. The clone and `git
fetch` were refused on this worker, so the files were read through a page
fetcher that returns text **without line numbers**; the line numbers in
`dpu95-plane.c` were counted by hand and are good to about two lines, and the
`dpu95-kms.c` numbers are named by function only. `dpu95-fetchunit.c`,
`dpu95-core.c`, `dpu95-crtc.c` and `dpu95-layerblend.c` were **not read at
`lf-6.12.y`** (see "Open").

## 1. Formats on the planes

| Fact | Where (`df24f9428e38`) | Tag |
|---|---|---|
| One format list serves every plane, primary and overlay alike: ARGB8888, XRGB8888, ABGR8888, XBGR8888, RGBA8888, RGBX8888, BGRA8888, BGRX8888, RGB565, **YUYV, UYVY, NV12, NV21** (13 entries) | `dpu95-plane.c:29-44` (`dpu95_plane_formats`); passed at `dpu95_plane_initialize`, `:625-629` | read from source |
| NV12 and NV21 are the only planar/semi-planar YUV formats; no YUV420 three-plane, no P010, no NV16/NV24 | same list | read from source |
| Linear modifier only; the modifier list given to `drm_universal_plane_init` is `NULL` | `dpu95_drm_plane_format_mod_supported`, `:109-114`; `:629` | read from source |
| So every plane the driver creates (2 primary + 5 overlay, per the 6.6 note) advertises NV12; no plane is excluded by type | `dpu95_plane_initialize` takes one list for all planes | read from source (7 plane count: from the 6.6 note, not re-read) |
| Whether the **plane** advertising NV12 can also be **used** for it depends on a free FetchYUV unit (section 2): the format list is not the real constraint | `dpu95_atomic_assign_plane_source_per_crtc` in `dpu95-kms.c` | inferred |

## 2. Which fetch unit takes NV12

| Fact | Where | Tag |
|---|---|---|
| Capability bits: `USE_FETCHECO` (bit 0), `USE_HSCALER` (1), `USE_VSCALER4` (2), `USE_VSCALER9` (3), `PACKED_YUV422` (4) | `dpu95.h:72-76` (`DPU95_FETCHUNIT_CAP_*`) | read from source |
| **FetchYUV** sets `cap_mask = FETCHECO \| HSCALER \| VSCALER4 \| VSCALER9 \| PACKED_YUV422`, in `dpu95_fy_init` | `dpu95-fetchyuv.c:16-20` (mask), `:223` (assignment) | read from source |
| `dpu95-fetchyuv.c` contains no `use_vs4` identifier and no SoC-revision test; every FetchYUV advertises VSCALER4 and VSCALER9 in its mask. At the 6.6.157 commit the same file drops `USE_VSCALER4` on silicon revision 1.0/1.1. Whether `lf-6.12.y` drops it elsewhere (`dpu95-core.c`) was **not read** | `dpu95-fetchyuv.c` whole file; 6.6 note row "Silicon rev 1.0 / 1.1" | read from source (absence in this file); core unread |
| **FetchLayer** (`dpu95_fl_init`) assigns neither `cap_mask` nor any `FETCHUNIT_CAP`; the struct comes from a zeroing allocation, so its mask is 0 | `dpu95-fetchlayer.c` (`dpu95_fl_init`, about `:87-125`) | read from source (mask 0: inferred from the absence of an assignment; `get_cap_mask` returning `fu->cap_mask` was not read, so doubly inferred) |
| There are no fetchwarp units in this driver: the unit types are FetchYUV, FetchLayer and FetchEco (6.6 note: FetchLayer 0,1; FetchYUV 0-3; FetchEco 0,1,2,9) | `dpu95.h`; 6.6 note "Hardware behind planes" | read from source (the fetchwarp name is from the task text; no `fetchwarp` file is under `dpu95/` in the files read, the directory listing itself was not read) |
| Per plane the atomic check computes `need_fe = fb->format->num_planes > 1`, `need_hs = src_w != dst_w`, `need_vs = src_h != dst_h`, `fb_is_packed_yuv422 = drm_format_info_is_yuv_packed() && drm_format_info_is_yuv_sampling_422()` and builds `cap_mask` from them | `dpu95-kms.c`, `dpu95_atomic_assign_plane_source_per_crtc`, about `:179-210` | read from source |
| A unit is taken only if available, `(cap_mask & unit_caps) == cap_mask`, and not bound to the other stream (no "hot migration"); none found gives `-EINVAL` ("failed to find fetchunit on stream%u") | same function, scan loop about `:212-258` | read from source |
| **NV12 therefore needs `USE_FETCHECO`, which only FetchYUV has.** An unscaled NV12 layer needs exactly `{FETCHECO}`; scaled horizontally adds `HSCALER`, scaled vertically adds `VSCALER4` | derived from the two rows above | inferred |
| NV12 is semi-planar 4:2:0, not packed 4:2:2, so it does **not** need `PACKED_YUV422`. YUYV/UYVY (packed 4:2:2, one plane) need `PACKED_YUV422` but not `FETCHECO` | `drm_format_info_is_yuv_packed` / `_sampling_422` calls in the cap-mask code | inferred (helper semantics from DRM core) |
| At most **4** layers can be YUV or scaled at once across both streams (4 FetchYUV); the two FetchLayer units carry only unscaled RGB layers. A 5th NV12 layer has no unit | 6.6 note "Hardware behind planes"; section above | inferred for the 6.12 count (unit counts read only at 6.6) |
| The chroma plane is fed through the unit's FetchEco: `dpu95_plane_atomic_update` sets `need_fetcheco` when `num_planes > 1`, programs the eco's stride from `fb->pitches[1]`, its base address from the UV base, and links it as the luma unit's dynamic source | `dpu95-plane.c:482-541` (update path) | read from source |
| `dpu95-fetchunit.c` (fetch unit order in the group list, which unit `list_for_each` visits first) was not read at 6.12. At 6.6.157 the scan visits FetchLayer0, FetchLayer1, then FetchYUV0..3; a plain RGB UI layer can therefore take a FetchLayer and leave the FetchYUV units for video | 6.6 note "Fetch unit order" | read from source at 6.6 only; **not read at 6.12** |

## 3. Scaling, size, alignment, pitch (these apply to NV12 as to any layer)

| Rule | Where | Tag |
|---|---|---|
| Scale limits passed to `drm_atomic_helper_check_plane_state`: `min_scale = FRAC_16_16(1, 2048)`, `max_scale = DRM_PLANE_NO_SCALING`, `can_position = true`, `can_update_disabled = false`: upscale up to 2048x per axis, **no downscale** | `dpu95_plane_atomic_check`, `dpu95-plane.c:400-403` | read from source (meaning of min/max: DRM core, inferred) |
| Source size at most 8192 x 8192 when "without scaling", judged `src_w == dst_w \|\| src_h == dst_h`; at most 2048 x 2048 when scaled on both axes. A layer scaled on one axis only gets 8192 | `dpu95_plane_check_max_source_resolution`, `:212-238`; constants `:25-27` | read from source |
| Zero source or destination width/height refused | `dpu95_plane_check_no_zero_res`, `:157-185` | read from source |
| Destination must lie inside the CRTC's adjusted mode (`x1<0`, `y1<0`, `x2>hdisplay`, `y2>vdisplay` refused) | `dpu95_plane_check_no_off_screen`, `:187-200` | read from source |
| Interlaced framebuffers refused | `dpu95_plane_check_no_deinterlacing`, `:202-210` | read from source |
| **Even source geometry for subsampled formats**: if `format->hsub == 2` the source width and x offset must be even; if `vsub == 2` the source height and y offset must be even. NV12 has `hsub = vsub = 2`, so width, height, x and y must all be even (YUYV/UYVY: width and x only) | `dpu95_plane_check_source_alignment`, `:240-270` (`:248-267`) | read from source (NV12 `hsub`/`vsub` = 2: DRM format table, inferred) |
| Luma plane: for NV12/NV21 `bpp` is set to 8 and the base address and pitch checks only fire for `bpp` 32 (4-byte) and 16 (the 16 bpp base test is 8-byte, a second test in the same function); **so no alignment or pitch-multiple test applies to the NV12 luma plane**; its pitch must be at most `0x10000` | `dpu95_plane_check_fb_plane_1`, `:284-339` (`:291-336`) | read from source |
| Chroma plane (`num_planes > 1`): UV base address must be 8-byte aligned (`uv_baseaddr & 0x7`), `pitches[1]` at most `0x10000` and even | `dpu95_plane_check_fb_plane_2`, `:341-367` | read from source |
| UV base address is `dma_addr + offsets[1] + pitches[1] * (y / vsub) + cpp[1] * (x / hsub)`, with `cpp[1]` = 2 for NV12 | `drm_plane_state_to_uvbaseaddr`, `:140-154` | read from source (`cpp[1]` = 2: DRM format table, inferred) |
| For a dumb-buffer NV12 producer this means: a page-aligned allocation with a chroma offset that is a multiple of 8, an even chroma pitch, and an even source rectangle, pass these checks. A source crop at odd coordinates is refused | derived | inferred |
| Hardware rules the code does not state (bandwidth, line-buffer depth for scaled YUV, burst alignment beyond these checks) are not covered here; no bandwidth check was found in the files read (6.6 note) | n/a | not measured |

## 4. Colour encoding and range

| Fact | Where | Tag |
|---|---|---|
| `drm_plane_create_color_properties` on every plane: encodings `BT601` and `BT709` only, ranges `LIMITED` and `FULL`; defaults **BT709** and **LIMITED** | `dpu95_plane_initialize`, `:652-658`; reset defaults `:73-75` | read from source |
| No BT.2020 encoding is offered | same call | read from source |
| A YUV framebuffer with BT709 **and** full range is refused (`-EINVAL`, "no BT709 full range support"). Allowed combinations for YUV: BT601 limited, BT601 full, BT709 limited | `dpu95_plane_check_no_bt709_full_range`, `:272-282` | read from source |
| The check tests `format->is_yuv`, so RGB framebuffers are not affected by these properties | same function | read from source |
| The properties exist on RGB-only use too; whether the hardware CSC is a fixed matrix per encoding or a programmable one, and which registers receive the choice, was not traced (`dpu95-fetchunit.c` unread at 6.12) | n/a | not read |
| A producer that writes BT.709 full-range NV12 must therefore either re-encode to limited range or choose BT601 for the commit | derived | inferred |
| The default pixel-blend mode, alpha, zpos (mutable 0..5), scaling filter (`DEFAULT`, `NEAREST_NEIGHBOR`) and absence of rotation match the 6.6 note | `:635-664`; 6.6 note rows | read from source (6.12 properties `:635-664`) |

## 5. What this means for "Video + UI" (inferred throughout)

- An NV12 layer can sit on any overlay plane, because every plane lists NV12; the constraint is the FetchYUV pool (4 units across both streams) and the single shared scaler pair. Inferred.
- An NV12 layer under an ARGB UI plane needs two distinct fetch units. The UI layer is unscaled RGB, so it can use a FetchLayer; the video layer takes a FetchYUV. The scan order decides which unit each gets and is known only for 6.6.157. Inferred.
- The plane with the lowest normalized zpos is blended opaque and ignores alpha and blend mode (6.6 note, `dpu95-layerblend.c`, not re-read). If the NV12 layer is the bottom plane it simply replaces the black background; the ARGB UI plane must then have a higher zpos for its alpha to show. Inferred from that row.
- The video layer must be upscaled or unscaled; a 1920x1080 NV12 source on a smaller panel needs a downscale, which this driver refuses. A source no larger than the panel mode is the usable case. Inferred from `max_scale = NO_SCALING`.
- The harness NV12 path (`crates/composition-drm/examples/plane_commit.rs`) was not checked against these rules in this note; whether its buffer layout satisfies the even-geometry and chroma-alignment rules is open.

## 6. Cross-check against the repository

| Repository statement | Where | This note | Verdict |
|---|---|---|---|
| FetchYUV (4 of 6 fetch units) can read YCbCr or feed a scaler; FetchLayer takes only unscaled RGB | `DriverProfile::Imx95Dpu` doc comment, `crates/composition-drm/src/profile.rs:40-44` | matches section 2 | same |
| `SCALED ∪ YUV` resource group of capacity 4 | `profile.rs:173` | NV12 consumes a FetchYUV; also scaled RGB does | same |
| `ANY` capacity 6, `SCALED_H` 1, `SCALED_V` 1 | `profile.rs:172-175` | one shared HScaler/VScaler | same |
| Upscale 2048x, no downscale; `max_source` 8192 with a 2048 scaled limit not modelled | `profile.rs:45-56` and the `apply` code | matches section 3 | same |
| NV12 and YUV format claims are "left as KMS reports them" | `profile.rs` comments; `docs/imx95-board.md` states no NV12 claim | the source lists NV12/NV21/YUYV/UYVY on every plane | consistent; format list is read from source, not observed |
| The profile has no rule for even source geometry, chroma alignment, BT709-full refusal | `profile.rs` | sections 3 and 4 | **not modelled**: such a frame passes the planner and is refused by `TEST_ONLY` |
| The profile does not model FetchYUV on the NV12 path needing FETCHECO separately from scaling | `profile.rs` | NV12 and "scaled" are one group of 4, as the source has them | same |
| Silicon rev 1.x has no VScaler4 (6.6): profile says it is observed revision 2.0 on 2026-11-28 | `profile.rs:49-53` | not re-observed here; 6.12 `dpu95-fetchyuv.c` has no rev test | not re-checked; core file unread at 6.12 |

## Open (not established by this note)

1. `dpu95-fetchunit.c`, `dpu95-core.c`, `dpu95-crtc.c`, `dpu95-layerblend.c` at `lf-6.12.y` were not read: fetch-unit list order, the 1.x revision handling, the CSC register programming and the zpos-0 opacity rule are only known from the 6.6.157 note.
2. Whether the board's kernel differs from the `lf-6.6` and `lf-6.12` sources in any plane rule: the board runs the Toradex 6.6.157 tree, not this branch.
3. Whether a 4:2:0 NV12 layer is actually accepted by `TEST_ONLY`, displayed with the right colours, and which `COLOR_ENCODING`/`COLOR_RANGE` pairs look correct: no board run. Nothing in this note is observed.
4. Decode path, protection or safety claims: out of scope. The DPU reads buffers; nothing here says where the NV12 data comes from.
5. The `plane_commit.rs` NV12 buffer layout against section 3 (even rectangle, chroma alignment 8, pitch even).
