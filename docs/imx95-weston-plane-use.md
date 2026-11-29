# i.MX95: which DPU planes Weston and imx-drm use (Linux side of the M2 comparison)

Written 2026-11-29. Source reading only. **Nothing here is observed on a board** (no board access in this item, 2026-11-29), and no timing or picture is claimed. It is an input to the Linux side of the WP3 / M2 comparison ([m2-comparison-plan.md](m2-comparison-plan.md), [m2-linux-scene.md](m2-linux-scene.md), [imx95-linux-zephyr-compare.md](imx95-linux-zephyr-compare.md)).

It does not repeat [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) (the kernel driver), [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md) (which layers hold the Weston recipe), [weston-imx-nxp-read.md](weston-imx-nxp-read.md) (NXP's fork against upstream 12.0.5) or [weston-release-read.md](weston-release-read.md) (upstream plane assignment). It adds what those leave open: how the two meet on the DPU, and the shipped `weston.ini`.

Tags: **read from source (date)** = read in the file, at the pin, on that date. **inferred** = a conclusion from rows named next to it, not read and not run. **open** = a question a source could not answer here. Line numbers are for the pinned commit.

## Pins

| Source | URL | Pin | How obtained |
| --- | --- | --- | --- |
| Kernel `drivers/gpu/drm/imx/dpu95/` | <https://git.toradex.com/linux-toradex.git> | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (branch `toradex_6.6-2.2.x-imx`, 6.6.157) | not re-read here; read by [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md), whose rows are cited below |
| weston-imx | <https://github.com/nxp-imx/weston-imx/tree/a29bbd0f65e68b9beda47a94144bd9b2801c42cb> | commit `a29bbd0f65e68b9beda47a94144bd9b2801c42cb` (branch `weston-imx-12.0.5`, no tag) | local checkout of that branch tip, files read 2026-11-29 (`libweston/backend-drm/{state-propose,fb,drm}.c`, `compositor/main.c`, `weston.ini.in`) |
| meta-imx | <https://github.com/nxp-imx/meta-imx/tree/474d2b45015f73e6b0d77729e2028b00e008f730> | commit `474d2b45015f73e6b0d77729e2028b00e008f730` (branch `scarthgap-6.6.52-2.2.2`) | files fetched over HTTPS at that commit, 2026-11-29: `meta-imx-bsp/recipes-graphics/wayland/{weston_12.0.5.imx.bb,weston-init.bbappend}`, directory `weston-init/` |
| oe-core `weston-init` | <https://github.com/openembedded/openembedded-core/tree/d521a7d8364fe038ce5205003170e80de218a83a/meta/recipes-graphics/wayland> | scarthgap branch tip `d521a7d8364fe038ce5205003170e80de218a83a` on 2026-11-29 | `weston-init.bb` and `weston-init/weston.ini` fetched by branch name; the SHA was read from the branch in the same session. Not the commit that built the board's image (open) |
| meta-toradex-bsp-common | <https://git.toradex.com/meta-toradex-bsp-common.git> | commit `8f13083c771e7187b61eb83e5ae216498e55864a` (branch `scarthgap-7.x.y`) | not re-fetched (the host refused automated access, 2026-11-29); cited from [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md) |

Whether the Reference Multimedia Image 7.8.0 was built from exactly these revisions is **open**: no manifest was read, and no Weston version string was observed (see [weston-imx-lease.md](weston-imx-lease.md)). Every statement about "the image" below holds only if the image builds the meta-imx recipe at these pins (**inferred**).

## (a) Planes the dpu95 KMS driver exposes

Everything in this section is **read from source (6.6.157-7.8.0, 64f85d65c112)** in [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md); the table points to its rows and adds nothing.

| Question | Answer | Row of imx95-dpu-source-6.6.md |
| --- | --- | --- |
| How many planes does one CRTC see, of what type? | 1 primary + 5 overlay = 6; no cursor plane. 2 CRTCs, 7 planes in all | "Plane count and types", "`possible_crtcs`" |
| Hardware behind them | 6 hardware planes in one group shared by both CRTCs (FetchLayer 0-1, FetchYUV 0-3, LayerBlend 1-6) | "Hardware behind planes" |
| Formats | one list of 13 for every plane (XRGB8888, ARGB8888, ... NV12, NV21) | "Formats" |
| Modifiers | linear only; the modifier list is NULL | "Modifiers" |
| zpos | mutable, range 0..5 on every plane, primary default 0, overlay default 1 | "zpos" |
| Alpha and blend | plane alpha and the three pixel blend modes; the zpos-0 plane is forced opaque | "Plane alpha", "Pixel blend modes", "Bottom plane is opaque" |
| Scaling | upscale up to 2048x, no downscale; one shared HScaler and VScaler; no VScaler on silicon rev 1.0/1.1; scaled sources at most 2048 per axis | "Scaling limits", "Scalers: sharing", "Silicon rev 1.0 / 1.1", "Source size" |
| Rotation | no property | "Rotation" |
| Primary mandatory? | no check in the driver; overlay-only frames are not refused by it (inferred there; unconfirmed by `TEST_ONLY`) | "Is the primary plane mandatory?" |

Two facts of that table decide what Weston can do and are used in (b): **no cursor plane** and **every plane has the same zpos range 0..5, so every overlay's minimum zpos equals the primary's**.

Not covered by that doc and still **open**: the SoC revision of the board, and whether the Toradex panel overlay enables the same CRTC and connector (see its "What this does not establish").

## (b) Which planes Weston in the Reference Multimedia Image assigns surfaces to

### b.1 Which Weston

The Toradex layers contain no Weston recipe; the i.MX BSP's recipe is meta-imx `weston_12.0.5.imx.bb`: weston-imx branch `weston-imx-12.0.5` at `a29bbd0f65e6`, DRM backend enabled (`kms`), `imxg2d` added only for `imxgpu2d` and `mx93-nxp-bsp` machine overrides (**read from source (2026-11-29)**; same rows as [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md) §3). Its `-Drenderer-g2d` is the only G2D switch; there is no `use-g2d` in the recipe (read 2026-11-29).

- G2D: the i.MX95 is not in the list of overrides that enable `imxg2d`. So the image's Weston has no G2D renderer, and the `use-g2d` key in `[core]` and the `--use-g2d` option are compiled only `#if defined(ENABLE_IMXG2D)` (`compositor/main.c:2962-2977`, `:2985-2987`) (**read from source (2026-11-29)**). Hence `use-g2d=true` in a `weston.ini` would be ignored on this image (**inferred**: it depends on the i.MX95 machine not carrying `imxgpu2d`, which was not read). Default when it is built: `use_g2d = false` if GBM is built (`drm.c:4264-4274`) (read 2026-11-29). G2D is a renderer on the primary plane, not a plane (weston-imx-nxp-read row G1).
- `enable-overlay-view` (`[core]`, default 0, `main.c:3017`; commented out in the tree's template `weston.ini.in:7`) gates the import of `wl_buffer`s of type `RENDERER_OPAQUE` as scanout candidates (`fb.c:816-825`): with the default, such a buffer gets no framebuffer and stays on the renderer (**read from source (2026-11-29)**). Only dmabuf buffers (`fb.c:811-815`) become plane candidates by default.

### b.2 The `weston.ini` the image ships

The image's `/etc/xdg/weston/weston.ini` comes from oe-core's `weston-init` recipe, edited in `do_install` by the recipe, by meta-imx's `weston-init.bbappend`, and by Toradex's `weston-init.bbappend`. meta-imx ships **no** `weston.ini` of its own: its `weston-init/` directory holds only `weston-start` (**read from source (2026-11-29)**). The NXP tree's `weston.ini.in` (`[core]` with `#use-g2d`, `idle-time=0`, `xwayland=true`, `modules=screen-share.so`) is the tree's template, not installed by this recipe (**inferred**: nothing in the recipe installs it).

The base file (oe-core, pin above, **read from source (2026-11-29)**), all active lines:

```
[core]
require-input=false

[screen-share]
command=/usr/bin/weston --backend=rdp-backend.so --shell=fullscreen-shell.so --no-clients-resize
```

Everything else in it is commented out, including `#shell=`, `#gbm-format=xrgb2101010`, every `[output]` section and `[libinput]`. There is **no `[output]` section, no plane or overlay option, no `use-g2d`, no `enable-overlay-view`, no `use-pixman`**.

Lines the recipes add after `[core]` (**read from source (2026-11-29)**):

| Added line | Condition | Applies to the Verdin iMX95 image? |
| --- | --- | --- |
| `#gbm-format=argb8888` (commented) | meta-imx bbappend, unless PACKAGECONFIG `gbm-format` | yes, but commented: no effect (inferred: that PACKAGECONFIG is off by default, read) |
| `xwayland=true` | PACKAGECONFIG `xwayland`, default set only if DISTRO_FEATURES has `x11` | open: the image's distro features were not read |
| `idle-time=0` | PACKAGECONFIG `no-idle-timeout`; Toradex adds it for `k3` and for `upstream` + `tdx-distro`, not for `verdin-imx95` ([toradex-weston-recipe-source.md](toradex-weston-recipe-source.md) §2) | no (inferred) |
| `use-pixman=true` | PACKAGECONFIG `use-pixman`; Toradex adds it for several i.MX6ULL/7/93 machines, not `verdin-imx95` (same doc) | no (inferred) |
| `backend=drm-backend.so` | `DEFAULTBACKEND`, set only for `qemuall` | no |

Service side: meta-imx rewrites `weston.service` to run `weston --log=${XDG_RUNTIME_DIR}/weston.log` as root; Toradex's bbappend also runs it as root and waits for `/dev/dri/card0` (read 2026-11-29 for meta-imx; Toradex part from [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md) §2). The final `ExecStart` after both edits was not assembled (**open**). So the effective Weston options are: the DRM backend, `renderer=auto` (GL if it initialises, else pixman, per upstream's selection; weston-imx `config_init_to_defaults` sets `WESTON_RENDERER_AUTO`, `drm.c:4266`), default `gbm-format` (not set), no G2D, no overlay-view. The installed file on the board was not read (**open**; it would be the one-line check that ends this).

### b.3 Which planes Weston picks, from the NXP code

`drm_assign_planes` tries planes-only, then mixed, then renderer-only (`state-propose.c:1004-1027`, unchanged from upstream: [weston-imx-nxp-read.md](weston-imx-nxp-read.md) row P6). Plane eligibility is in `drm_output_find_plane_for_view` (`state-propose.c:440-665`). All rows **read from source (2026-11-29)** unless marked.

| # | Rule | Effect on the DPU |
| --- | --- | --- |
| W1 | A `wl_shm` buffer can only go to the output's **cursor plane**; if there is none, the view is refused with `FB_FORMAT_INCOMPATIBLE` (`:476-481`). Cursor planes are skipped for every other buffer type (`:512-515`) | the DPU has **no cursor plane** ((a)), so a `wl_shm` surface (typical for `weston-terminal`, the desktop shell panel and most simple clients) is **never** put on a DPU overlay: it is drawn by the renderer into the primary plane's buffer (**inferred** from W1 plus (a)) |
| W2 | Only a dmabuf buffer, or with `enable-overlay-view` a `RENDERER_OPAQUE` buffer, gets a framebuffer (`fb.c:811-837`); a buffer is a candidate for a plane only if `drm_fb_compatible_with_plane` holds for it (`fb.c:841-853`) | a GPU client's dmabuf can be an overlay candidate if its format is in the 13-format list and its modifier is accepted; the DPU lists linear only, and Weston treats a plane with no modifier list as linear ([weston-imx-nxp-read.md](weston-imx-nxp-read.md) row H5). Whether a client's buffers are linear is **open** (depends on the GPU driver's allocator; not read) |
| W3 | A view that covers the whole output, is opaque and has no view yet on the scanout plane is skipped for overlays and may take the primary (`:572-577`); the primary is only used in planes-only mode (`:564-565`) | full-screen opaque dmabuf client: primary plane, no composition |
| W4 | A view with `alpha != 1.0` is refused on a plane whose `alpha` property has no range (`:593-599`) | the DPU has an alpha range ((a)), so plane alpha does not by itself send a view to the renderer |
| W5 | Views are handled top to bottom. An overlay view gets zpos `MIN(lowest_used - 1, plane->zpos_max)`, starting at `zpos_max` = **5** (`:619-622`); in mixed mode the primary is fixed at `zpos_min` = **0** (`:747`) | the first overlay view gets zpos 5, the next 4, and so on; with the primary at 0, up to five overlay views fit, which is all five overlays (**inferred**) |
| W6 | Underlay: a view whose area intersects the already-composited "bottom region" is tried against `current_lowest_zpos_underlay` (`:869-875`), which starts at the primary's zpos (`:751`); a plane is rejected if `plane->zpos_min >= current_lowest_zpos` (`:601-608`) | on the DPU every overlay has `zpos_min` = 0 and the primary is at 0, so `0 >= 0` rejects every overlay for an underlay view: **the NXP underlay path cannot place anything on the DPU**; such a view goes to the renderer (**inferred** from W6, W5 and (a): zpos range 0..5 on every plane). The rule that makes this work on hardware where the primary has a lower zpos range than the overlays does not hold here |
| W7 | Fallback when the plane is rejected: the view goes to the renderer and the primary carries the result (`:917-920`) | the usual outcome for anything that is not a plain dmabuf |
| W8 | Planes are used only for views exclusively on this output (`:827-833`), with no colour transform (`:858-863`) and not solid-colour (`:851-856`) | n/a for the scene |
| W9 | Mixed mode needs the previous primary framebuffer to be the renderer's own (GBM surface or pixman dumb buffer) and of the mode's size (`:712-742`) | the first repaint of an output is always renderer-only |
| W10 | `TEST_ONLY` is the final arbiter of each placement (`:959`; [weston-imx-nxp-read.md](weston-imx-nxp-read.md) row P6). Scaling refusals (no downscale, 2048 limit, rev 1.x no vertical scaling), fetch-unit availability and source alignment all come back through it | any such layer falls to the renderer; no part of Weston models the DPU's shared units ([weston-imx-nxp-read.md](weston-imx-nxp-read.md) row D1) |
| W11 | Duplicate zpos among enabled plane states aborts Weston (`assert`, `:305-340`) | not reachable with 5 overlays and zpos 5..1 above a primary at 0 (**inferred**) |

Summary (**inferred** from W1-W11 and (a)): with a typical desktop of `wl_shm` clients, Weston on this image uses **one** DPU plane, the primary, filled by the renderer. Overlay planes are used only for dmabuf clients (video, GPU surfaces) whose buffers satisfy W2, in the **overlay** (above the primary) direction; the **underlay** direction is unavailable on this DPU (W6). Nothing here says which planes were actually used on a board: no `drm.log`, no plane state dump, no `weston-debug` output was read (**not measured**).

Not read: `drm_fb_get_from_dmabuf`'s modifier handling beyond the calls named, the GL renderer, `g2d-renderer.c`, Weston's libinput and shell code. Plane-related code paths that were not changed by NXP are in [weston-release-read.md](weston-release-read.md).

## (c) What this means for the Linux vs M7 comparison

All of this is **inferred** from (a) and (b); nothing was run.

1. **Weston is not a counterpart of the scene's overlay stage.** Stage B ([m2-comparison-plan.md](m2-comparison-plan.md) §2.2) needs two planes combined by hardware: `base` at z 0 and a moving `top` at z 1, with plane alpha. Under Weston, a `wl_shm` client cannot reach an overlay (W1) and an underlay is impossible (W6), so a Weston run of the same two surfaces is, unless both are dmabuf clients with linear ARGB8888 buffers (W2), a one-plane scanout of a renderer-composed picture. It measures GPU or CPU composition, not the DPU blend the M7 would do. It must not be reported as "Linux overlay" in the comparison. If a Weston row is wanted, it is labelled *Linux, compositor (renderer path)*, with the planes actually used recorded from the plane state, not assumed.
2. **The engine through the DRM harness is the Linux counterpart.** It asks KMS for the planes itself ([m2-linux-scene.md](m2-linux-scene.md)), and (a) says what the DPU accepts: both layers unscaled (so the shared scalers and the 2048 rules do not enter), `ARGB8888` in the 13-format list, linear, plane alpha 0x8000 with pre-multiplied blend, destination inside the mode. The scene needs no unit the (a) table marks as scarce: two of six hardware planes, and FetchLayer suffices for an unscaled RGB layer (FetchLayer takes only an unscaled RGB layer there). Whether the kernel accepts it is a `TEST_ONLY` fact for the board (**open**).
3. **zpos and the bottom layer.** Kernel zpos is normalised from the engine's z order; the bottom plane's alpha and blend mode are ignored and it is opaque ((a), "Bottom plane is opaque"). The scene's `base` is opaque anyway, so the picture does not differ; but a Linux picture proves nothing about the M7's handling of a translucent bottom layer.
4. **Weston and the harness cannot share the CRTC.** Both need DRM master; the harness run needs Weston stopped and restored afterwards per [imx95-board.md](imx95-board.md) and `scripts/display-guard.sh`. A Weston baseline and an engine run are therefore two runs, not one. They scan out through the same driver path (flip event queued in `atomic_flush`, sent from the frame-complete interrupt; (a), "Page-flip event timing"), so their flip-event timing is comparable between themselves (**inferred**), but neither is comparable to the M7's latch signal without the method of [imx95-linux-zephyr-compare.md](imx95-linux-zephyr-compare.md) §3.
5. **What Weston could add:** the plane decision log. With the DRM backend's debug scope on, `drm_debug` lines already name the plane, zpos and failure reasons per view (`state-propose.c:624-639`; **read from source (2026-11-29)**); one such log of the shipped configuration would turn (b.3) from inferred to observed. That belongs to a board item, not to this one.
6. **Differences to record in the comparison table, Linux side:** shared fetch units and scalers between the two CRTCs (a non-scene CRTC is idle in the scene); the kernel's modeset-dependent unit binding; one-axis scaling quirks (not used by the scene); and the SoC revision, which decides vertical scaling but not this scene.

## Open questions

| # | Question | What settles it |
| --- | --- | --- |
| Q1 | Installed Weston version and the effective `weston.ini` and `ExecStart` | one read-only look at the board's files and `weston --version` |
| Q2 | Is the image built from the pinned meta-imx and oe-core revisions | the Toradex release manifest for BSP 7.8.0 (not read) |
| Q3 | Does the i.MX95 machine configuration carry `imxgpu2d` (and so `imxg2d`) | `verdin-imx95.conf`'s overrides and meta-imx's machine includes (not read to that depth) |
| Q4 | Modifier of GPU client buffers on this image (W2) | the GPU driver's allocator source, or a plane-state dump |
| Q5 | Planes Weston really uses for the shell and a video client | a `drm_debug` log or `modetest` plane state with Weston running, read-only |
| Q6 | Whether `TEST_ONLY` accepts the scene's two layers on the board's SoC revision | the harness probe ([imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md), "What this does not establish") |

## What this note does not claim

- No board was touched; no plane, log or `weston.ini` of a running system was read.
- No claim about weston-imx branches other than `weston-imx-12.0.5` at the pinned commit, nor about Torizon.
- No claim of a timing, a frame rate or a picture. The comparison's evidence layout is [m2-comparison-plan.md](m2-comparison-plan.md) §9.
- No Weston or NXP source is copied; identifiers and short phrases are quoted.
