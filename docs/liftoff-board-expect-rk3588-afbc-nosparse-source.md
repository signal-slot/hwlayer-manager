# Prediction: the NanoPC-T6 AFBC composition-layer rerun without the SPARSE bit (modifier `0x0800000000000001`), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read-from-source prediction, written **before** the board run `nanopc-t6-afbc-nosparse`.
The AFBC comp run of 2026-12-15 ([`liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md`](liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md)) used `0x0800000000000041` (AFBC 16x16 + SPARSE). The next run uses the modifier with no flag bit: `scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000001`. This page says what the kernel and `driver_real` should answer, so the run can confirm or contradict it.
**Portability evidence only. No M1, M2 or M3 claim.** No board was touched for this page and nothing was run on a device. No speed claim is made.

Companion pages: [`liftoff-board-expect-rk3588-afbc-comp-source.md`](liftoff-board-expect-rk3588-afbc-comp-source.md) (the page for the SPARSE run, same style), [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) §5 (CRTC plane count), [`afbc-layout-source-2026-12-14.md`](afbc-layout-source-2026-12-14.md), [`liftoff-afbc-composition-buffer-design.md`](liftoff-afbc-composition-buffer-design.md) §3, §6 and §8.
The page `docs/liftoff-vop2-afbc-five-plane-source.md` (plan item `vop2-afbc-source`) does **not exist on the tip this page was written from**, so it is not cited. Its subject is covered here by the project's earlier [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) §5, which this page re-checked against the kernel files. The five-plane page should be linked from here once it lands.

Tags: **read from source** (file and lines), **observed** (a dated board page or fixture, quoted), **inferred** (reasoning, to be checked by the run).

## 0. Sources read

- Linux `v6.18.55` (the board kernel is `6.18.55-current-rockchip64`, Armbian; observed 2026-12-15 in `liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md` §1). Files were fetched on 2026-12-15 into `$CONNECTED_DEPS_DIR/linux-v6.18.55/` from the kernel.org stable tree at tag `v6.18.55`, and the line numbers below are counted on those copies:
  - `V2C` = `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (2796 lines);
  - `REG` = `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c` (2622 lines);
  - `RFB` = `drivers/gpu/drm/rockchip/rockchip_drm_fb.c` (85 lines);
  - `GFB` = `drivers/gpu/drm/drm_gem_framebuffer_helper.c` (621 lines);
  - `DFB` = `drivers/gpu/drm/drm_framebuffer.c` (1238 lines).
- Whether Armbian's build equals the tag byte for byte for these files is **inferred equal**; the Armbian VOP2 patches were read earlier ([`rk3588-armbian-vop2-patches.md`](rk3588-armbian-vop2-patches.md)), not again here.
- `tools/liftoff-crosscheck/c/real/driver_real.c` at this tip: `afbc_block` (302-318), `comp_modifier_supported` (321-325), `afbc_layout` (339-355), `create_comp_fb` (741-795).
- `tools/liftoff-crosscheck/fixtures/rk3588-nanopc-t6-2026-12-13.probe.txt` lines 9-24 (the board's `IN_FORMATS`, observed 2026-12-13), and `docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp/` (`verbose-afbc/tally.txt`, `conditions-before.txt`).

## 1. Result in one paragraph

- **Cluster 33 lists `0x0800000000000001`, and so do Clusters 45 and 51; no Esmart plane lists it.** Esmart planes list linear only (§2, Q1).
- **ADDFB2 should accept the buffer**: the layout the driver builds is the same one as for `…041`, and the kernel's size rule ignores SPARSE (§3, Q2).
- **The dumb-buffer size does not change**: 1920 x 1105, pitch 7680, 8486400 bytes, as on 2026-12-15 (§4, Q3).
- **The five-plane `EINVAL` is not expected to depend on SPARSE.** The kernel's only count check for a CRTC is `nplanes > vp->nlayers`, which counts planes, not modifiers. So the rerun is predicted to give the same result as the SPARSE run on every frame: `comp=33` on frames 14, 15, 16, 24 and 34, `placed=3/n` on 14, 15, 16 and 34 (Esmart 63, 69, 75), 57 refused (§5, Q4). Most likely, then, the run only confirms that SPARSE is irrelevant.

## 2. Q1: do Cluster 33 and the Esmart planes list the non-SPARSE modifier?

| # | Statement | Tag |
|---|---|---|
| 1.1 | The RK3588 Cluster windows (`Cluster0-win0` to `Cluster3-win0`) take `format_modifiers_afbc` (`REG:1129`, `:1148`, `:1167`, `:1186`). Its first entry is `DRM_FORMAT_MOD_ARM_AFBC(AFBC_FORMAT_MOD_BLOCK_SIZE_16x16)`, no other bit, which is `0x0800000000000001` (`REG:203-204`). It has 9 entries, all 16x16; SPARSE is the second (`…041`) (`REG:203-237`). | read from source |
| 1.2 | The four Esmart windows (`Esmart0-win0` to `Esmart3-win0`) take `format_modifiers`, which is `LINEAR` and `INVALID` only (`REG:198-201`, used at `REG:1204`, `:1221`, `:1239`, `:1255`). | read from source |
| 1.3 | The board's fixture lists, on plane 33 (also 45, 51 and 39), `XR24:0x800000000000001` and `XR24:0x800000000000041` as two separate pairs. The Esmart planes 57, 63, 69, 75 list `XR24` without a modifier (linear only). The fixture cuts each Cluster list at 32 pairs; XR24 `…001` is the third pair, so it is inside the cut. | observed (nanopc-t6, 2026-12-13, `probe.txt` lines 9-24) |
| 1.4 | `rockchip_vop2_mod_supported` accepts a non-linear modifier only if `rockchip_afbc()` finds it in `plane->modifiers` (`V2C:372-384`, `:386-425`), and then asks only whether the format has an AFBC format code (`V2C:424`; XR24 does, as `ARGB8888`, `V2C:232`). It never looks at the SPARSE bit. | read from source |
| 1.5 | One caveat from the kernel's own comment: "SPLIT mandates SPARSE, RGB modes mandates YTR" (`REG:232`). That is about what the AFBC hardware or an encoder needs. The code enforces neither: the plain 16x16 entry is in the list without YTR, and nothing in `V2C` or `RFB` rejects an entry that is in the list (§3, §5). The `TEST_ONLY` run reads no pixel, so it does not touch that point. | read from source (comment); inferred (no enforcement) |

**Prediction Q1:** yes for 33, 45, 51 (and 39); no for 57, 63, 69, 75. libliftoff's `plane_check_layer_fb` should therefore pass the composition buffer on 33 exactly as for `…041` (comp page S4) (read from source for the lists; inferred for libliftoff's behaviour, which is the same code path as on 2026-12-15 with one different number).

## 3. Q2: does ADDFB2 accept it?

- `drm_mode_addfb2` (`DFB:330`) goes through `drm_internal_framebuffer_create` (`DFB:260`), which runs `framebuffer_check` (`DFB:155`, called at `DFB:301`) and then `fb_create`. `framebuffer_check` requires the modifier flag to be set for a non-zero modifier (`DFB:198-203`); `driver_real` passes `DRM_MODE_FB_MODIFIERS` (`driver_real.c:774`). The only modifier-specific case in it is `SAMSUNG_64_32_TILE` (`DFB:212-224`); `default` does nothing. (read from source)
- `rockchip_fb_create` (`RFB:28-60`) calls `drm_gem_fb_init_with_funcs`, whose `drm_any_plane_has_format` step needs some plane to list the (XR24, modifier) pair (`GFB:166`). Q1 says plane 33 does. Then, because `drm_is_afbc(modifier)` holds, it calls `drm_gem_fb_afbc_init` (`RFB:51-52`). (read from source)
- `drm_gem_afbc_min_size` (`GFB:522-577`) reads the block size from the modifier (`GFB:531-545`: 16x16 for `…001`), the TILED bit (`GFB:554`), and nothing else. It aligns the width and height to the block, takes `n_blocks`, and sets `afbc_size = ALIGN(n x 16, 64) + n x ALIGN(bpp x 256 / 8, 128)`. **SPARSE, YTR, CBR and SPLIT do not enter.** `drm_gem_fb_afbc_init` then refuses only if the GEM object is smaller than `afbc_size` (`GFB:613`). (read from source)
- `driver_real`'s `afbc_block` takes `0x0800000000000001`: vendor 0x08, type 0, no TILED bit, block code 1 gives 16x16 (`driver_real.c:302-318`); `comp_modifier_supported` is therefore true (`:321-325`). The parser takes 1-16 hex digits after `0x` (`parse_hex_modifier`, `:288`), so `0x0800000000000001` is fine. (read from source)

**Prediction Q2:** ADDFB2 accepts it; no `skipped:addfb-*`, no `composition-fb:` line on stderr, and the line `composition-modifier: 0x0800000000000001` first. Tag: **read from source** for the kernel side and for `driver_real`; the observed ADDFB2 acceptance of `…041` on this board (2026-12-15) is the nearest evidence, and the two requests differ only in the modifier's bit 6, which no check above reads. One residue: the Armbian build was not diffed (inferred equal).

## 4. Q3: does the dumb-buffer size change?

`afbc_layout` (`driver_real.c:339-355`) takes only the block size from the modifier (via `afbc_block`), so for `…001` and `…041` it gives the same numbers. For 1920x1080, hand-computed on 2026-12-15 (the arithmetic of `--composition-layout`, same formulae as `drm_gem_afbc_min_size`):

| Step | Value |
|---|---|
| aligned width x height (16x16 blocks) | 1920 x 1088 |
| `n` (superblocks) = 1920 x 1088 / 256 | 8160 |
| header = `ALIGN(8160 x 16, 64)` | 130560 |
| body = 8160 x 1024 | 8355840 |
| `afbc_size` | **8486400** |
| pitch = 1920 x 4 | 7680 |
| dumb height = ceil(8486400 / 7680) | **1105** (7680 x 1105 = 8486400, no slack) |

**Prediction Q3:** no change. The dumb buffer is 1920 x 1105 at 32 bpp, `pitch=7680`, `size=8486400`, as on 2026-12-15 (`afbc-comp.md` "The composition buffer of the AFBC run": 8486400, 1920 x 1105, observed as `inferred from the formula` there). Tag: **read from source** (the arithmetic, both files); the board's `size` is not printed on success, so the run will not show it unless `--verbose` or a `composition-fb:` line prints it. Running `driver_real --composition-layout 1920 1080 0x0800000000000001` on the host would show the same numbers (not run here: the tree has no libliftoff headers on this machine).

## 5. Q4: is the five-plane `EINVAL` expected to depend on SPARSE?

What was observed on 2026-12-15 (`afbc-comp.md` §5, `verbose-afbc/tally.txt`): every trial with Cluster 33 (AFBC `…041`) plus Esmart 57, 63, 69, 75 failed with `EINVAL` (25 of 25); 33 with up to three Esmart planes passed; four Esmart planes without 33 passed. dmesg printed nothing.

What the source says:
- `vop2_crtc_atomic_check` (`V2C:1819-1840`) counts the planes of the CRTC state with `drm_atomic_crtc_state_for_each_plane` and returns `-EINVAL` when `nplanes > vp->nlayers` (`V2C:1832-1836`). It writes no message (so none in dmesg, as observed). (read from source)
- `vp->nlayers = vop2_data->win_size / nvps` (`V2C:2481-2487`), with `nvps` the number of VPs that have a remote output node (`V2C:2345-2377`). RK3588 has 8 windows (`rk3588_vop_win_data`, 8 entries, `REG:1121-1260`); with 2 video ports in use that is 4 (inferred: the device tree was not read, and only 1 CRTC (81) appears in `conditions-before.txt`; the earlier page infers 2 VPs from the 2026-12-14 session). (read from source for the formula; inferred for 2 VPs)
- 33 + 4 Esmart = 5 planes > 4: refused. 33 + 3 = 4 and 4 Esmart alone = 4: accepted. This matches all three observed groups. (inferred; matches observed)
- `nlayers` is read at `V2C:1835` and written at `V2C:2486` only. Neither the AFBC path (`rockchip_afbc`, `vop2_convert_afbc_format`, `vop2_plane_atomic_update`, `rockchip_fb_create`) nor the SPARSE bit appears in the check. `SPARSE` is not named anywhere in `V2C` (the only flag test in the plane update is `AFBC_FORMAT_MOD_SPLIT` at `V2C:1334`, and `YTR` at `V2C:1287`). (read from source: no occurrence of `SPARSE` in `rockchip_drm_vop2.c`)
- The plane stage (`vop2_plane_atomic_check`, `V2C:995-1050`) checks scale, the 4x4 minimum, the maximum input size and odd YUV x, and does not look at the modifier either. It cannot fire for 57 in a way that depends on 33's buffer, since plane checks are per plane. (read from source)
- Earlier evidence from the same board agrees: the 2026-12-14 five-plane request with three AFBC (SPARSE) Clusters and two Esmart planes was refused `EINVAL`, and linear five-plane requests were refused too ([`rk3588-vop2-afbc-cursor-2026-12-14.md`](rk3588-vop2-afbc-cursor-2026-12-14.md) summary row "5-plane request with AFBC"). (observed, nanopc-t6, 2026-12-14)

**Prediction Q4:** no dependence on SPARSE. The same refusal reappears: every trial with 33 and four Esmart planes fails `EINVAL`; with `…001` the run gives `comp=33` and `placed=3/n` on frames 14, 15, 16 and 34 with Esmart 63, 69, 75, and `placed=0/2 comp=33` on frame 24. All other frames unchanged with `comp=-`. Tag: **inferred** from the read-from-source `nlayers` check (the refusal's cause is read from source; "the two-VP count makes `nlayers` 4" is inferred, because the device tree was not read). The prediction can fail only if (a) the Armbian kernel differs from `v6.18.55` in these files, or (b) a limit other than `nplanes > nlayers` exists in this build.

### 5.1 What each other result would mean

| Run shows | Meaning |
|---|---|
| `skipped:addfb-*` and a `composition-fb:` line, `…001` refused at ADDFB2 | contradicts Q2: the Armbian build or the driver differs from this reading. The RK3572 refused `…001` at ADDFB2 on 2026-12-14 ([`afbc-layout-source-2026-12-14.md`](afbc-layout-source-2026-12-14.md) line 53), for a different list (32x8); this board lists it. |
| `comp=-` and `placed=0/n` on 14, 15, 16, 34 | the `TEST_ONLY` with `…001` alone on 33 was refused: Q1 or the in-kernel format check differs. The `--verbose` log names the step. |
| `placed=4/n` on 14, 15, 16, 34 (57 accepted) | contradicts Q4: the 2026-12-15 refusal depended on SPARSE after all, and the source reading above misses a modifier-dependent rule. The first thing to do is a `drm.debug` run (see the drm.debug runbook of the same plan). |
| identical to 2026-12-15 (`placed=3/n`, 57 refused 25 of 25) | as predicted. SPARSE plays no part in the five-plane refusal. |

## 6. Not covered

- The contents of the buffer: zero-filled, never committed. A zero-filled `…001` buffer has no valid AFBC headers. `TEST_ONLY` reads no pixel (design §3.2), and a commit would, so this page predicts nothing about scanout.
- The device tree and the number of VPs on this board (the `nlayers = 4` step).
- Other modifiers (YTR, CBR, SPLIT), 32x8 (not listed on RK3588), and the `--composition-layout` output on a host (not run).
- Timings (`apply_ns`, `test_ns`).

## 7. Checklist for the board run

1. `driver.err` starts with `composition-modifier: 0x0800000000000001` and has no `composition-fb:` line.
2. `comp=33` on frames 14, 15, 16, 24, 34 and `comp=-` elsewhere (29 stays `skipped:unsupported-format`).
3. `placed=3/5`, `3/6`, `3/7`, `3/8` on 14, 15, 16, 34 (Esmart 63, 69, 75) and `0/2` on 24; the `--verbose` tally shows 33 + 4 Esmart refused with `Invalid argument` as on 2026-12-15.
4. Every `result.txt` field except timings equals `run-comp-afbc41/` of 2026-12-15 (`scripts/liftoff-real-compare.py`). If it does, SPARSE is irrelevant here.
5. If it differs, §5.1 names the first thing to look at.

All statements about the board's answer on this page are predictions; the run, not this page, is the evidence. Portability evidence only; no claim for M1, M2 or M3.
