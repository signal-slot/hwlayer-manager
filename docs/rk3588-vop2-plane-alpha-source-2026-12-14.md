# RK3588 VOP2 plane alpha 0x8000 shows red at about a quarter (source read)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read 2026-12-14 on the host. No board was used, no device was touched and no
code was run. This page looks for the cause of the `plane-alpha-50` picture
FAIL in [`rk3588-vop2-session-2026-12-14.md`](rk3588-vop2-session-2026-12-14.md)
§4.3 and proposes a rerun for a later board session.

Tags: **read from source** (a quotation or close paraphrase of the cited
lines at the pinned ref), **inferred** (reasoning from more than one row, or
arithmetic on quoted numbers), **observed** (a dated board fact, only quoted
here from the session page with its date; this page adds none).

## Pinned refs

- Mainline `v6.18`, commit `7d0a66e4bb9081d75c82ec4957c50034cb0ea449`:
  https://github.com/torvalds/linux/tree/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/drivers/gpu/drm
  (the same pin as [`rk3588-vop2-zpos-source.md`](rk3588-vop2-zpos-source.md)).
- Stable `v6.18.55`: https://github.com/gregkh/linux/tree/v6.18.55/drivers/gpu/drm/rockchip
  (the board runs `6.18.55-current-rockchip64`, observed 2026-11-28, see
  [`rk3588-armbian-vop2-patches.md`](rk3588-armbian-vop2-patches.md)).
- Files, fetched 2026-12-14 as raw single files into the dependency cache and
  numbered with `grep -n` / `sed -n`, so the line numbers are exact:
  - `REG` = `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c`
    (`v6.18` sha256 `aec772a6…f0651`, `v6.18.55` sha256 `31fcc3a4…c8c65d`)
  - `V2C` = `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`
  - `V2H` = `drivers/gpu/drm/rockchip/rockchip_drm_vop2.h`
  - `VOPH` = `drivers/gpu/drm/rockchip/rockchip_drm_vop.h` (the alpha enums;
    `V2H:14` includes it)
  - `BLEND` = `drivers/gpu/drm/drm_blend.c`
- All line numbers are `v6.18` unless marked `v6.18.55`.
- `v6.18` against `v6.18.55` (read from source, `diff`, 2026-12-14):
  `BLEND` and `VOPH` are identical. In `REG`, `vop2_parse_alpha()` and
  `vop2_setup_alpha()` are identical apart from
  `vop2_find_start_mixer_id_for_vp()`, which `v6.18.55` rewrote, and that
  function only chooses which MIX register set is written, not what goes
  into it. `v6.18.55` line numbers: `vop2_parse_alpha()` 1805-1862,
  `vop2_setup_cluster_alpha()` 1894-1955, `vop2_setup_alpha()` 1957-2091.
- The same two functions at `torvalds/linux` `master`
  `0c2bc7e77f8a46125d6da37a048612fe7dd4be24` (fetched 2026-12-14) differ from
  `v6.18` only in that same mixer-id function (read from source, `diff`). No
  upstream fix of the alpha programming has landed by that commit.
- Armbian: [`rk3588-armbian-vop2-patches.md`](rk3588-armbian-vop2-patches.md)
  found no Armbian `rockchip64-6.18` patch that touches `REG`, `V2C` or `V2H`
  (read from that page, 2026-11-30, not checked again here).

## 1. The setup of the failing step

| Fact | Where | Tag |
|---|---|---|
| Step `plane-alpha-50`, submission 3: layer 0 = buffer 1 on plane **63** (`Esmart1-win0`), `zpos` 1, `alpha=0x8000`, `blend=Opaque`, 960x540 at 240,135; layer 1 = buffer 2 on plane **57** (`Esmart0-win0`), `zpos` 0, `alpha=0xffff`, `blend=Opaque`, 960x540 at 720,405 | session page §4.3, `q9-harness-zorder-alpha.txt` `assign` lines; window names session page §1 | observed 2026-12-14 |
| Result: `a at 50% over black` measured 52,0,2 against 112,8,8; `a at 50% over green` measured 66,107,15 against 120,104,16; `VERDICT: FAIL` | session page §4.3 table | observed 2026-12-14 |
| Same run, step `pixel-alpha-premultiplied` (ARGB buffer, `Premultiplied`, plane alpha opaque): right half over black 104,0,11 against 112,8,8; over green 117,107,18 against 120,104,16; `VERDICT: PASS`. Opaque `E0,10,10` red reads 207-210 on this KVM | session page §4.2, §4.3 | observed 2026-12-14 |
| Buffer `a` is `XRGB8888`, filled with `colour::RED` = `0xFFE0_1010`; buffer `b` is `XRGB8888` `colour::GREEN` = `0xFF10_C010` | `tools/drm-harness/src/scenarios.rs:78`, `:340-341`; `tools/drm-harness/src/draw.rs:12-14` | read from source (repo) |
| The step sets only `alpha: 0x8000` on layer `a`; `blend` stays the `Layer` default `BlendMode::Opaque` | `scenarios.rs:374-384`; `crates/composition-core/src/types.rs:243` | read from source (repo) |
| The DRM backend writes `alpha` as `layer.alpha * max / 0xFFFF` (= 0x8000 for max 0xFFFF) and, when the plane has the property, writes `pixel blend mode` with the value named `"None"` for `Opaque`, `"Pre-multiplied"` for `Premultiplied`, `"Coverage"` for `Coverage` | `crates/composition-drm/src/lib.rs:559-577`, `:1302-1312`; `ALPHA_OPAQUE` `crates/composition-core/src/types.rs:211` | read from source (repo) |
| Planes of the output that the frame leaves out are turned off, so plane 33 (the console primary) is off during the step and only 57 and 63 are on the CRTC | `crates/composition-drm/src/lib.rs:1315-1320`; the session page §5 says plane 33 showed the console again only after the run | read from source (repo); the plane set is inferred |
| So the kernel saw: plane 63, normalized `zpos` 1, `XRGB8888` (no alpha channel), `alpha` 0x8000, `pixel blend mode` `None`; plane 57, normalized `zpos` 0, opaque, `None`. Background: black (no other plane) | rows above | inferred |
| The expectation `mix(RED, BLACK, .5)` / `mix(RED, GREEN, .5)` is what the DRM formula gives for any blend mode on an opaque format (§2) | `scripts/scenario-expect.py:104-106` | read from source (repo); correctness inferred |

## 2. What DRM says the result must be

| Fact | Where | Tag |
|---|---|---|
| `alpha` is the plane-wide opacity, 0 to 0xffff; "The pixel values in the framebuffers are expected to not be pre-multiplied by the global alpha associated to the plane" | `BLEND:100-105` | read from source |
| `"None"`: `out.rgb = plane_alpha * fg.rgb + (1 - plane_alpha) * bg.rgb` | `BLEND:156-160` | read from source |
| `"Pre-multiplied"`: `out.rgb = plane_alpha * fg.rgb + (1 - (plane_alpha * fg.alpha)) * bg.rgb` | `BLEND:162-168` | read from source |
| `"Coverage"`: `out.rgb = plane_alpha * fg.alpha * fg.rgb + (1 - (plane_alpha * fg.alpha)) * bg.rgb` | `BLEND:170-176` | read from source |
| If the format has no alpha component, `fg.alpha` is 1.0 "and all three equations become equivalent" | `BLEND:182-186` | read from source |
| So for the failing step every mode must give `0.5 * (224,16,16) = (112,8,8)` over black and `(120,104,16)` over green, as the expectation file says | rows above | inferred |

## 3. How VOP2 programs the mixer

### 3.1 Properties and register fields

| Fact | Where | Tag |
|---|---|---|
| Every VOP2 window gets `alpha` and a `pixel blend mode` with `None`, `Pre-multiplied` and `Coverage` | `V2C:2278-2280`, `V2C:2299-2300` | read from source |
| No code in `V2C` reads `pstate->alpha` or `pixel_blend_mode` except the debugfs summary print (`glb_alpha[0x%x]`, `alpha >> 8`); the mixer is set up in `REG` | `V2C:1926-1929`; `grep` of `V2C` | read from source |
| One alpha control word: `color_mode` bit 0, `alpha_mode` bit 1, `blend_mode` bits 2-3, `alpha_cal_mode` bit 4, `factor_mode` bits 5-7, `alpha_en` bit 8, `src_dst_swap` bit 9, `glb_alpha` bits 16-23. Four words per mixer stage: `src_color_ctrl`, `dst_color_ctrl`, `src_alpha_ctrl`, `dst_alpha_ctrl` | `REG:22-47` | read from source |
| Enum values: `ALPHA_SRC_PRE_MUL` = 0, `ALPHA_SRC_NO_PRE_MUL` = 1; `ALPHA_GLOBAL` = 0, `ALPHA_PER_PIX` = 1, `ALPHA_PER_PIX_GLOBAL` = 2; `ALPHA_SATURATION` = 0, `ALPHA_NO_SATURATION` = 1; `ALPHA_ZERO`..`ALPHA_SRC_GLOBAL` = 0..4 (`ALPHA_ONE` 1, `ALPHA_SRC_INVERSE` 3) | `VOPH:281-308` | read from source |
| `SRC_FAC_ALPHA_ZERO`..`SRC_FAC_ALPHA_SRC_GLOBAL` = 0..5 (`SRC_FAC_ALPHA_ONE` 1, `SRC_FAC_ALPHA_SRC_GLOBAL` 5) | `V2H:379-386` | read from source |
| The meaning of the bits in hardware (which alpha `color_mode` multiplies by, what `SRC_FAC_ALPHA_SRC_GLOBAL` multiplies by) is not in the source; no TRM was read | — | limit of this page |

### 3.2 `vop2_setup_alpha()`: what is chosen for a plane above the bottom

Called from `rk3568_vop2_setup_overlay()` for every CRTC update, after
`vop2_setup_cluster_alpha()` for Cluster windows (`REG:2316-2340`, read from
source). Both planes of the step are Esmart, so the Cluster path does not
apply.

| Fact | Where | Tag |
|---|---|---|
| A first loop sets `bottom_layer_alpha_en` only when the normalized-`zpos` 0 plane is not opaque and not a Cluster window | `REG:1944-1958` | read from source |
| `is_opaque(a)` is `(a >> 8) == 0xff` | `REG:1781-1784` | read from source |
| The zpos 0 plane is skipped; mixer stages are written "from second layer" | `REG:1972-1980` | read from source |
| `premulti_en = 1` only when `pixel_blend_mode == DRM_MODE_BLEND_PREMULTI`; `None` and `Coverage` both give 0 | `REG:1982-1985` (`v6.18.55` 2017-2020) | read from source |
| `pixel_alpha_en = fb->format->has_alpha` (not the blend mode) | `REG:1990` (`v6.18.55` 2025) | read from source |
| For an Esmart plane with an opaque bottom layer (the `else` branch, commented `Cd = Cs + (1 - As) * Cd`): `dst_premulti_en = true`, `src_pixel_alpha_en = pixel_alpha_en`, `src_glb_alpha_value = plane alpha`, `dst_glb_alpha_value = DRM_BLEND_ALPHA_OPAQUE` | `REG:2007-2013` (`v6.18.55` 2042-2048) | read from source |
| The four words go to `MIX0_*_CTRL + (mixer_id + zpos - 1) * 0x10`; on RK3588 `MIX0_SRC_COLOR_CTRL` is 0x650 and `MIX0_DST_ALPHA_CTRL` 0x65C | `REG:2015-2022`; `V2H:520-523` | read from source |

For the failing step this gives (inferred from the rows above and §1):
plane 57 at zpos 0 is skipped and is opaque, so `bottom_layer_alpha_en` is
false; plane 63 at zpos 1 takes the `else` branch with
`src_premulti_en = false` (`None`), `src_pixel_alpha_en = false`
(`XRGB8888` has no alpha), `src_glb_alpha_value = 0x8000`,
`dst_premulti_en = true`, `dst_glb_alpha_value = 0xffff`.

### 3.3 `vop2_parse_alpha()`: the register words

| Fact | Where | Tag |
|---|---|---|
| `src_glb_alpha_en` is set when the source global alpha is not opaque | `REG:1789` | read from source |
| `src_color_mode` is `ALPHA_SRC_PRE_MUL` if `src_premulti_en`, else `ALPHA_SRC_NO_PRE_MUL` | `REG:1791-1792` | read from source |
| `blend_mode`: no pixel alpha → `ALPHA_GLOBAL`; pixel alpha and opaque global → `ALPHA_PER_PIX`; pixel alpha and global → `ALPHA_PER_PIX_GLOBAL` | `REG:1801-1806` | read from source |
| `src_color_ctrl.alpha_en = 1` | `REG:1808` | read from source |
| **`ALPHA_GLOBAL`: `color_mode = src_color_mode`, `factor_mode = SRC_FAC_ALPHA_SRC_GLOBAL`** | `REG:1810-1812` | read from source |
| `ALPHA_PER_PIX`: `color_mode = src_color_mode`, `factor_mode = SRC_FAC_ALPHA_ONE` | `REG:1813-1815` | read from source |
| `ALPHA_PER_PIX_GLOBAL`: `color_mode = ALPHA_SRC_PRE_MUL` (fixed), `factor_mode = SRC_FAC_ALPHA_SRC_GLOBAL` | `REG:1816-1819` | read from source |
| `src_color_ctrl.glb_alpha = src_glb_alpha_value >> 8`; `alpha_mode` straight; saturation | `REG:1820-1822` | read from source |
| `dst_color_ctrl`: `ALPHA_GLOBAL`, `glb_alpha = dst_glb_alpha_value >> 8`, `color_mode = dst_color_mode`, `factor_mode = ALPHA_SRC_INVERSE` | `REG:1824-1829` | read from source |
| `src_alpha_ctrl`: same `blend_mode` as the source colour, `factor_mode = ALPHA_ONE`, saturation | `REG:1831-1834` | read from source |
| `dst_alpha_ctrl`: `ALPHA_PER_PIX` when the destination has pixel alpha and an opaque global alpha, `ALPHA_NO_SATURATION`, `factor_mode = ALPHA_SRC_INVERSE` | `REG:1836-1842` | read from source |

Words for plane 63 in the failing step (inferred, from the bit layout and the
enum values above; `glb_alpha` = 0x8000 >> 8 = 0x80):

| Word | Fields | Value |
|---|---|---|
| `src_color_ctrl` | `color_mode` NO_PRE_MUL (1), `blend_mode` GLOBAL (0), `factor_mode` SRC_GLOBAL (5), `alpha_en` 1, `glb_alpha` 0x80 | `0x008001A1` |
| `dst_color_ctrl` | `color_mode` PRE_MUL (0), `blend_mode` GLOBAL (0), `factor_mode` SRC_INVERSE (3), `glb_alpha` 0xff | `0x00FF0060` |
| `src_alpha_ctrl` | `blend_mode` GLOBAL (0), `factor_mode` ONE (1) | `0x00000020` |
| `dst_alpha_ctrl` | `blend_mode` PER_PIX (1), `alpha_cal_mode` NO_SATURATION (1), `factor_mode` SRC_INVERSE (3) | `0x00000074` |

With `Pre-multiplied` instead of `None`, only bit 0 of `src_color_ctrl`
changes: `0x008001A0` (inferred). `Coverage` gives the same words as `None`
(inferred: `REG:1982-1985` maps both to `premulti_en = 0`).

## 4. Is alpha applied twice? Yes, most likely in the source colour path

### 4.1 What the `color_mode` bit does, from the step that passed

| Reasoning | Tag |
|---|---|
| `pixel-alpha-premultiplied` (ARGB, `Pre-multiplied`, plane alpha opaque) takes `ALPHA_PER_PIX` with `color_mode = ALPHA_SRC_PRE_MUL` and `factor_mode = SRC_FAC_ALPHA_ONE` (`REG:1813-1815`). The buffer's half-alpha red is already `0x70` (premultiplied). It read 104 against 112, the same 0.93 ratio as the opaque red (210 against 224), so the hardware passed the colour through unscaled | inferred from source and the 2026-12-14 observation |
| So `ALPHA_SRC_PRE_MUL` = "the source is already premultiplied, do not multiply", and `ALPHA_SRC_NO_PRE_MUL` = "the hardware multiplies the source colour by the stage's alpha before the factor". That is the reading the `ALPHA_PER_PIX` branch needs to be correct for `Coverage` too (`NO_PRE_MUL` × factor `ONE` = `As·Cs`) | inferred |

### 4.2 Applied to the failing step

| Reasoning | Tag |
|---|---|
| In `ALPHA_GLOBAL` mode the stage's alpha is the global alpha `Ag` (there is no pixel alpha; `src_alpha_ctrl` is also `ALPHA_GLOBAL`). `color_mode = NO_PRE_MUL` therefore multiplies `Cs` by `Ag`, and `factor_mode = SRC_FAC_ALPHA_SRC_GLOBAL` multiplies it by `Ag` again: source term `Ag²·Cs` | inferred (the hardware meaning of `SRC_FAC_ALPHA_SRC_GLOBAL` is not in the source) |
| `dst_color_ctrl`: `color_mode` PRE_MUL (no extra multiply), `factor_mode = ALPHA_SRC_INVERSE`: destination term `(1 - Ag)·Cd` | inferred |
| Result: `out = Ag²·Cs + (1 - Ag)·Cd`, against DRM's `Ag·Cs + (1 - Ag)·Cd`. With `Ag` ≈ 0.5: red 224 → 56, i.e. **0.5 × 0.5 = 0.25** | inferred |
| Over black: `(56,4,4)`; at this KVM's 0.93-0.94 scale for red, about 52. Measured **52**,0,2 (observed 2026-12-14). A correct half would read about 104, as the passing step's half red did | inferred from the 2026-12-14 numbers |
| Over green `(16,192,16)`: `(56+8, 4+96, 4+8)` = `(64,100,12)`. Measured 66,**107**,15 (observed 2026-12-14). The green channel is the same 107 as in the passing step's half-over-green (117,**107**,18), where the destination factor is 0.5 too: so the destination weight is `1 - Ag` ≈ 0.5 in both, and only the source weight is short | inferred from the 2026-12-14 numbers |
| The weights do not sum to one (0.25 + 0.5), so this is not a correct blend at a different alpha (a plain `Ag` = 0.25 would give 0.75 green): the source alone is scaled once too often. That matches a double multiply on the source colour and nothing else in the list below | inferred |

The driver's own comment on this branch, `Cd = Cs + (1 - As) * Cd`
(`REG:2008`), is the premultiplied formula, i.e. it expects the source term
to arrive already multiplied once. For `ALPHA_GLOBAL` with `None` it then
both premultiplies (`NO_PRE_MUL`) and scales by the global factor
(inferred). The `ALPHA_PER_PIX_GLOBAL` branch avoids this by forcing
`ALPHA_SRC_PRE_MUL` (`REG:1816-1819`, read from source); the `ALPHA_GLOBAL`
branch does not.

### 4.3 The other candidates

| Candidate | Finding | Tag |
|---|---|---|
| Source colour premultiplied by the global alpha, then blended with the global alpha again | The most likely cause (§4.2): `REG:1810-1812` with `premulti_en = 0` for `None` | inferred from source; fits the 2026-12-14 numbers |
| The harness fills non-premultiplied pixels under a `Pre-multiplied` default | Ruled out for this step: the backend writes `None` explicitly (`lib.rs:1306-1311`), the buffer is `XRGB8888` (`has_alpha` false, so pixel alpha is not used, `REG:1990`), and the session page saw plane 57 left at `None` by the harness (observed 2026-12-14, §5). Under `Pre-multiplied` the source word would be `PRE_MUL` and the result a correct half (§3.3) | read from source / inferred |
| Global alpha applied twice through the bottom-layer path (`Cd·Agd`, `REG:1994-2000`) | Not taken: the zpos 0 plane (57) is opaque, so `bottom_layer_alpha_en` stays false (`REG:1944-1958`) | read from source / inferred |
| Cluster mix (`vop2_setup_cluster_alpha`, `REG:1859-1920`) | Not involved: 57 and 63 are Esmart windows (observed 2026-12-14, names from drm.debug) | inferred |
| KVM limited range or compressed levels (the low reading of the 2026-11-30 page) | Cannot explain a factor of two: in the same run the KVM read the opaque red at 210/224 and the premultiplied half red at 104/112, both about 0.93, and black at 0. Range compression scales every level the same way; the failing region read 52/224 = 0.23 | inferred from the 2026-12-14 numbers |
| 8-bit truncation of `alpha` (`>> 8`, `REG:1820`) | 0x8000 → 0x80 = 128/255 ≈ 0.502; a rounding of under 1%, not a factor of two | inferred |

### 4.4 Side effects of the same code (not observed)

- `Coverage` with a plane alpha below opaque on an opaque format takes the
  same path as `None` and should show the same `Ag²` source term (inferred).
- With `None` on a format that has alpha (`ARGB8888`), `REG:1990` still sets
  `src_pixel_alpha_en`, so the pixel alpha is used, which `BLEND:156-160`
  says `None` ignores (inferred; not observed on any board).
- `Pre-multiplied` on an opaque format gives `PRE_MUL` + `SRC_GLOBAL`, i.e.
  `Ag·Cs`, which is the DRM result (inferred). A backend on VOP2 could set
  `Pre-multiplied` on opaque formats whenever plane alpha is below opaque to
  get the DRM result. This is a proposal for the planner, not a change made
  here, and it needs the rerun below first.

## 5. Most likely cause

The mainline VOP2 driver (`v6.18` and `v6.18.55`, unchanged at `master`
`0c2bc7e7`) programs a plane without pixel alpha and with `pixel blend mode`
`None` (or `Coverage`) as `ALPHA_GLOBAL` + `ALPHA_SRC_NO_PRE_MUL` +
`SRC_FAC_ALPHA_SRC_GLOBAL` (`REG:1801-1812`, `REG:1982-1985`, read from
source). The source colour is multiplied by the plane alpha twice and the
destination once, giving `Ag²·Cs + (1 - Ag)·Cd` = 0.25 red + 0.5 background
at `alpha` 0x8000 (inferred). That matches both failing regions of the
2026-12-14 picture (observed 2026-12-14). The harness and its expectation
file follow `drm_blend.c` and are not the cause (inferred). The hardware
meaning of the two fields is inferred from the passing premultiplied step,
not read from a TRM.

## 6. Proposed rerun (later board session)

Goal: confirm the register words and show that only the blend mode changes
the level. Uses only existing tools and the session page's own methods: the
legacy `DRM_IOCTL_MODE_OBJ_SETPROPERTY` already used in its §5, `plane_commit`
(`crates/composition-drm/examples/plane_commit.rs`; it sets `alpha` and
`zpos` but not `pixel blend mode`, and leaves properties it does not name as
they are, header lines 13-22 and 44-49; quadrant colours full-scale red, green, blue, white, line 466), the KVM capture with two JPEG
qualities per shot (§4.2 of the session page), and read-only debugfs.

### 6.1 Register read-back (no camera needed)

During each hold, read `/sys/kernel/debug/dri/<minor>/vop2/regs` (created by
`V2C:2077-2091` for CRTC 0; `__vop2_regs_dump()` drops the regmap cache and
reads the hardware, `V2C:2033-2055`; the `OVL` block 0x600-0x6FF is in the
RK3588 dump list, `REG:1277-1283`; read from source). Find the MIX stage of
plane 63 (`0x650 + n*0x10`, four words; `n` depends on
`vop2_find_start_mixer_id_for_vp()`, which differs between `v6.18` and
`v6.18.55`, so look for the pattern rather than a fixed address).

| Plane 63 setting | Expected `SRC_COLOR` / `DST_COLOR` / `SRC_ALPHA` / `DST_ALPHA` |
|---|---|
| `alpha` 0x8000, `None` | `0x008001A1` / `0x00FF0060` / `0x00000020` / `0x00000074` |
| `alpha` 0x8000, `Pre-multiplied` | `0x008001A0` / `0x00FF0060` / `0x00000020` / `0x00000074` |
| `alpha` 0x8000, `Coverage` | as `None` |
| `alpha` 0x4000, `None` | `0x004001A1` / … (same three) |
| `alpha` 0x4000, `Pre-multiplied` | `0x004001A0` / … (same three) |

(all inferred from §3.3). A mismatch means the reading in §3 is wrong and
the picture results must be read afresh.

### 6.2 Pictures

1. Reproduce: `drm-harness … zorder-alpha` unchanged, read `vop2/regs`
   during `plane-alpha-50`; expect red over black ≈ 52 again (inferred from
   the 2026-12-14 reading).
2. For each mode `M` in `None`, `Pre-multiplied`, `Coverage`, and each alpha
   in 32768 and 16384: set plane 63 `pixel blend mode` to `M` with one
   `OBJ_SETPROPERTY`, then
   `plane_commit --hold-ms 20000 --layer plane=57,format=XR24,src=960x540,dst=240,135,960x540,zpos=1,alpha=65535,pattern=quadrants --layer plane=63,format=XR24,src=960x540,dst=720,405,960x540,zpos=2,alpha=A,pattern=quadrants`.
   `zpos` 1 and 2 keep both Esmart planes above the console primary 33,
   which `plane_commit` leaves on (equal-`zpos` ties avoided). Plane 63's
   red quadrant (screen 720-1200 × 405-675) lies exactly over plane 57's
   white quadrant; its green (1200-1680 × 405-675), blue (720-1200 ×
   675-945) and white (1200-1680 × 675-945) quadrants lie over the console.
   Judge only console regions without text. Plane 57's own quadrants are the
   opaque reference in the same picture.
3. Expected levels, as buffer values 0-255 (inferred; DRM says every mode
   gives the "DRM" column, §2):

| Region of plane 63 | DRM (any mode) | `None` / `Coverage` if §5 holds | `Pre-multiplied` if §5 holds |
|---|---|---|---|
| white over black, A = 32768 | 128 | 64 | 128 |
| red over 57's white, A = 32768 | (255,128,128) | (191,128,128) | (255,128,128) |
| green over black, A = 32768 | (0,128,0) | (0,64,0) | (0,128,0) |
| white over black, A = 16384 | 64 | 16 | 64 |

   On the KVM, compare with plane 57's opaque white in the same picture
   (white read 235 on 2026-12-14): `None` at 0x8000 should read about a
   quarter of it, `Pre-multiplied` about half. The 0x4000 row tells `Ag²`
   (1/16) from any fixed factor: a fixed extra halving would give 1/8.
4. Afterwards set planes 57 and 63 back to the `pixel blend mode` and
   `alpha` found at the start (the 2026-12-14 session found 57 at
   `Pre-multiplied` and 63 at 32768) and compare a `props` dump, as the
   session page §5 did.

Confirmation of §5 = the register words of §6.1 plus `None`/`Coverage` at
about a quarter and `Pre-multiplied` at about a half for 0x8000, and about
1/16 against 1/4 for 0x4000.
