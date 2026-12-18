# Prediction: the Cluster scaling run with AFBC frame-layer buffers on the NanoPC-T6 (RK3588 / VOP2), 2026-12-18

Read-from-source prediction plus a host fake replay, written **before** the plan item `t6-cluster-afbc` runs.
It says, for each of the 11 frames of `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588-cluster-scaling.xcheck` (opt-in `liftoff-afbc-layers on`, result `a30d85d3`), which plane libliftoff `c4226a7` should pick, and whether the VOP2 driver should accept a 2x, 4x, 5x and 8x scale on a Cluster window at `TEST_ONLY`, so the board run can confirm or contradict it.
**Portability evidence only. No M1, M2 or M3 claim.** No board was touched, nothing was run on a board, and no speed claim is made (`apply_ns` and `test_ns` are not predicted).

Companion pages in the same style: [`liftoff-board-expect-rk3588-afbc-comp-source.md`](liftoff-board-expect-rk3588-afbc-comp-source.md) (composition buffer, 35 frames), [`liftoff-vop2-afbc-five-plane-source.md`](liftoff-vop2-afbc-five-plane-source.md) (the CRTC layer budget), [`rk3588-vop2-scale-transform-source.md`](rk3588-vop2-scale-transform-source.md) (the scale bound, earlier read).

Tags: **read from source** (file and lines), **inferred** (reasoning, to be checked by the run), **host** (a line the host replay printed on 2026-12-18; fake model, not a board answer).

Sources read:
- Linux `v6.18.55` (gregkh/linux tag; the pin of the earlier VOP2 pages), files fetched on 2026-12-18 into `$CONNECTED_DEPS_DIR/linux-v6.18.55/`. Short names and line numbers below are of those copies. `V2C` = `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (2796 lines, sha256 `75ad7a38cfb51ebe…`, same as the five-plane page's copy); `VH` = `rockchip_drm_vop2.h`; `REG` = `rockchip_vop2_reg.c` (2622 lines); `DAH` = `drivers/gpu/drm/drm_atomic_helper.c` (4078 lines); `DRC` = `drivers/gpu/drm/drm_rect.c`.
- libliftoff `c4226a7` (the pin of `build-liftoff.sh`): `alloc.c`, `plane.c`.
- The frame file named above; `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md` ("AFBC frame-layer opt-in").
- Not re-read: the board's own kernel build and device tree (distribution patches: see [`rk3588-armbian-vop2-patches.md`](rk3588-armbian-vop2-patches.md)); `FRAC_16_16`'s definition (taken as `(mult << 16) / div`, inferred).

## 1. Result in one paragraph

- **Plane libliftoff picks:** Cluster **33** on every AFBC frame (all 9), Esmart **75** on the linear control frame (inferred; §3).
- **VOP2 `TEST_ONLY` on a Cluster window:** 1x, 2x, 4x **and also 5x and 8x** should be accepted, up and down, because `vop2_plane_atomic_check` passes the same 1/8..8 bounds for every window class and the Cluster `max_upscale_factor = 4` / `max_downscale_factor = 4` fields are defined in `REG` but read by no code of `V2C` (read from source; §2). That 5x and 8x pass is **inferred** from it. The "Cluster 4x" limit of the frame file's comments is not enforced at `TEST_ONLY` by this kernel; whether the hardware renders 5x or 8x is outside what `TEST_ONLY` can show.
- **If the board refuses 5x and 8x** (a distribution patch, or a hardware check this page did not find), libliftoff would try Cluster 45 and 51, find no Esmart candidate for an AFBC buffer, and give `placed=0/1`, `planes=comp`. The host fake model gives exactly this on 4 frames (§5, **host**).
- **Host replay:** the Rust fake model refuses the 5x and 8x frames (its Cluster limit is the file's 4x), accepts the rest (**host**; §5). It is not a prediction of the kernel; the kernel prediction above differs from it on 4 frames.
- The page depends on three things the run must settle: the opt-in's `ADDFB2` of a zero-filled AFBC dumb buffer, the kernel build equal to `v6.18.55` here, and `GETFB2` reporting the modifier (§6).

## 2. VOP2 `v6.18.55`: what a `TEST_ONLY` commit checks for this request

| # | Statement | Where | Tag |
|---|---|---|---|
| K1 | RK3588 Cluster windows (`Cluster0-win0` … `Cluster3-win0`) carry `format_modifiers_afbc`, `.max_upscale_factor = 4`, `.max_downscale_factor = 4`, `WIN_FEATURE_AFBDC \| WIN_FEATURE_CLUSTER`. Esmart windows have no AFBC modifier list and 8 / 8 | `REG:1121-1141` (Cluster0), `:1142-1160` (Cluster1), `format_modifiers_afbc` at `REG:203-238`; Esmart0-win0 at `REG:1199-1216` (`format_modifiers` linear list, factors 8 / 8) | read from source |
| K2 | The two factor fields are declared in `struct vop2_win_data` | `VH:200-201` | read from source |
| K3 | **No code in `drivers/gpu/drm/rockchip/*.c` or `*.h` reads them**: `grep max_upscale_factor\|max_downscale_factor` finds only the assignments in `REG` and the two declarations in `VH` | grep of the fetched tree, 2026-12-18 | read from source |
| K4 | `vop2_plane_atomic_check` sets `min_scale = FRAC_16_16(1, 8)`, `max_scale = FRAC_16_16(8, 1)` for every plane and calls `drm_atomic_helper_check_plane_state(pstate, cstate, min_scale, max_scale, true, true)` | `V2C:995-1023` | read from source |
| K5 | `drm_atomic_helper_check_plane_state` computes `hscale`/`vscale` with `drm_rect_calc_hscale/vscale` against the two bounds; a scale outside gives `-ERANGE` ("Invalid scaling of plane"); then it clips to the CRTC mode (`drm_rect_clip_scaled`) and, with `can_position` true, accepts any position | `DAH:894-965` (scale check `:931-940`, clip `:942-944`, `can_position` `:958`) | read from source |
| K6 | `drm_rect_calc_hscale` returns `-ERANGE` only for `scale < min` or `scale > max` (strict); `drm_calc_scale` rounds the scale up above 1.0 and down below 1.0 ("most pessimistic") | `DRC:133-183` | read from source |
| K7 | After the helper: format must convert (`vop2_convert_format`, `V2C:1032`), source and destination at least 4x4 (`:1036-1042`), source within `max_input` (`:1045-1052`; RK3588 `{ 4096, 4320 }`, `REG:2565-2570`), a YUV source must not start at an odd x. Nothing else about scale, modifier or window class | `V2C:1030-1064` | read from source |
| K8 | `rockchip_vop2_mod_supported` (the plane's `format_mod_supported`): a non-linear modifier must be in the plane's own list (`rockchip_afbc`) and the format must convert to an AFBC format (`vop2_convert_afbc_format`; `AR24`/`XR24` give `ARGB8888`). It is a format-list check (ADDFB2 and `IN_FORMATS`), not a `TEST_ONLY` rule; the RK3568-only "Cluster supports only AFBC" rule is gated on `VOP_VERSION_RK3568` | `V2C:372-425`, `:386-397` | read from source |
| K9 | The per-CRTC layer budget: `vop2_crtc_atomic_check` returns `-EINVAL` when the number of planes in the CRTC's state exceeds `vp->nlayers`; `nlayers = win_size / nvps` (`V2C:1835`, `:2486`). On CRTC 81 the five-plane page gives 4. Every frame here has **one** plane, far inside it | `V2C:1819-1839`, `:2486`; [`liftoff-vop2-afbc-five-plane-source.md`](liftoff-vop2-afbc-five-plane-source.md) §3 | read from source (the value 4 is inferred there) |
| K10 | AFBC-specific work (`afbc_en`, `actual_w % 4`, header pointer, tile count, `AFBC_*` register writes) is in `vop2_plane_atomic_update`, which a `TEST_ONLY` commit does not run | `V2C:1149-1357` (the `actual_w % 4` check `:1248`) | read from source |

What follows for the five scales (inferred from K3-K7; the arithmetic is mine, not the kernel's output):

| Scale | Frame(s) | `src`/`dst` width | `hscale` (16.16) | Bounds `8192`..`524288` | Rule that could refuse |
|---|---|---|---|---|---|
| up 1x | `afbc-up-x1` | 128 / 128 | 65536 | in | none |
| up 2x | `afbc-up-x2` | 128 / 256 | 32768 | in | none |
| up 4x | `afbc-up-x4`, `afbc-xr24-up-x4`, `linear-up-x4` | 128 / 512 | 16384 | in | none |
| up 5x | `afbc-up-x5` | 128 / 640 | 13107 | in | none (K3: the Cluster 4 is not read) |
| up 8x | `afbc-up-x8` | 128 / 1024 | 8192 | in (equal to `min`, strict test K6) | none |
| down 2x | `afbc-down-x2` | 1024 / 512 | 131072 | in | none |
| down 4x | `afbc-down-x4` | 1024 / 256 | 262144 | in | none |
| down 5x | `afbc-down-x5` | 1280 / 256 | 327680 | in | none |
| down 8x | `afbc-down-x8` | 1024 / 128 | 524288 | in (equal to `max`) | none |

Both axes are equal on every frame, so `vscale` gives the same. Source sizes are at most 1280x1280 (K7: within 4096x4320) and destinations at most 1024x1024 (inside 1920x1080, so no clipping). **The kernel prediction for `TEST_ONLY` is therefore "accept" for all 9 AFBC rows and the linear row (inferred).** The two rows at exactly `8192` and `524288` sit on the strict boundary of K6; if the board's kernel differs (the page cannot see its patches), they are the first to flip.

## 3. libliftoff `c4226a7`: which plane

| # | Statement | Where | Tag |
|---|---|---|---|
| L1 | Planes are tried primary first, then by descending `zpos`: on this board 33, 75, 69, 63, 57, 51, 45; 39 has `outputs=0x0` and is never a candidate for CRTC 81 | `plane.c:133-148`; frame file plane lines (observed 2026-12-13 per the file) | read from source (plane order); the topology is **observed** by the file |
| L2 | `plane_check_layer_fb`: when the layer's FB has `DRM_MODE_FB_MODIFIERS` in its `GETFB2` flags and the plane has an `IN_FORMATS` blob, the (format, modifier) pair must be in the blob, else the plane is skipped before any `TEST_ONLY` | `plane.c:319-367`; `alloc.c:544-548` | read from source |
| L3 | AFBC `AR24`/`XR24` with `0x0800000000000041` is listed on Cluster 33, 39, 45, 51 and on no Esmart plane (their lists are linear `0x0` only) | frame file plane lines | read from the frame file (topology observed 2026-12-13) |
| L4 | A linear `AR24` FB with the flag is listed on no Cluster plane; Esmart 57, 63, 69, 75 list it | same | read from the frame file |
| L5 | One layer, nothing else: the search tries the first compatible plane; the first `TEST_ONLY` success gives score 1, which is the best possible, so the search stops there (early exit when `best_score >= score + min(remaining layers, remaining planes)`) | `alloc.c:470-523`, `:442-460` | read from source |

Consequences (inferred from L1-L5 and K9):

- **AFBC frames:** candidates are 33, 51, 45 (L1, L2, L3), in that order of `zpos`-descending-after-primary: 33 first. If the kernel accepts (§2), the layer lands on **Cluster 33** with one `TEST_ONLY` (`tests=1`).
- **Linear frame:** 33, 45, 51 are skipped by L2 and L4; the first Esmart plane in order is **75**, accepted with one `TEST_ONLY`.
- **If the kernel refused a Cluster plane:** the layer would try the next of 51, 45 (same window class, same K3/K4 answer), then no Esmart candidate (L2 skips them for an AFBC buffer): `placed=0/1`, `planes=comp`, `tests=3` (the count is three Cluster attempts; the plane count 33, 51, 45 comes from L1). That is what the host fake model prints for its 4 refused frames (§5).

## 4. Frame-by-frame prediction (all 11 frames; the kernel columns are inferred from §2, the plane columns from §3)

Columns: **scale** is the frame's `src`→`dst`; **Cluster limit 4x** says whether the scale is inside or beyond the file's stated Cluster figure; **libliftoff plane** the plane libliftoff should pick; **`TEST_ONLY`** the predicted kernel answer for that plane; **if board refuses** what the run would show instead.

| # | Frame | Buffer | Scale | Cluster limit 4x | libliftoff plane | `TEST_ONLY` | Predicted `result` | If board refuses (§3) | Tag |
|---|---|---|---|---|---|---|---|---|---|
| 0 | `afbc-up-x1` | 100 AFBC AR24 128² | 1x | inside | Cluster 33 | accept | `placed=1/1 planes=33 tests=1` | `0/1`, `comp` | inferred |
| 1 | `afbc-up-x2` | 100 | up 2x | inside | Cluster 33 | accept | `placed=1/1 planes=33 tests=1` | `0/1`, `comp` | inferred |
| 2 | `afbc-up-x4` | 100 | up 4x | on the limit | Cluster 33 | accept | `placed=1/1 planes=33 tests=1` | `0/1`, `comp` | inferred |
| 3 | `afbc-up-x5` | 100 | up 5x | **beyond** | Cluster 33 | **accept** (K3) | `placed=1/1 planes=33 tests=1` | `0/1`, `comp`, `tests=3` | inferred |
| 4 | `afbc-up-x8` | 100 | up 8x | **beyond** | Cluster 33 | **accept** (K6, equal to `min`) | `placed=1/1 planes=33 tests=1` | `0/1`, `comp`, `tests=3` | inferred |
| 5 | `afbc-down-x2` | 102 AFBC AR24 1024² | down 2x | inside | Cluster 33 | accept | `placed=1/1 planes=33 tests=1` | `0/1`, `comp` | inferred |
| 6 | `afbc-down-x4` | 102 | down 4x | on the limit | Cluster 33 | accept | `placed=1/1 planes=33 tests=1` | `0/1`, `comp` | inferred |
| 7 | `afbc-down-x5` | 103 AFBC AR24 1280² | down 5x | **beyond** | Cluster 33 | **accept** (K3) | `placed=1/1 planes=33 tests=1` | `0/1`, `comp`, `tests=3` | inferred |
| 8 | `afbc-down-x8` | 102 | down 8x | **beyond** | Cluster 33 | **accept** (K6, equal to `max`) | `placed=1/1 planes=33 tests=1` | `0/1`, `comp`, `tests=3` | inferred |
| 9 | `afbc-xr24-up-x4` | 101 AFBC XR24 128² | up 4x | on the limit | Cluster 33 | accept | `placed=1/1 planes=33 tests=1` | `0/1`, `comp` | inferred |
| 10 | `linear-up-x4` | 104 linear AR24 128² | up 4x | n/a (Esmart, 8x) | Esmart 75 | accept | `placed=1/1 planes=75 tests=1` | n/a (an Esmart refusal would be a new finding) | inferred |

Frames are numbered from 0 in file order. `apply=ok` is predicted on every row: libliftoff's own final `TEST_ONLY` of the allocation repeats the accepted request (the same assumption as the afbc-comp page, U6 there). A frame that ends `placed=0/1, planes=comp` is still `apply=ok` (host fake: all four refused frames print `apply=ok`).

Two rows are the **decisive ones for L-c and L-d**: rows 3 and 4 (up 5x, 8x) and rows 7 and 8 (down 5x, 8x). If the board accepts them, the Cluster "4x" limit of the leads page is an annotation only, not a `TEST_ONLY` rule, and the check "does the kernel refuse a Cluster 5x" has its answer. If it refuses them, something other than K3-K7 does it (a patch, or a check this page did not read), and the `--verbose` log of libliftoff names the plane and `errno`.

## 5. Host replay (Rust fake model; tag: host)

Run on 2026-12-18 on the integration-tip commit `a30d85d3`, in this task's workspace (nothing under the repository was changed).

- Driver: `tools/liftoff-crosscheck/build-liftoff.sh` built libliftoff `c4226a7`, libdrm 2.4.124 headers, the fake libdrm and the fake C driver `c/driver.c` (**host**; the build needed `meson`/`ninja`, which the script took from `$CONNECTED_DEPS_DIR/meson-venv`). The driver binary path is not recorded here.
- The fake C driver refuses `liftoff-afbc-layers` as an unknown record (frame file header, `PROTOCOL-real.md`). The replay therefore used a **copy of the frame file with the one `liftoff-afbc-layers on` line removed**, in `$TMPDIR`; nothing else was edited and the committed file is unchanged. In the fake, buffers carry their modifier from the `buffer` lines, so the plane candidacy (L2) is the same as on the board; no AFBC buffer is made (the fake has no memory).
- Commands (from `tools/liftoff-crosscheck/`): `<driver> --accept-all <copy>` and `cargo run -q -- run <copy> --driver <driver>`. Both exited 0 (**host**).

**`<driver> --accept-all`** (the fake kernel accepts everything; **host**): all 11 frames print `apply=ok placed=1 planes=33 tests=1`, except `linear-up-x4`, which prints `planes=75 tests=1`. This is the libliftoff plane choice with a permissive kernel, and it agrees with §3 on all 11 rows: Cluster 33 for the 9 AFBC frames, Esmart 75 for the linear frame.

**`run`, model `full`** (the Rust model with the file's per-plane scaling; **host**): 11 frames, 7 `both-accept`, 4 `both-reject`.

| Frame | `core` (Rust planner) | libliftoff against the fake model | `run` class |
|---|---|---|---|
| `afbc-up-x1`, `afbc-up-x2`, `afbc-up-x4`, `afbc-down-x2`, `afbc-down-x4`, `afbc-xr24-up-x4` | accept, plane 33 | `placed=1/1 apply=ok planes=33 tests=1` | `both-accept` |
| `linear-up-x4` | accept, plane **57** | `placed=1/1 apply=ok planes=75 tests=1` | `both-accept` (the two choose different planes; the class does not compare them) |
| `afbc-up-x5`, `afbc-up-x8`, `afbc-down-x5`, `afbc-down-x8` | reject (`NoPlane layer=0 OUTPUT \| FORMAT \| SCALING`) | `placed=0/1 apply=ok planes=comp tests=3` | `both-reject` |

Under the structural setting (no scaling rule) the same four frames are `liftoff-only` (core rejects, libliftoff accepts with `planes=33 tests=1`): 4 findings. Both facts are the fake model's, which reads the Cluster `up/down 0x40000` of the frame file as a hard limit (**host**).

**How the replay and §4 relate.** The fake's 4x Cluster limit is the frame file's own annotation, taken from the design table, not from the kernel. §2 (K3) says the kernel's `TEST_ONLY` does not enforce it. So on 4 of 11 frames (rows 3, 4, 7, 8) the **host fake and the kernel prediction disagree on purpose**: the fake shows what libliftoff does *when a Cluster plane refuses* (`comp`, `tests=3`, matching §3), the kernel column shows what `v6.18.55` is predicted to do. On the other 7 rows they agree. Which of the two the board shows is the result of the run.

Rust leg of `liftoff-crosscheck real`: no AFBC buffer can be made there (`src/real.rs` makes linear dumb buffers), so the 10 AFBC frames print `buffer-<id>-not-made` and only `linear-up-x4` is compared (frame file header; not re-run here, since `real` opens a device).

## 6. Things the board run could show instead

| Run shows | On which frames | Meaning |
|---|---|---|
| `skipped:` with reason `afbc-layer-layout` or an `ADDFB2` error, and a stderr line (`driver_real.c:872`) | all 10 AFBC frames | the kernel or the layout refuses the zero-filled dumb-backed AFBC buffer at `ADDFB2`, before any `TEST_ONLY`; nothing about scaling is learned (the afbc-comp page's first row; the AFBC-comp run of 2026-12-15 passed `ADDFB2` with this modifier) |
| `placed=0/1`, `planes=comp` on rows 3, 4, 7, 8 only | those 4 | the board refuses beyond 4x: the Cluster limit is enforced by something this page did not read; compare with the fake's output (§5) |
| `placed=0/1`, `planes=comp` on rows 2, 6, 9 too | 4x frames | the refusal is not the scale; look at the `--verbose` log (plane and `errno`) |
| `placed=0/1`, `planes=comp` on all AFBC rows | 9 | the AFBC layer is not accepted on Cluster 33 at all (a formats or modifier problem, or K10-type check at `TEST_ONLY` on the board's kernel) |
| `planes=33` on `linear-up-x4` | row 10 | contradicts L2/L4 (GETFB2 not reporting the flag, or a linear pair on the Cluster plane) |
| `planes=51` or `planes=45` on an AFBC frame | any | 33 was refused and the next Cluster window took the layer; that shows a per-window difference |
| `placed=0/1` on `linear-up-x4` | row 10 | a new finding for Esmart 75 at 4x: the Esmart limit is 8x (K1) |

## 7. Checklist for the board run

1. `liftoff-afbc-layers on` is in effect (the driver prints `afbc-layers: on` on stderr, `driver_real.c:1631`); no `skipped:` frame is expected.
2. Rows 0-9: `planes=33`; row 10: `planes=75`.
3. Rows 3, 4, 7, 8 (5x, 8x): record accept or refuse, with the `--verbose` log of a refusal; this is the answer to L-c and L-d.
4. Compare with the fake's output of §5 and with §4's "if board refuses" column.
5. Zeroed AFBC headers are never scanned out at `TEST_ONLY` (K10); a real commit is not part of this run.

All statements about the board's answer on this page are **inferred**; the host table is **host**. The board run, not this page, is the evidence. No speed claim, no cross-board claim, no M1, M2 or M3 claim.
