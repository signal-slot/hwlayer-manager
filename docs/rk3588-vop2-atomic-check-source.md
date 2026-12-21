# RK3588 VOP2 at v6.18.55: every reason plane or CRTC atomic check refuses (read from source, 2026-12-19)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read 2026-12-19 on a host. No board was used and no device was touched. This page
is a source-read note for the WP5 compositor trial
([`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md), [`wp5-trial-advise.md`](wp5-trial-advise.md)).
In that trial, a plane that `composition_core::advise` assigns and the kernel refuses with
`TEST_ONLY` counts as a finding for the engine's capability data. This page lists every
path through which the NanoPC-T6's kernel refuses a plane or CRTC in the atomic check.
For each path it says whether the trial's capability file
[`rk3588-nanopc-t6.xcheck`](../crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck)
and the engine's capability model (`crates/composition-core`) express the rule. That way a
refusal can be sorted into one of three causes: a real capability gap, a rule the model
cannot state, or something outside the advice (left-over planes, the harness).
It is portability evidence only. It makes no M1, M2 or M3 claim.

Tags: **read from source** (a statement about a file at the pinned tag, with line numbers
counted on that copy, or about a file of this repository at the tip this page was written
on), **inferred** (reasoning across more than one source row, or from a source row plus a
quoted board fact), **observed** (a dated board fact quoted from an existing record; this
page adds none).

## 1. Kernel and source pin

- Kernel of the NanoPC-T6: `6.18.55-current-rockchip64`, observed 2026-12-14
  (`conditions-before.txt`, line 2)
  and observed 2026-12-15 ([`board-regression-nanopc-t6-2026-12-15.md`](board-regression-nanopc-t6-2026-12-15.md), Kernel row).
- Vendor kernel or not: the records name the image Armbian (observed 2026-12-19,
  [`board-regression-nanopc-t6-2026-12-19.md`](board-regression-nanopc-t6-2026-12-19.md), Board row;
  "Armbian kernel" in [`board-regression-ok3572-c-2026-12-12.md`](board-regression-ok3572-c-2026-12-12.md), observed 2026-12-12).
  The `-current-rockchip64` suffix is Armbian's name for its kernel built from mainline
  stable plus Armbian's patch set. It is not the Rockchip BSP vendor kernel, whose VOP2
  driver is a different and much larger file (inferred from the naming; the record does not
  say "vendor kernel", and Armbian's patches were not read). **Caveat:** if Armbian patches
  `rockchip_drm_vop2.c`, the board may differ from this page. So far every board fact
  quoted below agrees with the mainline source (inferred, §4).
- Tree read: Linux stable (`git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git`),
  tag `v6.18.55`, tag object `5c70e682251f50354711645fd494be38495f46ec`, peeled commit
  `725bd2f3c81d54edccb66fead01d4c0c222e2231`. That is the exact upstream tag of the board's
  version, so no "closest" tag had to be picked (read from source: `git ls-remote`,
  2026-12-19). The checkout went into the dependency cache as a sparse, depth-1 fetch.
- It is the same pin as [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md)
  and [`liftoff-vop2-afbc-five-plane-source.md`](liftoff-vop2-afbc-five-plane-source.md). The first
  three files hash the same as listed there (read from source, sha256 first 16 hex):

  | Short | File | Lines | sha256 (first 16) |
  |---|---|---|---|
  | `V2C` | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` | 2796 | `75ad7a38cfb51ebe` |
  | `REG` | `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c` | 2622 | `31fcc3a4faf842dc` |
  | `VH` | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.h` | 866 | `7f9afbb90c999824` |
  | `RFB` | `drivers/gpu/drm/rockchip/rockchip_drm_fb.c` | 85 | `3e56fe8623cce821` |
  | `DAH` | `drivers/gpu/drm/drm_atomic_helper.c` | 4078 | `3dba1fd87a54aad7` |
  | `DAT` | `drivers/gpu/drm/drm_atomic.c` | 1922 | `35b4259fe48107c9` |
  | `DAU` | `drivers/gpu/drm/drm_atomic_uapi.c` | 1570 | `8e3357e19fea9747` |
  | `DPL` | `drivers/gpu/drm/drm_plane.c` | 1822 | `c48bb5967842f96f` |
  | `DPR` | `drivers/gpu/drm/drm_property.c` | 999 | `00546353964d9b50` |

Repository files are cited by path and line at the tip this page was written on:
`XC` = `crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck`,
`CAPS` = `crates/composition-core/src/caps.rs`, `PLN` = `crates/composition-core/src/planner.rs`,
`TA` = `crates/composition-fake/examples/trial_advise.rs`.

## 2. The check path, in order

The order in which a `TEST_ONLY` commit is checked (read from source):

1. **Property set** (`DAU:1021` → `DPR:933-971`). A range property outside its range, or a
   bitmask property with an undeclared bit, fails before any check runs. A rotation value
   needs exactly one `ROTATE_*` bit (`DAU:529-536`).
2. **Core plane check** `drm_atomic_plane_check` (`DAT:599-696`, called at `DAT:1475`).
   It checks CRTC and FB set together, `possible_crtcs`, format and modifier, CRTC
   coordinates overflow, the source inside the FB, and damage clips.
3. **Driver check**: `rockchip_drm_mode_config_funcs.atomic_check = drm_atomic_helper_check`
   (`RFB:62-66`). That runs the modeset checks, then `drm_atomic_normalize_zpos`, because
   `normalize_zpos = true` (`RFB:84`, `DAH:1115-1119`). Then every plane's
   `vop2_plane_atomic_check` (`DAH:1041`, `V2C:995-1065`) and every CRTC's
   `vop2_crtc_atomic_check` (`DAH:1058`, `V2C:1819-1839`).

## 3. Every refusal, with the model's coverage

Columns: **XC** = does the trial's xcheck state the rule? **Engine** = can the capability
model (`CAPS`) plus the planner's static checks (`PLN:596-656`) state it at all? Answers:
yes, no or partly. Every "Rule" cell is read from source at the cited lines. Every XC and
Engine cell is read from source in this repository, except where the cell says inferred.

### 3.1 Format and modifier

| # | Rule (errno) | Kernel source | XC | Engine |
|---|---|---|---|---|
| F1 | The FB format must be in the plane's format list, else `-EINVAL` ("invalid pixel format") | `DAT:632-639`, `DPL:916-926`. Lists: Cluster `formats_cluster` (14), `REG:58-73`; Esmart `formats_esmart` (21), `REG:106-128`; bound per window at `REG:1121-1267` | **yes**: `format` lines per plane, `XC:57-88` (Cluster), `XC:193-213` (Esmart) | **yes**: `PlaneCaps::formats` (`CAPS:84`), checked as a (format, modifier) pair (`PLN:606-612`, `RejectReasons::FORMAT`) |
| F2 | Because the driver has `format_mod_supported`, the core does **not** check the modifier against the plane's modifier list. `rockchip_vop2_mod_supported` decides instead (`DPL:928-930`, `V2C:386-425`, hook at `V2C:1420`) | `V2C:386-425` | partly (see F3-F6) | yes (one flat pair list can hold any accepted set) |
| F3 | `DRM_FORMAT_MOD_INVALID` is refused | `V2C:392-393` | yes (never listed) | yes |
| F4 | `LINEAR` is accepted on **every** RK3588 window, Cluster included. The "Cluster needs AFBC" refusal is RK3568 only (`V2C:395-403`, `V2C:414-415`). Board: linear accepted on Cluster, observed 2026-11-28 (quoted in [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) §3) | `V2C:395-415` | **partly**: no linear pair on Clusters (`XC:57-88`), so the advice under-claims. It never puts a linear buffer on a Cluster, which never causes a refusal (`XC:35-41` says so) | yes |
| F5 | On RK3588, `XRGB2101010`/`XBGR2101010` need a listed AFBC modifier; linear is refused ("Only support 32 bpp format with afbc"). Board: XR30/XB30 linear ADDFB `EINVAL`, observed 2026-11-28 (same page, §3) | `V2C:405-412` | yes: XR30/XB30 appear only with AFBC modifiers (`XC:57-58`, `71-72`, `85-86`) | yes |
| F6 | Any other modifier must be in the plane's modifier list (`rockchip_afbc`, `V2C:372-384`), and the format must map to an AFBC format code (`V2C:220-254`, `V2C:424`). Cluster list: nine Arm AFBC 16x16 variants (`REG:203-238`). Esmart list: linear only (`REG:198-201`), so **Esmart refuses every AFBC buffer** | `V2C:417-424` | **partly**: only 32 pairs per Cluster plane, with three of the nine modifiers (`0x…01`, `0x…41`, `0x…11`, the last for four formats only; `XC:57-88`). Against 126 pairs observed 2026-11-28 (`XC:35-41`). Under-claim only, never an over-claim. Esmart lists linear only (`XC:193-213`): yes | yes |
| F7 | The Cluster's YUV formats (`YU08`, `YU10`, `YUYV`, `Y210`) carry the comment "non-Linear mode only" (`REG:69-72`). Nothing in the RK3588 path enforces it (F4) | `REG:69-72`, `V2C:395-415` | yes (listed with AFBC only) | yes |

AFBC buffers that are wrongly sized or have the wrong block size are refused at `ADDFB2`
(`RFB:47-53`, `drm_gem_fb_afbc_init`), before any atomic check. They show up as a
framebuffer error, not as a `TEST_ONLY` refusal. See
[`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) §3 for those
rules (read from source there).

### 3.2 AFBC limits in the atomic path

| # | Rule | Kernel source | XC | Engine |
|---|---|---|---|---|
| A1 | No AFBC-specific refusal exists in `vop2_plane_atomic_check` or `vop2_crtc_atomic_check`: no stride, width-alignment, rotation-with-AFBC or AFBC-count test (`V2C:995-1065`, `V2C:1819-1839`) | — | n/a | n/a |
| A2 | Silent adjustments in `atomic_update` (never an error). An AFBC `actual_w` that is not a multiple of 4 is rounded down to a multiple of 4 (`V2C:1247-1251`). A stride not 64-pixel aligned with X-mirror or rotate 90/270 only prints a debug line (`V2C:1296-1299`) | `V2C:1247-1251`, `1296-1299` | no | no. A `TEST_ONLY` accept does not prove the picture is exact (inferred) |

### 3.3 Scaling and minimum and maximum sizes

| # | Rule (errno) | Kernel source | XC | Engine |
|---|---|---|---|---|
| S1 | Scale `src/dst` must lie in [1/8, 8] on both axes, for **every** window, Cluster and Esmart alike. Otherwise `-ERANGE` from `drm_atomic_helper_check_plane_state`. The check uses the rotated, **unclipped** rectangles; clipping comes after it (`DAH:928-944`) | `V2C:1007-1008`, `V2C:1023-1027`, `DAH:931-939` | **partly**: Esmart 8x up and down (`XC:192`, `215`, `238`, `261`) matches. Cluster says 4x (`XC:56`, `90`, `124`, `158`), an under-claim. Board: both classes exactly 8x, 1/8.03 refused with `ERANGE`, observed 2026-12-07 ([`rk3588-vop2-session-downscale-2026-12-07.md`](rk3588-vop2-session-downscale-2026-12-07.md)) | yes: `ScaleLimits` per plane (`CAPS:46-51`, `CAPS:86`), checked per axis on the clipped layer (`PLN:583-594`, `PLN:615-631`, inputs from `PLN:404-441`). The ratio is the same before and after an exact clip (inferred) |
| S2 | The per-window `max_upscale_factor`/`max_downscale_factor` fields (Cluster 4, Esmart 8, `REG:1136-1137`, `REG:1212-1213`) are **not read** by the atomic check. The only users are their declaration (`VH:200-201`) and the data tables | `VH:200-201` | — (the source of the xcheck's "Cluster 4x" is probably these fields as quoted by the design, inferred) | — |
| S3 | Source wider than 4096 or higher than **4320** gives `-EINVAL` ("Invalid source") (`rk3588_vop.max_input = { 4096, 4320 }`) | `V2C:1045-1053`, `REG:2570` | **partly, over-claim**: `max_source=4096x7680` on every plane (`XC:56` etc.). A source 4321..7680 high would be advised and refused. The 7680 comes from [`rk3588-backend-design.md`](rk3588-backend-design.md) (`XC:12-14`), which does not match this kernel (inferred). No trial scene comes near it (1920x1080 output) | yes: `max_source` (`CAPS:88`, `PLN:632-637`) |
| S4 | Source **or** destination under 4x4 (after clipping): the plane is marked not visible and the check **returns 0**. This is not a refusal: `TEST_ONLY` accepts, and the plane is not shown ("min size is 4x4" in the log) | `V2C:1036-1043` | no | **no**: no minimum size in `PlaneCaps` (`CAPS:75-99`). A `TEST_ONLY` accept would hide a plane the advice expects to see (inferred) |
| S5 | The destination may lie partly or wholly off the CRTC: `can_position = true`, `can_update_disabled = true` | `V2C:1023-1025`, `DAH:922-926`, `DAH:941-958` | yes (`full_output=0`, `XC:56` etc.) | yes: `full_output_only` (`CAPS:98`, `PLN:650-652`) |
| S6 | Esmart with horizontal downscale and `actual_w % 16 == 1`: the width is cut by one pixel. A destination past `hdisplay`/`vdisplay` is trimmed. Both happen silently in `atomic_update` | `V2C:1209-1246` | no | no (not a refusal) |
| S7 | Core: CRTC coordinates that overflow `INT_MAX` give `-ERANGE`. A source rectangle outside the FB gives `-ENOSPC` | `DAT:643-652`, `DAT:655-676` | n/a (buffer data, not capability) | n/a. The engine takes the source as given (inferred) |

### 3.4 Rotation and reflection

| # | Rule (errno) | Kernel source | XC | Engine |
|---|---|---|---|---|
| R1 | Cluster0-3 expose `rotation` = ROTATE_0, ROTATE_90, ROTATE_270, REFLECT_X, REFLECT_Y. Esmart0-3 expose ROTATE_0 and REFLECT_Y. A bit outside the property's set (for example ROTATE_180, which no window declares) fails at property set, `-EINVAL` | `REG:1131-1132` (Cluster0; same at the other Clusters), `REG:1207` (Esmart0; same at the others), `V2C:2298-2301`, `DPR:954-959` | **partly**: `transforms=-` on every plane (`XC:56` etc.). The advice never sends a transformed layer to a plane, so it causes no refusal but under-claims the Clusters | **partly**: per-plane `transforms` mask (`CAPS:94`, `PLN:647-649`) over Normal, Rotate90/180/270, FlipH, FlipV (`TA:155-162`). Combined values the kernel accepts (rotate-90+reflect-x; reflect-x+reflect-y, which equals 180) have no single `Transform` (inferred) |
| R2 | Exactly one ROTATE bit per value | `DAU:529-536` | n/a | n/a |
| R3 | Board: Cluster planes accept rotate-0/90/270, reflect-x, reflect-y, rotate-90+reflect-x and reflect-x+reflect-y, and refuse rotate-180. Esmart accepts rotate-0 and reflect-y only. Observed 2026-11-28 ([`rk3588-vop2-session-rotation-2026-11-28.md`](rk3588-vop2-session-rotation-2026-11-28.md), plane table) | agrees with R1 (inferred) | — | — |
| R4 | No check refuses rotation together with AFBC, YUV or scaling. Rotation only swaps the axes for the scale check (`DAH:928`) | `V2C:995-1065` | n/a | yes: the axes are swapped before the scaling check (`PLN:575-581`) |

### 3.5 Odd offsets

| # | Rule (errno) | Kernel source | XC | Engine |
|---|---|---|---|---|
| O1 | Any YUV FB (`fb->format->is_yuv`: NV12/21/16/61/24/42/15/20/30, YUYV and the other packed 4:2:2, the Cluster YUV formats) with an **odd source x** (`src.x1 >> 16`, after clipping) gives `-EINVAL` ("Yuv format not support odd xpos"). The source comment says clipping can produce the odd x | `V2C:1055-1062` | no | **no**: no source-alignment rule in `PlaneCaps`. The planner's clip (`PLN:482-553`) can produce an odd source x for a YUV layer that crosses the left edge (inferred) |
| O2 | No odd-y, odd-width or odd-destination refusal for any window. RK3568 Esmart's even-`dst_w` rule is applied silently (`V2C:599-609`) | `V2C:599-609` | n/a | n/a |

### 3.6 Window-to-video-port binding

| # | Rule (errno) | Kernel source | XC | Engine |
|---|---|---|---|---|
| B1 | A plane may only go to a CRTC in its `possible_crtcs`, else `-EINVAL` | `DAT:625-630` | **yes**: `outputs=` mask (`XC:56`, `90`, ...) | yes: `PlaneCaps::outputs` (`CAPS:82`, `PLN:601-603`) |
| B2 | How `possible_crtcs` is built. Every RK3588 window has `possible_vp_mask` = VP0-3 (`REG:1126` etc.). At probe, each connected VP takes the first free window marked `PRIMARY` (Cluster0-3 are marked so, `REG:1139` etc.) as its primary, with `possible_crtcs` = that CRTC alone (`V2C:2381-2418`). Every other window becomes an overlay on all connected VPs (`V2C:2420-2450`) | `V2C:2381-2450` | yes: 33 reaches CRTC 81 only (0x1), 39 reaches only CRTC 82, which is not in the file (0x0, `XC:32-34`, `XC:90`), the others 0x1 (inferred agreement) | yes |
| B3 | A plane with CRTC and no FB, or FB and no CRTC, gives `-EINVAL` | `DAT:609-617` | n/a | n/a (harness frame shape) |

### 3.7 zpos

| # | Rule (errno) | Kernel source | XC | Engine |
|---|---|---|---|---|
| Z1 | `zpos` is a range property 0..`registered_num_wins - 1` = 0..7 on every window, default = window index. A value outside it fails at property set, `-EINVAL` | `V2C:2304-2305`, `DPR:943-946` | **yes**: `zpos=0..7` (`XC:56` etc.). Board: 0..7 on every plane, observed 2026-12-15 (regression record, Planes row) | yes: `Zpos::Range` (`CAPS:59-64`). The planner gives strictly rising values inside the range (`PLN:785-797`) |
| Z2 | Equal or non-contiguous zpos values are **not** refused: `normalize_zpos` sorts them, with ties broken by plane id | `RFB:84`, `DAH:1115-1119` | n/a | n/a |
| Z3 | Normalisation adds **every plane currently on the CRTC** to the state (`drm_atomic_helper_crtc_normalize_zpos`, `drm_blend.c`). A plane left enabled by an earlier client (fbcon's plane 33 on CRTC 81, observed 2026-12-14 in `conditions-before.txt`) therefore stays in the commit unless the frame disables it (inferred) | `DAH:1115-1119` | n/a | n/a. This matters for C1 |

### 3.8 Cluster and Esmart rules, and the CRTC check

| # | Rule (errno) | Kernel source | XC | Engine |
|---|---|---|---|---|
| C1 | **Per-VP layer budget**: `vop2_crtc_atomic_check` counts every plane on the CRTC in the new state and returns `-EINVAL` with no message of its own if `nplanes > vp->nlayers`. `nlayers = win_size / nvps` is fixed at probe, 8 windows divided by the VPs with an output in the device tree (`V2C:2478-2487`). With two CRTCs (81 and 82) the budget is 4 per CRTC (inferred; device tree not read). Board: five planes on CRTC 81 refused, four accepted, observed 2026-11-28 and 2026-12-14 (quoted in [`liftoff-vop2-afbc-five-plane-source.md`](liftoff-vop2-afbc-five-plane-source.md) §1) | `V2C:1819-1839` (test `V2C:1830-1836`), `V2C:2478-2487`, `REG:2574` | **no**: no `group` line. The file's own note says it "cannot express" the 5-plane refusal (`XC:47-48`). That is not quite right: a `group consumers=any planes=33,39,45,51,57,63,69,75 capacity=4` line (format read at `TA:232-250`) would express it for the one output (inferred; the xcheck is not changed here) | **yes, unused**: `ResourceGroup` with `LayerTraits::ANY` limits how many member planes are enabled (`CAPS:128-147`, `PLN:695-705`) |
| C2 | The budget counts planes, not window classes: AFBC, Cluster against Esmart, size and format play no part | `V2C:1830-1836` | n/a | n/a |
| C3 | Cluster windows: AFBC-capable (`WIN_FEATURE_AFBDC`), 14 formats, the nine-AFBC modifier list plus linear (F4), rotation 90/270 and both reflections. Only `win0` of each Cluster is registered upstream, so no Cluster sub-window (win1) pairing rule exists in this kernel | `REG:1093-1200` | yes for formats and modifiers (partly, F6); rotation partly (R1) | yes / partly as above |
| C4 | Esmart windows: linear only, 21 formats (8 RGB, 9 two-plane YUV, 4 packed 4:2:2), REFLECT_Y only. Multi-region ("4 Multi-region", `REG:1097`) is not exposed as planes | `REG:106-128`, `REG:1202-1266` | yes (formats); rotation partly (R1) | yes |
| C5 | Gamma LUT: wrong size gives `-EINVAL`. A second CRTC enabling the LUT while one is in use, without seamless update, gives `-EINVAL`. Only when `GAMMA_LUT` changes | `V2C:1792-1817` | n/a | n/a (the trial sets no LUT) |
| C6 | No per-VP `max_output` test in the atomic check: `vp->data->max_output` is not read in `V2C`, and `mode_fixup` always returns true (`V2C:1439-1446`) | `V2C:1439-1446` | n/a | n/a |
| C7 | No shared-resource rule (AXI read IDs, line buffers) refuses a commit: the AXI IDs are fixed per window (`REG:1106-1119` comment, `V2C:1266-1270`) | `V2C:1266-1270` | n/a | n/a |

## 4. Reading a TEST_ONLY refusal of the advice

Inferred from §3. Use these steps to sort a refusal of an advised plane set on the
NanoPC-T6 (6.18.55):

1. **`-EINVAL` and more than four planes on CRTC 81 in the commit, counting planes left on
   (fbcon's 33)**: the C1 budget. If the advice itself has five or more planes, the engine
   lacks the C1 data: a capability finding, fixable with a `group` line. If the advice has
   four or fewer and a left-over plane made it five, it is a harness or frame finding, not
   capability data.
2. **`-ERANGE`**: scaling outside [1/8, 8] (S1) or a coordinate overflow (S7). With the
   current xcheck (Cluster 4x, Esmart 8x) the advice cannot exceed 8x, so an `-ERANGE` on
   advised scaling would point to a different ratio in the frame than in the scene
   (rounding, rotation) rather than to the capability data.
3. **`-EINVAL` with "Invalid source: ... max input"** in `dmesg`: S3, the xcheck's 7680
   over-claim. A capability finding.
4. **`-EINVAL` with "Yuv format not support odd xpos"**: O1. A rule the model cannot state.
   Report it as a model gap, not as wrong data.
5. **`-EINVAL` with a `[PLANE:..] invalid pixel format` debug line**: F1/F5/F6. This
   cannot come from the xcheck's own pairs (all are accepted pairs, F4-F6). It would point
   to the frame's buffer, or to an Armbian patch.
6. **Accepted but the plane is not seen**: S4 (under 4x4) or S6 trims. Not a refusal.

Every rule in §3 that the board was tried on agrees with this source: F4, F5 (observed 2026-11-28),
S1 (observed 2026-12-07), R3 (observed 2026-11-28), C1 (observed 2026-12-14),
Z1 (observed 2026-12-15). That gives no sign that the Armbian patch set changes these
paths (inferred).

## 5. Not covered

- Armbian's patch set for `current-rockchip64`: not read (§1).
- The board's device tree (the number of VPs with an output, which sets `nlayers`): not
  read. The value 4 is inferred from the two CRTCs.
- The Rockchip BSP kernel's VOP2 driver: not read. It does not apply to this board.
- Whether the trial harness frames disable planes they do not use (§3.7 Z3, §4 step 1):
  not checked here. It belongs to the trial items.
