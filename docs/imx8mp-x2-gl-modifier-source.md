# i.MX8MP (Armadillo-X2): the buffer modifier a Wayland EGL client gets, read from source

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-20 for plan #472, item `imx8mp-modifier-note`. Host only: no board
was used, no client or compositor was run, and **nothing here is a measured
result**. It is the Armadillo-X2 counterpart of
[rk3588-mesa-modifier-source.md](rk3588-mesa-modifier-source.md). It asks which
DRM format modifier `weston-simple-egl`, `weston-simple-dmabuf-egl` and similar
clients get on the GC7000UL, so that a state dump in the X2 trial can tell plane
from renderer composition, and whether the display path can scan it out.
Portability evidence only; nothing here counts toward M1-M3.

## 0. Provenance

| Fact | Value | Tag |
|---|---|---|
| Weston in the container image | `weston` and `libweston-14-0` 14.0.2+imx-3 in `localhost/at-debian-image:v2.1.0` (= `:latest`), with `gl-renderer.so`, `g2d-renderer.so`, `weston-simple-egl`, `weston-simple-dmabuf-egl`, `weston-simple-shm` ([scout](wp5-compositor-scout-x2-2026-12-19.md)); read from the image archive's dpkg status, never run | observed 2026-12-19 (package list); that the loaded image is that archive is inferred |
| Kernel GPU driver | `card0` is `40000000.mix_gpu_ml`, driver `galcore`, DRM name `vivante`, Galcore `6.4.11.p4.1190909` in dmesg, plus `renderD128`; no KMS on it ([imx8mp-x2-board.md](imx8mp-x2-board.md) "DRM devices and drivers") | observed 2026-11-28 |
| Container devices | the existing `slint-launcher` container gets `/dev/dri` and `/dev/galcore` ([scout](wp5-compositor-scout-x2-2026-12-19.md)) | observed 2026-12-19 |
| GPU userspace libraries | **not recorded**. The look lists only `libweston-14/*.so` paths from the image archive (`look.txt`); no `libEGL`, `libGAL`, `libgbm`, `libvivante` or Mesa package name was read, and the Vivante userspace volume's contents are unknown | not measured |
| Display card | `imx-drm` 1.0.0 on card1; both primary planes list 7 formats, no `IN_FORMATS` property in [props-2026-11-28.txt](../crates/composition-drm/tests/data/imx8mp-x2/props-2026-11-28.txt) (planes 32 and 35 carry only the geometry, `FB_ID`, `type` and `zpos` properties); `DRM_CAP_ADDFB2_MODIFIERS` = 0 ([probe-raw](../crates/composition-drm/tests/data/imx8mp-x2/probe-raw-2026-11-28.txt)) | observed 2026-11-28 |
| Mesa read | `https://gitlab.freedesktop.org/mesa/mesa.git`, tag `mesa-25.0.7`, commit `742a20f48c59e8649533c84c4d49dd95b403f5da`, shallow clone into `$CONNECTED_DEPS_DIR/mesa` on 2026-12-20. Read only for the etnaviv alternative of §2 | read from source |
| Weston-imx read | `https://github.com/nxp-imx/weston-imx.git`, branch `weston-imx-14.0.2`, commit `be99fd1adad7e77c8c31926b09520ade5cdaca35` (the pin of [weston-14.0.2-imx-3-state-propose-source.md](weston-14.0.2-imx-3-state-propose-source.md)), shallow clone into `$CONNECTED_DEPS_DIR/weston-imx` on 2026-12-20. The branch tip is not proven to be the `+imx-3` package build | read from source |
| NXP kernel header | `https://raw.githubusercontent.com/nxp-imx/linux-imx/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/include/uapi/drm/drm_fourcc.h` (commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`, `lf-6.6.52-2.2.2`, the pin of [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md)) | read from source |

Path prefixes: `W` = weston-imx tree at `be99fd1a`, `M` = Mesa tree at `742a20f4`,
`K` = the NXP header above. Tags: **observed** (a dated board record in this
repository), **read from source** (`file:line`), **inferred**, **not measured**.

## 1. Short answer

- **Which GL stack: NXP Vivante userspace (imx-gpu-viv), not Mesa etnaviv.**
  The kernel driver bound to the GPU is `galcore`, a different driver from the
  mainline `etnaviv`; they cannot both own the GC7000UL, and Mesa's etnaviv
  driver talks to etnaviv's DRM ioctls, not to galcore's. The container is also
  given `/dev/galcore`. — inferred from observed 2026-11-28 and 2026-12-19
  (driver name and device); the userspace package itself was never read, so
  "imx-gpu-viv" is a conclusion, not a recorded fact.
- **EGL window and EGL fullscreen modifier: not readable from source.** The
  allocation is done inside the closed Vivante `libgbm` / `libEGL` (the GBM
  backend and the Wayland EGL platform of imx-gpu-viv ship as binaries). No
  public source decides it, so **no hex value can be stated for these two
  client types as read from source.** What source bounds is the *candidate set*
  in §3. — read from source (candidate set); the choice is `not measured`
- **`wl_shm` client** (`weston-simple-shm`, `weston-terminal`): no modifier at
  all; the buffer is a shared-memory pool, never a dmabuf, and Weston imports
  it through the renderer. In the plane code it is the "no plane, renderer"
  case (the Weston-imx note §3.2 and `enable-overlay-view`, W
  `libweston/backend-drm/fb.c:819-826` as read in
  [weston-imx-nxp-read.md](weston-imx-nxp-read.md) row H4, for the 12.0.5 tree). — read from source (no dmabuf); inferred (consequence)
- **Scan-out of any non-linear Vivante modifier on this board: no.** The
  display planes have no `IN_FORMATS`, the driver reports
  `DRM_CAP_ADDFB2_MODIFIERS` = 0 (observed 2026-11-28), and the vendor LCDIFv3
  plane is created with a NULL modifier list and `fb_modifiers_not_supported`
  ([imx8mp-lcdif-source.md](imx8mp-lcdif-source.md) §9, read from source).
  Only the implicit linear layout (`0x0`) can be scanned out. A client buffer
  carrying `0x0600000000000002` or any other tile modifier therefore ends in
  the renderer, or is refused at the Weston plane check (§4). — read from
  source; inferred for the combined consequence
- **Only linear (`0x0`) or an implicit-modifier buffer can ever be scanned
  out.** A trial dump that shows a plane in use on the X2 means a linear client
  buffer; one that shows no plane is not by itself evidence of a tiled buffer.
  — inferred

## 2. Which stack: evidence and the etnaviv alternative

| Fact | Detail | Tag |
|---|---|---|
| galcore, not etnaviv | `card0` driver `galcore`, DRM name `vivante`; Galcore version in dmesg | observed 2026-11-28 |
| Mesa etnaviv, if it were the stack | `supported_modifiers[]` = `LINEAR`, `VIVANTE_TILED`, `VIVANTE_SUPER_TILED`, `VIVANTE_SPLIT_TILED`, `VIVANTE_SPLIT_SUPER_TILED`; tile-status variants (`VIVANTE_MOD_TS_*`, DEC400) are added only when the `ETNA_DBG_SHARED_TS` debug flag is on and the GPU has fast clear | read from source: `M`src/gallium/drivers/etnaviv/etnaviv_screen.c:598-604, :618-681 |
| Hex values of that list | `LINEAR` `0x0`, `VIVANTE_TILED` `0x0600000000000001`, `SUPER_TILED` `...02`, `SPLIT_TILED` `...03`, `SPLIT_SUPER_TILED` `...04` (vendor `0x06`) | read from source: `M`include/drm-uapi/drm_fourcc.h:419, :798-828 |
| Why that list is not used here | Mesa etnaviv needs the etnaviv kernel driver; this board runs galcore. A Mesa etnaviv client would also not match the Weston build, which is NXP's | inferred |
| Mesa 25.0.7's etnaviv hardware DB has an `nxp` section | `M`src/etnaviv/hwdb/nxp/gc_feature_database.h exists, so etnaviv knows NXP GPUs in general; whether it lists the GC7000UL of this SoC is not read | read from source (file exists); content not read |

## 3. What Weston-imx handles, i.e. the candidate set

Weston itself never chooses the client's modifier. A client picks one from what
the compositor advertises and what its own driver supports; the Weston side is
the list it advertises and what it accepts at scan-out.

| Fact | Detail | Where | Tag |
|---|---|---|---|
| Vivante modifiers Weston-imx recognises | `DRM_FORMAT_MOD_VIVANTE_SUPER_TILED` and `..._SPLIT_SUPER_TILED` in the G2D renderer (stride from `ALIGN_TO_64(width)`, tiling `G2D_SUPERTILED`); `SUPER_TILED` and `SUPER_TILED_FC` in the DRM backend's GBM alignment helper (64) | `W`libweston/renderer-g2d/g2d-renderer.c:1778-1779, :1802-1806; `W`libweston/backend-drm/fb.c:386-402 | read from source |
| The G2D renderer advertises only these | linear, `AMPHION_TILED`, `VIVANTE_SUPER_TILED`, `VIVANTE_SPLIT_SUPER_TILED` (and always `MOD_INVALID`); other tile modifiers are dropped from its list | `W`libweston/renderer-g2d/g2d-renderer.c:1975-2008 | read from source |
| The GL renderer advertises what EGL reports | it builds its per-format list from `eglQueryDmaBufModifiersEXT` of the Vivante `libEGL`; the list itself comes from that closed library | `W`libweston/renderer-gl/gl-renderer.c:3140-3165 | read from source (the code path); the contents `not measured` |
| Hex values | `0x0600000000000002` `VIVANTE_SUPER_TILED`, `0x0600000000000004` `VIVANTE_SPLIT_SUPER_TILED`, `0x0600000000000005` `VIVANTE_SUPER_TILED_FC` (NXP-only value, not in Mesa's header), `0x0600000000000001` `VIVANTE_TILED`, `0x0600000000000003` `VIVANTE_SPLIT_TILED`, `0xf000000000000001` `AMPHION_TILED`, `0x00ffffffffffffff` `INVALID`, `0x0` linear | `K`include/uapi/drm/drm_fourcc.h:417, :422, :772-811, :1602; `M`include/drm-uapi/drm_fourcc.h | read from source (bit layout); values inferred (arithmetic) |
| `SUPER_TILED_FC` | "FC" is not documented in the header text read here; its meaning (fast-clear metadata) is a guess | `K`include/uapi/drm/drm_fourcc.h:811 | read from source (the name); meaning inferred, weak |

The candidate set for a Vivante EGL client is therefore: `0x0` (linear),
`0x0600000000000002` (super-tiled) and perhaps the split or FC variants, or no
explicit modifier (`INVALID`). Which one a given client gets from the closed
library is the open question of §6. Note that `weston-simple-dmabuf-egl` also
allocates by itself with GBM and passes whatever modifier GBM reports (the
scene note [wp5-trial-scenes-imx8mp-x2.md](wp5-trial-scenes-imx8mp-x2.md) scene C
makes the same point). — inferred

## 4. Weston's side of scan-out on this display

All rows read from source in the Weston-imx note
[weston-14.0.2-imx-3-state-propose-source.md](weston-14.0.2-imx-3-state-propose-source.md)
§3.2 (not re-read here; the chain is quoted):

| Step | Consequence for a Vivante buffer | Tag |
|---|---|---|
| `fb_modifiers` = `DRM_CAP_ADDFB2_MODIFIERS` = 0 (observed 2026-11-28) | `drmModeAddFB2WithModifiers` is never called; the fb is added with the legacy `AddFB2` and no modifier (`W`libweston/backend-drm/fb.c:221-262). The Vivante 64x64 alignment in that function (`fb.c:228-233`) sits inside the skipped branch | read from source; cap value observed 2026-11-28 |
| No `IN_FORMATS` | the plane's table holds one modifier per fourcc, the fork's fallback being linear (kms.c:595 in the 12.0.5 read, `weston-imx-nxp-read.md` row H5; the 14.0.2 line is in the Weston-imx note) | read from source |
| The dmabuf's modifier must be explicit | `INVALID` is rejected outright; a modifier not in the plane's table is refused (`not assigning view ... with modifier 0x... not supported`) | read from source (`W`libweston/backend-drm/fb.c:443-471, :702-720) |
| Result | `0x0` linear buffer: placeable on a plane by the fork. Any `0x06...` tile modifier: never on a plane, always the renderer (GL or G2D) | inferred |

## 5. Per client type

| Client type | Expected modifier | Plane possible? | Tag |
|---|---|---|---|
| `wl_shm` (`weston-simple-shm`, terminal) | none (shared memory, no dmabuf) | no: renderer | read from source (no dmabuf path); inferred |
| EGL window (`weston-simple-egl`, `weston-simple-dmabuf-egl`) | one of the §3 candidate set, **chosen by closed Vivante code; no hex value can be stated from source** | only if it is `0x0` | candidate set read from source; choice `not measured` |
| EGL fullscreen (`weston-simple-egl -f -o`) | same as the window; there is no separate fullscreen allocation rule in the Weston code read (the size and the opaque flag change, the modifier list does not) | only if `0x0`; then the primary plane of CRTC 37 | inferred |
| Weston's own renderer output (GBM scanout surface) | allocated by Weston with `gbm_surface_create_with_modifiers` from the plane table, which is linear-only here, falling back to `GBM_BO_USE_LINEAR` (`W`libweston/backend-drm/drm-gbm.c:188-226) | yes (it is the primary plane's buffer) | read from source |

## 6. Not read, not measured, and what the blob prevents

- **The Vivante userspace is a closed binary** (NXP `imx-gpu-viv` as shipped in
  the Yocto/Debian i.MX images; the package was not identified on the X2 and
  not read). Its GBM backend, its Wayland EGL platform and its choice among
  the §3 modifiers cannot be read as source. Whether it advertises tile
  modifiers through `EGL_EXT_image_dma_buf_import_modifiers`, in which order,
  and whether it prefers linear when the compositor sends a linear-only
  tranche cannot be known without running a client. No public documentation of
  this choice was read for this note, so none is claimed.
- Whether Weston-imx in the container uses the GL renderer or the G2D renderer
  (`--use-g2d`; `use_g2d` option, [weston-imx-nxp-read.md](weston-imx-nxp-read.md) row H1) is a run-time setting not recorded; it changes the advertised list (§3).
- `+imx-3` package patches against the `be99fd1a` branch tip: not read.
- No client ever ran on the X2 in this repository's records: every modifier
  statement about EGL clients is `not measured`.
- To settle it on the board (later, by the trial item, not here): one state
  dump with `weston-simple-egl` running prints `modifier=` per fb; or the
  `weston-debug` drm-backend `[view] ... format:` line. A tile modifier there
  means renderer composition; `0x0` plus a plane in use means plane scan-out.
