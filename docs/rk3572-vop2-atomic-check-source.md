# RK3572 VOP2 at the Rockchip vendor kernel `develop-6.12`: every reason plane or CRTC atomic check refuses (read from source, 2026-12-20)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read 2026-12-20 on a host. No board was used and no device was touched. This page
is a source-read note for the WP5 compositor trial of the OK3572-C
([`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md), [`wp5-trial-advise.md`](wp5-trial-advise.md),
[`wp5-trial-runbook-ok3572.md`](wp5-trial-runbook-ok3572.md)). In that trial a plane that
`composition_core::advise` assigns and the kernel refuses with `TEST_ONLY` counts as a
finding for the engine's capability data. This page is the RK3572 counterpart of
[`rk3588-vop2-atomic-check-source.md`](rk3588-vop2-atomic-check-source.md): it lists every path
through which the VOP2 driver of this SoC refuses a plane or CRTC in the atomic check,
says whether the trial's capability file
[`rk3572-ok3572c.xcheck`](../crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c.xcheck)
(`XC` below) states the rule, and lists where the source contradicts the xcheck (§5).
It is portability evidence only. It makes no M1, M2 or M3 claim. It changes neither the
xcheck nor the scenes.

Tags: **read from source** (a statement about a file at the pinned commit, with line
numbers counted on that copy), **inferred** (reasoning across more than one source row, or
from a source row plus a quoted board fact), **observed** (a dated board fact quoted from an
existing record; this page adds none), **not measured**.

## 1. Kernel and source pin

- Kernel the board reports: `6.12.58`, the Forlinx vendor kernel (observed 2026-12-19,
  [`board-regression-ok3572-c-2026-12-19.md`](board-regression-ok3572-c-2026-12-19.md), Kernel row;
  the same on 2026-12-12 and 2026-12-13). The scout of the same day found nothing
  that contradicts it (`wp5-compositor-scout-ok3572-2026-12-19.md`).
- Which tree: the SoC has no mainline VOP2 table (`rk3572` has zero hits in mainline
  `rockchip_vop2_reg.c`, read from source in [`rk3572-display-source.md`](rk3572-display-source.md) Q1), so
  the board's display path is the Rockchip BSP driver, not mainline (inferred from that page).
  Forlinx's own tree (`OK3572-linux-source`, `kernel-6.12`) is a packaged tarball and was
  **not fetched**; this page reads the closest public tree instead.
- Tree read: Rockchip vendor kernel `rockchip-linux/kernel`, branch `develop-6.12`, commit
  `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`
  (<https://github.com/rockchip-linux/kernel/tree/470f9dccbdc42e7b8a824d0a5c5640a10e9457d2>),
  the same pin as [`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md)
  and [`rk3572-display-source.md`](rk3572-display-source.md). Its Makefile says 6.12.69, so it is newer
  than the board's 6.12.58; no tag names the commit. Whether the Forlinx tree equals it in
  the files below is **not measured**. A Forlinx difference would show as a refusal this
  page cannot explain (§4 step 7).
- The files were fetched per file at that commit into the dependency cache (line counts
  and sha256, first 16 hex, read from source):

  | Short | File (under `drivers/gpu/drm/rockchip/`) | Lines | sha256 (first 16) |
  |---|---|---|---|
  | `V2C` | `rockchip_drm_vop2.c` | 20194 | `d98722fab93691d8` |
  | `REG` | `rockchip_vop2_reg.c` | 7591 | `d52e1faab40ddb8f` |
  | `VH` | `rockchip_drm_vop2.h` | 548 | `33eea9ca37b798c4` |
  | `RFB` | `rockchip_drm_fb.c` | 413 | `bacd29f8d829a625` |
  | `RDV` | `rockchip_drm_drv.c` | 3465 | `f48094bd680570dc` |
  | `RDH` | `rockchip_drm_drv.h` | 1051 | `2ceb14c1782644ae` |

- DRM core files (`drm_atomic.c`, `drm_atomic_helper.c`, `drm_plane.c`, `drm_property.c`)
  were **not** fetched from the vendor tree. Where this page names a core check it
  repeats what [`rk3588-vop2-atomic-check-source.md`](rk3588-vop2-atomic-check-source.md) read at mainline
  `v6.18.55` (function names only, no line numbers; the vendor 6.12 core may differ in
  detail). Repository files: `XC` = the xcheck above.

## 2. The check path, in order

Read from source (vendor driver) or repeated from the RK3588 note (core):

1. **Property set**: range properties and bitmask properties are checked by the core (as
   in the RK3588 note §2).
2. **Core plane check** (`drm_atomic_plane_check`): CRTC and FB together, `possible_crtcs`,
   format in the plane's list, `format_mod_supported` (here `rockchip_vop2_mod_supported`,
   `V2C:3102-3150`, installed in the plane funcs at `V2C:9204`), coordinate overflow,
   source inside the FB.
3. **Driver check**: `rockchip_atomic_check` = `drm_atomic_helper_check`, then (only with
   `CONFIG_DRM_DISPLAY_DP_HELPER`) `drm_dp_mst_atomic_check` (`RFB:359-372`, table at
   `RFB:375-379`). `normalize_zpos = true` (`RFB:412`). Then each plane's
   `vop2_plane_atomic_check` (`V2C:7610-7830`, hook `V2C:8831`) and each CRTC's
   `vop2_crtc_atomic_check` (`V2C:12938-13006`, hook `V2C:16743`).
4. **Framebuffer creation** (before any atomic check): every pitch must be a multiple of
   4, else `-EINVAL` at `ADDFB2` (`RFB:328-334`); an AFBC modifier runs
   `drm_gem_fb_afbc_init` (`RFB:348-355`). A wrong buffer shows as a framebuffer error, not
   as a `TEST_ONLY` refusal.

## 3. Windows of the SoC

Read from source (`REG:5183-5493`, `rk3572_vop_win_data`; details also in
[`rk3572-display-source.md`](rk3572-display-source.md) Q1 and [`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md) §2):

| Window | Type | VP | Max input | Up/down (data) | Rotation set | Modifiers |
|---|---|---|---|---|---|---|
| Esmart0-win0 | primary | VP0 | 4096x4096 | 8 / 8 | `REFLECT_Y` | linear |
| Esmart1-win0 | primary | VP1 | 4096x4096 | 8 / 8 | `REFLECT_Y` | linear |
| Cluster0-win0, Cluster1-win0 | overlay | VP0, VP1 | 4096x4096 | 8 / 4 | `REFLECT_X`, `REFLECT_Y` | 16 AFBC 32x8, RFBC 64x4, tiled 4x4 mode 0/1, linear (`REG:378-455`) |
| Cluster0-win1, Cluster1-win1 | overlay, `CLUSTER_SUB` | VP0, VP1 | 2048x4096 | 8 / 4 | same | same; refused at `plane_init` unless `support-multi-area` (`V2C:18184-18187`) |
| Msmart0-win0 | overlay | VP0 | 4096x4096 | 8 / 8 | `REFLECT_Y` | linear |
| Msmart1-win0 | overlay | VP1 | 2048x4096 | 8 / 8 | `REFLECT_Y` | linear |
| Cursor0, Cursor1 | cursor | VP0, VP1 | 256x256 | 1 / 1 | `REFLECT_Y` | `format_modifiers` (linear) |

The board lists eight planes, the two `win1` planes failed to init (observed 2026-12-14,
[`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md) §1 quoting the session record), so the rules for
`CLUSTER_SUB` below apply only if a Forlinx device tree sets `support-multi-area`
(inferred; not measured). No window of this SoC lists a rotation of 90, 180 or 270: the
`rotation` property holds `ROTATE_0` plus the window's reflect bits
(`V2C:18232-18234`). The blend modes are none, premultiplied and coverage for every plane
(`V2C:18167-18168`, `18236`).

## 4. Every refusal, point by point against the RK3588 note

Columns: **Rule (errno)**; **Source**; **RK3588 note** (the row of the same topic there);
**XC** (does the xcheck state it); **Engine** (can the capability model state it).
Every Rule and Source cell is read from source unless it says inferred.

### 4.1 Format and modifier

| # | Rule (errno) | Source | RK3588 | XC | Engine |
|---|---|---|---|---|---|
| F1 | The FB format must be in the plane's format list, else `-EINVAL` (core). Lists: Cluster `formats_for_rk3576_cluster` (27 entries, `REG:78-107`), Esmart `formats_for_vop3_esmart` (30, `REG:153-185`), Msmart `formats_for_msmart` (25, `REG:186-224`), Cursor `formats_for_cursor` (14, `REG:225-`). The driver then needs a hardware code: `vop2_convert_cluster_format` / `vop2_convert_format` return `-EINVAL` ("unsupported format") for anything else (`V2C:2659-2762`, called at `V2C:7708-7712`) | `REG:78-260`, `V2C:2659-2762`, `V2C:7708-7714` | F1 same; the RK3588 lists are shorter and have no 2101010 on Esmart | yes: `format` lines per plane | yes: `PlaneCaps::formats` |
| F2 | The core does not check the modifier against the plane's list because the driver has `format_mod_supported`. `rockchip_vop2_mod_supported` refuses: `DRM_FORMAT_MOD_INVALID`; `Y210` unless AFBC or RFBC; any non-linear modifier not in the plane's AFBC/RFBC/tiled list; and (RK3568 or RK3588 only) the Cluster-linear and XRGB2101010 rules. `LINEAR` is accepted for every other format on every window | `V2C:3102-3150` | F2-F5: same hook. **Differs**: the RK3588 refusals of linear 2101010 and linear Cluster YUV are gated on `VOP_VERSION_RK3588` here (`V2C:3121`, `7771-7782`) and do not apply to the RK3572 | partly (F3-F4) | yes |
| F3 | Linear on a Cluster is accepted for every Cluster format except `Y210`, including the formats the table comments "non-Linear mode only" (`YU08`, `YU10`, `YUYV`, `VUY888`, `VUY101010`). The comment is not enforced on this SoC. The xcheck lists these formats with linear (observed 2026-12-13, [`rk3572-ok3572c.xcheck`](../crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c.xcheck) header), which agrees with the source (inferred) | `REG:99-106`, `V2C:3102-3150` | F4/F7 (RK3588 same: nothing enforces the comment) | yes (listed as observed); no `Y210` linear pair, which matches the `Y210` refusal | yes |
| F4 | Any non-linear modifier must be in the plane's list (`rockchip_afbc`, `rockchip_rfbc`, `rockchip_tiled`: `RDV:643-676`, `V2C:3070-3100`). Only Cluster lists non-linear ones; Esmart, Msmart and Cursor list linear only, so **they refuse every AFBC, RFBC or tiled buffer** | `RDV:643-676`, `REG:5253-5259` and the other windows | F6 same for Esmart (RK3588 Cluster has nine 16x16 AFBC variants, here 16 variants of 32x8 AFBC) | partly: only the `0x800000000000022` pair (AFBC 32x8 split) is listed, on six formats (§5 C2) | yes (flat pair list) |
| F5 | After the list test `mod_supported` returns true only if the format has an AFBC, tiled or VOP3-tiled code, by an `||` over the three converters that does not look at which kind of modifier it is: an AFBC modifier with `NV12` passes because `NV12` has a tiled code. Whether the hardware then decodes it is not decided by the check (inferred from the `||`) | `V2C:3148-3150`, `V2C:2780-2860` | none | no | no |
| F6 | `afbc_en` (AFBC or RFBC modifier) and a tiled modifier at once give `-EINVAL` ("afbc and tiled format can't be enabled at same time"); with one modifier value this cannot occur for a listed modifier, so it is a guard (inferred) | `V2C:7745-7757` | no equivalent | n/a | n/a |
| F7 | AFBC-sized buffers are checked at `ADDFB2` (pitch multiple of 4 and the AFBC size rules), not at `TEST_ONLY` | `RFB:328-355` | `RFB:47-53` there | n/a | n/a |

### 4.2 Scaling, size and position

| # | Rule (errno) | Source | RK3588 | XC | Engine |
|---|---|---|---|---|---|
| S1 | A window that has scaling registers gets scale `src/dst` in [1/8, 8] on both axes from `drm_atomic_helper_check_plane_state(..., min 1/8, max 8, can_position true, can_update_disabled true)`; outside it `-ERANGE`. A window without them (**Cursor**, whose register block has no `scl`) gets `DRM_PLANE_NO_SCALING`, so only exact 1:1 passes. The limit is the same for Cluster and Esmart and Msmart | `V2C:7627-7628`, `7679-7684`; cursor regs `REG:4189-4210` (no `scl` member; read from source, the absence is inferred from reading that block) | S1 same, [1/8, 8] on every window | **partly** (§5 C1): Cluster down 4x, Esmart/Msmart 8x, Cursor `none` | partly |
| S2 | The per-window `max_upscale_factor` / `max_downscale_factor` (Cluster 8/4, others 8/8, cursor 1/1) are **not** compared in the atomic check. They only feed the immutable `SCALE_RATE` property (`V2C:18259-18262`) and a test for "does this window scale" (`V2C:17952`). So the Cluster's "down 4" is advice to userspace, not a kernel refusal | `V2C:18259-18262`, `V2C:17952`, `REG:5253-5290` | S2 same | see C1 | n/a |
| S3 | Source wider or higher than the window's `INPUT_WIDTH` / `INPUT_HEIGHT` (the data `max_input`) gives `-EINVAL` ("Invalid source ... max input"): 4096x4096, Esmart/Cluster/Msmart0; Msmart1 2048x4096; cursor 256x256. In splice mode (`hdisplay` above the VP limit) the width doubles; not reachable at 1080p (inferred) | `V2C:7650-7653`, `7725-7733`, `18247-18252` | S3: RK3588 `max_input 4096x4320` | yes: `max_source` per plane matches the data (§5) | yes |
| S4 | Source or destination under 4x4: `pstate->visible = false`, **returns 0** ("min size is 4x4"). Not a refusal: `TEST_ONLY` accepts, the plane is not shown. A destination fully off the CRTC is the same: the core marks it invisible and the driver logs "is invisible" and returns 0 | `V2C:7686-7692`, `7715-7723` | S4/S5 same | yes for off-screen (`edge=accept`, observed 2026-12-13 per the xcheck header); no for 4x4 | no minimum size in `PlaneCaps` |
| S5 | Destination may lie partly or wholly off the CRTC (`can_position = true`) | `V2C:7679-7681` | S5 same | yes: `full_output=0` | yes |
| S6 | **Msmart minimum width** (RK3572 only): with an Msmart grid blob attached (`msmart_data`), source width must be 17 or more for NV12/NV21/NV16/NV61/NV24/NV42 and 16 or more otherwise, else `-EINVAL`; the grid check also refuses too many grids and a grid under 4x4. Without the blob (the normal case for a compositor) neither runs | `V2C:7391-7415`, `7736-7743`, `7824-7832`, `7426-7570` | none | no | no (a Msmart-only property blob; a compositor does not set it, inferred) |
| S7 | Core: coordinate overflow `-ERANGE`; source outside the FB `-ENOSPC` | core, via the RK3588 note S7 | S7 | n/a | n/a |

### 4.3 Rotation and reflection

| # | Rule (errno) | Source | RK3588 | XC | Engine |
|---|---|---|---|---|---|
| R1 | The rotation property holds `ROTATE_0` plus the window's set: Esmart, Msmart, Cursor `REFLECT_Y`; Cluster `REFLECT_X` and `REFLECT_Y`. `ROTATE_90/180/270` is in no window's set, so any rotation is refused at property set. (The code tests for 90 and 270 together, `V2C:7675`, but they are not reachable.) The RK3588 Cluster exposes 90 and 270 | `REG:5253-5290` and the other windows, `V2C:18232-18234`, `V2C:7660-7677` | R1: RK3588 Cluster has 90/270 | yes: `transforms` `normal,flip_h,flip_v` on Clusters, `normal,flip_v` elsewhere | yes |
| R2 | **Cluster, linear buffer**: `REFLECT_X` (or 90/270) is refused with `-EINVAL` ("Unsupported linear rotation"). `REFLECT_Y` on a linear Cluster is accepted. With AFBC, both reflections are accepted | `V2C:7785-7792` | RK3588 R4: no such rule | **no**: `flip_h` is listed on Clusters 149 and 167 with no buffer condition (§5 C3) | no |
| R3 | **Cluster, tiled buffer**: both reflections and any rotation are refused ("Unsupported x/y mirror") | `V2C:7794-7800` | none | no | no |
| R4 | Splice mode only (`hdisplay` above the VP limit; not at 1080p): refuses X mirror and rotation, a Cluster sub-window, and a window that is not a left window | `V2C:6985-7020` | none | n/a | n/a |

### 4.4 Alignment

| # | Rule (errno) | Source | RK3588 | XC | Engine |
|---|---|---|---|---|---|
| O1 | **No odd-x refusal for YUV.** `vop2_linear_yuv_format_check` only adjusts offsets (NV12/NV21 x and y to even; NV15/NV20 to 4 pixels here, 8 on RK3568/RK3588/RK3528/RK3562; NV30 x to 4) and prints a warning. Its return value is ignored (`V2C:7808`). So the RK3588 refusal "Yuv format not support odd xpos" has no counterpart: an odd offset is accepted and silently moved. A `TEST_ONLY` accept does not prove the picture is exact | `V2C:7022-7160`, `V2C:7808` | O1: RK3588 refuses with `-EINVAL` | no | no |
| O2 | `RK3576` and `RK3528` and `RK3562` also align the NV12 source height to 2 lines; `RK3572` does not appear in that list | `V2C:7022-7160` (the NV12 branch) | none | no | no |

### 4.5 Plane-to-port binding, zpos and the per-output plane count

| # | Rule (errno) | Source | RK3588 | XC | Engine |
|---|---|---|---|---|---|
| B1 | A plane may go only to a CRTC in its `possible_crtcs`, else `-EINVAL` (core). `possible_crtcs` is made from `possible_vp_mask` by `vop2_win_get_possible_crtcs` (`V2C:18306-18324`): Esmart0 and Msmart0 and Cursor0 VP0 only; Esmart1 and Msmart1 and Cursor1 VP1 only; both Clusters either | `V2C:18306-18324`, `REG:5183-5493` | B1, B2 | yes: `outputs=` masks 0x1, 0x2, 0x3 (observed 2026-12-13) | yes |
| B2 | The two Esmart windows are the primary planes, one per VP (type `PRIMARY`); the Clusters, Msmarts and cursors are not | `REG:5185-5230` | RK3588: first free Cluster per VP | yes: `kind=primary` on 59 and 106 | yes |
| Z1 | `zpos` is a mutable range 0 .. `registered_num_wins - 1`, default the window index. `registered_num_wins` counts every window entry in the table (ten), set before any plane fails to init, so the range is 0..9 even with eight planes registered (read from source, `V2C:19097-19197`, `18237`; board: 0..9, observed 2026-12-13 per the xcheck header) | `V2C:18237`, `V2C:19197` | Z1: 0..7 | yes: `zpos=0..9` | yes |
| Z2 | Equal or gappy zpos values are not refused; `normalize_zpos` sorts them | `RFB:412` | Z2 | n/a | n/a |
| C1 | **No per-output plane count.** `vop2_crtc_atomic_check` does the splice decision, refresh-rate, post-CSC, ACM, Dolby Vision and HDMI VRR bookkeeping and returns 0 in every path (`V2C:12938-13006`). There is no loop over the CRTC's planes and no `nlayers` comparison (as already read in [`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md) §3, `nplanes` has no hit in `V2C`). The RK3588 budget "planes on the CRTC at most `nlayers`" **does not exist here** (inferred from the contrast) | `V2C:12938-13006` | C1: refused above 4 planes per VP | yes: no `group` line, none needed | yes |
| C2 | The upper bound is structural: VP0 can be fed by Esmart0, Cluster0, Cluster1, Msmart0 and Cursor0 (five planes, four non-cursor), VP1 likewise. A sixth plane on one VP cannot exist, because the core refuses a plane not in `possible_crtcs` | `REG:5183-5493` | n/a | yes by `outputs=` | yes |
| C3 | Commit-time rules the check cannot show: the cursor must be the top `zpos` entry (`DRM_ERROR("Cursor must at the top layer")` and a skipped zpos setup, `V2C:14049-14056`), and "Cluster1 AFBC before Cluster0" only warns (`V2C:8761-8770`) | `V2C:14049-14056`, `V2C:8761-8770` | none | n/a | n/a |
| C4 | Cluster two-window mode (`CLUSTER_SUB`, only if registered): same modifier as win0, win1 inside 2048 pixels, win0 must be enabled, and (RK3572 and later) no YUV with AFBC | `V2C:6889-6944`, `V2C:7802-7806` | RK3588 has no win1 plane | n/a on this board | n/a |
| C5 | No per-VP `max_output` test in the atomic check; the dclk and 4096/2048 output limits belong to the mode check (`mode_valid`), not read here (not measured). VP1 is at most 2048x2048 (`REG:2314-2315`, read from source in [`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md) §4) | `REG:2277-2335` | C6 | n/a | n/a |

## 5. Contradictions with `rk3572-ok3572c.xcheck`

Each line: the xcheck claim, what the source says, which way the advice can go wrong.

- **C1. Scaling `down:0x40000` (4x) on Clusters 149 and 167.** The atomic check has no
  4x test (S2); it accepts 1/8 as on Esmart. The xcheck is **stricter** than the kernel:
  advise will not ask for a Cluster downscale between 4x and 8x that the kernel would take.
  No refusal follows; it is a missed chance. (Read from source; the "down 4" in the data is
  quoted from [`rk3572-display-source.md`](rk3572-display-source.md).) Whether the hardware gives a good picture
  above 4x is not measured.
- **C2. AFBC pairs.** The xcheck lists one modifier (`0x800000000000022`, AFBC 32x8 with
  split) on six RGB formats, because the probe prints at most 32 pairs per plane
  (the xcheck header). The source accepts, per Cluster, the 16 AFBC 32x8 variants, RFBC
  64x4 and the two 4x4 tiled modes for the formats that have the matching hardware code
  (F2, F4, F5). So the xcheck is **narrower** than the kernel: no refusal follows, but an
  advice cannot use another variant, and `XR24`/`AR24` with the other variants and RGB888,
  RGB565 or YUV AFBC pairs are not claimed. Fixing it needs a probe of the full
  `IN_FORMATS` blob, not a source value.
- **C3. `flip_h` on Clusters, with no buffer condition.** The xcheck gives
  `transforms=normal,flip_h,flip_v` to planes 149 and 167. The source refuses `REFLECT_X`
  on a Cluster whose buffer is linear (R2) and any reflection on a tiled buffer (R3). The
  xcheck is **wider** than the kernel for linear buffers: an advice that puts `flip_h` on a
  Cluster with a linear client buffer would be refused with `-EINVAL` ("Unsupported linear
  rotation") in `TEST_ONLY`. This is the one claim the source contradicts in a way that can
  show up as a refusal; none of the four trial scenes contains a flip or transform line (read from source: grep of
  the four `rk3572-ok3572c-*.scene` files, 2026-12-20), so the trial would not meet it. A capability finding for the engine's data if a
  scene ever does. The model has no "transform needs AFBC" rule (Engine column R2).
- **C4. `max_source`.** `4096x4096` on Esmart0, Esmart1, Clusters and Msmart0, `2048x4096`
  on Msmart1 and `256x256` on cursors agree with the data (S3). **No contradiction**.
  Checked here, not a finding.
- **C5. Odd YUV offsets, Msmart width, 4x4 minimum.** Not claimed by the xcheck and, unlike
  RK3588, none is a refusal on a normal request (O1, S4, S6). **Not a contradiction**: they
  are silent adjustments (§4.4), and the engine cannot state them.
- **C6. Linear formats on the Cluster that the table calls "non-linear only".** The
  xcheck lists `YU08`, `YU10`, `YUYV`, `VU24`, `VU30` linear on the Clusters (observed
  2026-12-13). The source agrees that the kernel accepts them (F3). **No contradiction**;
  the comment in the source table is not enforced. Only `Y210` linear is refused and the
  xcheck does not list it.
- **C7. `zpos` 0..9, `alpha`, `blend=opaque,premul,coverage`, `full_output=0`, no group
  line, CRTC 94 and 141.** All agree with Z1, §3, S5 and C1.
- **Not contradicted but not stated:** a window not in `possible_crtcs` of CRTC 94 or 141
  (B1) is stated by `outputs=`. The Cluster `win1` planes are not in the xcheck because the
  board did not register them (§3).

Compared with the RK3588 note: the RK3588 `max_source` over-claim (7680 high) has no
counterpart here (4096 is the data value), and neither have the 4-plane budget or the
linear-Cluster-YUV refusal (both absent from this source). One rule is new: C3 (R2).

## 6. Reading a TEST_ONLY refusal of the advice (RK3572)

Inferred from §4. Sort a refusal of an advised plane set on the OK3572-C:

1. **`-EINVAL` with "Unsupported linear rotation"** in `dmesg`: R2 / C3. An advice put
   `flip_h` on a Cluster with a linear buffer. A capability finding (the xcheck over-claims).
2. **`-EINVAL` with "Unsupported x/y mirror ... tiled format"**: R3, a reflection on a
   tiled buffer. The frame, not the xcheck, set it.
3. **`-EINVAL` with "Invalid source: ... max input"**: S3. A source above the window's
   limit. A capability finding if the xcheck listed that size, otherwise the scene.
4. **`-ERANGE`**: scale outside [1/8, 8] (S1), or a cursor not at 1:1. The Cluster 4x rule
   in the xcheck makes this unreachable for Clusters; on the cursor it would point at the
   frame.
5. **`-EINVAL` with "unsupported format"** or a core "invalid pixel format": F1 / F2, a
   format or modifier pair the plane does not list. All xcheck pairs are accepted pairs
   (observed 2026-12-13), so this points at the frame's buffer or at a Forlinx patch.
6. **`-EINVAL` with "afbc and tiled" or a Cluster two-window message**: F6 or C4; neither
   is expected on this board.
7. **A refusal from a count of planes on one CRTC**: not expected from this source (C1). If
   it happens with linear buffers, the board's kernel differs from the pin (as stated in
   [`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md) §6), which is a finding of its own.
8. **Accepted but the plane is not seen**: S4 (under 4x4 or fully off the CRTC), or a silent
   offset adjustment (O1). Not a refusal.

Left-over planes on the CRTC from an earlier client stay in a commit that does not
disable them, because `normalize_zpos` adds every plane of the CRTC (as RK3588 Z3; the
core part was read there, inferred for this tree). That is a harness matter, not
capability data.

## 7. Not covered

- The Forlinx 6.12.58 kernel tree: not fetched, not read (§1). All lines are of the
  Rockchip vendor tree `develop-6.12` at the pinned commit, which is newer.
- The vendor DRM core (`drm_atomic*.c`, `drm_plane.c`): not read; core rules are repeated
  from the RK3588 note's mainline reading.
- The board device tree (`support-multi-area`, `disable-afbc-win`, `disable-win-move`,
  per-window AFBC disabling): not read; effects inferred from the board's plane list.
- Mesa / GL modifier output for the client buffers: not this note.
- Hardware effects: the source does not say what the hardware does for the silent
  adjustments or for two Clusters decoding AFBC at once (they share one decoder):
  **not measured**.
