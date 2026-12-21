# SL1680 (Synaptics Astra) VPP plane, CPCB and scaler limits, read from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-01. Desk work only. **No board was touched and no hardware
claim is made**; anything about board behaviour is **not measured**.

**Scope.** SL1680 is **not listed in SoW §5.4**. This page counts toward
**none of M1, M2 or M3**. It makes **no backend decision**. It closes source
gaps 1-2 of `docs/sl1680-sow54-readiness.md` §3 as far as the public source
allows.

## 1. Pins and how this was read

| Repository | Commit |
|---|---|
| https://github.com/synaptics-astra/linux_6_12-drivers-synaptics (branch `scarthgap_6.12_v2.7.0`) | `09447a3b7a84489e7d3b92aee5017d7b9edecd67` |
| https://github.com/synaptics-astra/linux_6_12-main | `8745be9bc8b8efe8979dfe04c3a792e7f4c96657` |

Both were cloned and checked out at these commits; line numbers below were
read from the clones with `grep -n`, not from a web-fetch helper. Paths are
under `soc/berlin/` of the drivers repo (links use
`https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin`).
Tag `RFS` = read from source (URL at the pinned commit plus lines);
`inferred` = reasoning, reasoning given.

## 2. Which branch of the #define chain applies

| Fact | Tag |
|---|---|
| `modules/drm/Makefile` and `modules/vpp/Makefile` select the `vsxxx` variant for `CONFIG_AVIO_PLATYPUS`, `CONFIG_AVIO_DOLPHIN` or `CONFIG_AVIO_DOLPHIN_A0`, and add `-DUSE_DOLPHIN=1` for both Dolphin options. | RFS: [modules/drm/Makefile L18-19, L37-42](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/Makefile#L18-L42); [modules/vpp/Makefile L6-7, L64-71](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/vpp/Makefile#L64-L71) |
| The only public defconfigs with an AVIO option are `dolphin_defconfig` and `dolphin_sizelimit_defconfig`, both `CONFIG_AVIO_DOLPHIN_A0=y`. | RFS: [dolphin_defconfig L193](https://github.com/synaptics-astra/linux_6_12-main/blob/8745be9bc8b8efe8979dfe04c3a792e7f4c96657/arch/arm64/configs/dolphin_defconfig#L193); [dolphin_sizelimit_defconfig L138](https://github.com/synaptics-astra/linux_6_12-main/blob/8745be9bc8b8efe8979dfe04c3a792e7f4c96657/arch/arm64/configs/dolphin_sizelimit_defconfig#L138) |
| SL1680 is the Dolphin SoC (desk page §2). So `USE_DOLPHIN` is defined and the `vsxxx` headers apply. That the SL1680 shipping image uses these defconfigs is **not shown** by the source. | inferred (from `docs/sl1680-display-source.md` §2 plus the Makefile/defconfig facts) |
| `vpp_defines.h` is at `modules/avio/vpp/ca/include/vpp_defines.h` (only copy). It includes `vpp_priv.h`, which the vsxxx include path resolves to `modules/avio/vpp/ca/include/vsxxx/vpp_priv.h`. | RFS: [vpp_defines.h L9](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/vpp/ca/include/vpp_defines.h#L9); [vpp/Makefile L71](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/vpp/Makefile#L71); [drm/Makefile L32](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/Makefile#L32) (`-I.../vpp/ca/include/$(SYNA_DRM_TYPE)`) |

## 3. The three constants (gap 1)

All three are the trailing enumerator of an enum, so each equals the count of
entries above it.

| Constant | Value on Dolphin | Chain | Tag |
|---|---|---|---|
| `MAX_NUM_CPCBS` | **2** | `CPCB_1 = 0`; `CPCB_2 = 1` only `#ifdef USE_DOLPHIN`; then `MAX_NUM_CPCBS` | RFS: [vsxxx/vpp_priv.h L43-52](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/vpp/ca/include/vsxxx/vpp_priv.h#L43-L52) |
| `MAX_NUM_PLANES` | **3** as the public source stands (PLANE_MAIN 0, PLANE_PIP 1, PLANE_GFX1 2) | `PLANE_GFX2 = 3`, `PLANE_AUX`, `PLANE_OVP_EL`, `PLANE_MAIN_EL`, `PLANE_VMX` sit inside `#ifdef VPP_ALLOW_ALL_PLANES`; without that macro `MAX_NUM_PLANES` follows `PLANE_GFX1` and is 3. With it, on Dolphin, it would be 8 (last is `PLANE_VMX = 7`). | RFS: [vsxxx/vpp_priv.h L55-77](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/vpp/ca/include/vsxxx/vpp_priv.h#L55-L77) |
| `MAX_NUM_CPCB_ZORDERS` | **3** (`CPCB_ZORDER_1..3` = 0..2) | no conditional | RFS: [vpp_defines.h L319-326](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/vpp/ca/include/vpp_defines.h#L319-L326) |

### 3.1 The `VPP_ALLOW_ALL_PLANES` caveat

`VPP_ALLOW_ALL_PLANES` appears only in two `#ifdef` tests
([vsxxx/vpp_priv.h L60](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/vpp/ca/include/vsxxx/vpp_priv.h#L60),
[tee_ca_vpp.h L21](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/vpp/ca/include/tee_ca_vpp.h#L21)). A
`git grep VPP_ALLOW_ALL_PLANES` over both pinned trees finds no `#define`,
no `-D` in any Makefile and no Kconfig symbol. So in the public source it is
**never defined**, and `MAX_NUM_PLANES` is 3. A define passed by a build
system outside these two trees (a Yocto recipe, for instance) was **not
searched** and cannot be excluded. Hence "3 as the source stands", not
"3 on the board". Corroboration without defining it: the non-`ALL_PLANES` branch
of `tee_ca_vpp.h` uses a hard 8 for `MAX_NUM_PLANES_ALL`
([L21-25](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/vpp/ca/include/tee_ca_vpp.h#L21-L25)), which would be redundant
if the enum were already 8; this is inferred, not a proof.

### 3.2 What the constants do in the DRM driver

| Fact | Tag |
|---|---|
| `syna_modeset_createEntries` loops `FIRST_PLANE`..`MAX_NUM_PLANES`, creating one DRM plane each, so **3 planes** (MAIN, PIP, GFX1) unless the macro is defined. The `PLANE_GFX2` table entries (4th) in `syna_drm_plane_priv.h` are then never indexed. | RFS: [drm/vsxxx/syna_drm_priv.c L251](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.c#L251); [syna_drm_plane_priv.h L56-97](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_plane_priv.h#L56-L97) |
| The zpos property is created per plane as `drm_property_create_range(dev, 0, "zpos", 0, MAX_NUM_CPCB_ZORDERS-1)`: range **0..2** (a custom property, not the core one). | RFS: [syna_drm_priv.c L270](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.c#L270) |
| `syna_primary_plane_id[MAX_NUM_CPCBS] = { PLANE_GFX1, PLANE_PIP }` (second entry under `USE_DOLPHIN`): CRTC 0 primary is GFX1, CRTC 1 primary is PIP. `MAX_CRTC` is `MAX_NUM_CPCBS`, i.e. **2 CRTCs** at most. | RFS: [syna_drm_priv.c L57-62](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.c#L57-L62); [syna_drm_priv.h L14](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.h#L14) |
| Possible-CRTC mask resolved: `CPCB_1 = 0`, `CPCB_2 = 1`, so the PIP mask is `1<<1` (dual-PIP) or `1<<0` otherwise; other planes `1<<0`. | RFS: [syna_drm_priv.c L243-246](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.c#L243-L246) + vpp_priv.h L43-52 above |

The driver also caps the CRTC count by mode: `GET_MAX_CRTC_FOR_MODE(mode)` is 1 unless the mode is `VPP_VOUT_DUAL_MODE_PIP`, then `MAX_CRTC` (2) (RFS: [syna_drm_priv.h L48-49](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.h#L48-L49)). Which mode the board runs (`disp-mode`) was not read from a board, so 1 or 2 CRTCs is **not measured**.

## 4. Scaler ratio and line-buffer limits (gap 2)

**Result: no numeric hardware ratio or line-buffer limit exists in the public
source.** What was searched, in both pinned trees at the given commits:

- `git grep -n -i` for `scal(er|ar)`, `SCL`, `line.?buf`, `linebuf`,
  `downscal`, `upscal`, `max_ratio`, `FRC`, `ratio`, `zoom`,
  `resize`, `stretch`, `shrink`, `decim` over `modules/vpp`,
  `modules/avio/vpp`, `modules/drm` and `modules/avio/common/vpp_vbuf.h`.
- The Dolphin firmware headers `modules/avio/fw_inc/dolphin` and
  `fw_inc/dolphina0` (they hold only `aio.h`, `avio.h`, `avioDhub.h`,
  `avioGbl.h`, `avio_dhub_cfg_prv.h`, `avio_memmap.h`: no VPP/scaler
  register map), and the whole of `linux_6_12-main` for the macro above.

What does exist:

| Item | Value | Tag |
|---|---|---|
| Scaler is a firmware/TEE command | Command IDs `VPP_SETSCALARCOEFFMODE`, `VPP_LOADSCLCUSTCOEFFS`, `VPP_SETSCALARNONLINERCONTROL`, `VPP_SETSCALARPHASEDDA` are names only; the scaler programming is behind the VPP TEE/firmware, whose body is not in the public tree. Ratio and line-buffer limits therefore live in that binary or in hardware documentation, **not available here**. | RFS: [vpp_cmd.h L73-74, L79, L81](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/vpp/vpp_cmd.h#L73-L81) / inferred for "behind firmware" |
| Window size limits (the only numeric bounds) | min input/output 24x24, max output 3840x2160; validation uses strict `>`, so effective minimum 25. These are window bounds, not ratio limits. | RFS: [vpp/include/vpp_api.h L38-43](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/vpp/include/vpp_api.h#L38-L43) |
| `VPP_SUPPORT_SCALAR` | `1` for vsxxx, `0` for asxxx. A repo-wide `grep` finds **no use** of it besides these two defines, so it gates nothing in the public source. | RFS: [vsxxx/syna_drm_priv.h L29](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.h#L29); [asxxx/syna_drm_priv.h L31](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/asxxx/syna_drm_priv.h#L31) |
| Vertical decimation hint in the buffer descriptor | `m_v_scaling`: "2 indicate 1/2 420sp downscale, 4 indicate 1/4" (a buffer-side field for 4:2:0 semi-planar input, not a stated plane limit). | RFS: [avio/common/vpp_vbuf.h L224](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/avio/common/vpp_vbuf.h#L224) |
| Which planes scale | The driver gates per plane only: scaling is refused for a CRTC's primary plane while modeset is off, and for PIP in dual-PIP mode; **every other plane is allowed through the same path**. The source has no per-plane scaler table. Which of MAIN, PIP, GFX1 has a hardware scaler is **not established**. | RFS: [syna_drm_priv.c L114-129](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.c#L114-L129) / the unestablished part is a negative result |
| DRM-level ratio | min 0, max `INT_MAX` (no DRM limit), as in the desk page §7. | desk page, not re-read |

Not the display scaler: `modules/isp/dolphin/be/drv/src/scl/` and
`modules/isp/dolphin/be/v4l2/scaler/` contain an ISP back-end frame-rate/scaler
driver (a V4L2 m2m scaler). It is a camera/ISP path and was not read for
limits; nothing links it to the display planes. This is inferred from the
directory names and the grep hits.

## 5. Corrections to the desk evaluation

(`docs/sl1680-display-source.md` is not edited.)

| Desk page line | Status |
|---|---|
| §5 "Planes on Dolphin": "four planes is the count the tables imply, not a confirmed one" | **Corrected for the public source:** `MAX_NUM_PLANES` is 3 unless `VPP_ALLOW_ALL_PLANES` is defined, and nothing in the pinned trees defines it. The fourth table entry (`PLANE_GFX2`) is not reached. Residual doubt: an out-of-tree define. |
| §5 "Possible CRTCs": mask "unresolved" | **Resolved:** `CPCB_1`=0, `CPCB_2`=1; PIP mask `1<<1` in dual-PIP, else `1<<0`. |
| §8 / zpos: custom zpos property | **Confirmed and bounded:** range 0..2 (`MAX_NUM_CPCB_ZORDERS` = 3). |
| §7 "Hardware ratio / line-buffer limits: Not found" | **Confirmed absent**, now with the search list in §4. Unlike the desk page, §4 also names the `fw_inc` headers searched. |
| §7 "`VPP_SUPPORT_SCALAR` ... its uses were not seen" | **Confirmed:** it has no uses. |
| §7 "Per-plane scaler capability not established" | **Still not established.** |
| §1 / §11 file names such as `MOD/...` | These abbreviate `soc/berlin/modules/...`; `vpp_defines.h` lives under `modules/avio/vpp/ca/include/`, which is why it was not found in `MOD/vpp/include`, `MOD/avio/include` or `MOD/drm`. |

## 6. Still open (board or other sources)

- Whether the shipping image defines `VPP_ALLOW_ALL_PLANES` (board question: count planes with `modetest -p`; **not measured**).
- Hardware scaler ratio, line-buffer width and per-plane scaler presence: need the SoC reference manual or the VPP firmware; no public source found.

## 7. Plane rotation property (added 2026-12-07)

Source question only. **No new hardware observation** is made here, and
SL1680 is not in SoW §5.4 and counts toward none of M1-M3. Pinned tree: the
public Synaptics Astra kernel at commit
`09447a3b7a84489e7d3b92aee5017d7b9edecd67` (`09447a3`), cloned and checked
out for this section. Base URL `B` =
`https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/`.
Upstream core references are Linux `v6.12` (the kernel line of the branch).

| Fact | Tag | Source |
|---|---|---|
| The SL1680 DRM driver never calls `drm_plane_create_rotation_property`. A grep of `soc/berlin/modules/drm` for `rotation` and `ROTATE` finds no property creation or attach for it. | read from source (negative grep result) | `B` whole `drm/` tree at `09447a3` |
| The only plane properties the vsxxx driver creates and attaches are the custom range properties `zpos` (0..`MAX_NUM_CPCB_ZORDERS`-1), `alpha` (0..0x1FFF) and `mute` (0..1). None is a rotation property. | read from source | [vsxxx/syna_drm_priv.c L268-L306](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/vsxxx/syna_drm_priv.c#L268-L306) |
| The asxxx variant attaches a property only to a CRTC (`drm_object_attach_property(&crtc->base, ...)`), none to a plane. | read from source | [asxxx/syna_drm_priv.c L420](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/asxxx/syna_drm_priv.c#L420) |
| The driver's own rotation code (a `display_rotate` debugfs file and a software rotate-buffer path in `syna_vpp.c`) is compiled only `#ifndef CONFIG_SYNA_DRM_DISABLE_ROTATION`. The DRM Makefile adds `-DCONFIG_SYNA_DRM_DISABLE_ROTATION` unconditionally, with the comment "Rotation can be supported from GPU / Avoid memory allocation as memory is less in this chips". It sits outside every `ifeq` block. So that code is not built from this tree. Even where built, it is a debugfs knob, not a plane property. | read from source | [Makefile L52-L54](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/Makefile#L52-L54); [drm_syna_debugfs.c L22-L23, L165, L212](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/drm_syna_debugfs.c#L212); [syna_vpp.c L36](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/syna_vpp.c#L36) |
| The plane atomic-update only logs `plane_state->rotation` in a `DRM_DEBUG_ATOMIC` line; it does not act on it. | read from source | [drm_syna_plane.c L134-L140](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/drm_syna_plane.c#L134-L140) |
| The plane uses the stock helper `.reset = drm_atomic_helper_plane_reset`. | read from source | [drm_syna_plane.c L232](https://github.com/synaptics-astra/linux_6_12-drivers-synaptics/blob/09447a3b7a84489e7d3b92aee5017d7b9edecd67/soc/berlin/modules/drm/drm_syna_plane.c#L232) |
| The helper reset sets `plane_state->rotation = DRM_MODE_ROTATE_0` (value 1, `BIT(0)`), whether or not a rotation property exists. | read from source (upstream, not the Synaptics tree) | [drivers/gpu/drm/drm_atomic_state_helper.c L251, v6.12](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/drm_atomic_state_helper.c#L251) |
| DRM core's plane state print writes `\trotation=%x` from `state->rotation` unconditionally for every plane (debugfs `.../state`). | read from source (upstream) | [drivers/gpu/drm/drm_atomic.c L724, v6.12](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/drm_atomic.c#L724) |
| `drm_plane_create_rotation_property` is the call that would expose a `rotation` property; it also writes `plane->state->rotation`. Without it, `probe --raw` has no `rotation` entry. | read from source (upstream) | [drivers/gpu/drm/drm_blend.c L272-L299, v6.12](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/drm_blend.c#L272) |

### What this means for the board conflict

- Session A's `rotation=1` in the debugfs state and session B's property list
  without `rotation` are **consistent**, not in conflict. *Inferred* from the
  rows above: `rotation=1` is the core's printout of the default
  `DRM_MODE_ROTATE_0` and says nothing about a rotation property.
- *Inferred:* the public source gives the SL1680 planes no rotation property,
  so a client cannot rotate through DRM plane properties on this tree.
  Rotation would have to be done by the client (for example on the GPU, as the
  Makefile comment suggests).
- Caveat, *inferred*: the running image's kernel may be built from other
  sources than this tag, or with a different Makefile. This section does not
  show that the image's modules match `09447a3`; the board's property list
  (session B) is the observation, and it agrees with the source.
- The 2026-11-30 and 2026-12-01 observed pages are not edited by this
  section. Their wording should be revised by the plan item that owns them.
