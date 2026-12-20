# Verdin iMX95: the buffer modifier a Wayland EGL client gets, read from source

Written 2026-12-20 for plan #472, item `imx95-modifier-note`. Host only: the
board was off (it has been switched off since 2026-12-10), no client or
compositor was run, and **nothing here is a measured result**. It is the
Verdin iMX95 counterpart of
[rk3588-mesa-modifier-source.md](rk3588-mesa-modifier-source.md) and
[imx8mp-x2-gl-modifier-source.md](imx8mp-x2-gl-modifier-source.md). It asks
which GL stack the image uses, which DRM format modifier `weston-simple-egl`
and similar clients can get from it, and whether the DPU planes can scan that
out, so that the §5.B trial ([wp5-trial-runbook-imx95.md](wp5-trial-runbook-imx95.md),
[wp5-trial-scenes-imx95.md](wp5-trial-scenes-imx95.md)) can check the answer
with one `modifier=` read. Portability evidence only; nothing here counts
toward M1-M3.

Tags: **observed** (a dated board record in this repository), **read from
source** (`file:line` at a pin), **inferred** (reasoned from rows named next to
it), **not read** (closed or not fetched), **not measured** (only a run can
settle it). Everything about the GPU userspace is at best read from build
recipes, never observed on the board.

## 0. Provenance

| Fact | Value | Tag |
|---|---|---|
| Board image | Toradex Reference Multimedia Image 7.8.0+build.17 (scarthgap, "TDX Wayland with XWayland"), kernel `6.6.157-7.8.0`; DRM has `card0` (`imx95-dpu`), `card0-LVDS-1` and `renderD128`, nothing else ([imx95-probe-2026-11-28.txt](imx95-probe-2026-11-28.txt) header) | observed 2026-11-28 |
| DPU planes | six planes (primary 31, overlays 51, 59, 67, 75, 83), each with `IN_FORMATS` of 13 formats, **every pair `:0x0`**; `driver cap addfb2 modifiers: 1` ([imx95-probe-2026-11-28.txt](imx95-probe-2026-11-28.txt) lines 39, 76-168; [imx95-board-records.md](imx95-board-records.md) item 4) | observed 2026-11-28 |
| GPU userspace on the board | **never listed.** No record names a Mesa, Mali, EGL or GBM package, `eglinfo` output or a `/dev/mali0` node on this board. Everything about the GL stack below is a conclusion from build recipes | not measured |
| Weston on the board | not recorded as running a GL client; [imx95-weston-plane-use.md](imx95-weston-plane-use.md) reads the recipe `weston_12.0.5.imx.bb`. The Weston that ran during the 2026-12-03 runs is not identified by version in the records | not measured |
| Toradex machine file | `https://git.toradex.com/meta-toradex-nxp.git`, branch `scarthgap-7.x.y`, commit `e0f9a9c3a84fe7f26538092f272db56c3e4770c1` (the commit [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) ties to BSP 7.8.0), shallow clone into `$TMPDIR` on 2026-12-20 | read from source |
| NXP BSP layer | `https://github.com/nxp-imx/meta-imx.git`, branch `scarthgap-6.6.52-2.2.2`, commit `474d2b45015f73e6b0d77729e2028b00e008f730`, shallow clone on 2026-12-20. That the 7.8.0 image was built against this meta-imx revision is **not proven** (Toradex pulls it in its manifest, which was not read) | read from source; the match is inferred |
| Weston-imx | `https://github.com/nxp-imx/weston-imx.git`, branch `weston-imx-12.0.5`, commit `a29bbd0f65e68b9beda47a94144bd9b2801c42cb` (the pin of [imx95-weston-plane-use.md](imx95-weston-plane-use.md)), shallow clone on 2026-12-20 | read from source |
| NXP kernel | `https://github.com/nxp-imx/linux-imx`, tag `lf-6.6.52-2.2.2`, commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (the pin of [imx95-dpu-planes-source.md](imx95-dpu-planes-source.md)); files `drivers/gpu/drm/imx/dpu95/dpu95-plane.c`, `include/uapi/drm/drm_fourcc.h`, `drivers/gpu/drm/Kconfig`, `drivers/gpu/arm/Kconfig`, fetched raw on 2026-12-20. The running Toradex tree `64f85d65` was **not** re-read (its git host refused automated fetches) | read from source |

Prefixes: `TX` = meta-toradex-nxp at `e0f9a9c3`, `MI` = meta-imx at `474d2b45`,
`W` = weston-imx at `a29bbd0f`, `K` = linux-imx at `5a0a5e71`.

## 1. Short answer

- **GL stack: NXP's Arm Mali userspace blob (`mali-imx`, release r50p6 in this
  layer), not Mesa panthor.** The Verdin iMX95 machine file sets
  `IMX_DEFAULT_BSP = "nxp"` (`TX`conf/machine/verdin-imx95.conf:21) and pulls in
  `imx-base.inc`; meta-imx's mx95 override list then contains `imxgpu:imxgpu3d`
  and `mx95-nxp-bsp`, and sets `PREFERRED_PROVIDER_virtual/egl`,
  `virtual/libgles1/2/3` to `mali-imx`
  (`MI`meta-imx-bsp/conf/machine/include/imx-base-extend.inc:33, :73-76). The
  recipe `mali-imx_r50.6.bb` (`COMPATIBLE_MACHINE = "(mx95-nxp-bsp)"` at mali-imx.inc:107, licence
  "Proprietary") ships `libEGL`, `libgbm`, `libGLESv1/2` and the dlopened
  `libmali.so` (`MI`meta-imx-bsp/recipes-graphics/mali/mali-imx.inc:8-14, :31-52).
  — read from source (recipes); that the image contains exactly these packages
  is inferred
- **Not panthor, because the kernel has none.** The NXP 6.6 tree has no
  panthor entry in `drivers/gpu/drm/Kconfig` and builds the Arm out-of-DRM
  `drivers/gpu/arm/midgard` (kbase) driver
  (`K`drivers/gpu/arm/Kconfig:22; `K`drivers/gpu/Makefile:5). The board has no
  DRM node for the GPU: DRM shows only the DPU's `card0` and `renderD128`
  (observed 2026-11-28). — read from source (NXP tag, not the Toradex tree);
  the Toradex tree matching is inferred; the running kernel's config was never
  read
- **Which modifier the blob's EGL or GBM gives a window or a fullscreen
  surface: not readable.** `libmali.so`, its `libgbm` and its Wayland EGL
  platform are a closed binary. No public source decides it, so **no hex value
  can be stated as read from source for either surface.** What source bounds
  is the candidate set (§3) and what the DPU can take (§4). — not read
- **What the DPU takes: only `0x0` (linear).** All six planes list only `0x0`
  (observed 2026-11-28), the driver's `format_mod_supported` is
  `modifier == DRM_FORMAT_MOD_LINEAR` and registers the plane with a NULL
  modifier list (`K`dpu95-plane.c:107-112; [imx95-dpu-planes-source.md](imx95-dpu-planes-source.md)
  row "Modifiers"). Any Arm AFBC modifier (`0x08...`) cannot be scanned out on
  this board. — observed 2026-11-28 (lists); read from source (code)
- **Consequence under Weston-imx 12.0.5:** a client dmabuf with an explicit
  `0x0` modifier and a listed format (XR24, AR24 are both in the 13) may be
  promoted to a plane; a dmabuf with any other modifier, or with
  `DRM_FORMAT_MOD_INVALID` (implicit), never is and goes to the renderer
  (§4). A `wl_shm` client has no modifier at all. — inferred from §4
- **Weston's own output buffer on the primary plane** is allocated from the
  plane's table, i.e. with `0x0` only (§4). — read from source (the call);
  the blob's reply is not measured

## 2. Which stack: evidence

| Fact | Detail | Where | Tag |
|---|---|---|---|
| BSP selection | `IMX_DEFAULT_BSP = "nxp"` | `TX`conf/machine/verdin-imx95.conf:21 | read from source |
| SoC overrides | `MACHINEOVERRIDES_EXTENDER:mx95:use-nxp-bsp` includes `imxdrm:imxdpu:imxgpu:imxgpu2d:imxgpu3d:mx95-nxp-bsp` (the `mainline` variant has none of these) | `MI`.../imx-base-extend.inc:33-34 | read from source |
| EGL/GLES provider | `mali-imx` for `virtual/egl`, `virtual/libgles1/2/3`; `libgbm` also provided by `mali-imx` (`PROVIDES`) | `MI`.../imx-base-extend.inc:73-76; `MI`.../mali/mali-imx.inc:8-14 | read from source |
| Desktop GL | `virtual/libgl` is `mesa-gl` for `imxgpu`: Mesa supplies only desktop `libGL`, not EGL/GLES | `MI`.../imx-base-extend.inc:82-84 | read from source |
| The blob is closed | recipe licence `Proprietary`, `fsl-eula` unpack of a binary archive (sha256 `208cc3e2...`, srcrev abbreviation `a43c3df`); `INHIBIT_PACKAGE_STRIP` because the binaries come stripped | `MI`.../mali/mali-imx_r50.6.bb:3-8; mali-imx.inc:16-19 | read from source |
| Weston is built for it | `weston_12.0.5.imx.bb` `kms` PACKAGECONFIG depends on `virtual/egl virtual/libgles2 virtual/libgbm`, so Weston links the blob's EGL and GBM | `MI`meta-imx-bsp/recipes-graphics/wayland/weston_12.0.5.imx.bb:63 | read from source |
| Kernel side | Arm kbase tree `drivers/gpu/arm/midgard` is wired in; no panthor line in the DRM Kconfig; DRM Kconfig line 165 mentions "ARM Mali GPUs using an userspace Blob" (the in-tree `drm/arm` display help text) | `K`drivers/gpu/arm/Kconfig:21-22; `K`drivers/gpu/drm/Kconfig:165 | read from source |
| Mesa panthor for comparison | needs a mainline-style DRM GPU node; the board shows only the DPU on DRM | [imx95-probe-2026-11-28.txt](imx95-probe-2026-11-28.txt) | observed 2026-11-28 (nodes); the exclusion is inferred |

Open: whether Toradex 7.8.0 ships a r50p6 blob or another release, whether
the image has the blob at all (Toradex's "Wayland with XWayland" image could
use a different GL provider), and whether `/dev/mali0` exists. A run needs
`ls /dev/mali* /usr/lib/libmali* /usr/lib/libEGL*` and `eglinfo` (§6). —
not measured

## 3. Candidate set: what the sources bound

Weston never picks the client's modifier. The client picks from what the
compositor advertises and what its own driver supports.

| Fact | Detail | Where | Tag |
|---|---|---|---|
| Renderer tranche | built from `eglQueryDmaBufModifiersEXT` of the blob's EGL; `DRM_FORMAT_MOD_INVALID` is added for every format ("EGL implementations support implicit modifiers") | `W`libweston/renderer-gl/gl-renderer.c:3060-3100 (`populate_supported_formats`) | read from source (the code path); the contents not measured |
| Scanout tranche | the renderer list **intersected** with the union of the planes' format/modifier lists | `W`libweston/backend-drm/drm.c:2072-2120 (`get_scanout_formats`); table set at :4170-4176 | read from source |
| The plane list | from `IN_FORMATS` if the blob exists, otherwise each fourcc with `DRM_FORMAT_MOD_LINEAR` only | `W`libweston/backend-drm/kms.c:542-600 | read from source |
| So the scanout tranche holds | at most `0x0` per format: `INVALID` is not in any plane's list, so it drops out; every `0x08...` AFBC value is not in the list either | inferred from the three rows above and the observed plane lists | inferred |
| Arm AFBC values (the usual blob modifiers) | `DRM_FORMAT_MOD_ARM_AFBC(mode)` = vendor `0x08`, type AFBC `0x0`, mode bits `16x16 = 0x1`, `YTR = 1<<4`, `SPLIT = 1<<5`, `SPARSE = 1<<6`, `TILED = 1<<8`; e.g. `16x16\|SPARSE\|YTR` = `0x0800000000000051`, `16x16\|SPARSE\|SPLIT\|YTR` = `0x0800000000000071` | `K`include/uapi/drm/drm_fourcc.h:419, :1120-1127, :1143-1196 | read from source (bits); sums inferred (arithmetic) |
| Which of those the blob's EGL lists | **not read**. The Arm blob's habits on other boards are not evidence for this release | `libmali.so` closed | not read |
| What the blob's GBM allocates for a Weston scanout surface | closed. Weston calls `gbm_surface_create_with_modifiers` with the primary plane's modifier list (here `{0x0}`); on failure it falls back to `gbm_surface_create`; `GBM_BO_USE_LINEAR` is added only if the GBM device fd differs from the KMS fd, which it does not here: `b->gbm = gbm_create_device(device->drm.fd)` on the DPU's own fd | `W`libweston/backend-drm/drm-gbm.c:188-226, :366 | read from source (the calls); blob's reply not measured |

The candidate set for a Mali client is therefore: `0x0`, one or more
`0x08...` AFBC values, and `INVALID` (implicit). Which one a given client
gets from the closed library is §6.

## 4. Weston's and the kernel's side of scan-out

| Step | Consequence | Where | Tag |
|---|---|---|---|
| KMS fb add | with `DRM_CAP_ADDFB2_MODIFIERS` = 1 (observed 2026-11-28) the fb is added with `drmModeAddFB2WithModifiers` and the buffer's modifier | `W`libweston/backend-drm/fb.c:216-232; cap read `W`libweston/backend-drm/kms.c:1914-1921 | read from source; cap observed 2026-11-28 |
| A dmabuf with `INVALID` modifier is never promoted | it is refused with `FAILURE_REASONS_DMABUF_MODIFIER_INVALID` | `W`libweston/backend-drm/fb.c:443-447 | read from source |
| A dmabuf whose modifier is not in the plane's list is refused | log line `not placing view on <type>: no free <type> planes matching format ... modifier 0x...` | `W`libweston/backend-drm/fb.c:698-730 | read from source |
| Plane list is linear only | observed lists show only `0x0` | [imx95-probe-2026-11-28.txt](imx95-probe-2026-11-28.txt) | observed 2026-11-28 |
| Kernel last word | `format_mod_supported` accepts only `0x0` (a TEST_ONLY or commit with another modifier fails in `drm_atomic`'s framebuffer check before the driver) | `K`dpu95-plane.c:107-112 | read from source; the failing path is inferred |
| Result | explicit `0x0` + listed format: plane candidate. Any `0x08...` or `INVALID`: renderer | inferred | inferred |

The 12.0.5 source above is the NXP fork; the Weston version on the board is
not recorded (§0). For the 14.0.2 differences see
[weston-14.0.2-imx-3-state-propose-source.md](weston-14.0.2-imx-3-state-propose-source.md).

## 5. Per client type

| Client type | Modifier expected | Plane possible | Tag |
|---|---|---|---|
| `wl_shm` (`weston-simple-shm`, terminal) | none (no dmabuf); Weston imports through the renderer | no: renderer, shown on the primary plane in Weston's own buffer | read from source (no dmabuf path in W2 of [imx95-weston-plane-use.md](imx95-weston-plane-use.md)); inferred |
| EGL window (`weston-simple-egl`) | one of §3, **chosen by closed code; no hex value can be stated** | only if `0x0` | candidate set read from source; choice not measured |
| EGL fullscreen (`weston-simple-egl -f`) | same as the window: no separate fullscreen allocation rule exists in the Weston code read | only if `0x0`, on the primary or an overlay | inferred |
| `weston-simple-dmabuf-egl` | allocates itself with GBM and passes what the blob's GBM reports | only if `0x0` | inferred (same point as scene C of [wp5-trial-scenes-imx95.md](wp5-trial-scenes-imx95.md)) |
| Weston's own renderer output | GBM scanout surface created from the plane table `{0x0}`; its fb has the modifier the blob's `gbm_bo_get_modifier` reports | yes, it is the primary plane's buffer | read from source (the call); blob's reply not measured |

The trial scenes B and C write `modifier=0x0` for the client buffer
(`crates/composition-fake/tests/data/trial-scenes/imx95-b-egl-fullscreen.scene`).
That is an assumption of the scene, **not** a finding of this note: if the blob
hands out AFBC, `advise` places a plane that Weston never does, and the
difference is caused by the scene's buffer, not by capability data.

## 6. Not read, not measured

- The blob (`libmali.so`, its GBM, its Wayland EGL platform): closed; whether
  it lists linear at all through `EGL_EXT_image_dma_buf_import_modifiers`,
  whether it prefers AFBC when the compositor offers it, and what it does with
  a linear-only tranche (§3, last row of the scanout discussion) cannot be
  known without running it. No public documentation of this choice was read.
- The release and contents of the blob in the 7.8.0 image; the Toradex
  manifest's meta-imx revision; the running kernel's config and whether kbase
  is built; whether `/dev/mali0` exists. A listing of `/dev`, the libraries
  and `eglinfo` settles all four.
- The Weston version actually running, and whether Toradex's image uses the
  `weston_12.0.5.imx` recipe or a Toradex Weston.
- Everything about the Toradex kernel tree `64f85d65` (not fetched).

## 7. Predictions a §5.B trial can check

Each prediction is **inferred** (from §1-§5) and checked by one `modifier=` read
of the DRM state dump (`/sys/kernel/debug/dri/0/state`, plane blocks, line
`format=... modifier=0x...`) taken with the client running, as the runbook
does; a second dump tells client buffers (fb id alternating) from Weston's
own.

| # | Prediction | If it holds | If it fails |
|---|---|---|---|
| P1 | **No plane in any dump shows a `modifier=` other than `0x0`.** Not for the shm scenes, not for the EGL scenes, not for Weston's own buffer | the kernel's linear-only plane and Weston's check agree | a non-zero value on a plane means the lists in §0 or the check in §4 were read wrongly: stop and re-read `fb.c` and the plane driver |
| P2 | **Scene A/D (`wl_shm`): the primary plane carries `modifier=0x0`** (Weston's own buffer); no overlay plane is enabled except shell surfaces such as the cursor/panel if Weston gives them | consistent with W1 of [imx95-weston-plane-use.md](imx95-weston-plane-use.md) | `modifier=` of the primary other than `0x0` would mean the blob's GBM ignored the `{0x0}` list |
| P3 | **Scene B (`weston-simple-egl -f`): either (a) a plane shows the client's size with `modifier=0x0` and its fb id changes between dumps, or (b) the dump looks like P2 and the client's modifier is not visible.** (a) means the blob allocates linear for this surface; (b) means it allocates AFBC or implicit and Weston composites | (a) `advise`'s plane for scene B is confirmed in kind | (b) is not a failure: read the client's modifier from `WAYLAND_DEBUG=1` (the `zwp_linux_buffer_params_v1.add` modifier words) or Weston's `drm-backend` debug line `not placing view ... modifier 0x...`, and note that the scene's `modifier=0x0` was wrong for this stack |
| P4 | **If (b), the refused-modifier line names an `0x08...` value, not `INVALID`.** The expectation is that an Arm blob offering modifiers lists AFBC; `INVALID` would mean it supports only implicit buffers | first AFBC value seen is `0x0800000000000051` or another AFBC mode from §3 | only `INVALID`: the blob never advertised an explicit modifier, so the client can never be scanned out on this board |
| P5 | **Scene C (`weston-simple-dmabuf-egl`) behaves as B.** | same as B | a difference between B and C shows where the blob's choice depends on the allocator (GBM versus EGL window) |
| P6 | **The kernel `TEST_ONLY` check of an AFBC buffer on any plane is refused**; of a `0x0` buffer in a listed format, accepted | confirms §4's kernel row | acceptance of an AFBC modifier would contradict the observed plane lists |

Reads for the board session beside the dump (not part of this note's claims):
`ls -l /dev/mali* /dev/dri`, `ls /usr/lib/libmali* /usr/lib/libEGL*`,
`eglinfo` or `weston-info`'s `zwp_linux_dmabuf_v1` modifier lines, and
`weston --version`.

## 8. What to do with this

- The imx95 capability data lists linear only, which agrees with §4; no
  change is suggested by this note.
- Scenes B and C: if P3 turns out (b), the scene files' `modifier=0x0` should
  be re-recorded with the observed client modifier, not the capability data.
- Do not read any AFBC claim for the Mali on this board from the RK3588 note:
  that board's Mesa panfrost stack is open source and different.
