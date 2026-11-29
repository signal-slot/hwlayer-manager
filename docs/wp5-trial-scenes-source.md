# WP5 compositor trial: candidate Weston client scenes (source note)

Written 2026-11-29 for `docs/wp5-compositor-trial-plan.md` §5.A.4 (fix the scenes and their buffer metadata) and §5.B.3 (scene driving). It is a source reading. Nothing was run and no board was touched.

Tags: **read from source** (a line of the cited file), **inferred**, **proposal**, **not measured**. Table cells without a tag are read from source.

## 1. Which source was read

Read from upstream `https://gitlab.freedesktop.org/wayland/weston.git`, tag `12.0.5`, shallow-cloned into a scratch directory outside the repository on 2026-11-30 (nothing vendored). The tag is an annotated object (`0a82a10b7a7ce9f8d53353bd882cff45ad83ce01`); it points at commit **`3d2cd9978c68c6338e902e9369266dbe8c4766c3`**. Every `file:line` below was checked against that commit by grep on 2026-11-30, and every one is read from source at that commit.

An earlier draft of this note was read from NXP's `weston-imx` branch `weston-imx-12.0.5` (commit `a29bbd0f65e68b9beda47a94144bd9b2801c42cb`, the `SRCREV` of the NXP recipe in `docs/weston-imx-lease.md`, L2, L3) because the fetch had failed. This version replaces it. That fork is the Weston that the Toradex i.MX95 image is expected to ship (the image itself is inferred, L8 of that doc). Whether the fork differs from upstream in these client files was **not checked**: this is an **open item**, the line numbers and strings may differ there.

All `file:line` below are `clients/<file>:<line>` at upstream commit `3d2cd99`.

Which of these clients are installed on the image: **not measured**. Which ones the image's Weston build includes is also not measured. Build conditions are in §4.

## 2. Per-client metadata

Fourcc names: `XR24` is `DRM_FORMAT_XRGB8888`, `AR24` is `ARGB8888`, `RG16` is `RGB565`. They match the plane format names in `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`.

### 2.1 `weston-simple-shm` (`simple-shm.c`)

| Item | Value | Tag |
|---|---|---|
| Buffer size | Default 250x250: `create_window(display, 250, 250)` (`simple-shm.c:693`). No option changes it. `main` reads no `argv` (`simple-shm.c:685-717`). After a configure with width and height above 0 the window and the buffers follow that size (`simple-shm.c:304-314`, `:137-138`, `:414-416`). | read from source |
| Buffer count | 2 (`MAX_BUFFER_ALLOC`, `simple-shm.c:46`, `:379`) | read from source |
| Stride, size | `stride = width * 4`, `size = stride * height` (`simple-shm.c:166-167`) | read from source |
| Format | `WL_SHM_FORMAT_XRGB8888`, fixed (`simple-shm.c:426`). The client exits if the compositor does not offer it (`simple-shm.c:527`, `:650`). | read from source |
| Modifier | None. `wl_shm` buffers carry no modifier. | read from source |
| Fullscreen or windowed | Windowed (`xdg_toplevel`, title `simple-shm`, `simple-shm.c:358-365`). It never requests fullscreen or maximized. It only tracks a state the compositor sets (`simple-shm.c:283-300`). | read from source |
| Flags | None | read from source |
| Plane eligibility | An `wl_shm` buffer is CPU memory. Whether Weston can put it on a plane, by copying into a dumb buffer or by refusing, is a compositor decision not read here. | inferred |

### 2.2 `weston-simple-dmabuf-egl` (`simple-dmabuf-egl.c`)

| Item | Value | Tag |
|---|---|---|
| Buffer size | Square, `window_size`, default **256** (`simple-dmabuf-egl.c:1529`). `-s N` sets it with `strtol` (`:1553-1555`). `create_window(display, window_size, window_size, opts)` (`:1577`). The `xdg_toplevel` configure handler has an empty body (`:480-484`), so a compositor resize or fullscreen request does not change the buffer size. | read from source |
| Buffer count | 4 (`NUM_BUFFERS`, `:135`) | read from source |
| Format | Default `DRM_FORMAT_XRGB8888` (`:1525`). `-f 0x<fourcc>` overrides it (`:1566-1568`, `strtoul(optarg, NULL, 0)`, so a numeric fourcc such as `0x34325241` for `AR24`). The client prints `format 0x%X is not available` and exits if the compositor does not advertise it (`:1426-1428`). | read from source |
| Modifier rule | The client binds `zwp_linux_dmabuf_v1` at version 3 at most and only if the compositor offers version 3 or higher (`:1091-1095`). It does **not** use the version 4 feedback object. It collects the legacy per-format `modifier` events for its one format and drops `DRM_FORMAT_MOD_INVALID` (`:1033-1051`). It then keeps only the modifiers that EGL can import (`:1302-1372`). If at least one remains it calls `gbm_bo_create_with_modifiers` or the `...2` variant with that list and `GBM_BO_USE_RENDERING` (`:344-364`; calls at `:347`, `:355`), and records the modifier GBM chose. If the list is empty, or the call fails, it calls `gbm_bo_create` and records `DRM_FORMAT_MOD_INVALID` (implicit modifier) (`:366-374`). No scanout usage flag is ever passed. | read from source |
| Which modifier results on the i.MX95 | Depends on the GPU driver's GBM and EGL and on what Weston advertises. | not measured |
| Fullscreen or windowed | Windowed `xdg_toplevel` (`:672-692`, title and app id `simple-dmabuf-egl`, `:689-690`). No call to set fullscreen exists in the file (no hit for `set_fullscreen`). With only `zwp_fullscreen_shell_v1` it uses that path (`:696-700`). | read from source |
| Flags | `-i/--import-immediate=0|1`, `-d/--drm-render-node=<path>` (default `/dev/dri/renderD128`, `:1528`), `-s/--size=<px>`, `-e/--explicit-sync=0|1` (default 1), `-f/--format=0x<fourcc>`, `-m/--mandelbrot`, `-g/--direct-display`, `-h/--help` (usage text `:1483-1507`, option table `:1531-1541`) | read from source |
| `-g` | Enables the `weston_direct_display_v1` extension on the buffer's params (`:414-415`). The help text says this "attempts direct scan-out" and the image is shown inverted (`:1497-1502`). | read from source |
| Plane eligibility | `-g` is the one switch in these clients that asks for direct scan-out. Without it Weston decides alone. | read from source (`-g`); inferred (rest) |

### 2.3 `weston-simple-dmabuf-feedback` (`simple-dmabuf-feedback.c`)

| Item | Value | Tag |
|---|---|---|
| Buffer size | The `xdg_toplevel` configure size, which for a fullscreen toplevel is the output size (`:779-800`, `:802-812`, `:476-491`). All buffers are recreated at that size when it changes. | read from source |
| Size on the i.MX95 | The probe's active output is 1280x800 (`output 39 1280 800 59993` in `imx95-observed.xcheck`), so 1280x800 is expected if Weston fullscreens it on that output. | inferred |
| Buffer count | 4 (`NUM_BUFFERS`, `:58`; array `:191`, loop `:608`) | read from source |
| Format and modifier rule | It binds `zwp_linux_dmabuf_v1` only if the compositor offers version 4 (`:1444-1450`). It asks for per-surface feedback (`:972-978`). Rule at each `done` (`:1322-1371`, scanout branch `:1339-1355`): tranches are walked in order. For a tranche with the **scanout** flag it takes the first format that is not the initial format and that `pixel_format_get_info` knows, with all the modifiers of that format in that tranche, and the buffer usage becomes `GBM_BO_USE_RENDERING | GBM_BO_USE_SCANOUT` (`:1291-1320`). For a renderer tranche it takes `INITIAL_BUFFER_FORMAT` = `DRM_FORMAT_XRGB8888` (`:64`) with all its modifiers and usage `GBM_BO_USE_RENDERING` (`:1270-1289`). Buffers are created with that modifier list (`:534-572`), falling back to `gbm_bo_create` and `DRM_FORMAT_MOD_INVALID` when the list is empty or the call fails (`:550-572`). | read from source |
| Consequence | On a stock Weston with no scanout tranche the client uses `XR24` with the renderer tranche's modifiers. The source comment says the client only reaches another format if the DRM backend is hacked to treat `XR24` as unsupported by the planes (`:1525-1527`). A hacked Weston is not allowed in the trial plan §7. | read from source (comment); inferred (consequence) |
| Fullscreen or windowed | Fullscreen: `xdg_toplevel_set_fullscreen(window->xdg_toplevel, NULL)` (`:1002`). The surface also gets an opaque region over the whole output (`:714-717`). | read from source |
| Lifetime | It stops after `MAX_TIME_SECONDS = 3` seconds (`:1552`, `:1565`). The trial's "two state dumps a few seconds apart" (§5.B.4 of the plan) does not fit this client. | read from source |
| Flags | None. `main` ignores `argv` (`:1546-1575`). | read from source |
| Build condition | Needs `renderer-gl` (§4). | read from source |

### 2.4 `weston-simple-egl` (`simple-egl.c`)

| Item | Value | Tag |
|---|---|---|
| Buffer size | Default 250x250 (`window.buffer_size`, `simple-egl.c:1313-1315`). Fullscreen or maximized: the logical size from the configure (`:516-524`), turned into the buffer size with the transform, fractional scale and integer scale (`:336-418`). With `-r` and fullscreen it is the smaller side squared (`:388-403`). The EGL window is created and resized at that size (`:434-436`, `:410-412`). | read from source |
| Format | The client does not name a fourcc. It asks EGL for a config with RGB and alpha size 1, GLES2 (`:185-194`). `-o` (opaque) or `-s` (16 bpp) sets the alpha size to 0 (`:199-200`, `config_attribs[9]`). `-s` also sets `buffer_bpp = 16` (`:1338-1339`). The wl_buffer format that Mesa then allocates for those configs is not in this file. | read from source (request); inferred (the fourcc: `AR24` without `-o`, `XR24` with `-o`, `RG16` with `-s`) |
| Modifier | Chosen by the EGL driver's Wayland platform, not by this file. | inferred; not measured |
| Opaque region | Set to the whole window when `-o` or fullscreen (`:614-621`, `:675-681`). | read from source |
| Fullscreen or windowed | Windowed by default. `-f` calls `xdg_toplevel_set_fullscreen` (`:769`). `-m` is maximized (`:771`). F11 toggles fullscreen (`:1050-1054`). | read from source |
| Flags | `-d <us>` swap delay, `-f` fullscreen, `-r` fixed ratio when fullscreen, `-m` maximized, `-o` opaque surface, `-s` 16 bpp config, `-b` no vsync (`eglSwapInterval 0`), `-t` tearing, `-T` toggle tearing every 5 s, `-v` moving vertical bar, `-h` help (`:1285-1303`, parsing `:1328-1352`) | read from source |
| Scale hints | If the compositor offers `wp_viewporter` and `wp_fractional_scale_manager_v1` the buffer is scaled by the preferred fractional scale and the surface gets a viewport (`:726-736`, `:773-781`). Weston 12 offers these protocols: not checked here. | read from source (client); not measured (compositor) |

### 2.5 `weston-terminal` (`terminal.c`, with `window.c` of the toy toolkit)

| Item | Value | Tag |
|---|---|---|
| Grid size | 80 columns by 24 rows when not fullscreen or maximized (`terminal.c:3126`, `terminal_create` first sets 80x25 at `:3014-3015`). | read from source |
| Buffer size in pixels | `columns * average_width + margin` by `rows * line_height + margin` plus window frame, with margin 5 (`terminal.c:2959`, `:871-877`). It depends on the font (default `monospace` size 14, `:3159-3160`), so it is not a fixed number. | read from source (formula); not measured (pixels) |
| Format | The toy toolkit draws with Cairo `ARGB32` (`window.c:699-711`) and the `wl_shm` format is `XRGB8888` if the surface has `SURFACE_OPAQUE`, else `ARGB8888` (`window.c:719-722`). The main surface is created with only `SURFACE_HINT_RESIZE` (`window.c:1322-1333`), so it is `ARGB8888`. The only other caller of `surface_create_surface` is `window.c:1646`, which passes flags `0` for non-main surfaces. | read from source (rule); inferred (`AR24` for the main surface) |
| Modifier | None (`wl_shm`). | read from source |
| Opaque region | The terminal widget is not transparent (`terminal.c:2954`), so the widget area is declared opaque inside the frame (`window.c:2141-2150`, `:4100-4103`). A `wl_shm` `AR24` buffer with an opaque region is the case a compositor can treat as opaque. | read from source |
| Fullscreen or windowed | Windowed by default with a client-side frame. `-f/--fullscreen` or `-m/--maximized` (`terminal.c:3121-3126`). Fullscreen toggles by key (`:2272`). | read from source |
| Flags | `--fullscreen/-f`, `--maximized/-m`, `--font=NAME`, `--font-size=SIZE`, `--shell=SHELL` (table `terminal.c:3132-3136`, usage text `:3164-3170`). Defaults come from `weston.ini` section `terminal` (`:3159-3161`). | read from source |
| Side effects | It forks a shell on a pty (`forkpty` at `terminal.c:3091`, failure message `:3108`). On a board that is a login-free shell as the user running it. | read from source |

## 3. Proposed scenes

All scenes are a **proposal**. "Layers" lists the client's surface. Shell surfaces (background, panel, cursor) of the image's Weston shell are not in the lists: which shell and which `weston.ini` the image runs is **not measured**, and each scene's record has to add them from the DRM state dump. Expected placements are not stated, because the compositor's assignment is what the trial observes.

Plane formats from `imx95-observed.xcheck`: every plane (31, 42, 51, 59, 67, 75, 83) lists the same 13 formats `AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 YUYV UYVY NV12 NV21`, each with modifier `0x0` (linear) only (read from that file, which cites the 2026-11-28 probe). Output is 1280x800 on CRTC 39. Plane 42 reaches no output of CRTC 39 (`outputs=0x0` in that file).

"Fits by format" means only: the format is in the plane list **and** a buffer with modifier `0x0` or an implicit modifier is assumed. It says nothing about scaling, size limits, zpos, the `shm` copy, or the kernel verdict. A GPU-allocated dmabuf may carry a vendor modifier that no plane lists (not measured).

| Scene | Clients and flags | Layers (client surfaces) | Fits a plane by format |
|---|---|---|---|
| **A: one shm window** | `weston-simple-shm` | 1 layer, 250x250, `XR24`, no modifier, windowed | Yes: `XR24` is listed on all planes. Needs a dmabuf copy for a plane (inferred). |
| **B: fullscreen EGL, opaque** | `weston-simple-egl -f -o` | 1 layer, buffer = output size (1280x800 inferred), `XR24` (inferred), opaque region over the whole surface | Yes if the buffer is `XR24` with modifier `0x0` or implicit. The GPU's real modifier is not measured. |
| **C: windowed dmabuf, explicit** | `weston-simple-dmabuf-egl -s 256` (and a variant with `-g`) | 1 layer, 256x256, `XR24`, modifier from the GBM rule in §2.2 | Yes by format. By modifier: not measured. The `-g` variant asks for direct scan-out. |
| **D: shm window plus terminal** | `weston-simple-shm`, `weston-terminal` | 2 layers: 250x250 `XR24`, and the terminal at 80x24 cells, `AR24` (inferred) with an opaque region | Yes by format for both (`XR24`, `AR24`). Both are `wl_shm`. |
| **E: fullscreen dmabuf feedback** | `weston-simple-dmabuf-feedback` | 1 layer, output size (1280x800 inferred), `XR24` on a stock Weston, modifiers from the renderer tranche | Yes by format. Runs only 3 s (§2.3), so the DRM state must be taken within that time or the client re-started. Optional: it exists to test a scanout tranche that a stock Weston may never send. |

Notes for choosing:

- A, B and C give the three buffer kinds (`wl_shm`, GL via Wayland EGL, GBM dmabuf) with one client each, which is the smallest set that tells what each kind does. D is the only one with more than one client layer. Together that is 5 scenes; the plan allows 3 to 5. E is the one to drop first, because of the 3-second life and the need for a scanout tranche.
- Every scene fits by format on every plane of the recorded topology, since all planes list the same 13 formats. So format alone cannot discriminate scenes on this board. Size, scaling, modifier and zpos will have to, and those come from `driver_profile` data and the board, not from this note.
- Scene metadata for `ce_layer` (§5.A.4 of the plan): use the sizes and formats of §2 only where tagged read from source. Where this note says inferred (EGL format, terminal pixel size, fullscreen size) the real buffer must be read from the compositor or the DRM state dump at run time, or the scene is dropped (plan §8: "do not guess").

## 4. Build conditions (from `clients/meson.build`)

All read from source. Whether the image has any of them: **not measured**.

- `simple-shm`: entry at `meson.build:157` (needs only Wayland client libs).
- `simple-dmabuf-egl`: entry at `meson.build:93`, `dep_libdrm` (not the headers-only dependency), deps `egl`, `glesv2`, `gbm`, option `renderer-gl` (`meson.build:112`).
- `simple-dmabuf-feedback`: entry at `meson.build:66`, deps `egl`, `glesv2`, `gbm`, option `renderer-gl` (`meson.build:88`).
- `simple-egl`: entry at `meson.build:132`, option `renderer-gl` (`meson.build:151`).
- `terminal`: entry at `meson.build:242-244`, depends on the toy toolkit (`dep_toytoolkit`).

## 5. What this note leaves open

- Which Weston clients are installed on the image: **not measured**. A scene with no installed client is out (plan §5.B.3).
- Whether NXP's `weston-imx-12.0.5` commit `a29bbd0` differs from upstream 12.0.5 in these client files: **not checked** (open item; the image is expected to ship the fork).
- What the compositor's shell adds to each scene, and which modifiers Weston advertises: **not measured**.
- Everything about planes beyond the format column, and every timing: **not measured**.
- No hardware milestone is claimed.

## 6. Re-check commands (no board)

Run in `clients/` of a checkout of the tag (upstream `3d2cd99`, or the NXP fork for the open item), then fix the numbers above if they moved. Done against upstream on 2026-11-30:

```
grep -n "create_window(display, 250\|WL_SHM_FORMAT_XRGB8888" simple-shm.c
grep -n "window_size\|DRM_FORMAT_XRGB8888\|gbm_bo_create\|set_fullscreen\|direct_display" simple-dmabuf-egl.c
grep -n "INITIAL_BUFFER_FORMAT\|is_scanout_tranche\|set_fullscreen\|MAX_TIME_SECONDS" simple-dmabuf-feedback.c
grep -n "buffer_size\|config_attribs\|strcmp(\"-" simple-egl.c
grep -n "option_\|terminal_resize\|CAIRO_FORMAT\|SURFACE_OPAQUE" terminal.c window.c
```

## 7. Rows for files this item does not change

None needed. The trial plan's §5.A.4 could cite this note once it is merged; the plan was not changed here.
