# RK3588: the buffer modifier Mesa gives a Wayland EGL client, read from source

Written 2026-12-19 for plan #472, item `mesa-modifier-note`. Host only: no board
was used, no client or compositor was run, and **nothing here is a measured
result**. It answers the one fact §9 of
[weston-12.0.5-state-propose-source.md](weston-12.0.5-state-propose-source.md)
leaves open: which DRM format modifier a Wayland EGL client (the installed
`es2gears_wayland`, `eglgears_wayland`, `egltri_wayland`, or `weston-simple-egl`)
gets from Mesa's panfrost driver on the NanoPC-T6's Mali-G610 (Panthor), and
whether the RK3588 VOP2 planes list that modifier. Portability evidence only;
nothing here counts toward M1-M3.

## 0. Provenance

| Fact | Value | Tag |
|---|---|---|
| Mesa on the NanoPC-T6 | Debian packages `libegl-mesa0`, `libgbm1`, `libgl1-mesa-dri`, `libglx-mesa0`, `mesa-libgallium` at **`25.0.7-2+deb13u1`** ([packages.txt](fences/panthor-producer-nanopc-t6-2026-12-15/nanopc-t6/packages.txt) lines 11-19); `eglinfo` surfaceless: EGL driver name `panthor`, renderer `Mali-G610 (Panfrost)`, version string `Mesa 25.0.7-2+deb13u1`, `EGL_EXT_image_dma_buf_import_modifiers` present ([eglinfo.txt](fences/panthor-producer-nanopc-t6-2026-12-15/nanopc-t6/eglinfo.txt)) | observed 2026-12-15 |
| Where the version is *not* recorded | [liftoff-board-nanopc-t6-2026-12-14/](liftoff-board-nanopc-t6-2026-12-14/conditions-before.txt), [board-regression-nanopc-t6-2026-12-15.md](board-regression-nanopc-t6-2026-12-15.md) and the look [wp5-trial-nanopc-t6-look-2026-12-19.md](wp5-trial-nanopc-t6-look-2026-12-19.md) name `mesa-utils-bin 9.0.0-2+b2` and `panthor` on card1, but no Mesa library version. The version above comes from the fence record of the same board and image | observed 2026-12-19 (look, `mesa-utils-bin` line); version source observed 2026-12-15 |
| Still the same Mesa on 2026-12-19 | The look says "same image as the 2026-12-13/14/15 records"; no Mesa package was re-read on 2026-12-19 | inferred from the look note |
| Other Mesa trees on the board | A Mesa 26.2.1 source/build tree under root's home from earlier work ([wp5-trial-nanopc-t6-look-2026-12-19.txt](wp5-trial-nanopc-t6-look-2026-12-19.txt) §2; fence record); not a Debian package. Whether the gears demos would load it (e.g. through `LD_LIBRARY_PATH`) is not recorded; this note assumes the system Mesa 25.0.7 | observed 2026-12-15 (tree exists); the assumption is inferred |
| Mesa source read | `https://gitlab.freedesktop.org/mesa/mesa.git`, tag `mesa-25.0.7`, commit `742a20f48c59e8649533c84c4d49dd95b403f5da` (tag object `081368f8…`), shallow clone into `$CONNECTED_DEPS_DIR/mesa` on 2026-12-19. Upstream only: the Debian revision `2+deb13u1` patches were **not read** | read from source |
| Weston source read (only the dmabuf-feedback chain) | `https://gitlab.freedesktop.org/wayland/weston.git`, tag `12.0.5`, commit `3d2cd9978c68c6338e902e9369266dbe8c4766c3`, the same pin as the Weston note; shallow clone into `$CONNECTED_DEPS_DIR/weston` on 2026-12-19. No Weston exists on the board (look note, 2026-12-19), so this is the version the trial notes use, not a board version | read from source |
| RK3588 plane lists | Cluster planes 33/39/45/51: 14 formats under 9 Arm AFBC 16x16 modifiers, no linear pair listed; Esmart 57/63/69/75: 21 formats, linear only ([platform-capabilities.md](platform-capabilities.md) "Cluster `IN_FORMATS`" and "Esmart `IN_FORMATS`" rows). The nine values are in [rk3588-vop2-formats-source.md](rk3588-vop2-formats-source.md) "Modifier lists" | observed 2026-11-28 (lists); values read from source (kernel `REG:203-238`) |

Path prefixes below: `M` = Mesa tree at `742a20f4`, `W` = Weston tree at
`3d2cd99`. Tags: **read from source** (with `file:line`), **inferred** (reasoned
from cited lines and recorded board facts), **observed** (a dated board record
in this repository). Anything that only a run would settle says `not measured`.

## 1. Short answer

- **Steady state, Weston 12.0.5 + Mesa 25.0.7 on this board, one windowed or
  fullscreen opaque EGL surface in XR24 or AR24:
  `0x0800000000000051` = `AFBC(16x16 | SPARSE | YTR)`.** It is the first entry of
  panfrost's preference list that is also in Weston's scanout tranche, and the
  Cluster planes list it (entry 5 of the nine). — inferred (chain in §2-§5)
- **The first frames, about 2 s, before Weston sends the scanout tranche:
  `0x0800000000000062` = `AFBC(32x8 | SPARSE | SPLIT)`.** No RK3588 plane lists
  32x8, so these frames go to Weston's renderer. — inferred (§4, §5)
- **Never linear, never u-interleaved, never plain `AFBC(16x16)`
  (`0x...01`)** for such a surface under Weston: every tranche Weston sends
  holds an AFBC modifier that panfrost ranks above them. — inferred (§3, §5)
- Kernel side: XR24 with `0x0800000000000051` passed `TEST_ONLY` on Cluster
  planes (all 108 buildable listed AFBC pairs passed, observed 2026-11-28,
  [platform-capabilities.md](platform-capabilities.md) "Linear on a Cluster
  plane" row) and was scanned out and decoded correctly on plane 45 from a
  CPU-built buffer ([rk3588-vop2-afbc-cursor-2026-12-14.md](rk3588-vop2-afbc-cursor-2026-12-14.md)
  row `22-one-cluster-ytr-sparse`, observed 2026-12-14). A GPU-written panfrost
  buffer on that plane: `not measured`.
- **Capability-data consequence:** the trial xcheck
  [rk3588-nanopc-t6.xcheck](../crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck)
  keeps only the first 32 Cluster pairs (`0x...01` x14, `0x...41` x14, `0x...11`
  for XR30 XB30 XR24 AR24), so **`0x...51` is not in it**. `trial_advise` would
  therefore put a Mesa-rendered gears window on no plane, where the kernel
  accepts it on a Cluster plane. That is the advice refusing what the kernel
  takes, the reverse of the plan's "advise assigns, kernel refuses" finding,
  and it comes from the known 32-pair truncation the xcheck header already
  records. — inferred

## 2. Which device and driver the client ends up on

| Step | What the source does | Where | Tag |
|---|---|---|---|
| Weston's own EGL | Weston's GBM device is card0 (`rockchip-drm`, no render node). Mesa's pipe loader falls back to `kmsro` for a KMS-only device, and `kmsro` builds a panfrost render-only screen when the render device is `panthor` | `M`src/gallium/auxiliary/pipe-loader/pipe_loader_drm.c:206-208; `M`src/gallium/winsys/kmsro/drm/kmsro_drm_winsys.c:109-113 | read from source |
| Weston's EGL device | For a KMS-only fd, `dri2_setup_device()` looks up the compatible render-capable device, and the EGL device it finds is that render node | `M`src/egl/drivers/dri2/egl_dri2.c:851-860; `M`src/egl/main/egldevice.c:273-280 | read from source |
| Weston's announced device | `gl-renderer` takes `EGL_DRM_RENDER_NODE_FILE_EXT` (falling back to `EGL_DRM_DEVICE_FILE_EXT`) and creates the default dmabuf feedback with that device's `st_rdev` as main device and its renderer tranche | `W`libweston/renderer-gl/egl-glue.c:470-480; `W`libweston/renderer-gl/gl-renderer.c:3781-3806 | read from source |
| So, on this board | main device = `renderD128` (Panthor; card1 + `renderD128` are the GPU in the look note, observed 2026-12-19) | — | inferred |
| Client side | The Wayland EGL platform takes the default feedback's main device, looks up its render node and opens it | `M`src/egl/drivers/dri2/platform_wayland.c:1976-1997; `M`src/loader/loader.c:275-293 | read from source |
| Client driver | Kernel driver `panthor` is in the pipe loader's driver list and is an alias of the panfrost screen | `M`src/gallium/auxiliary/pipe-loader/pipe_loader_drm.c:344-345; `M`src/gallium/auxiliary/target-helpers/drm_helper.h:347 | read from source |
| Render vs display fd | Without `DRI_PRIME` (or a driconf device id) `loader_get_user_preferred_fd()` returns early and sets the display fd equal to the render fd, so the client's use flags reach the driver unchanged | `M`src/loader/loader.c:418-449, :613-616; `M`src/egl/drivers/dri2/platform_wayland.c:2287, :1082-1086 | read from source; "no `DRI_PRIME` in the trial" inferred |

## 3. What panfrost advertises and prefers on the G610

| Fact | Detail | Where | Tag |
|---|---|---|---|
| AFBC available | `has_afbc` = arch ≥ 5 and `afbc_features == 0`; the Panthor kmod sets `afbc_features = 0`, the G610 (product `0xa867`) is arch 10 | `M`src/gallium/drivers/panfrost/pan_device.c:95; `M`src/panfrost/lib/pan_props.c:174-179; `M`src/panfrost/lib/kmod/panthor_kmod.c:263; `M`src/panfrost/model/pan_model.c:71 | read from source |
| AFRC | `has_afrc` needs arch ≥ 10 and bit 25 of `TEXTURE_FEATURES_0`; the G610's value of that bit is not recorded in this repository. It does not change the answer: AFRC entries come after LINEAR in the preference list | `M`src/panfrost/lib/pan_props.c:185-189 | read from source; bit `not measured` |
| Preference list | `pan_best_modifiers[]`, "descending order of preference": 1 `AFBC(32x8\|SPARSE\|SPLIT)`, 2 `AFBC(32x8\|SPARSE\|SPLIT\|YTR)`, 3 `AFBC(16x16\|TILED\|SC\|SPARSE\|YTR)`, 4 `AFBC(16x16\|TILED\|SC\|SPARSE)`, 5 `AFBC(16x16\|SPARSE\|YTR)`, 6 `AFBC(16x16\|SPARSE)`, 7 `ARM_16X16_BLOCK_U_INTERLEAVED`, 8 `LINEAR`, then six AFRC entries | `M`src/panfrost/lib/pan_layout.c:30-70 | read from source |
| Numeric values (Arm vendor `0x08<<56`; block 16x16 = 1, 32x8 = 2; YTR `1<<4`, SPLIT `1<<5`, SPARSE `1<<6`, TILED `1<<8`, SC `1<<9`; u-interleaved = Arm type MISC, value 1) | 1 `0x0800000000000062`, 2 `0x0800000000000072`, 3 `0x0800000000000351`, 4 `0x0800000000000341`, 5 `0x0800000000000051`, 6 `0x0800000000000041`, 7 `0x0810000000000001`, 8 `0x0` | `M`include/drm-uapi/drm_fourcc.h:421, :1140-1141, :1160-1221, :1360-1361 | read from source (bits); values inferred (arithmetic) |
| Plain `AFBC(16x16)` | Not in the list at all: every panfrost AFBC modifier carries SPARSE. So `0x0800000000000001` and `0x...11` are never allocated by panfrost | `M`src/panfrost/lib/pan_layout.c:38-58 | read from source |
| Which entries are advertised for a format | `panfrost_walk_dmabuf_modifiers()` walks the same list and drops AFBC entries if the format cannot be AFBC, SPLIT entries that `panfrost_afbc_can_split()` refuses, YTR entries for non-RGB formats, TILED entries before arch 7 | `M`src/gallium/drivers/panfrost/pan_screen.c:344-398 | read from source |
| XR24 / AR24 (`BGRX8888` / `BGRA8888`) on arch 10 | Both map to AFBC mode `R8G8B8A8` (so AFBC ok and 32x8 SPLIT ok), YTR ok (4 channels, RGB colourspace), TILED ok (arch ≥ 7). So all eight entries 1-8 are advertised for both | `M`src/panfrost/lib/pan_afbc.c:70-90, :121-160, :172-203; `M`src/panfrost/lib/pan_texture.h:284-305; visual table `M`src/egl/drivers/dri2/platform_wayland.c:118-127 | read from source; the per-format result inferred |
| Choice from a given list | `panfrost_resource_create_with_modifiers()` walks `pan_best_modifiers[]` in order and takes the first entry present in the caller's list | `M`src/gallium/drivers/panfrost/pan_resource.c:888-905 | read from source |
| Choice with no list | Shared resources with no modifier get LINEAR ("for compatibility with older consumers") | `M`src/gallium/drivers/panfrost/pan_resource.c:748-759 | read from source |
| Scanout bind | `PIPE_BIND_SCANOUT` changes the allocation path only with a render-only device (`dev->ro`); the client opens `renderD128` directly (§2), so the modifier is not changed by it | `M`src/gallium/drivers/panfrost/pan_resource.c:781-827 | read from source; "no `ro` on the client" inferred |
| Size rules | The 16x16-or-smaller and 128x128 rules of `panfrost_should_afbc()` / `panfrost_should_tile_afbc()` apply only when panfrost picks by itself (`panfrost_best_modifier()`), not when a list is passed | `M`src/gallium/drivers/panfrost/pan_resource.c:307-382, :467-541 | read from source |

## 4. How the Wayland EGL platform picks the modifier

| Step | Detail | Where | Tag |
|---|---|---|---|
| Per-surface feedback | When the compositor offers `zwp_linux_dmabuf_v1` version ≥ 4, each surface subscribes to surface feedback | `M`src/egl/drivers/dri2/platform_wayland.c:762-797 | read from source |
| Tranche walk | `create_dri_image_from_dmabuf_feedback()` walks the tranches in the order sent ("descending order of preference"), adds `__DRI_IMAGE_USE_SCANOUT` for a tranche flagged SCANOUT, and stops at the first tranche that yields an image | `M`src/egl/drivers/dri2/platform_wayland.c:1098-1134 | read from source |
| Fallback | Without usable surface feedback, the display-wide format/modifier set from the default feedback is used | `M`src/egl/drivers/dri2/platform_wayland.c:1136-1145, :1333-1342, :2018-2056 | read from source |
| Modifier list handed to the driver | The tranche's modifiers for the surface's fourcc; a list holding only `INVALID` counts as "no modifiers" | `M`src/egl/drivers/dri2/platform_wayland.c:1000-1086 | read from source |
| Flags → bind | `USE_SHARE` → `PIPE_BIND_SHARED`, `USE_SCANOUT` → `PIPE_BIND_SCANOUT`; with a list, `resource_create_with_modifiers` is called | `M`src/gallium/frontends/dri/dri2.c:1073-1145 | read from source |
| Reallocation | A new surface feedback (`done`) sets `received_dmabuf_feedback`; the next swap releases all buffers and allocates again from the new tranches | `M`src/egl/drivers/dri2/platform_wayland.c:603-618, :1395-1399 | read from source |
| Surface compression | Only an `EGL_EXT_surface_compression` rate narrows the list (fixed-rate AFRC); the gears demos set none | `M`src/egl/drivers/dri2/platform_wayland.c:930-962 | read from source; "gears set none" inferred from the mesa-demos read in the Weston note §8 |

## 5. What Weston offers, and the intersection with the RK3588 planes

| Tranche | Content | Where | Tag |
|---|---|---|---|
| Renderer (default, `RENDERER_PREF`) | Every format the GL renderer imports, each with `DRM_FORMAT_MOD_INVALID` plus every modifier `eglQueryDmaBufModifiersEXT` returns — i.e. panfrost's list of §3 (Weston's EGL is the same panfrost driver through kmsro, §2) | `W`libweston/renderer-gl/gl-renderer.c:3000-3044 | read from source; "same list" inferred |
| Scanout (`SCANOUT_PREF`, sent first) | Renderer formats ∩ union of all non-cursor plane `IN_FORMATS` (planes with an `IN_FORMATS` blob list no `INVALID`); added when a view fails with an fb/import reason, removed on `FORCE_RENDERER` / `NO_PLANES_AVAILABLE`, 2 s debounce | `W`libweston/backend-drm/drm.c:2020-2078; `W`libweston/backend-drm/kms.c:556-597; `W`libweston/linux-dmabuf.c:452-460; `W`libweston/linux-dmabuf.h:77-80; `W`libweston/backend-drm/state-propose.c:364-381 (the Weston note §6) | read from source |
| Why the first frames miss | A 32x8 buffer: `drmModeAddFB2WithModifiers` on card0 with a modifier no plane lists → `ADD_FB_FAILED` (or `GBM_BO_IMPORT_FAILED` earlier) → "add scanout tranche" | `W`libweston/backend-drm/fb.c:205-228, :426-478; `W`libweston/backend-drm/state-propose.c:372-376 | read from source; the kernel refusal inferred from the plane lists |

The intersection for XR24 (AR24 is the same):

| panfrost entry (§3) | Value | Cluster (33/39/45/51) lists it? | Esmart (57-75) lists it? | In Weston's scanout tranche? | In the trial xcheck? |
|---|---|---|---|---|---|
| 1 `32x8\|SPARSE\|SPLIT` | `0x0800000000000062` | no (no 32x8) | no | no | no |
| 2 `32x8\|SPARSE\|SPLIT\|YTR` | `0x0800000000000072` | no | no | no | no |
| 3 `16x16\|TILED\|SC\|SPARSE\|YTR` | `0x0800000000000351` | no (no TILED/SC) | no | no | no |
| 4 `16x16\|TILED\|SC\|SPARSE` | `0x0800000000000341` | no | no | no | no |
| **5 `16x16\|SPARSE\|YTR`** | **`0x0800000000000051`** | **yes (entry 5 of 9)** | no | **yes, panfrost's first** | **no (cut by the 32-pair cap)** |
| 6 `16x16\|SPARSE` | `0x0800000000000041` | yes (entry 2) | no | yes | yes |
| 7 u-interleaved | `0x0810000000000001` | no | no | no | no |
| 8 linear | `0x0` | not listed (the kernel accepts it on Cluster anyway, observed 2026-11-28) | yes | yes | yes (Esmart) |

Plane lists: observed 2026-11-28 ([platform-capabilities.md](platform-capabilities.md)
RK3588 rows; values from [rk3588-vop2-formats-source.md](rk3588-vop2-formats-source.md)).
xcheck column: read from the file. Panfrost column: read from source (§3).
"Weston's scanout tranche" column: inferred from §5's first table.

So the sequence for one opaque EGL window is (inferred):

1. Before any surface feedback is resent, only the renderer tranche exists →
   panfrost takes entry 1 → `0x0800000000000062`. Weston cannot put it on any
   plane → renderer, and the scanout tranche is added.
2. About 2 s later the surface feedback with the scanout tranche arrives → the
   client reallocates; panfrost takes entry 5 → `0x0800000000000051` → Weston
   can place it on a Cluster plane (the Weston note §9, "AFBC-modifier buffer
   listed on a Cluster plane" branch).
3. If that view later ends with `NO_PLANES_AVAILABLE` (every Cluster plane it
   may use is taken), Weston removes the scanout tranche, the client goes back
   to `0x...62`, the next import fails, the tranche is added again: the buffer
   may switch between the two every ~2 s. Not seen anywhere; it follows from
   `W`state-propose.c:364-381, :655-657 and the 2 s debounce (Weston note §6).

## 6. Per-scene prediction

Scenes are those of the `trial-scenes` item, **still in review and not on
`main`** (scene names only; every buffer in them is a placeholder, as their
headers say). Weston column from the Weston note §9 with the modifier now
fixed by §5; nothing here is measured. Every row is **inferred**.

| Scene | Mesa EGL involved? | Predicted modifier (steady) | Planes listing it | What it means for the trial |
|---|---|---|---|---|
| `rk3588-gears-single` (es2gears, 300x300, scene says `modifier=0x0`) | yes | `0x0800000000000051` (first ~2 s `0x...62`) | Cluster 45, 51 (33 needs a full-output view in planes-only mode; 39 unreachable) | Weston: plane 45. The scene's `0x0` does not match the real buffer → by the runbook's rule the scene must be re-typed from the dump or dropped. `trial_advise` with the current xcheck: no plane for `0x...51` (Esmart is linear-only, Cluster list truncated) → composition. Kernel: accepts on a Cluster (observed 2026-11-28 / 2026-12-14, §1) |
| `rk3588-gears-trio` (three windows, scene says `0x0`) | yes, all three | `0x...51` each | Cluster 45, 51 only | Two windows fit on 45 and 51; the third has no free AFBC plane → renderer, and per §5 step 3 its buffer may flip between `0x...51` and `0x...62` every ~2 s, so the two dumps may disagree for that window. advise (current xcheck): none of the three on a plane |
| `rk3588-fullscreen-afbc` (scene says `0x...01`) | only if a fullscreen EGL client is used (none installed: the gears demos never go fullscreen, Weston note §8) | a Mesa client would give `0x...51`, never `0x...01` (§3) | `0x...51`: Cluster incl. primary 33 | `0x...01` is a harness-only value; it is a valid kernel/advise test but not what Mesa produces |
| `rk3588-fullscreen-linear` (`0x0`) | no Mesa EGL client gets linear under Weston (§5) | — | Esmart; Cluster accepts unlisted linear | Linear comes only from a CPU/`wl_shm`/linear-GBM client; not from the installed demos |
| `rk3588-shm-window` | no (`wl_shm`) | — | — | Outside this note; Weston renders it (Weston note §3.1) |
| `rk3588-translucent-panel` | only if the panel were an EGL client | AR24 → `0x...51` | Cluster | Still renderer: alpha < 1 and plane alpha min=max (Weston note §9); the modifier does not change that |
| `rk3588-video-nv12` | no: NV12 is not an EGL window format of the Wayland platform (visual table) | — | Esmart lists NV12 linear | Outside this note (`M`src/egl/drivers/dri2/platform_wayland.c:68-171) |

## 7. Notes for the board run and the capability data

- One `weston-debug drm-backend` frame (the `[view] … format:` line, Weston
  note §9) or one debugfs `state` dump with the gears running confirms or
  refutes the `0x0800000000000051` prediction; the state dump prints
  `modifier=` per plane (look note §7). — inferred
- To compare `trial_advise` and Weston on the gears scenes without the
  truncation artefact, the xcheck would need the full 126 Cluster pairs (or at
  least XR24/AR24 with `0x...51`). That is a data change for the owner of the
  xcheck, not made here. — inferred
- `PAN_MESA_DEBUG=linear` forces LINEAR only for panfrost's own choice
  (`panfrost_best_modifier()`, `M`src/gallium/drivers/panfrost/pan_resource.c:475-477);
  with a list passed it has no effect in this code (that is the only use of
  `PAN_DBG_LINEAR` in the driver). `PAN_MESA_DEBUG=noafbc` clears `has_afbc`
  (`M`src/gallium/drivers/panfrost/pan_screen.c:901-902), which removes AFBC
  from what panfrost *advertises* (§3). It does **not** stop a client from
  allocating AFBC from a list: `panfrost_resource_create_with_modifiers()`
  does not test `has_afbc` (`M`src/gallium/drivers/panfrost/pan_resource.c:888-905).
  So it would have to be set for **Weston**: then Weston's renderer list has no
  AFBC, its XR24 scanout tranche is LINEAR only, and a gears client would end
  on `0x0` (after a first u-interleaved buffer) → Esmart. A possible way to get
  a linear scene from the installed demos, if a run wants one. — inferred from
  the cited lines; `not measured`

## 8. Not read / not measured

- The Debian `2+deb13u1` patch set of Mesa: not read; a patch touching
  `pan_layout.c` or `platform_wayland.c` would change this note.
- Mesa main or 26.x: not read; the board runs 25.0.7.
- Weston 14.0.2 (what Debian trixie would install): not read; the feedback
  logic cited here is 12.0.5's.
- No compositor exists on the board (observed 2026-12-19, look note), so no
  client ever ran there: every modifier in §1, §5 and §6 is `not measured`.
- Whether the G610 has AFRC (`TEXTURE_FEATURES_0` bit 25): `not measured`;
  it does not change the result (AFRC ranks after LINEAR).
- Correct picture of a GPU-written `0x...51` buffer on a Cluster plane:
  `not measured` (only CPU-built AFBC was shown, 2026-12-14).
