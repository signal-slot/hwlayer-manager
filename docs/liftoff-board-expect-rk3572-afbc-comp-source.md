# Prediction: libliftoff with an AFBC composition buffer and `liftoff-modeset on` on the OK3572-C (RK3572 / VOP2), 2026-12-15

Read-from-source prediction for the board item `ok3572-c-afbc-modeset` (lead L-d on the RK3572), written **before** that run.
It says what libliftoff `c4226a7` in `driver_real` should answer on the Forlinx OK3572-C (RK3572, Forlinx vendor kernel 6.12.58) for every one of the 35 frames of `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck` when the frame file carries `liftoff-composition-layer on`, `liftoff-composition-modifier <AFBC modifier>` and `liftoff-modeset on` (`scripts/liftoff-frame-variant.sh --comp --comp-modifier <hex> --modeset`).
**Portability evidence only. No M1, M2 or M3 claim.** No board was touched for this page and nothing was run on one. No speed claim is made: `apply_ns` and `test_ns` are not predicted.

Companion pages in the same style: [`liftoff-board-expect-rk3588-afbc-comp-source.md`](liftoff-board-expect-rk3588-afbc-comp-source.md) (the same opt-in on RK3588), [`liftoff-board-expect-rk3572-modeset-source.md`](liftoff-board-expect-rk3572-modeset-source.md) ("the modeset prediction", linear composition buffer on this board). The run this page extends is [`liftoff-board-ok3572-c-2026-12-15.md`](liftoff-board-ok3572-c-2026-12-15.md) ("the 2026-12-15 page", runs `modeset-1` and `modeset-comp`). The RK3588 result it is compared with is [`liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md`](liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md) ("the T6 AFBC page"). The design is [`liftoff-afbc-composition-buffer-design.md`](liftoff-afbc-composition-buffer-design.md) ("the design").

Tags: **read from source** (file and lines named), **observed (board, DATE)** (quoted from a dated board page; comparison only, not new evidence), **inferred** (reasoning, to be checked by the run), **not measured** (no evidence either way). Every predicted cell of §5 is **inferred**.

## 1. Result in one paragraph

- **The AFBC composition buffer has no plane on this board.** libliftoff puts a composition layer on the primary plane only. The only primary plane on CRTC 94 is Esmart0 (plane 59), and it lists XR24 with the linear modifier only. So `plane_check_layer_fb` passes over plane 59 for the AFBC framebuffer before any `TEST_ONLY` commit, and the composition layer is never placed (read from source, libliftoff and the vendor VOP2 tables, §2; the plane list observed (ok3572-c, 2026-12-13) and (ok3572-c, 2026-12-14)).
- **Hence the L-a gain of the linear run is lost.** On frames 15, 16 and 34 there is no valid allocation: `placed=0/n`, every layer composed, `comp=-`. On frame 24 it is `placed=0/2`, `comp=-`. This is the RK3588 **linear** comp pattern (observed (nanopc-t6, 2026-12-14) and (nanopc-t6, 2026-12-15)), not the RK3588 AFBC one (inferred, §3).
- **The other 30 frames answer as the modeset runs of 2026-12-15**, with `comp=-`. Frame 29 stays `skipped:unsupported-format` (inferred, §3).
- **Predicted classes:** `same-split` 29, `liftoff-more-planes` 1 (frame 25), `advise-more-planes` 4 (frames 15, 16, 24, 34), `not-compared(liftoff-skipped)` 1 (frame 29). The linear modeset-comp run gave 32 / 1 / 1 / 1 (observed (ok3572-c, 2026-12-15)) (inferred).
- **The modifier decides only whether the frames are answered at all** (§4):
  - With an AFBC **32x8** modifier that the Cluster planes list (for example `0x0800000000000042` or `0x0800000000000002`), ADDFB2 accepts the buffer and the table of §5 applies (read from source, §2.3; inferred for this kernel).
  - With an AFBC **16x16** modifier (`0x0800000000000041`, the RK3588 pick, or `0x0800000000000001`), this board refused ADDFB2 with `EINVAL` on 2026-12-14. The run would then print `skipped:addfb-EINVAL` on 34 frames (inferred from that observation; the stand-in source does not show that refusal, §4).
- **No five-plane limit like RK3588's is reached.** No request with an AFBC plane reaches the kernel, because libliftoff refuses the buffer on 59 before any `TEST_ONLY` (inferred, §6). The stand-in vendor source has no plane-count check for VP0, and VP0 has 5 attachable planes (read from source, §6).

## 2. What the prediction rests on

### 2.1 Sources read (2026-12-15)

| Source | What | How obtained |
| --- | --- | --- |
| Rockchip vendor kernel `rockchip-linux/kernel`, branch `develop-6.12`, commit `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` (Makefile 6.12.69) | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` ("VV2"), `rockchip_vop2_reg.c` ("VREG"), `rockchip_drm_fb.c` ("RFB"), `rockchip_drm_gem.c` ("RGEM"), `rockchip_drm_drv.c`; core `drm_framebuffer.c` ("DFB"), `drm_gem_framebuffer_helper.c` ("GEMFB"), `drm_atomic.c` ("DATOM") | raw files of that commit from GitHub into `$CONNECTED_DEPS_DIR/rk-vendor-6.12-470f9dcc` (2026-12-15). It is the same pin as [`rk3572-vop2-afbc-cursor-source-2026-12-14.md`](rk3572-vop2-afbc-cursor-source-2026-12-14.md) §0 and [`rk3572-display-source.md`](rk3572-display-source.md) "Pins" |
| Mainline `v6.12.58` (stable tag) | `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c`, `rockchip_drm_vop2.c`, **only** to answer whether mainline supports the RK3572 | raw files of tag `v6.12.58` into `$CONNECTED_DEPS_DIR/linux-v6.12.58-rockchip` (2026-12-15) |
| libliftoff `c4226a7` (`c4226a79b7a52f59bb51789b1eda112658609125`, the pin of `tools/liftoff-crosscheck/build-liftoff.sh`) | `alloc.c`, `plane.c` | the pin's archive URL in that script, into `$CONNECTED_DEPS_DIR/libliftoff-c4226a7` (2026-12-15) |
| This repository at `4c765bd537e7` | `tools/liftoff-crosscheck/c/real/driver_real.c`, `PROTOCOL-real.md` "Composition modifier", `scripts/liftoff-frame-variant.sh`, the frame file, the probe fixture `fixtures/rk3572-ok3572-c-2026-12-13.probe.txt`, and the board pages and artifacts named below | the workspace |

**Which VOP2 source was read:** the vendor 6.12 tree above. It is a **stand-in** for the Forlinx 6.12.58 tree, which is not public (read from source, [`rk3572-display-source.md`](rk3572-display-source.md) "Pins"). Details may differ on the board; one known difference is in §4.

**Mainline does not support the RK3572 at all.** The `of_device_id` table of mainline `v6.12.58` `rockchip_vop2_reg.c` lists only `rockchip,rk3566-vop`, `rockchip,rk3568-vop` and `rockchip,rk3588-vop` (lines 501-507). The file has no `rk3572` and no `rk3576` string. In `rockchip_drm_vop2.c` the only `rk3576` strings are two comments (lines 1399 and 2012), and there is no `rk3572` string (read from source, grep, 2026-12-15).

### 2.2 The board side: planes, formats and modifiers

| # | Statement | Tag |
| --- | --- | --- |
| B1 | Five planes reach CRTC 94 (HDMI-A-1): primary **59** (Esmart0-win0), overlays **149** (Cluster0-win0), **167** (Cluster1-win0), **184** (Msmart0-win0), cursor **77**. `driver_real` registers these five (`--register crtc`). | observed (ok3572-c, 2026-12-13) (probe `KEPT` line, frame-file header lines 13-15); register rule read from source (modeset prediction S7) |
| B2 | **Plane 59 lists 30 formats, all with the linear modifier only.** XR24 is among them. So do 184 (25 formats) and 77 (14 formats). | observed (ok3572-c, 2026-12-13) (probe fixture, plane 59, 184 and 77 lines); observed (ok3572-c, 2026-12-14) ([`rk3572-afbc-cursor-preflight-2026-12-14.md`](rk3572-afbc-cursor-preflight-2026-12-14.md) §3: "Esmart, Msmart and Cursor list linear only"; `afbc-modifier-pick.py` finds nothing for 59, 184 or 77) |
| B3 | **Clusters 149 and 167 list 20 modifiers:** linear; 16 Arm AFBC **32x8** variants `0x0800000000000002 + 0x10*k` (k = 0..15: every combination of YTR, SPLIT, SPARSE and CBR); and the Rockchip `0x0b10000000000001`, `0x0b00000000000002` and `0x0b00000000000003`. **No AFBC 16x16 modifier is listed on any plane.** The 2026-12-13 probe caps each list at 32 pairs, so it shows only `0x0800000000000022` (32x8 + SPLIT) on the Clusters. | observed (ok3572-c, 2026-12-14) (preflight page §3, `probe-raw.txt`); observed (ok3572-c, 2026-12-13) (probe fixture, truncated) |
| B4 | AFBC modifier the **primary** advertises: **none** (B2). AFBC modifiers the **Cluster** planes advertise: the 16 32x8 variants of B3. For XR24 the pick of `scripts/afbc-modifier-pick.py` on 149 and 167 is `0x0800000000000042` (32x8 + SPARSE). | observed (ok3572-c, 2026-12-14) ([`rk3572-vop2-afbc-cursor-2026-12-14.md`](rk3572-vop2-afbc-cursor-2026-12-14.md) §1) |
| B5 | ADDFB2 on this board: all 16 32x8 modifiers and the Rockchip ones passed ADDFB2 and `TEST_ONLY` with zero-filled dumb buffers, on the Clusters. AFBC 16x16 (`0x0800000000000001`) was refused at ADDFB2 with `EINVAL` on every plane (95 refusals). XR24 AFBC 32x8 buffers of 960x528 and 640x352 were also added, committed and scanned out on Cluster0 149. | observed (ok3572-c, 2026-12-14) ([`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md) "AFBC and other modifiers (case d)"; [`rk3572-vop2-afbc-cursor-2026-12-14.md`](rk3572-vop2-afbc-cursor-2026-12-14.md) §2) |
| B6 | With `liftoff-modeset on` and a **linear** composition buffer, the composition layer went to 59 on frames 15, 16, 24 and 34. Every frame line of `modeset-1` is the 2026-12-13 answer. Classes: modeset 30 / 4 / 0 / 1, modeset-comp 32 / 1 / 1 / 1. Each modeset run added 13 cursor and 3 `invisible` kernel lines. The modeset target was connector 230 (HDMI-A-1), mode 1920x1080, on 34 frames. | observed (ok3572-c, 2026-12-15) (the 2026-12-15 page §1, §4, §5; `modeset-1/liftoff.out`, `modeset-comp/liftoff.out`, `modeset-comp/result.txt`) |
| B7 | The `advise` answers are not changed by the opt-ins (the Rust side drops the `liftoff-*` directives). On 15, 16 and 34, `advise` places 4/6, 4/7 and 4/8 with its target on 59; on 24 it places 1/2; on 25 it places 1/1. | observed (ok3572-c, 2026-12-15) (the 2026-12-15 page §4, "Rust planners"; `modeset-comp/result.txt`) |

### 2.3 The kernel side (read from source, vendor stand-in)

| # | Statement | Where |
| --- | --- | --- |
| K1 | The RK3572 Esmart0 window is the `DRM_PLANE_TYPE_PRIMARY` entry of `rk3572_vop_win_data`. Its `format_modifiers` table is `format_modifiers`, which holds `DRM_FORMAT_MOD_LINEAR` and the `DRM_FORMAT_MOD_INVALID` terminator only. That gives the linear-only `IN_FORMATS` of B2. | VREG 5183-5189, 5208 (Esmart0 entry); VREG 249-252 (`format_modifiers`) |
| K2 | `rockchip_vop2_mod_supported` accepts a non-linear modifier only if it is AFBC, RFBC or tiled **for that plane**, i.e. in the plane's own list. | VV2 3102-3147 |
| K3 | The core `drm_atomic_plane_check` refuses a framebuffer whose (format, modifier) the plane does not have (`drm_plane_has_format`), with `EINVAL` and a debug-level message only. This matters only if a request ever put the AFBC buffer on 59; libliftoff does not (L2). | DATOM 634-640 |
| K4 | ADDFB2 path. `drm_internal_framebuffer_create` checks flags, the size limits and `framebuffer_check` (format known, pitch at least `width * 4` for XR24, modifiers consistent). **No check asks whether any plane lists the (format, modifier) pair.** `rockchip_fb_create` then needs every pitch to be a multiple of 4 and, for AFBC, `drm_gem_fb_afbc_init`. | DFB 154-246, 269-300; RFB 317-357 |
| K5 | `drm_gem_fb_afbc_init` → `drm_gem_afbc_min_size`. It takes block size 16x16 or 32x8 (else `EINVAL`), aligns the width and height to the block, and computes `afbc_size = ALIGN(n * 16, 64) + n * ALIGN(bpp * 256 / 8, 128)`. It refuses with `EINVAL` if the GEM object is smaller than `afbc_size`. | GEMFB 522-577, 597-618 |
| K6 | `rockchip_gem_dumb_create`: `pitch = ALIGN(width * 4, 64)`, `size = pitch * height` for 32 bpp. | RGEM 800-811 |
| K7 | `vop2_crtc_atomic_check` has no test on the number of planes and none that needs a plane on an enabled CRTC. Its only error paths are about dynamic metadata, outside the check. `rockchip_atomic_check` is `drm_atomic_helper_check` plus the DP MST check, and it does not call `drm_atomic_helper_check_crtc_primary_plane`. | VV2 12938-13006; RFB 358-371 |

### 2.4 libliftoff `c4226a7` and `driver_real` (read from source)

| # | Statement | Where |
| --- | --- | --- |
| L1 | A composition layer is refused on any non-primary plane (`cannot put composition layer on non-primary plane`). | `alloc.c` 397-405 |
| L2 | `plane_check_layer_fb`: for a framebuffer whose `GETFB2` flags have `DRM_MODE_FB_MODIFIERS`, on a plane with an `IN_FORMATS` blob, the (format, modifier) pair must be in the blob. Otherwise the plane is passed over right after `layer_add_candidate_plane` and **before** `device_test_commit`, so no kernel request is made for it. | `plane.c` 319-367; `alloc.c` 537-547 |
| L3 | `check_alloc_valid`: with a composition layer set, an allocation that does not use it must place every non-composition layer (`Cannot skip composition`), and one that uses it must leave at least one layer unplaced. `best_score` starts at -1. If no leaf is valid, the apply puts no layer on any plane (`(No layer has a plane)`) and still returns 0. | `alloc.c` 410-438, 466-479, 1113-1163 |
| L4 | Early exit: a branch stops when `best_score >= score + min(remaining scoring layers, remaining compatible planes)`. With no valid leaf, `best_score` stays -1 and nothing is cut. The allocation timeout is the driver's `timeout_ns` default of 60000000000 ns. | `alloc.c` 440-452, 510-522, 1103-1106; `driver_real.c` 1260 |
| D1 | `comp_modifier_supported` takes linear, or an Arm AFBC modifier with block code 1 (16x16) or 2 (32x8) and no TILED bit. Other bits (SPARSE, YTR, SPLIT, CBR) pass through. The Rockchip `0x0b…` modifiers are refused at parse time (exit 1, no stdout). | `driver_real.c` 299-325; `PROTOCOL-real.md` "Composition modifier" |
| D2 | `create_comp_fb` (AFBC): it computes `afbc_layout`, makes a dumb buffer of `aligned_w` x `DIV_ROUND_UP(afbc_size, pitch)`, and checks `dumb.pitch == aligned_w * 4` and `dumb.size >= afbc_size` (else `skipped:comp-layout`). Then it calls `drmModeAddFB2WithModifiers(..., DRM_MODE_FB_MODIFIERS)` (else `skipped:addfb-<ERRNO>` plus one `composition-fb:` stderr line). It is called once per frame, after the frame's own buffers, with the mode size; under the modeset opt-in that is the connector's preferred mode. | `driver_real.c` 736-794, 1056-1063; `PROTOCOL-real.md` "Composition modifier" |
| D3 | The composition layer has `zpos` 0 and the frame layers `zpos` rank + 1 when the opt-in is on. Frame 29 is skipped (`unsupported-format`) before any buffer is made. | `driver_real.c` 1070-1073; the T6 AFBC prediction S8 and frame 29 row |

## 3. The argument (inferred from B1-B7, K1-K7, L1-L4, D1-D3)

**Step 1, the buffer is made (32x8 modifier).** For a 1920x1080 mode and a 32x8 modifier, `afbc_layout` gives `aligned` 1920x1080, `n` = 8100, `afbc_size` = 129600 + 8294400 = 8424000 bytes, pitch 7680 and a dumb buffer of 1920 x 1097. The vendor dumb buffer has pitch `ALIGN(7680, 64)` = 7680 and size 7680 x 1097 = 8424960 (K6), so D2's checks pass and there is no `comp-layout` skip. The kernel's own `afbc_size` is the same 8424000 (K5), which is at most the object size, and the pitch is a multiple of 4 (K4), so ADDFB2 accepts it. The figures are the design's 32x8 row (design §6.2 table). B5 says this board accepts 32x8 framebuffers at ADDFB2 at other sizes. Read from source for the stand-in; inferred for the board kernel.

**Step 2, the composition layer has no plane.** The composition layer can only go on a primary plane (L1), and on CRTC 94 that is 59 (B1). 59 lists XR24 with linear only (B2, K1). The framebuffer carries `DRM_MODE_FB_MODIFIERS` with the AFBC modifier: `driver_real` adds it with that flag (D2), and `GETFB2` reported it on the RK3588 (observed (nanopc-t6, 2026-12-15), T6 AFBC page §5). So `plane_check_layer_fb` passes over 59 for it (L2), and no `TEST_ONLY` is sent with the AFBC buffer on any plane. Every allocation therefore has `composited = false`.

**Step 3, what that does to each frame group (L3).**
- **Case A, every layer fits (n ≤ 5, all frames but 15, 16, 24, 29, 34).** A leaf that places every layer is valid without composition. The search tree for the frame layers is the one of the modeset run, because the composition layer is cut before any kernel test (L2) and has the lowest `zpos` (D3). Only partial leaves become invalid. So the same first full leaf is found and kept: the same `planes=` as `modeset-1`, `comp=-`. Frame 25 (an off-screen layer, libliftoff `2/2`) and frame 14 (5 layers on 5 planes) belong here.
- **Case B, more layers than planes (15, 16, 34: 6, 7, 8 layers on 5 planes).** A leaf without the composition layer can place at most 5 < n layers, so it is invalid. A leaf with the composition layer cannot exist (step 2). There is no valid leaf: `best_score` stays -1, no layer gets a plane, and the driver prints `placed=0/n`, every layer composed, `comp=-` (L3). The RK3588 linear comp run printed the same form for the same reason (observed (nanopc-t6, 2026-12-15): `run-comp-linear` frames 14, 15, 16, 34, `placed=0/n`, `composed=` all, `comp=-`).
- **Case C, frame 24 (`combo-rotate-90`).** No plane takes the rotated layer 1 (observed (ok3572-c, 2026-12-13) and (ok3572-c, 2026-12-15): `modeset-1` `placed=1/2 0:59 1:-`). Without the composition layer, the leaf `0:59` leaves layer 1 unplaced and is invalid. So `placed=0/2`, `composed=0,1`, `comp=-`.
- **Frame 29.** Skipped before any buffer is made (D3): `skipped:unsupported-format`, `comp=-`.

**Step 4, the final `TEST_ONLY`.** On Case B and C frames, the driver's final request is the modeset (CRTC 94 `ACTIVE=1`, `MODE_ID`, connector 230) with all five registered planes disabled, under `ALLOW_MODESET`. The stand-in source has no rule that needs a plane on an enabled CRTC (K7), so the prediction is `verdict=accept`. That exact request was never sent on this board: the modeset runs always placed at least one layer (inferred; see U3).

**Step 5, classes against `advise` (B7; `real.rs` classes compare placed counts).**
- 15, 16, 34: `advise` 4 against libliftoff 0, so `advise-more-planes`.
- 24: `advise` 1 against 0, so `advise-more-planes`.
- 25: libliftoff 2 against `advise` 1, so `liftoff-more-planes`.
- 29: `not-compared(liftoff-skipped)`.
- The other 29 frames: `same-split`.

## 4. Which modifier the run uses, and what each gives

`scripts/liftoff-frame-variant.sh --comp-modifier` takes any `0x` value and has no default (read from source, `scripts/liftoff-frame-variant.sh` lines 7, 16-19, 44), so the board item chooses one. Predictions for each kind:

| Modifier | Listed on this board? | ADDFB2 | libliftoff result | Tag |
| --- | --- | --- | --- | --- |
| `0x0800000000000042` (32x8 + SPARSE; the `afbc-modifier-pick` choice for 149 and 167) | Clusters only, not 59 (B3, B4) | accepted (§3 step 1) | §5 table: no `comp=59`, 15, 16, 24, 34 at `placed=0/n` | inferred |
| `0x0800000000000002` (32x8, no SPARSE: the no-SPARSE analogue of the T6 rerun) | Clusters only, not 59 | accepted | the same §5 table | inferred |
| any other Arm 32x8 variant of B3 (YTR, SPLIT, CBR combinations) | Clusters only | accepted (the layout and K5 do not depend on those bits) | the same §5 table | inferred |
| `0x0800000000000041` (16x16 + SPARSE, the RK3588 value) or `0x0800000000000001` | **on no plane** (B3) | **refused, `EINVAL`**, as on 2026-12-14 (B5) | `skipped:addfb-EINVAL` on 34 frames, each with a `composition-fb:` stderr line; frame 29 `skipped:unsupported-format`; class `not-compared(liftoff-skipped)` on all 35 | inferred from B5 |
| a Rockchip `0x0b…` modifier, TILED, 64x4 | Clusters (`0x0b…`) | not reached | `driver_real` exits 1 at parse time with `unsupported composition modifier` and prints nothing on stdout | read from source (D1) |

**The 16x16 refusal is not explained by the stand-in source.** K4 and K5 would accept a 16x16 XR24 buffer of the right size: no core check asks whether a plane lists the modifier. 1920x1080 at 16x16 needs 8486400 bytes and gets a dumb buffer of 1920 x 1105, which is enough (D2, K6; the T6 AFBC page §1 gives the same numbers). Yet the board refused 16x16 at ADDFB2 on 2026-12-14 (B5). Either the Forlinx 6.12.58 tree adds a check that the stand-in does not have, or the 2026-12-14 sweep's 16x16 buffers differed. Not measured; that page's tool was not re-read. If a 16x16 run is made and ADDFB2 accepts it, the result is the §5 table, because 59 does not list 16x16 either (L2) (inferred).

## 5. Frame-by-frame prediction (all 35 frames; every row inferred)

Columns:
- **modeset-1** and **linear modeset-comp**: the observed (ok3572-c, 2026-12-15) libliftoff answers, from `modeset-1/liftoff.out` and `modeset-comp/liftoff.out`.
- **AFBC (32x8) prediction**: the predicted `liftoff.out` answer (verdict, placed, planes, composed, `comp=`).
- **class**: the predicted class against `advise` (B7).
- **case**: the case of §3.

Changed rows (against linear modeset-comp) are in **bold**.

| # | Frame | modeset-1 | linear modeset-comp | AFBC (32x8) prediction | class | case | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | `two-planes` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` composed `-` `comp=-` | `same-split` | A | inferred |
| 1 | `rotate` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 2 | `move-0` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 3 | `move-900` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 4 | `move-1800` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 5 | `move-2700` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 6 | `a-over-b` | 2/2 `0:184,1:59` | the same, `comp=-` | accept 2/2 `0:184,1:59` `comp=-` | `same-split` | A | inferred |
| 7 | `b-over-a` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 8 | `alpha-plane` | 2/2 `0:184,1:59` | the same, `comp=-` | accept 2/2 `0:184,1:59` `comp=-` | `same-split` | A | inferred |
| 9 | `alpha-pixel` | 2/2 `0:184,1:59` | the same, `comp=-` | accept 2/2 `0:184,1:59` `comp=-` | `same-split` | A | inferred |
| 10 | `combo-1-layer-full` | 1/1 `0:59` | the same, `comp=-` | accept 1/1 `0:59` `comp=-` | `same-split` | A | inferred |
| 11 | `combo-2-layers` | 2/2 `0:59,1:77` | the same, `comp=-` | accept 2/2 `0:59,1:77` `comp=-` | `same-split` | A | inferred |
| 12 | `combo-3-layers` | 3/3 `0:59,1:184,2:77` | the same, `comp=-` | accept 3/3 `0:59,1:184,2:77` `comp=-` | `same-split` | A | inferred |
| 13 | `combo-4-layers` | 4/4 `0:59,1:167,2:184,3:77` | the same, `comp=-` | accept 4/4 `0:59,1:167,2:184,3:77` `comp=-` | `same-split` | A | inferred |
| 14 | `combo-5-layers` | 5/5 `0:59,1:149,2:167,3:184,4:77` | the same, `comp=-` | accept 5/5 `0:59,1:149,2:167,3:184,4:77` `comp=-` | `same-split` | A (5 layers, 5 planes) | inferred |
| **15** | `combo-6-layers` | 5/6 `0:-,1:59,2:149,3:167,4:184,5:77` | 4/6 `0:-,1:-,2:149,3:167,4:184,5:77` `comp=59` | **accept 0/6 all `-`, composed `0,1,2,3,4,5`, `comp=-`** | **`advise-more-planes`** (4 against 0) | B | inferred |
| **16** | `combo-7-layers` | 5/7 `0:-,1:-,2:59,3:149,4:167,5:184,6:77` | 4/7 `…,3:149,4:167,5:184,6:77` `comp=59` | **accept 0/7 all `-`, composed `0,1,2,3,4,5,6`, `comp=-`** | **`advise-more-planes`** (4 against 0) | B | inferred |
| 17 | `combo-1-layer-partial` | 1/1 `0:59` | the same, `comp=-` | accept 1/1 `0:59` `comp=-` | `same-split` | A | inferred |
| 18 | `combo-plane-alpha-50` | 2/2 `0:59,1:77` | the same, `comp=-` | accept 2/2 `0:59,1:77` `comp=-` | `same-split` | A | inferred |
| 19 | `combo-argb-opaque` | 2/2 `0:59,1:77` | the same, `comp=-` | accept 2/2 `0:59,1:77` `comp=-` | `same-split` | A | inferred |
| 20 | `combo-blend-premultiplied` | 2/2 `0:59,1:77` | the same, `comp=-` | accept 2/2 `0:59,1:77` `comp=-` | `same-split` | A | inferred |
| 21 | `combo-blend-coverage` | 2/2 `0:59,1:77` | the same, `comp=-` | accept 2/2 `0:59,1:77` `comp=-` | `same-split` | A | inferred |
| 22 | `combo-upscale-2x` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 23 | `combo-downscale-2x` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| **24** | `combo-rotate-90` | 1/2 `0:59,1:-` | 0/2 composed `0,1` `comp=59` | **accept 0/2 `0:-,1:-`, composed `0,1`, `comp=-`** | `advise-more-planes` (1 against 0; the class is unchanged, `comp=` is not) | C | inferred |
| 25 | `combo-off-screen` | 2/2 `0:59,1:77` | the same, `comp=-` | accept 2/2 `0:59,1:77` `comp=-` | `liftoff-more-planes` (2 against 1) | A | inferred |
| 26 | `combo-partly-off-screen` | 2/2 `0:59,1:77` | the same, `comp=-` | accept 2/2 `0:59,1:77` `comp=-` | `same-split` | A | inferred |
| 27 | `combo-nv12` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 28 | `combo-nv12-upscale-2x` | 2/2 `0:59,1:184` | the same, `comp=-` | accept 2/2 `0:59,1:184` `comp=-` | `same-split` | A | inferred |
| 29 | `combo-unsupported-format-HWLX` | `skipped:unsupported-format` | the same | `skipped:unsupported-format`, `comp=-` | `not-compared(liftoff-skipped)` | skipped before any buffer (D3) | inferred |
| 30 | `zpos-distinct-3` | 3/3 `0:59,1:184,2:77` | the same, `comp=-` | accept 3/3 `0:59,1:184,2:77` `comp=-` | `same-split` | A | inferred |
| 31 | `zpos-inverted-3` | 3/3 `0:184,1:167,2:59` | the same, `comp=-` | accept 3/3 `0:184,1:167,2:59` `comp=-` | `same-split` | A | inferred |
| 32 | `zpos-sparse-3` | 3/3 `0:59,1:184,2:77` | the same, `comp=-` | accept 3/3 `0:59,1:184,2:77` `comp=-` | `same-split` | A | inferred |
| 33 | `zpos-bg-on-top-2` | 2/2 `0:184,1:59` | the same, `comp=-` | accept 2/2 `0:184,1:59` `comp=-` | `same-split` | A | inferred |
| **34** | `combo-8-layers-beyond-planes` | 5/8 `0:-,1:-,2:-,3:59,4:149,5:167,6:184,7:77` | 4/8 `…,4:149,5:167,6:184,7:77` `comp=59` | **accept 0/8 all `-`, composed `0,1,2,3,4,5,6,7`, `comp=-`** | **`advise-more-planes`** (4 against 0) | B | inferred |

### 5.1 Predicted totals (inferred)

| Field | AFBC 32x8 run | Linear modeset-comp (observed (ok3572-c, 2026-12-15)) |
| --- | --- | --- |
| `skipped:` lines | 1 (frame 29, `unsupported-format`); no `addfb-*`, no `comp-layout` | 1 (frame 29) |
| `comp=59` | 0 | 4 (15, 16, 24, 34) |
| `comp=-` | 35 | 31 |
| `placed=0/n` with every layer composed | 4 (15, 16, 24, 34) | 0 |
| `same-split` / `liftoff-more-planes` / `advise-more-planes` / `not-compared` | **29 / 1 / 4 / 1** | 32 / 1 / 1 / 1 |
| `liftoff-real-compare.py` at `4c765bd537e7`, linear modeset-comp → AFBC | `same` 32, `changed` 3 (15, 16, 34) | n/a |
| `liftoff-real-compare.py` at `4c765bd537e7`, `modeset-1` → AFBC | `same` 31, `changed` 4 (15, 16, 24, 34: placed 5 → 0, or 1 → 0 on 24) | n/a |

The compare rows use the tool at this page's commit. It compares the libliftoff verdict, placed count, composed set and class per frame, not `comp=` (read from source, `scripts/liftoff-real-compare.py` lines 8, 70-71). Against linear modeset-comp, frame 24 keeps `placed=0/2`, `composed=0,1` and its class, so this tool counts it `same`; only its composition plane changes (`comp=59` → `-`). The `compare-comp-plane` item of the same plan changes the tool to compare that plane. If it lands before the run, the first row becomes `same` 31, `changed` 4 (15, 16, 24, 34) (inferred). Against `modeset-1`, frame 24 changes (1/2 → 0/2) with either version.

### 5.2 Kernel log lines (inferred)

- **No AFBC-related line.** No request with the AFBC buffer reaches a plane (step 2), so no `vop2_plane_atomic_check` line names an AFBC framebuffer. No `Cluster1 should not be enabled before Cluster0` warning appears either: that is a commit-time `DRM_WARN` ([`rk3572-vop2-afbc-cursor-source-2026-12-14.md`](rk3572-vop2-afbc-cursor-source-2026-12-14.md) §2.3), and every request here is `TEST_ONLY` with linear frame buffers.
- **Cursor and `invisible` lines: at least the modeset run's 13 + 3, count not predicted.** The frame-layer search tree is the modeset run's (§3 case A), but partial leaves no longer set `best_score`. So fewer branches are cut early (L4), and on 15, 16, 24 and 34 nothing is cut. More trials can only add `Invalid source … at Cursor0` and `… is invisible(…` lines, never remove them. The linear modeset-comp run's 27 + 15 lines (observed (ok3572-c, 2026-12-15)) came partly from trials with the composition layer on 59, which do not happen here. So the count may be above or below that run's.
- Timing is not predicted and no speed claim is made (not measured). The full searches of frames 15, 16 and 34 can be long; that they end well inside the driver's timeout (L4) is inferred, not measured.

## 6. Does a five-plane limit like RK3588's apply?

- **Not reached by this run (inferred).** On RK3588 the `EINVAL` came with AFBC Cluster 33 plus four Esmart planes in one request (observed (nanopc-t6, 2026-12-15), T6 AFBC page §5). Here the AFBC buffer never enters a request (§3 step 2), and every request has linear buffers only. Five linear planes on VP0 (59, 149, 167, 184, 77) were accepted on frame 14 in every modeset run (observed (ok3572-c, 2026-12-15)).
- **What the stand-in source says about a five-plane AFBC request on VP0 (read from source).** `rk3572_vop` has `nr_layers = 5`. Five windows can attach to VP0: Esmart0, Msmart0, Cluster0, Cluster1 and Cursor0. Neither `vop2_plane_atomic_check` nor `vop2_crtc_atomic_check` counts planes against it ([`rk3572-vop2-afbc-cursor-source-2026-12-14.md`](rk3572-vop2-afbc-cursor-source-2026-12-14.md) §4, VREG 7460-7480; K7 here). On the RK3572 the AFBC plane would be a Cluster **overlay**, not the primary, so the libliftoff composition layer can never be the AFBC plane here (L1, B2).
- **Why the RK3588 refuses the fifth plane** is outside this page. Another item of the same plan reads the RK3588 kernel for it. If that reason is a per-VP AFBC or bandwidth rule, whether the RK3572 vendor tree has the same rule for AFBC Cluster frame layers stays **not measured**: this run cannot test it.

## 7. Other outcomes the run can give, and what each would mean (inferred)

| Run shows | On which frames | Meaning |
| --- | --- | --- |
| `skipped:addfb-EINVAL` with a `composition-fb:` line | 34 (all but 29) | a 16x16 modifier was used (§4), or the Forlinx kernel refuses this 32x8 1920x1080 buffer although the stand-in accepts it (K4, K5). Read the `composition-fb:` line (dumb size, `afbc_size`) |
| `skipped:comp-layout` | 34 | the board's dumb pitch or size differs from K6 (`ALIGN(width * 4, 64)`) |
| `comp=59` on any frame | 15, 16, 24, 34 | contradicts L2 or B2: plane 59's `IN_FORMATS` would then list the AFBC pair. Read 59's blob before anything else |
| `placed=4/n` or `5/n` with `comp=-` on 15, 16, 34 | those 3 | contradicts L3: libliftoff would have kept an invalid partial allocation |
| `reject:EINVAL` (final `TEST_ONLY`) on 15, 16, 24, 34 | those 4 | the kernel refuses an active CRTC with no enabled plane, which the stand-in has no rule for (K7). It points to a Forlinx-tree difference or to `drm.debug` work, not to libliftoff |
| any frame of case A different from `modeset-1` | any | contradicts §3 case A (the search order or the validity rule) |

## 8. What this page does not settle

- **U1, the board kernel.** Every kernel statement is read from the vendor stand-in `470f9dcc` (6.12.69), not from the Forlinx 6.12.58 tree, which is not public. The known divergence is the 16x16 ADDFB2 refusal (§4). Not measured.
- **U2, the modifier the run will use.** The page predicts per modifier kind (§4). The §5 table is the 32x8 case.
- **U3, the empty-plane final commit under modeset.** A `TEST_ONLY` modeset of CRTC 94 with no enabled plane was never sent on this board. `accept` rests on K7 only (inferred).
- **U4, kernel line counts and timings** (§5.2): not predicted.
- **U5, AFBC on a Cluster frame layer.** That is the only way to put AFBC into a libliftoff request on this board. It needs frame-file buffers with a 32x8 modifier, which no board frame file has, not the composition buffer. Not covered.
- **Not covered:** scanout or AFBC content (the buffer is zero-filled and never committed); YUV or 10-bit AFBC; the Rockchip `0x0b…` modifiers; frames on CRTC 141 (DSI-1).

## 9. Checklist for the board run

1. `driver.err` starts with `composition-modifier: 0x08000000000000X2` (the chosen 32x8 value) and has **no** `composition-fb:` line. A 16x16 value gives the §4 row instead.
2. 34 modeset lines `frame N: TEST_ONLY modeset of CRTC 94 to connector 230 mode 1920x1080 (1920x1080)`, as on 2026-12-15.
3. `comp=-` on all 35 frames; `placed=0/6`, `0/7`, `0/8` and `0/2` on 15, 16, 34 and 24, all `accept`.
4. The other 31 frames equal `modeset-1` of 2026-12-15 in every non-timing field, assignments included (`scripts/liftoff-real-compare.py` plus a field check of `liftoff.out`).
5. `classes:` line: `advise-more-planes=4 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=29`.
6. No AFBC or Cluster-order line in dmesg; cursor and `invisible` lines at least 13 and 3.
7. If 1-5 fail, §7 says where to look first. Use `driver_real --verbose` on the failing frame: it shows whether 59 was passed over silently (L2) or tested.

All statements about the board's answer on this page are inferred. The board run, not this page, is the evidence. Portability evidence only; no M1, M2 or M3 claim is made.
