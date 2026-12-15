# AFBC composition buffer for `driver_real`: design and source study (2026-12-15)

Design for an opt-in AFBC composition framebuffer in the real-device libliftoff driver
(`tools/liftoff-crosscheck/c/real/driver_real.c`), so that the RK3588 comp comparison can give
libliftoff's composition layer a buffer the only primary plane advertises. Lead: NanoPC-T6
comp run, [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md)
§5.2, §8 and §11 ("Composition buffer format"), and the 2026-12-13 page's lead L-d.

This page is a **source study and a design only**. No board was used. No code was changed: the
driver is being changed by another item (the `liftoff-modeset` option, lead L-e), and the
implementation here is meant to come after it. Each statement is tagged one of these:
- **read from source**: file, version and lines, from the files listed in §1;
- **read from the repo**: a file of this repository at commit `940ecbfa`;
- **observed (board, date)**: quoted from an existing board page, not observed again here;
- **inferred**: reasoning, not checked on a board.

**No board claim is made, and nothing here says anything about M1, M2 or M3.**

## 0. Summary

- **Today:** `driver_real` makes every buffer, the composition buffer included, as a dumb buffer
  plus `drmModeAddFB2` with no modifier flag. That gives linear XR24. On the RK3588, the
  Cluster planes (primary 33 included) advertise no linear modifier in `IN_FORMATS`, so
  libliftoff never offers the composition layer to plane 33. With a composition layer set,
  libliftoff then composes every layer (`placed=0/n comp=-`) (§2, §5).
- **What the kernel checks:** for an AFBC framebuffer, the rockchip `fb_create` adds one check,
  a minimum GEM size, to the generic checks. That check does not care whether the GEM object
  came from `CREATE_DUMB`. A `TEST_ONLY` commit runs only `atomic_check`, which never reads the
  buffer's contents. So a zero-filled dumb buffer large enough for the AFBC layout should pass
  ADDFB2 and plane checks (read from source, inferred for the board; §3).
- **Proposed directive:** `liftoff-composition-modifier <hex>`, a header directive next to
  `liftoff-composition-layer on`. It allows only 0 (linear, the same as today) or an Arm AFBC
  modifier with 16x16 or 32x8 blocks and no `TILED` flag. The AFBC buffer is a dumb buffer of
  `aligned_w` x `ceil(afbc_size / pitch)` 32 bpp pixels, added with
  `drmModeAddFB2WithModifiers(…, DRM_MODE_FB_MODIFIERS)` (§6).
- **Modifier for the NanoPC-T6:** `0x0800000000000041` (AFBC 16x16 + SPARSE), the pick of
  `scripts/afbc-modifier-pick.py` for plane 33 in the T6 probe fixture. It is also in the
  kernel's RK3588 Cluster list (§4).
- **Prediction for a later board run (inferred):** on frames 14, 15, 16 and 34, libliftoff
  should place 4 layers on the Esmart planes and put the composition layer on 33 (`comp=33`)
  instead of `placed=0/n comp=-`. Frame 24 should become `placed=0/2 comp=33` (§8).

## 1. Sources

All were fetched on 2026-12-15 into `$CONNECTED_DEPS_DIR/afbc-study/`. The line numbers below
are of these exact files. Five of the kernel files have the same sha256 prefix as the copies
read for [`afbc-layout-source-2026-12-14.md`](afbc-layout-source-2026-12-14.md): RKFB, GEMFB,
FB, VOP2 and VOP2REG.

| Key | File | Version | sha256 (prefix) |
|---|---|---|---|
| RKFB | `drivers/gpu/drm/rockchip/rockchip_drm_fb.c` | Linux stable `v6.18.55` | `3e56fe86` |
| RKGEM | `drivers/gpu/drm/rockchip/rockchip_drm_gem.c` | same | `a33b1b43` |
| VOP2 | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` | same | `75ad7a38` |
| VOP2REG | `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c` | same | `31fcc3a4` |
| GEMFB | `drivers/gpu/drm/drm_gem_framebuffer_helper.c` | same | `8c5fc433` |
| FB | `drivers/gpu/drm/drm_framebuffer.c` | same | `b9eb2a85` |
| PLANE | `drivers/gpu/drm/drm_plane.c` | same | `c48bb596` |
| ATOMIC | `drivers/gpu/drm/drm_atomic.c` | same | `35b4259f` |
| UAPI | `drivers/gpu/drm/drm_atomic_uapi.c` | same | `8e3357e1` |
| DUMB | `drivers/gpu/drm/drm_dumb_buffers.c` | same | `7cdce823` |
| LALLOC | `alloc.c` | libliftoff `c4226a79b7a5` (the pin of `build-liftoff*.sh`), archive sha256 `c50aeb88` | `bf8b48cf` |
| LPLANE | `plane.c` | same | `a7c9bafb` |
| LLAYER | `layer.c` | same | `b3cc52ec` |
| LH | `include/libliftoff.h` | same | `63212ffc` |
| LIBDRM | `xf86drmMode.c` | libdrm tag `libdrm-2.4.123` (the driver's static libdrm) | `642bf813` |

`v6.18.55` is the tag that the NanoPC-T6 kernel `6.18.55-current-rockchip64` names (observed
(nanopc-t6, 2026-12-14), page `-b` §1). That kernel is a distribution build, and its patches
were not read. Inferred: its AFBC and VOP2 checks are the same as the tag's.
`rockchip_drm_drv.c` from the same tag was also fetched, only to grep it (no
`fb_modifiers_not_supported` in any rockchip file read).

## 2. How `driver_real` makes the composition buffer today (read from the repo, `940ecbfa`)

| Statement | Where |
|---|---|
| A frame whose CRTC has no valid mode is skipped (`skipped:crtc-inactive`). The composition layer's size is the CRTC's current `hdisplay` x `vdisplay` | `driver_real.c:706-715` |
| Buffers are dumb buffers. `create_fb` calls `DRM_IOCTL_MODE_CREATE_DUMB` with the layer's width, height and bpp, then `drmModeAddFB2(…, flags 0)`. No modifier array and no `DRM_MODE_FB_MODIFIERS` | `driver_real.c:582-610` |
| A frame layer whose buffer modifier is not 0 or `DRM_FORMAT_MOD_INVALID` is skipped (`unsupported-modifier`): "Only linear (0) and implicit … modifiers can be dumb" | `driver_real.c:462-474`; `PROTOCOL-real.md` "Frame mapping" |
| With `liftoff-composition-layer on`, one more buffer is made per frame: `{ mode_w, mode_h, XRGB8888, DRM_FORMAT_MOD_LINEAR }` through the same `create_fb`. A failure gives `skipped:dumb-<ERRNO>` or `skipped:addfb-<ERRNO>` | `driver_real.c:737-745`; `PROTOCOL-real.md` "Composition-layer opt-in" |
| The composition layer has `FB_ID`, `SRC_*` = whole mode << 16, `CRTC_*` = whole mode and `zpos` 0. It is set with `liftoff_output_set_composition_layer`. The frame layers take `zpos` rank + 1 | `driver_real.c:753-755, 804-829` |
| Apply, then one final commit: `liftoff_output_apply(out, req, 0, &opts)`, then `drmModeAtomicCommit(fd, req, DRM_MODE_ATOMIC_TEST_ONLY, NULL)`. Every line ends with ` comp=<plane-id|->` | `driver_real.c:838-890` |
| The fake driver (`../driver.c`) makes its composition buffers in `add_composition_buffers`: XR24 `DRM_FORMAT_MOD_LINEAR`, one per output. The fake `drmModeGetFB2` returns `flags = DRM_MODE_FB_MODIFIERS` with the buffer's modifier, and the fake builds `IN_FORMATS` from the topology's `format` lines | `c/driver.c:466-496`; `c/fake_drm.c:133-192, 557-570` |
| The Rust reader accepts and drops `liftoff-composition-layer` (at most once, before the first frame). Any other unknown record is a syntax error. Both C drivers also exit on an unknown record | `src/xcheck.rs:680, 708-727`; `driver_real.c:344-370`; `c/driver.c:431-458` |

So the composition buffer is always linear XR24. A frame file cannot ask for anything else.

## 3. Making an AFBC framebuffer without a GPU, for `TEST_ONLY`

### 3.1 The path of ADDFB2 on rockchip (read from source)

| Step | Check | Source |
|---|---|---|
| 1 | Allowed flags are `INTERLACED`, `MODIFIERS` only. Width and height must be inside `mode_config` min/max: rockchip sets 0..4096 x 0..4096 | FB 269-283; RKFB 70-79 |
| 2 | `DRM_MODE_FB_MODIFIERS` is refused only if the driver set `fb_modifiers_not_supported`. That flag is set only for a driver whose planes give no modifier list. VOP2 passes `win_data->format_modifiers` to `drm_universal_plane_init`, and no rockchip file read sets the flag | FB 285-289; PLANE 410-424; VOP2 2286-2290 |
| 3 | `framebuffer_check`: the handle must not be 0. `height x pitch + offset` must fit 32 bits. `pitches[0]` must be at least the format's minimum pitch (XR24: `width x 4`). A modifier without the flag is refused. All planes must have the same modifier | FB 155-245 |
| 4 | Rockchip `fb_create` first calls `drm_gem_fb_init_with_funcs`, then `drm_gem_fb_afbc_init` when `drm_is_afbc(modifier[0])` | RKFB 31-60 |
| 5 | `drm_gem_fb_init_with_funcs`: some plane must list the (format, modifier) pair (`drm_any_plane_has_format`). The GEM object is looked up by handle, and must be at least `(height - 1) x pitch + width x cpp + offset` bytes | GEMFB 165-197 |
| 6 | `drm_gem_afbc_min_size`: the block size must be 16x16 or 32x8 (64x4 and 32x8_64x4 give `-EINVAL`). With `TILED`, the alignment is x8 and the header alignment 4096. `n = ALIGN(w, bw) x ALIGN(h, bh) / 256`, `afbc_size = ALIGN(n x 16, 64) + n x ALIGN(bpp x 256 / 8, 128)`, where bpp comes from `drm_format_info_bpp` (32 for XR24) | GEMFB 24-29, 506-520, 522-577 |
| 7 | `drm_gem_fb_afbc_init`: the GEM object must be at least `afbc_size` bytes. That is the only AFBC-specific ADDFB2 check | GEMFB 599-620 |

What matters for a dumb buffer:
- **Read from source:** none of steps 1-7 asks where the GEM object came from.
  `drm_gem_fb_init_with_funcs` takes the handle through `drm_gem_object_lookup` and checks only
  `obj->size` (GEMFB 178-189, 613). Rockchip's `dumb_create` makes an ordinary
  `rockchip_gem_object`: `pitch = ALIGN(width x bpp / 8, 64)`, `size = pitch x height`
  (RKGEM 401-418). It is backed by IOMMU pages or DMA memory, as any rockchip GEM object is
  (RKGEM 178-189).
- **Read from source:** the generic dumb ioctl refuses only a zero width, height or bpp, or a
  size that overflows (DUMB 63-83). It has no maximum width of its own. The DUMB overview says
  that dumb objects "may not be used for gpu acceleration" (DUMB 54-56). That is about GPU
  rendering, not about which modifier ADDFB2 accepts.
- **Inferred:** so a dumb buffer with `size >= afbc_size`, added with an AFBC modifier the
  Cluster list carries, passes ADDFB2 on this kernel.

### 3.2 What a `TEST_ONLY` commit checks (read from source)

| Statement | Source |
|---|---|
| With `DRM_MODE_ATOMIC_TEST_ONLY`, the ioctl calls only `drm_atomic_check_only`. No commit, `atomic_update` or register write happens | UAPI 1546-1552 |
| `drm_atomic_plane_check` refuses a plane whose `drm_plane_has_format(plane, format, fb->modifier)` is false | ATOMIC 633-640 |
| `drm_plane_has_format`: the format must be in the plane's list. If the driver has `format_mod_supported`, that function decides, and the modifier list is not looked at | PLANE 916-944 |
| `rockchip_vop2_mod_supported` refuses `DRM_FORMAT_MOD_INVALID`. On RK3568 it refuses linear on Cluster planes. On RK3588 it refuses 10-bit RGB without AFBC. It accepts linear for every other format and plane. It accepts any other modifier only if `rockchip_afbc()` finds it in the plane's own list and `vop2_convert_afbc_format(format)` is valid (XR24, AR24, XB24 and AB24 are `VOP2_AFBC_FMT_ARGB8888`) | VOP2 372-384, 386-425, 220-254 |
| `vop2_plane_atomic_check` checks scaling (1/8..8 here, then the per-window factors), visibility, a 4x4 minimum, `max_input` (RK3588: 4096 x 4320) and odd YUV x. It has no AFBC-specific check | VOP2 995-1065; VOP2REG 2550, 2570 |
| The AFBC register programming (header pointer, `stride = pitch x 8 / bpp`, tile count, width rounded down to 4) is in `vop2_plane_atomic_update`, which a `TEST_ONLY` never reaches | VOP2 1145-1360; UAPI 1546-1552 |

**Inferred:**
- A `TEST_ONLY` request never reads the buffer. A zero-filled dumb buffer is not valid AFBC
  content, as the RK3572 session found for a real scanout
  ([`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md) §8). It is still
  enough for a cross-check that never commits.
- The driver must never send this buffer without `TEST_ONLY`. `driver_real` already never
  does.

### 3.3 Side note: linear on the RK3588 Cluster planes (read from source, then inferred)

- **Read from source:** the RK3588 Cluster windows use `format_modifiers_afbc`, which has 9
  AFBC entries and no `DRM_FORMAT_MOD_LINEAR` (VOP2REG 203-238, 1121-1140). `IN_FORMATS` is
  built from `plane->modifiers` (PLANE 197-259). So `IN_FORMATS` lists no linear pair for the
  Cluster planes. This matches the 2026-12-13 probe (observed (nanopc-t6, 2026-12-13), the
  fixture's first 32 pairs are all AFBC).
- **Read from source:** `drm_plane_has_format` asks `rockchip_vop2_mod_supported` and not the
  list, and on RK3588 that function returns true for linear XR24 (VOP2 395-415). So the
  kernel's atomic check would **accept** linear XR24 on a Cluster plane, although `IN_FORMATS`
  does not list it.
- **Inferred:** libliftoff trusts `IN_FORMATS` (§5) and so never tries linear on 33. The board
  result "0/n with a linear composition buffer" comes from what the kernel advertises, not
  from a kernel refusal. This study does not settle whether the VOP2 hardware scans out linear
  RGB from a Cluster window on RK3588 (no commit is proposed). A `TEST_ONLY` probe of linear
  XR24 on plane 33 would show the kernel's answer. It is listed as a lead in the handoff and is
  not part of this design.

## 4. Which modifier to pick from the Cluster plane's `IN_FORMATS`

| Statement | Tag |
|---|---|
| The RK3588 Cluster list (all four Cluster windows) has 9 entries, all 16x16 blocks: none, SPARSE, YTR, CBR, YTR\|SPARSE, CBR\|SPARSE, YTR\|CBR, YTR\|CBR\|SPARSE, YTR\|SPARSE\|SPLIT. It has no 32x8 entry, and no TILED, SC or USM | read from source (VOP2REG 203-238) |
| Every entry is AFBC 16x16 and none is TILED, so the kernel's size rule for all of them is `ALIGN(n x 16, 64) + n x 1024` at 32 bpp (§3.1 step 6). SPLIT, SPARSE, YTR and CBR do not change `afbc_size` | read from source (GEMFB 522-577) / inferred |
| `python3 -I scripts/afbc-modifier-pick.py tools/liftoff-crosscheck/fixtures/rk3588-nanopc-t6-2026-12-13.probe.txt` prints `PICK plane=33 type=Primary format=XR24 modifier=0x800000000000041 (AFBC 16x16+SPARSE)` (the same for 45 and 51, `NONE` for the Esmart planes 57-75, "linear only") | run on the host on 2026-12-15 against the committed fixture (a listing, not a board measurement) |
| The fixture cuts each Cluster list at 32 pairs (`# note: truncation`), so it shows only the 0x…01, 0x…41 and 0x…11 groups. The full list is the kernel's 9 entries | read from the repo (fixture header) / read from source |
| The picker prefers what the CPU encoder can build (16x16, then SPARSE, then no YTR, then no CBR) and refuses SPLIT. For `TEST_ONLY` the content does not matter, so any listed entry would do. Using the picker's choice keeps one modifier for both a later real-content run (`afbc_probe`) and the cross-check | read from the repo (`scripts/afbc-modifier-pick-README.md`) / inferred |
| **Choice for the T6:** `0x0800000000000041` with XR24 (the existing composition format). `0x0800000000000001` (plain 16x16) is the fallback if a board refuses SPARSE | inferred (choice) |

The directive takes the modifier from the frame file and does not read `IN_FORMATS` itself.
`driver_real` therefore does not guess, and a run on another SoC names its own value. Planes
whose list has the pair are found by `drm_any_plane_has_format` at ADDFB2 (§3.1 step 5). A
modifier that no plane lists fails ADDFB2 with `EINVAL`, which becomes
`skipped:addfb-EINVAL`.

## 5. How libliftoff `c4226a7` uses the composition layer's FB and modifier (read from source)

| Statement | Source |
|---|---|
| Before an allocation, libliftoff reads each layer's FB with `drmModeGetFB2` (`layer_cache_fb_info`) and keeps `pixel_format`, `modifier` and `flags` | LLAYER 314-364; LALLOC 917-929, 1038 |
| The kernel's `GETFB2` sets `DRM_MODE_FB_MODIFIERS` in `flags` and returns `fb->modifier`, unless the driver has `fb_modifiers_not_supported`. So a linear buffer added without the flag still comes back as "modifier 0, flag set" on rockchip | FB 612-628 |
| `plane_check_layer_fb` returns true ("not enough information to reject") when there is no FB, no `DRM_MODE_FB_MODIFIERS` flag or no `IN_FORMATS` blob. Otherwise it needs the (format, modifier) pair to be in the plane's `IN_FORMATS` | LPLANE 318-367 |
| In `output_choose_layers`, a layer that fails `plane_check_layer_fb` is passed over **after** `plane_apply` and `layer_add_candidate_plane` but **before** any `TEST_ONLY` commit. It logs nothing, and the request cursor is reset | LALLOC 525-547 |
| The composition layer goes only on a `DRM_PLANE_TYPE_PRIMARY` plane ("cannot put composition layer on non-primary plane") | LALLOC 397-405 |
| `check_alloc_valid` refuses an allocation that leaves a layer without a plane unless the composition layer is used, and refuses to use the composition layer when every layer has a plane. `best_score` starts at -1 | LALLOC 410-439, 470-479, 1113 |
| Primary planes come first in the plane list, then the others from high to low zpos | LPLANE 129-147 |
| The composition layer has the highest priority when the layers are ordered | LALLOC 746-757 |
| The header documents only "Users should be able to blend layers that haven't been mapped to a plane to this layer". It says nothing about the composition layer's format. Its candidate-plane feedback loop ("re-allocate the layer's FB according to the IN_FORMATS property") is the intended way to find a usable FB | LH 105-114, 192-205 |

**Inferred:**
- The only thing libliftoff needs from the composition FB is that `GETFB2` reports a
  (format, modifier) pair in plane 33's `IN_FORMATS`. With an AFBC FB, `plane_check_layer_fb`
  passes for 33, and the first `TEST_ONLY` with the composition layer on 33 is sent to the
  kernel.
- After that, the kernel checks of §3.2 decide.
- `liftoff_layer_is_candidate_plane(comp, plane33)` is already true in today's runs (the
  candidate is added before the FB check), so the driver could also print it as a diagnostic.
  That is not part of this proposal.

## 6. Proposed design

### 6.1 Directive

```
liftoff-composition-modifier <hex>
```

- A header directive in the same family as `liftoff-composition-layer` and `liftoff-modeset`.
  It may appear at most once, after `origin` and before the first `frame`. A second line or a
  late line exits 1 with no stdout, as for the other directives.
- `<hex>` is `0x` followed by 1-16 hex digits. Any other spelling exits 1.
- It needs `liftoff-composition-layer on` somewhere in the header. If the parse ends with the
  modifier line present and the composition layer off or absent, the driver exits 1
  (`liftoff-composition-modifier without liftoff-composition-layer on`). This keeps a silent
  no-op out of the committed frame files.
- Allowed values (anything else exits 1 at parse time, `unsupported composition modifier`):
  - `0x0`: linear. Every line and every ioctl is the same as without the directive.
  - Arm AFBC (`modifier >> 52 == 0x080`) with block size code 1 (16x16) or 2 (32x8) and no
    `TILED` bit (bit 8). Other flag bits (YTR, SPLIT, SPARSE, CBR, SC, DB, BCH, USM) are passed
    through untouched. They do not change the kernel's size rule (§3.1 step 6), and the
    kernel decides whether a plane lists them.
  - TILED, 64x4, 32x8_64x4, `DRM_FORMAT_MOD_INVALID` and non-Arm modifiers are refused. The
    reason is that the driver could not compute a size the kernel accepts (TILED would need
    the x8 alignment and the 4096 header alignment; it can be added later if a board lists
    it).
- The composition format stays XR24. A `liftoff-composition-format` directive is not proposed.
  If a later board lists only AB24 with YTR, that would be the next step (the AFBC
  documentation names AB24 as the canonical YTR format, `afbc-layout-source-2026-12-14.md`
  "Components and byte order"). The VOP2 accepts XR24 with every Cluster modifier (VOP2
  220-254, 424).

The `liftoff-modeset` design of the plan uses a frame-file directive for the same reason: the
runner (`scripts/liftoff-board-run.sh`) passes the driver only the frame file. A board run
makes a copy of the frame file with the line added, as the comp runs do.

### 6.2 Allocation (per frame, replacing the composition branch of `driver_real.c:737-745`)

With an AFBC modifier `m`, a mode of `W` x `H`, `bw`/`bh` = 16/16 or 32/8 and `cpp` = 4:

```
aligned_w = ALIGN(W, bw); aligned_h = ALIGN(H, bh)
n         = aligned_w * aligned_h / 256
afbc_size = ALIGN(n * 16, 64) + n * ALIGN(32 * 256 / 8, 128)      # = ALIGN(n*16,64) + n*1024
pitch     = aligned_w * 4                                          # 64-aligned whenever bw is 16 or 32
dumb      = CREATE_DUMB { width = aligned_w, height = DIV_ROUND_UP(afbc_size, pitch), bpp = 32 }
check     : dumb.pitch == pitch and dumb.size >= afbc_size, else skipped:comp-layout
fb        = drmModeAddFB2WithModifiers(fd, W, H, XR24,
              handles  = { dumb.handle },
              pitches  = { dumb.pitch },
              offsets  = { 0 },
              modifier = { m, 0, 0, 0 },
              &fb_id, DRM_MODE_FB_MODIFIERS)
```

- **Why these values (inferred from §3):**
  - `offsets[0] = 0`, because the VOP2 sets `AFBC_HDR_PTR` at the FB's base plus
    `offsets[0]` (VOP2 1182-1191, 1345).
  - `pitches[0] = aligned_w x 4`, because the VOP2 derives the header row stride from the
    pitch (VOP2 1293-1302). That only matters for scanout, but it costs nothing.
  - The generic size check `(H - 1) x pitch + W x 4` is at most `afbc_size` (GEMFB 185-189).
  - `framebuffer_check`'s minimum pitch `W x 4` is at most `pitch` (FB 193).
  - `size >= afbc_size` (GEMFB 613).
- **The check line:** rockchip's `dumb_create` gives exactly `pitch = ALIGN(aligned_w x 4, 64)`
  (RKGEM 406-412), which is `aligned_w x 4`. Another driver may pad the pitch. That case is
  refused (`skipped:comp-layout`) rather than guessed.
- **Worked values for the T6 mode 1920 x 1080 (inferred, arithmetic; the same numbers as
  `afbc-layout-source-2026-12-14.md` "What ADDFB2 checks"):**

| Modifier | aligned | n | header | `afbc_size` | pitch | dumb (w x h) | dumb size |
|---|---|---|---|---|---|---|---|
| 16x16 (`0x…01`, `0x…41`, …) | 1920 x 1088 | 8160 | 130560 | 8486400 | 7680 | 1920 x 1105 | 8486400 |
| 32x8 (not in the RK3588 list) | 1920 x 1080 | 8100 | 129600 | 8424000 | 7680 | 1920 x 1097 | 8424960 |

- **Skip reasons:** the dumb buffer and ADDFB2 keep the existing `skipped:dumb-<ERRNO>` and
  `skipped:addfb-<ERRNO>`, so the line grammar and `real.rs` stay unchanged. One new reason is
  added: `comp-layout` (the pitch or size check above). On any composition-FB failure the
  driver also writes one stderr line (into the runner's `driver.err`):
  `composition-fb: modifier=0x… fb=WxH dumb=WxH pitch=P size=S afbc_size=A: <step>-<ERRNO>`.
  This tells a composition failure apart from a layer-buffer failure without changing stdout.
- **Header echo:** once, at start, on stderr: `composition-modifier: 0x0800000000000041` (or
  `linear`). This puts the setting in the fetched files.
- **Lifetime:** the buffer is made and freed per frame with the others (`destroy_fb` is
  unchanged: `drmModeRmFB` + `DESTROY_DUMB`). The buffer is never mapped or written. A dumb
  buffer is zero-filled, and `TEST_ONLY` does not read it.
- **With `liftoff-modeset on`** (the other item): `W` x `H` is the connector's preferred mode
  instead of the CRTC's current mode. The formulas are unchanged. Inferred: the two options
  compose with no extra rule, provided the modeset item keeps `mode_w`/`mode_h` as the single
  source of the composition size.
- **Not changed:** frame-layer buffers stay linear-only (`unsupported-modifier` stays).
  Extending AFBC to frame layers would follow the same layout code, but it is a separate lead:
  frame files carry no AFBC buffers today.

### 6.3 Other files that would change (for the implementing item; none changed here)

| File | Change |
|---|---|
| `tools/liftoff-crosscheck/c/real/driver_real.c` | parse the directive, refuse bad values, the layout and `AddFB2WithModifiers` branch, `comp-layout`, the stderr lines |
| `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md` | a "Composition modifier" subsection under "Composition-layer opt-in", `comp-layout` in the skip table, the stderr lines |
| `tools/liftoff-crosscheck/c/driver.c`, `c/PROTOCOL.md` | the fake driver accepts the same directive and gives `add_composition_buffers` that modifier, so the fake `GETFB2` returns it and libliftoff's `IN_FORMATS` check runs on the fake as on the board. The fake makes no dumb buffer, so it has no layout step |
| `tools/liftoff-crosscheck/src/xcheck.rs` (+ `xcheck/tests.rs`) | accept and drop `liftoff-composition-modifier <hex>` like `liftoff-composition-layer`. Otherwise `liftoff-crosscheck real` refuses the frame file ("unknown record") |
| `tools/liftoff-crosscheck/README.md` | one line in the opt-in list |
| `scripts/liftoff-frame-variant.sh` (if the frame-variant item lands it) | a variant `comp-afbc=<hex>` that writes both lines |

## 7. Host test plan

All tests are host-only. None opens a DRM device.

1. **`c/real/selftest.sh` (dry run, word for word):**
   - With `../testdata/composition.xcheck` plus `liftoff-composition-modifier 0x0800000000000041`:
     the same stdout as `on` without it (dry run makes no buffer), and the
     `composition-modifier:` stderr line.
   - `0x0`: lines the same as without the directive.
   - Each of these exits 1 with no stdout: a second line; a line after a frame; no
     `liftoff-composition-layer on` (absent, and `off`); `0x0800000000000101` (TILED);
     `0x0800000000000003` (64x4); `0x00ffffffffffffff` (`DRM_FORMAT_MOD_INVALID`);
     `0x0b00000000000001` (non-Arm); `41` (no `0x`); `0x` + 17 digits.
2. **Layout arithmetic.** A small `--composition-layout WxH MOD` option of `driver_real` that
   prints `aligned=… n=… afbc_size=… pitch=… dumb=WxH` and exits 0, without a device. The
   selftest checks:
   - the two rows of the §6.2 table;
   - an odd size, e.g. 1366 x 768: 16x16 gives aligned 1376 x 768, n 4128, `afbc_size`
     `ALIGN(66048, 64) + 4227072` = 4293120, pitch 5504, dumb 1376 x 780;
   - that `(H - 1) x pitch + W x 4 <= afbc_size` for every case.

   If cargo is available, the selftest also compares `kernel_min_size` printed by
   `cargo run --example afbc_probe -- layout` (`crates/composition-drm`) for the same sizes, so
   the two implementations of GEMFB 522-577 cannot drift apart. That last step is skipped,
   with a note, if cargo is missing.
3. **Fake driver (`c/selftest.sh`):** this is the host reproduction of the T6 finding.
   - Use a copy of `frames/board/nanopc-t6-rk3588.xcheck`, whose fake topology has the Cluster
     primary 33 with AFBC pairs only. With `liftoff-composition-layer on` and no modifier,
     frames 14-16 and 34 must give `placed=0/n … comp=-`, as on the board (observed
     (nanopc-t6, 2026-12-14), page `-b` §5.2).
   - With `liftoff-composition-modifier 0x0800000000000041` added, they must give `comp=33`.
     The exact `placed=` is what the fake model gives. Record it as the fake's answer, not as a
     board prediction.
   - This is the test that shows the directive reaches libliftoff through `GETFB2`.
4. **Rust (`xcheck/tests.rs`):**
   - The directive is accepted before the first frame and dropped by `write`.
   - It is refused when duplicated or after a frame, and a bad value is refused.
   - Inferred choice: the Rust side does not check the "needs composition on" rule (the C
     drivers do), as it does not check the value of `liftoff-composition-layer` beyond on/off.
   - A `tests/` case: `liftoff-crosscheck real --liftoff` on a recorded `liftoff.out` with
     `comp=33` still parses (the grammar is unchanged).
5. **`scripts/vkms-vm-test.sh` (where the node can run it):**
   - vkms planes advertise linear only (expected; not read here). The AFBC directive therefore
     gives `skipped:addfb-EINVAL` on every frame, with the `composition-fb:` stderr line.
   - `0x0` gives the linear lines.
   - This checks the error path on a real kernel without a board.

## 8. What a later board run on a NanoPC-T6 with a sink would show

The run: the same session as page `-b` (display guard, `TEST_ONLY` only, runner options
unchanged), with a third frame-file copy that has `liftoff-composition-layer on` and
`liftoff-composition-modifier 0x0800000000000041`. Everything below is **inferred** from §3-§5
and page `-b`. None of it is a board claim.

| Frames | Page `-b` comp run (observed (nanopc-t6, 2026-12-14)) | Expected with the AFBC composition FB | Why |
|---|---|---|---|
| all | — | no `skipped:addfb-*` and no `comp-layout` | §3.1: a dumb buffer of 8486400 bytes meets `afbc_size`, and 0x…41 is in plane 33's list |
| 14, 15, 16, 34 (5-8 layers) | `placed=0/n`, `comp=-`, accept | `placed=4/n` on 57, 63, 69, 75 (the top 4 layers by zpos), the rest composed, `comp=33`, accept, if the kernel accepts AFBC XR24 1920x1080 on Cluster0 together with 4 linear Esmart layers | 33 now passes `plane_check_layer_fb` (§5). `check_alloc_valid` allows 4 + comp. Layers under a composited layer cannot go above it (`has_composited_layer_over`, LALLOC 388-395), so only the top layers can be placed. 45 and 51 still refuse the linear frame layers by `IN_FORMATS` |
| 24 `combo-rotate-90` (2 layers, both composed) | `placed=0/2`, `comp=-` | `placed=0/2`, `comp=33` | an allocation with only the composition layer has score 0 > -1 and is valid (LALLOC 418-433, 1113) |
| 0-13, 17-23, 25-28, 30-33 (fit the Esmart planes) | same as plain, `comp=-` | unchanged, `comp=-` | `check_alloc_valid` refuses the composition layer when every layer is placed |
| 29 | skipped (unknown fourcc) | unchanged | not reached |

What the run would settle:
- (a) whether the distribution kernel accepts a dumb-backed AFBC FB at ADDFB2. A
  `skipped:addfb-EINVAL` on every frame would point to a kernel patch not in the tag, or a
  wrong size;
- (b) whether `TEST_ONLY` accepts the composition layer on 33 next to 4 Esmart layers. A
  `comp=-` with `placed=0/n` again would mean the kernel refused it: libliftoff's
  `--verbose` log names the plane and errno (`test-only commit failed (…)`), as in
  page `-b`'s method;
- (c) the like-for-like comparison with `advise`. On page `-b`, `advise` placed 3 layers plus
  its target on Esmart 57. libliftoff with 4 Esmart layers plus the composition layer on 33
  would place one more layer, so the class of 14-16 and 34 may turn to
  `liftoff-more-planes` (inferred).
- Timing: `apply_ns` should grow on these frames, because libliftoff now sends `TEST_ONLY`
  requests that include plane 33. No speed claim follows from that.

Limits:
- One mode (1920x1080). One modifier (the fallback is 0x…01).
- XR24 only. Nothing about real AFBC content or scanout: the buffer is zero-filled and never
  committed.
- The RK3572 (OK3572-C) runs a vendor 6.12 kernel whose VOP2 source was not read. Its primary
  planes list linear only (`scripts/afbc-modifier-pick-README.md` "Known listing result"), so
  this directive is not the RK3572 lead.

## 9. Not covered

- The RK3588 Cluster hardware path for linear RGB (§3.3): a lead, not this design.
- AFBC frame-layer buffers, YUV or 10-bit AFBC, TILED, 64x4, and the RK3576 32x8 list.
- Any other SoC's AFBC rules. Of the board frame files in
  `tools/liftoff-crosscheck/frames/board/`, only `nanopc-t6-rk3588.xcheck` and
  `ok3572-c-rk3572.xcheck` have `format` lines with an Arm (`0x08…`) modifier (grep on
  2026-12-15). The kernel sources of the other SoCs were not read for this page.
