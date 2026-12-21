# OK3572-C (RK3572, Mali-G310): the buffer modifier the GL stack gives a Wayland EGL client

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-20 for plan #472, item `rk3572-modifier-note`. Host only: no board
was touched, no client or compositor was run, and **nothing here is a measured
result**. It is the RK3572 counterpart of
[rk3588-mesa-modifier-source.md](rk3588-mesa-modifier-source.md): which DRM format
modifier `glmark2-es2-wayland` (windowed or `--fullscreen`) gets, so that one DRM
state dump in the trial can tell a plane from renderer composition. Portability
evidence only; nothing here counts toward M1-M3.

**The RK3588 note cannot be copied.** The RK3572 image has no Mesa and no GPU DRM
node. Its GL stack is Arm's closed userspace blob (libmali), so the modifier
choice is made inside a binary whose source is not public. Section 5 says what
that leaves unknown.

Tags: **observed** (a dated board record in this repository), **read from
source** (public source, with pin and `file:line`), **inferred** (reasoned from
tagged facts), `not measured`.

## 0. Which GL stack: libmali, not Mesa

| Fact | Value | Tag |
|---|---|---|
| GPU and driver | Mali-G310, 1 core, r1p0; Arm vendor kbase kernel driver (platform driver `mali`, DDK release `g29p1-11eac0`), device `/dev/mali0`; `CONFIG_DRM_PANTHOR` and `CONFIG_DRM_PANFROST` not set; the only DRM nodes are `card0` and `renderD128` of `rockchip-drm` | observed 2026-12-19 ([fences/gpu-driver-ok3572-c-2026-12-19.md](fences/gpu-driver-ok3572-c-2026-12-19.md) §2.1-§2.3) |
| Userspace | `/usr/lib/libmali-valhall-g310-g29p1-wayland-gbm.so` plus `libmali.so.1.9.0`, `libmali-hook.so.1.9.0`, `libEGL.so.1`, `libgbm.so.1`, `libGLESv2.so.2`; Weston's maps include `libmali-hook.so.1.9.0` and `libmali.so.1.9.0`. No Mesa file is named in any record | observed 2026-12-19 (same record §2.6) |
| What the blob reports | `EGL version: 1.5 Valhall-"g29p1-11eac1"`, `EGL vendor: ARM`, `GL version: OpenGL ES 3.2 v1.g29p1-11eac1.…`, `GL renderer: Mali-G310` | observed 2026-12-15 (`weston-boot-state.txt` lines 253-256) |
| Image | Buildroot 2025.02.7, Forlinx OK3572-Linux build 2026-06-03, kernel 6.12.58, Weston 14.0.2 | observed 2026-12-19 ([wp5-compositor-scout-ok3572-2026-12-19.md](wp5-compositor-scout-ok3572-2026-12-19.md)) |
| Version caveat | Blob release `g29p1-11eac1`; the kernel side reads `g29p1-11eac0` (a read of the pinned tree, not a board read). Not claimed to be the same build | read from source (fence record §3.1); observed 2026-12-15 (blob) |
| Public source read | (a) Weston tag `14.0.2` (annotated tag object `e4c184c6df360aec775113c45555e9d5a7b695b`, commit `015b3b4d4c05da44a22349ea6e651d1a8f678c59`), shallow clone into `$CONNECTED_DEPS_DIR/weston-14.0.2` on 2026-12-20; the version the board reports. (b) The public libmali mirror `https://github.com/JeffyCN/mirrors.git`, branch `libmali`, commit `4d1814ebc46ddbc3345a985743cc52eb4e5f885d`: `hook/hook.c` (open source) and the committed binary `lib/aarch64-linux-gnu/libmali-valhall-g310-g29p1.so` (listed for `valhall-g310: rk3572` in its `gpu-chips.txt`). The binary's strings carry `g29p1-11eac1`, the board's string, but it is **not proven to be the board's file**: the board has the `-wayland-gbm` variant, whose hash was not recorded | read from source (a, b); the binary match inferred |

Path prefixes: `W` = Weston tree at `015b3b4d`, `H` = libmali mirror at `4d1814eb`.

## 1. Short answer

- **The modifier a glmark2 window gets is not in any public source.** It is chosen
  inside `libmali` (EGL Wayland platform of the blob). What is knowable: the
  candidates, and what Weston does with each (§3-§4). — inferred
- **If the blob hands Weston no explicit modifier** (`DRM_FORMAT_MOD_INVALID`,
  `0x00ffffffffffffff`, "implicit"), Weston never puts the view on a plane: it
  refuses with `FAILURE_REASONS_DMABUF_MODIFIER_INVALID`
  (`W`libweston/backend-drm/fb.c:397-403). The view is renderer-composited.
  — read from source (Weston); that the blob does this: not measured
- **If it hands an explicit Arm AFBC modifier** (vendor `0x08` in the top byte,
  e.g. `0x0800000000000042` = AFBC 32x8 \| SPARSE, the one the harness picked on
  the Cluster planes), Weston can try it only on a plane whose `IN_FORMATS` lists
  that modifier: Cluster 149 or 167. — inferred (§4)
- **If it hands `DRM_FORMAT_MOD_LINEAR` (`0x0`)**, only the primary and Esmart
  overlay planes list it, and the scene files' `modifier=0x0` would be right.
  — inferred
- **A renderer-composited view shows no client buffer on a plane at all**: the
  dump has the output's primary plane (Esmart0 59 on HDMI-A-1) holding a
  Weston-allocated framebuffer (observed 2026-12-19 on the shell-only desktop: "fb
  1024x600 XR24 … allocated by = weston", scout 2026-12-19), and the client's
  dmabuf is never an fb. — inferred from that observation and §4
- **There is a stronger reason the plane question may be moot on this image:**
  Weston's own boot log says `DRM: does not support atomic modesetting`
  (§2). — observed 2026-12-15; consequence read from source

## 2. What the recorded Weston log says (observed 2026-12-15, with a conflict)

| Line of the boot log (2026-12-15, `weston-boot-state.txt`) | Meaning in Weston 14.0.2 | Tag |
|---|---|---|
| `DRM: does not support atomic modesetting` (line 236 region: the three `DRM:` lines) | `device->atomic_modeset` is false (`W`libweston/backend-drm/kms.c:1877-1884; read: it is cleared only by `WESTON_DISABLE_ATOMIC` in the environment or a failed cap read). Then `sprites_are_broken = true` (`W`kms.c:1912-1913), `drm_assign_planes()` logs "no overlay plane support" and goes straight to the renderer-only state (`W`state-propose.c:983-1004). **No client view is ever put on an overlay plane** | observed 2026-12-15 (line); consequence read from source |
| `DRM: does not support GBM modifiers` | `fb_modifiers` is 0 (`W`kms.c:1888-1894); then `drm_plane_populate_formats()` takes the legacy format list and gives every format only `DRM_FORMAT_MOD_INVALID` (`W`kms.c:567-575, :614-625), and `drm_fb_addfb()` uses plain `drmModeAddFB2` without modifiers (`W`fb.c:222-236) | observed 2026-12-15; consequence read from source |
| `dmabuf support: modifiers` (EGL features) | the blob exposes `EGL_EXT_image_dma_buf_import_modifiers`, so Weston's renderer tranche holds `INVALID` plus whatever `eglQueryDmaBufModifiersEXT` returns (`W`libweston/renderer-gl/egl-glue.c:698-704; `W`gl-renderer.c:3482-3523) | observed 2026-12-15; list contents `not measured` |
| `warning: Disabling render GPU timeline and explicit synchronization due to missing EGL_ANDROID_native_fence_sync extension` | Weston's EGL context does not offer the extension, although the blob's strings contain its name (fence record §2.6) | observed 2026-12-15 |

**Conflict, unresolved:** the same board's harness probe says
`driver cap addfb2 modifiers: 1` and `client caps: … atomic true`
(`probe-raw.txt`),
taken with Weston stopped (observed 2026-12-15). So the kernel supports both; the
two Weston lines point to `WESTON_DISABLE_ATOMIC` and `WESTON_DISABLE_GBM_MODIFIERS`
(or equivalents) being set for Weston. The init script sources `/etc/profile`
(`S49weston`, scout record), which loads `/etc/profile.d/weston.sh`; **that file's
content was not recorded**, so the cause is inferred, not read. The scout dump
(Weston 14.0.2, 2026-12-19) shows exactly one plane per output in use, which is
consistent with no overlay use (observed 2026-12-19), but does not prove it.
**This is the first thing a board run should check** (`/proc/<weston pid>/environ`,
`/etc/profile.d/weston.sh`, and the `DRM:` lines of a fresh `weston.log`), because
it decides whether any scene can end with a client on a plane.

## 3. How a Weston 14.0.2 client path would run (what Weston does)

| Step | Behaviour | Where | Tag |
|---|---|---|---|
| Buffer arrives | A `zwp_linux_dmabuf_v1` buffer carries one modifier for all planes; absent modifier fields mean `DRM_FORMAT_MOD_INVALID` | `W`libweston/linux-dmabuf.c:84-132 | read from source |
| View onto a plane | `drm_fb_get_from_dmabuf()` refuses any dmabuf with modifier `INVALID`; otherwise it imports with `gbm_bo_import(…, GBM_BO_IMPORT_FD_MODIFIER)` and registers the fb | `W`libweston/backend-drm/fb.c:397-403, :430-436, :222-231 | read from source |
| Renderer fallback | Any refusal leaves the view to the GL renderer, which imports the dmabuf as an `EGLImage` (the blob's `eglCreateImage` with `EGL_EXT_image_dma_buf_import(_modifiers)`) | `W`libweston/backend-drm/state-propose.c:983-1004 | read from source; the blob's import: `not measured` |
| What clients are told | Renderer tranche: all renderer formats, each with `INVALID` plus the queried modifiers; scanout tranche: renderer formats ∩ plane `IN_FORMATS` (with `fb_modifiers == 0` the planes list only `INVALID`, §2) | `W`gl-renderer.c:3482-3523; `W`kms.c:567-575 | read from source |
| Whether the blob client uses feedback | The blob's strings hold `zwp_linux_dmabuf_v1`, `zwp_linux_buffer_params_v1`, `EGL_EXT_surface_compression` and `EGL_WL_bind_wayland_display`, but **no** `zwp_linux_dmabuf_feedback_v1`. So it may only read the legacy `format`/`modifier` events (a single display-wide set, no per-surface scanout tranche) | `H`lib/aarch64-linux-gnu/libmali-valhall-g310-g29p1.so, `strings` | read from the committed binary (strings only); the conclusion inferred |

## 4. What the public part of libmali says

| Fact | Detail | Where | Tag |
|---|---|---|---|
| `libmali-hook` is open source and a thin wrapper | It wraps `eglGetDisplay` (falling back to Wayland, X11, then GBM platform displays) and adds missing GBM entry points | `H`hook/hook.c:150-315 | read from source |
| GBM modifier handling | If the blob lacks `gbm_bo_create_with_modifiers(2)` / `gbm_surface_create_with_modifiers(2)`, the hook accepts a call only when the list holds `LINEAR` or `INVALID` (or is empty) and falls back to plain `gbm_bo_create` / `gbm_surface_create`; `gbm_bo_get_modifier()` **returns `DRM_FORMAT_MOD_LINEAR` whenever the blob says `INVALID`** | `H`hook/hook.c:150-205, :246-253 | read from source |
| The blob exports all of these | `nm -D` on the committed g310 binary lists `gbm_bo_create_with_modifiers`, `gbm_bo_create_with_modifiers2`, `gbm_bo_get_modifier`, `eglQueryDmaBufModifiersEXT` | `H`lib/aarch64-linux-gnu/libmali-valhall-g310-g29p1.so | read from the committed binary (symbol table) |
| Consequence | The `LINEAR`-for-`INVALID` rewrite applies to the GBM surface of **Weston's own** output buffers and to GBM clients, not to the Wayland EGL window path of an app; so it gives no answer for glmark2 on Wayland. Only if a client allocates through `libgbm` does it see `0x0` for an unknown layout | inferred from `hook.c` | inferred |
| AFBC exists in the blob | Strings: `AFBC_COMPRESSION_MODE_R8G8B8A8`, `AFBC_FORMAT_MOD_TILED`, `GLES_DISABLE_SURFACE_AFBC`, `GLES_DISABLE_TEXTURE_AFBC`, `EGL_EXT_surface_compression`, `get_window_format_drm_modifier_from_env`. Their **meaning and defaults are not documented**; `get_window_format_drm_modifier_from_env` suggests an environment override of the window modifier, but its variable name was not found | `H` binary strings | read from the committed binary (strings only); meaning inferred |
| AFBC on the display side | The planes that could take AFBC are the Cluster planes 149 and 167: 16 Arm AFBC 32x8 variants plus three Rockchip modifiers (observed 2026-12-14, [rk3572-vop2-session-2026-12-14.md](rk3572-vop2-session-2026-12-14.md)). The harness pick for XR24 is `0x0800000000000042` (observed 2026-12-15, `afbc-modifier-pick.txt`). Primary 59 and 106 and overlays 184 and 203 list linear only (the same pick file) | observed 2026-12-14 and 2026-12-15 |

Modifier arithmetic (Arm vendor `0x08<<56`; block 16x16 = 1, 32x8 = 2; YTR
`1<<4`, SPLIT `1<<5`, SPARSE `1<<6`, TILED `1<<8`): `0x…42` = 32x8\|SPARSE,
`0x…22` = 32x8\|SPLIT, `0x…62` = 32x8\|SPARSE\|SPLIT, `0x…51` = 16x16\|SPARSE\|YTR.
— read from source (the same bit list as the RK3588 note, `drm_fourcc.h`)

## 5. What cannot be read from source

The libmali EGL/Wayland platform is a closed binary. Not known, and not
claimable here:

- which modifier `eglCreateWindowSurface` + `eglSwapBuffers` on a Wayland window
  allocates (linear, an AFBC variant, or an implicit/`INVALID` buffer), for XR24
  or AR24, windowed or fullscreen;
- the modifier list `eglQueryDmaBufModifiersEXT` returns to Weston, and so what
  the renderer tranche holds;
- whether the blob's client reads dmabuf feedback or the legacy events (§3: only a
  string-level hint);
- whether the board's `-wayland-gbm` library equals the committed mirror binary;
- the EGL window-format environment override named in §4;
- anything about Forlinx patches to the userspace stack.

Only a run settles these: one DRM state dump (`modifier=` per plane) or Weston's
debug scope with a glmark2 window up.

## 6. Prediction table (all inferred; none measured)

| Case | Modifier to expect | Plane in the dump | Reading |
|---|---|---|---|
| Blob gives implicit buffers | `INVALID` (client side); no `modifier=` anywhere | Weston renders; primary plane 59 holds a Weston fb | The "renderer composition" signature on this image |
| Blob gives linear (`0x0`) | `0x0` | Only if atomic is on (§2): Esmart 184 (HDMI) for an overlay; else renderer | Matches the scene files |
| Blob gives AFBC (e.g. `…42`) | an `0x08…` value | Only if atomic and fb modifiers are on: Cluster 149 or 167, which list it; else renderer | Scene `modifier=0x0` is then wrong |
| Atomic and GBM modifiers off in Weston (§2, observed log) | whatever the client chose | **No overlay at all** | Every scene ends renderer-only except cursor |

Under the observed log the last row applies, so the likely outcome of the trial
is a plane list identical to the shell-only desktop for all four scenes. That is
a prediction from one recorded boot, **inferred**; a fresh `weston.log` settles it.

## 7. Comparison with the scene files

Files read: `crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c-glmark-window.scene`,
`-glmark-fullscreen.scene`, `-terminal-glmark.scene`, `-terminal.scene`,
`rk3572-ok3572c.xcheck` (not edited).

| Scene field | Scene says | Source says | Match |
|---|---|---|---|
| `glmark` layer modifier (window, fullscreen, terminal-glmark) | `0x0` | unknown (§5); linear is one of three candidates, and the one `hook.c` returns for a GBM client | **cannot be confirmed**; mismatch if the blob gives AFBC or implicit |
| `glmark` format | `XR24` | Weston's output EGL config is XRGB8888 (observed 2026-12-15); glmark2's own config choice is not recorded | unconfirmed |
| `terminal` layer (`wl_shm`, AR24, `0x0`) | `0x0` | a `wl_shm` buffer has no dmabuf modifier at all; Weston uploads it, so `0x0` is a placeholder, not a value any dump will show | **mismatch by construction** (header says "placeholder" for `dst=`, not for the modifier) |
| glmark size, fullscreen | `1920x1080` | output 94 is 1920x1080 (observed 2026-12-13) | consistent; glmark2 fullscreen scaling unknown |
| xcheck AFBC pairs | Cluster 149/167: 12 lines of `0x0800000000000022` (32x8\|SPLIT) | board lists 16 AFBC 32x8 variants, including `…42` (observed 2026-12-14/15); the xcheck cap of 32 pairs per plane cut them | the harness's own pick `…42` is **not in the xcheck**; `trial_advise` would refuse an AFBC glmark buffer the kernel accepts (reverse of the "advise assigns, kernel refuses" finding) |
| xcheck `kind` for planes 59, 106, 184, 203 | linear only | same (observed) | match |
| Scene premise: glmark on plane 59 (zpos 0) in the §3 advice table of [wp5-trial-scenes-ok3572.md](wp5-trial-scenes-ok3572.md) | advise places glmark on primary plane 59 | on this image Weston's own fb occupies 59 (observed 2026-12-19) | a difference to **report, not grade** |

## 8. Notes for the board run

- Read first: `/proc/<weston pid>/environ`, `/etc/profile.d/weston.sh`, and the
  `DRM:` lines of a fresh `/var/log/weston.log` (§2). — inferred need
- With glmark2 running, one debugfs `state` dump shows `modifier=` per fb; `0x0`
  vs `0x08…` there settles §5 for that client; no dump line for the client fb
  means renderer composition. Weston's debug scope (`weston-debug drm-backend`;
  `weston-debug` is installed, observed 2026-12-19) prints the `[view] … format:`
  line if the scope exists in this build (`not measured`).
- The blob's window modifier override (§4) and `GLES_DISABLE_SURFACE_AFBC` are
  strings only; not to be used in the trial without reading what they do.

Prior art in this repository that this note does not repeat:
[rk3572-display-source.md](rk3572-display-source.md) (VOP2 plane rules) and
[wp5-trial-scenes-ok3572.md](wp5-trial-scenes-ok3572.md) (the scene set).
