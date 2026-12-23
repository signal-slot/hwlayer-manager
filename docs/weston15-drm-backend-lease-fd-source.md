# Weston 15 DRM backend on an imported lease fd, legacy KMS (source note)

Date: 2026-12-20. Desk work, no device, no board access, nothing built or run.

Tags: **read from source (2026-12-20)** = read at the pinned commit below;
**inferred** = follows from source read, not seen running; **not measured** =
needs the board. Context: plan #474, item "OK3572-C session with the patched
Weston as a drm-lease-manager lessee on DSI-1". Rows 3 to 5 and 12 to 14 of
`docs/agl-drm-lease-patches-source.md` describe the patch path. The factory
Weston on this board logged `DRM: does not support atomic modesetting`
(observed 2026-12-20, `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md`).

## Pin

| Item | Value |
| --- | --- |
| Repository | `wayland/weston` at `gitlab.freedesktop.org` |
| Tag read | `15.0.0`, peeled commit `c9c305121cfb3427182eaf3761961094b1196b99` (shallow clone in the dependency cache, `git rev-parse HEAD` 2026-12-20) |
| Other 15.0.x tags (tag list only, **not read**) | `15.0.1` commit `a4939fd123f509766e60b2d310d801b215c9822d`, `15.0.2` commit `de09947fc128d4c7af3d8e292a1044a812aee954` (from `git ls-remote`, 2026-12-20) |
| Paths | In 15.0.0 the frontend is `frontend/main.c` (it was `compositor/main.c` in 13.x). The DRM backend is `libweston/backend-drm/`. Launcher and input: `libweston/launcher-*.c`, `libweston/libinput-seat.c`. All `file:line` below are at this commit. |

**What this note does not cover.** The AGL patches were not re-read here and
were not applied to this tree. The tree below is **unpatched 15.0.0**: it has
no `device_fd`, no `import_drm_device_fd` and no `--drm-lease` option (grep of
`drm.c` and `frontend/main.c`, read from source 2026-12-20). Everything below
about the fd import is therefore the *existing* code the patch plugs into,
plus what `docs/agl-drm-lease-patches-source.md` says the patch does (those
rows are for Weston 13.x, so they are **inferred** to carry over). Whether the
patches apply to 15.0.x is the job of the item `agl-weston15-patch-check`.

## Where the imported fd enters

| # | Finding | Tag |
| --- | --- | --- |
| 1 | Without the patch the backend gets its fd in only one place: `drm_device_is_kms()` (`drm.c:4149`) opens the node with `weston_launcher_open()` (`drm.c:4162`), calls `drmModeGetResources()` and requires at least one CRTC, one connector and one encoder (`drm.c:4170-4172`). It stores `drm.fd`, `drm.id` (from the sysnum), `drm.filename` and `drm.devnum` (`drm.c:4187-4191`). `find_primary_gpu()` (`drm.c:4214`) and `open_specific_drm_device()` (`drm.c:4292`) are its two callers. The patch splits this function so that an already open fd skips `weston_launcher_open()` (patch rows 3 and 12). | read from source (2026-12-20) |
| 2 | Everything after that uses only `device->drm.fd`, the filename, the id and the devnum. These are: `init_kms_caps()` (`drm.c:4637`, defined `kms.c:2004`), the CRTC list, planes, connectors, the DRM event source (`drm.c:4735`), and the udev hotplug test, which matches on the `card<N>` sysnum against `drm.id` (`drm.c:3886-3902`). So the udev device built from the devnum must carry the right sysnum and node name, otherwise the `id` and the `using <node>` log are wrong. That is why the patch calls `udev_device_new_from_devnum`. | read from source (2026-12-20); the patch part is inferred |
| 3 | The patch is said to leave the fd out of the launcher. Teardown still calls `weston_launcher_close(ec->launcher, device->drm.fd)` (`drm.c:4073`). For an fd the launcher never opened, libseat's `seat_close_device` logs `libseat: No device with fd %d found` (`launcher-libseat.c:156`) and returns. This line is expected at shutdown and is not an error. | read from source (2026-12-20) for the close call and the log text; that it fires for an imported fd is inferred |

## (a) Legacy KMS calls on a lessee fd

Selection of the legacy path: `init_kms_caps()` sets
`atomic_modeset = (drmSetClientCap(ATOMIC) == 0) && (DRM_CAP_CRTC_IN_VBLANK_EVENT == 1)`
(`kms.c:2060-2063`; the `cap` tested is the vblank-event cap read at
`kms.c:2038`). It logs `DRM: supports|does not support atomic modesetting`
(`kms.c:2064`). The environment variable `WESTON_DISABLE_ATOMIC` forces the
legacy path (`kms.c:2060`). If atomic is off, `sprites_are_broken` is set
(`kms.c:2092`), so overlays are not used (see (b)).

| # | Call | Where | Needs objects outside the lease? | Tag |
| --- | --- | --- | --- | --- |
| 4 | `drmModeSetCrtc(fd, crtc, fb, 0, 0, connectors, n, &mode)`, on the first repaint, on recovery, and when the stride changed. The connectors are those of the output's heads. Followed by a legacy gamma reset, `drmModeCrtcSetGamma()` (helper `drm_output_reset_legacy_gamma`, `kms.c:843`, called `kms.c:937`). | `kms.c:927-937` | Only the output's own CRTC, its connector(s) and the framebuffer. Nothing else. | read from source (2026-12-20) |
| 5 | `drmModePageFlip(fd, crtc, fb, DRM_MODE_PAGE_FLIP_EVENT, output)` on every later frame. Failure logs `queueing pageflip failed`. | `kms.c:945-948` | CRTC and fb only. | read from source (2026-12-20) |
| 6 | Cursor: `drmModeSetCursor` and `drmModeMoveCursor`, only when `output->cursor_plane` exists. On error `cursors_are_broken` is set. | `kms.c:775-820`, called `kms.c:958` | The CRTC; the cursor plane must be in the lease for the output to have one (see (b)). | read from source (2026-12-20) |
| 7 | DPMS: `drmModeConnectorSetProperty` on the connector's DPMS property, only when the property exists and the state changed. | `kms.c:960-974` (property lookup `:962`) | The connector only. | read from source (2026-12-20) |
| 8 | Disable path: `drmModeSetCursor(...0)` (only with a cursor plane) then `drmModeSetCrtc(fd, crtc, 0,...)`. | `kms.c:878-894` | CRTC only. | read from source (2026-12-20) |
| 9 | `drmModeSetPlane(fd, plane,0,...)` only in `drm_plane_destroy()`, and only for overlay planes. Overlay planes are only those that the lessee fd lists. | `drm.c:1535-1536` | Only planes the fd lists. | read from source (2026-12-20) |
| 10 | Read-side calls at start: `drmModeGetCrtc` (inherited mode, `drm.c:2094`; gamma size, `drm.c:2185`), `drmModeGetEncoder` (`drm.c:660`, `drm.c:2090`), `drmModeGetConnector` (`drm.c:3696`), `drmModeObjectGetProperties` for CRTC, plane and connector (`drm.c:2489`, `drm.c:1393`, `drm.c:3042`), `drmWaitVBlank` (`drm.c:1049`) in `drm_output_start_repaint_loop()` (`drm.c:994`). | as listed | Own objects, but see row 11. | read from source (2026-12-20) |
| 11 | **`drmModeGetEncoder(conn->encoder_id)` and the possible-CRTC mask.** `drm_connector_get_possible_crtcs_mask()` (`drm.c:651-671`) walks every encoder id of the connector and ORs `encoder->possible_crtcs`. Encoders are not in the lease list of CRTCs and connectors. A lease normally still lets `GETENCODER` work (kernel side), but this was not read. If it failed, the loop skips the encoder (`drm.c:662`-`664`) and the mask stays 0, and `drm_output_pick_crtc()` then falls to "pick any free CRTC" (`drm.c:2447-2453`), which still works. | read from source (2026-12-20) for Weston; the kernel's answer is not measured |
| 12 | The legacy path asserts no scaling, no clipping and no fence (`kms.c:908-919`). On a non-atomic KMS the primary plane is therefore always full-screen at 0,0 with the mode size. Weston 15 only reaches this with a primary-plane-only view of the output, which is what the pixman path produces (see (e)). | read from source (2026-12-20) |

**Not read:** whether this vendor kernel lets a lessee set `DRM_CLIENT_CAP_ATOMIC`.
The factory log (observed 2026-12-20) says the master fd did not. A lessee on
the same kernel will most likely log the same line, **inferred**; the
`cap == 1` clause above also depends on `DRM_CAP_CRTC_IN_VBLANK_EVENT`, whose
value on the board is **not measured**.

## (b) Enumeration of CRTCs, planes, connectors; no cursor or one plane

| # | Finding | Tag |
| --- | --- | --- |
| 13 | **CRTCs.** `drmModeGetResources(fd)` (`drm.c:4693`) then `drm_backend_create_crtc_list()` (`drm.c:2541-2558`). One `drm_crtc` per entry of `res->crtcs[]`, with `pipe = i`, the *index in that returned list* (`drm.c:2550`, `drm_crtc_create` at `drm.c:2483-2512`). On a lessee fd the list holds only the leased CRTCs. | read from source (2026-12-20) |
| 14 | **Index risk.** `pipe` is later used as a bit position: planes via `possible_crtcs & (1 << pipe)` (`drm.c:362-380`, last line), connectors via `possible_crtcs & (1 << crtc->pipe)` (`drm.c:2411`). If the kernel gives a lessee global CRTC bit positions in `possible_crtcs` but a re-numbered resource list, the two disagree and the output finds no plane: `Failed to find primary plane for output DSI-1` (`drm.c:2577`) or `Output 'DSI-1': No available CRTCs.` (`drm.c:2711`). Whether the kernel renumbers for a lessee is **not read here**. The lease runbook should treat these two log lines as the first things to look for. | read from source (2026-12-20) for Weston; kernel side not measured |
| 15 | **Planes.** `create_sprites()` (`drm.c:1555`): `drmModeGetPlaneResources(fd)`, then `drmModeGetPlane` per id (`drm.c:1573`). Universal planes were enabled before (`kms.c:2032`), so primary, overlay and cursor planes are all listed, but only those in the lease. A plane without a `type` property is dropped (`drm.c:1439`). `zpos` and `alpha` ranges are optional (`drm.c:1409-1428`). If plane resources are missing at all, it logs `failed to get plane resources` and goes on with an empty plane list (`drm.c:1567-1569`). | read from source (2026-12-20) |
| 16 | **Connectors.** `drm_backend_discover_connectors()` (`drm.c:3681-3706`) loops over `res->connectors[]`, so a connector that the lease does not contain never becomes a head. There is no log line for it. | read from source (2026-12-20) |
| 17 | **Primary plane required.** `drm_output_init_planes()` (`drm.c:2568`): no primary plane available for the output's CRTC logs `Failed to find primary plane for output <name>` and the output fails to enable (`drm.c:2577-2580`). The plane search skips planes claimed by other outputs and planes with a CRTC bound elsewhere (`drm.c:1486-1513`). | read from source (2026-12-20) |
| 18 | **No cursor plane is not fatal.** The lookup for a cursor plane that finds none sets `cursors_are_broken = true` (`drm.c:2587-2598`), so `WESTON_CAP_CURSOR_PLANE` is not announced (`drm.c:4730-4731`) and the cursor is drawn by the renderer. | read from source (2026-12-20) |
| 19 | **Only one plane (primary).** Works. No overlay is stacked, there is no cursor plane (row 18), and on legacy KMS overlays are off anyway (row 4 intro). The plane-assignment code then takes the "no overlay plane support" branch (`state-propose.c:1261-1274`, `drm_debug` line quoted there). `drm_backend_create_faked_zpos()` is called (`drm.c:4726`, defined `drm.c:136`) for planes without `zpos`. | read from source (2026-12-20) |
| 20 | What the DSI-1 lease on the OK3572-C actually contains (which VOP2 planes, whether any of type cursor) is not known from source. The daemon's lease-contents reading is in `docs/dlm-aarch64.md`. | not measured |

## (c) Launcher and libseat with an imported fd

| # | Finding | Tag |
| --- | --- | --- |
| 21 | In 15.0.0 the only launcher is libseat: `ifaces[] = { &launcher_libseat_iface, NULL }` (`launcher-util.c:34-37`). There is no direct (root, TTY) launcher and no logind launcher left. | read from source (2026-12-20) |
| 22 | `weston_launcher_connect()` is called inside `drm_backend_create()` (`drm.c:4611`), before the device is looked up (`drm.c:4627-4635`). It is not conditional on the fd. If it fails: `fatal: your system should either provide the logind D-Bus API, or use seatd.` (`drm.c:4613-4614`) and the backend fails. **So a seat is still required even with an imported fd**, unless the patch moves or guards this call. The patch rows 13 say the launcher is "bypassed for the fd" and that "the compositor has already created its launcher before the backend is loaded". In 15.0.0 the call is inside the backend, so that statement does not match this tree; it is **inferred** that the patch (for 13.x) does not remove the call either. | read from source (2026-12-20); the patch part is inferred |
| 23 | The libseat open (`launcher-libseat.c:227-272`) logs `Trying libseat launcher...` (`launcher-util.c:51`), then `libseat_open_seat()`. Failure: `libseat: could not open seat` (`:251`). Success: `libseat: session control granted` (`:268`). The seat backend (seatd, logind, builtin) is chosen inside libseat, not by Weston. | read from source (2026-12-20) |
| 24 | `compositor->session_active` is initialised to `true` (`compositor.c:9956`), so the first `enable_seat` callback returns at once (`launcher-libseat.c:85-86`) and sends no session signal. | read from source (2026-12-20) |
| 25 | **`libseat_open_device` is not called for the imported DRM fd** (it comes from the lease), but it *is* called for each input device: libinput's `open_restricted` goes to `weston_launcher_open()` (`libinput-seat.c:250-257`), which is `libseat_open_device` (`launcher-libseat.c:126`). So input devices need a seat that can hand out `/dev/input/event*` nodes. | read from source (2026-12-20) |
| 26 | `DRM_CAP`/KMS master: the libseat seat is also what makes VT switching work (`weston_setup_vt_switch_bindings`, `drm.c:4691`). With the builtin libseat backend, a process that is not on a VT may be refused a session or an input device; that is a libseat property and is **not measured**. | `drm.c:4691` read from source; the rest not measured |

## (d) Running without input, and the udev requirement

| # | Finding | Tag |
| --- | --- | --- |
| 27 | `--continue-without-input` (backend option, `frontend/main.c:4217`, help text `:757`) sets `c->require_input = false` (`:4246-4247`). Then `udev_input_enable()` with no device logs `warning: no input devices found, but none required as per configuration.` and returns success (`libinput-seat.c:308-312`). Without the option it logs `warning: no input devices on entering Weston. Possible causes:` and returns -1 (`libinput-seat.c:314-324`), which makes `drm_backend_create` fail with `failed to create input devices` (`drm.c:4713`). The `weston.ini` `[core] require-input=false` has the same effect (`frontend/main.c:5530-5531`; default `true`). | read from source (2026-12-20) |
| 28 | `[libinput] disable-input=true` (`frontend/main.c:1244-1245`) sets `compositor->disable_input`. `udev_input_init()` then logs `Frontend disabled all input devices.` and returns 0 *before* creating a libinput context (`libinput-seat.c:348-351`). The libinput object is never created, and the weston.ini is read (`weston_compositor_init_config`, `main.c:1178`) before the backend loads (`main.c:5526` init_config, backend load at `:4255` inside `load_drm_backend`, called later). | read from source (2026-12-20) |
| 29 | **Pitfall with row 28.** `session_notify()` calls `udev_input_enable(&b->input)` when the session becomes active again (`drm.c:4091-4096`), and `udev_input_enable()` calls `libinput_get_fd(input->libinput)` without a NULL test (`libinput-seat.c:284`). With `disable-input` and a later VT/seat re-activation this would dereference NULL. It only happens after a disable-then-enable of the seat; at start the session is already active (row 24). Whether it matters for a single run is **inferred**: it should not. | read from source (2026-12-20); the effect is inferred |
| 30 | **udev.** `drm_backend_create()` calls `udev_new()` and aborts with `failed to initialize udev context` if that fails (`drm.c:4618-4622`). It creates a udev monitor on netlink and exits the creation if it cannot be enabled: `failed to initialize udev monitor` / `failed to enable udev-monitor receiving` (`drm.c:4738-4752`). So the udev library and a netlink socket are needed even with an imported fd and without input. `/run/udev` data is not needed for DRM itself when the node is given: the lookup is by devnum (patch) or by subsystem/sysname (`open_specific_drm_device`, `drm.c:4296`). The device enumeration of `find_primary_gpu()` reads `/sys` through udev (`drm.c:4222-4228`) and is not used on the imported path (**inferred**). Backlight lookup uses the udev device's sysfs parent (`backlight_init`, `drm.c:3248`), and a missing backlight is not an error. | read from source (2026-12-20); the imported-path part is inferred |
| 31 | On a minimal image (no udevd) the udev context still works, but `udev_device_new_from_devnum` and sysattr reads return little. Whether the board's image has udevd or only mdev is **not read here**. Check the 2026-12-20 preflight. | not measured |

## (e) Pixman renderer on dumb buffers

| # | Finding | Tag |
| --- | --- | --- |
| 32 | Selection: `--use-pixman` (`frontend/main.c:4216`) or `[core] use-pixman=true` give `config.renderer = WESTON_RENDERER_PIXMAN`. Without either, the default is GL if EGL is built, else Vulkan, else pixman (`drm.c:4648-4657`). `--use-pixman` together with an explicit `--renderer` fails (`main.c:4221-4224`). | read from source (2026-12-20) |
| 33 | `init_pixman()` (`drm.c:1347`) needs no GBM and no render node. GBM is only created for the GL path (`drm-gbm.c:113`, `:131`), so `b->gbm` is NULL with pixman. | read from source (2026-12-20) |
| 34 | `drm_output_init_pixman()` (`drm.c:1893-1948`) makes two dumb buffers with `drm_fb_create_dumb()` (`fb.c:281`): `DRM_IOCTL_MODE_CREATE_DUMB`, `drmModeAddFB` (`drm_fb_addfb`), `DRM_IOCTL_MODE_MAP_DUMB`, `mmap` on the *DRM fd itself* (`fb.c:316-345`). These are plain ioctls and an mmap on the lessee fd. The fb format is the backend's `b->format` (XRGB8888 by default, `drm.c:4600-4603`). It must have a pixman format and a legacy depth, otherwise `format 0x... is not compatible with dumb buffers` (`fb.c:306`). | read from source (2026-12-20) |
| 35 | Shadow framebuffer: `pixman-shadow` is true by default (`frontend/main.c` near `:4245`, `config.use_pixman_shadow`; also `config_init_to_defaults` `drm.c:4852-4856`). The log line is `DRM: output <name> uses shadow framebuffer.` (`drm.c:1932`). | read from source (2026-12-20) |
| 36 | Dumb-buffer creation and `mmap` need a lessee to be allowed to create GEM objects. Whether this kernel (with or without the permission bypass, see `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md`) allows `CREATE_DUMB` on a lessee fd is **not read here and not measured**; in the mainline kernel it is not master-only. Its effect would be the log line `Failed to init output pixman state` (`drm.c:2811-2814`). | not measured |
| 37 | With atomic off, only the primary plane is ever used, and the dumb buffer is the only fb scanned out. `drm_output_render_pixman()` (`drm.c:539`) renders into one of the two dumb buffers; `drm_output_repaint()` (`drm.c:889`) takes the legacy apply (`kms.c:1767`, `:1838`). | read from source (2026-12-20) |

## (f) Output config that keeps only DSI-1; a connector Weston does not see

| # | Finding | Tag |
| --- | --- | --- |
| 38 | Head names come from the connector type table and the connector type id: DSI connectors are `DSI` (`drm.c:1785`), giving `DSI-1` for type id 1. | read from source (2026-12-20) |
| 39 | A lessee fd lists only its connectors (row 16), so with a lease for DSI-1 only, the only head is `DSI-1`. No `[output]` section is needed for that. | read from source (2026-12-20) |
| 40 | To make it explicit, a `weston.ini` section `[output]` with `name=DSI-1` and optional `mode=<modeline or preferred>` (`frontend/main.c:3134`, key `mode`, default `preferred`) configures it. A section with `mode=off` makes the head skip (`main.c:3579-3583`; `drm_head_prepare_enable`). Note that an `[output]` section for `HDMI-A-1` on the lessee is harmless: no such head exists. | read from source (2026-12-20) |
| 41 | A section for a connector Weston never saw is simply never consulted; there is no warning. No log line says that a configured name is missing. `--drm-device` and `--additional-devices` are not needed. | read from source (2026-12-20) |
| 42 | `require-outputs` (`[core]`) defaults to `any` (`frontend/main.c:5532`). The run fails with `Error: Could not enable any output` (`main.c:3781-3784`) only if no output could be enabled. With `all-found` any failed head also fails the run (`main.c:3776-3779`). Keep the default. | read from source (2026-12-20) |
| 43 | `weston_head_is_non_desktop`: a head flagged non-desktop is skipped unless the section sets a `mode` (`main.c:3584-3586`). A DSI panel is not flagged non-desktop in the DRM backend code read; the kernel property is **not measured**. | read from source (2026-12-20); property not measured |
| 44 | Hotplug while running: a udev event for the card runs `drmModeGetResources`, and `drm_backend_update_connectors_post_destroy` destroys heads whose connector is no longer in the resources, logging `DRM: head '<name>' (connector N) disappeared.` (`drm.c:3799-3803`). A revoked lease (the resources call failing) logs `drmModeGetResources failed` and the handler returns (`drm.c:3941-3945`). Nothing here restarts the compositor. | read from source (2026-12-20) |

## (g) Log lines for judging the run

Weston prefixes lines with its own timestamps; match on the text. Order is the
order of the code.

| # | Log line (text) | Source | What it shows |
| --- | --- | --- | --- |
| 45 | `initializing drm backend` | `drm.c:4571` | The DRM backend started. |
| 46 | `Trying libseat launcher...` then `libseat: session control granted` | `launcher-util.c:51`, `launcher-libseat.c:268` | A seat is available. Absence or `libseat: could not open seat` / `fatal: your system should either provide the logind D-Bus API, or use seatd.` means the run stopped before the fd matters. |
| 47 | `using <node>` | `kms.c:2010` | The backend took the device and the node name. With the patch the node name is whatever the udev devnum lookup returns. This is the **line to judge the fd import**, together with the missing `libseat` open of a DRM node (no `libseat: ... device` debug entry for the DRM node, needs the `libseat` debug scope, **inferred**). |
| 48 | `Could not get DRM lease <name>` | patch (`drm-lease.c`, row 4 of `docs/agl-drm-lease-patches-source.md`) | The lease was not obtained. Weston then falls back to the normal device search (row 14 of that doc), so a `using /dev/dri/card0` line without a prior lease success would mean the **fallback**, and the factory-like master open. |
| 49 | `DRM: does not support atomic modesetting` | `kms.c:2064` | Legacy path as expected. |
| 50 | `DRM: does not support GBM modifiers`, `... Atomic async page flip`, `... picture aspect ratio` | `kms.c:2073`, `:2081`, `:2097` | Capability lines, informative. |
| 51 | `DRM: head 'DSI-1' found, connector <id> is connected, EDID make ...` | `drm.c:3128`, `:3269` | The leased connector is seen. A head name other than `DSI-1` (for example `HDMI-A-1`) means the fd was not the DSI lease. |
| 52 | `Failed to find primary plane for output DSI-1`, `Output 'DSI-1': No available CRTCs.` | `drm.c:2577`, `:2711` | Failure of (b), row 14 or 17. |
| 53 | `Output DSI-1 (crtc <id>) video modes:` | `drm.c:2841` | Output enabled on the lessee's CRTC. |
| 54 | `DRM: output DSI-1 uses shadow framebuffer.` | `drm.c:1932` | Pixman dumb-buffer path ready. |
| 55 | `warning: no input devices found, but none required as per configuration.` (or `Frontend disabled all input devices.`) | `libinput-seat.c:309`, `:349` | Expected with `--continue-without-input` or `disable-input`. |
| 56 | `Error: Could not enable any output` | `frontend/main.c:3783` | No output at all. |
| 57 | `set mode failed: ...` / `queueing pageflip failed: ...` | `kms.c:933`, `:948` | The legacy calls of (a) failed. The error text would show whether it is a permission failure on the lessee. |
| 58 | `libseat: No device with fd <n> found` at exit | `launcher-libseat.c:156` | Expected for an imported fd (row 3). |

The fd import itself leaves no dedicated Weston log line in the code read. The
evidence is the combination of: no `drmModeGetResources`-capable open of a
DRM node through libseat, `using <node>` (row 47), only the `DSI-1` head (row
51), and the daemon's own log of the lease grant. That is **inferred**.
Whether the patch adds its own log line besides `Could not get DRM lease` is
**not read here** (see row 4 of `docs/agl-drm-lease-patches-source.md`, which lists only that failure message).

## Summary for the session

- Needed on the board for this Weston run, from source: a libseat seat
  (row 22), udev and a netlink socket (row 30), dumb buffers on the lessee fd
  (row 36). Input devices are not needed if `--continue-without-input` is
  given (row 27).
- Not needed: GBM, EGL, a render node, atomic KMS, overlay planes, a cursor
  plane (rows 18, 19, 33).
- Biggest open risks, none measured: the CRTC bit index on a lessee (row
  14), whether libseat can give a session to this process (rows 22 and 26),
  and dumb-buffer creation on the lessee fd (row 36).

## Delta for 15.0.2

The pin is tag `15.0.2`, peeled commit `de09947fc128d4c7af3d8e292a1044a812aee954`
(`WESTON_COMMIT` in `scripts/check-agl-weston15-patches.sh`). The note above was
read at 15.0.0 (`c9c305121cfb3427182eaf3761961094b1196b99`). I fetched the
single raw files below at both tags (gitlab.freedesktop.org/wayland/weston,
2026-12-20) and compared them. Every row is **read from source (2026-12-20)**.

| File | Cited in rows | 15.0.0 to 15.0.2 | Result |
|---|---|---|---|
| `frontend/main.c` | 27, 28, 32, 40, 42, 43 | byte-identical | unchanged: all `main.c:` citations apply as written |
| `libweston/backend-drm/kms.c` | 3, 4-8, 12, 38, 47-50 | byte-identical | unchanged |
| `libweston/launcher-libseat.c` | 3, 23-25, 46, 58 | byte-identical | unchanged |
| `libweston/libinput-seat.c` | 25, 27-29, 55 | byte-identical | unchanged |
| `libweston/backend-drm/fb.c` | 34 (`:281`, `:306`, `:316-345`) | changed only from line 404 on (drop of the `is_opaque` argument of the dmabuf and bo helpers) | unchanged for the cited lines; the dumb-buffer path is not touched |
| `libweston/backend-drm/drm.c` | all `drm.c:` citations | 46 more lines; edits only in the writeback code (capture-task destroy listener, `drm_writeback_state_free(c, state)`, `drm_fb_get_from_dmabuf` without `is_opaque`) | see below |

`drm.c` rows. Every cited line has identical text at the new position, so
no cited function changed in content; only the numbers shift:

- **Unchanged** (up to line 718): `drm.c:136`, `:362-380`, `:539`, `:651-671`
  (rows 11, 14, 19, 37).
- **Moved by +21** (old 889 to 3269 becomes 910 to 3290; no cited line sits
  between old 719 and 888 and none between 3270 and 3680). Examples: `drm_output_repaint()`
  `:889` becomes `:910`; `drm_output_start_repaint_loop()` `:994` becomes `:1015`;
  `init_pixman()` `:1347` becomes `:1368`; `create_sprites()` `:1555` becomes `:1576`;
  `drm_output_init_pixman()` `:1893-1948` becomes `:1914-1969`;
  `drm_output_pick_crtc()` area `:2447-2453` becomes `:2468-2474`;
  `drm_backend_create_crtc_list()` `:2541-2558` becomes `:2562-2579`;
  `drm_output_init_planes()` `:2568` becomes `:2589`, its failure `:2577` becomes `:2598`;
  `No available CRTCs` `:2711` becomes `:2732`; `Failed to init output pixman state`
  `:2811-2814` becomes `:2832-2835`; `video modes` `:2841` becomes `:2862`;
  `head ... found` `:3128` becomes `:3149`, `:3269` becomes `:3290`;
  `backlight_init` `:3248` becomes `:3269`.
- **Moved by +46** (old 3681 and later; the writeback hunks add 25 lines above):
  `drm_backend_discover_connectors()` `:3681-3706` becomes `:3727-3752`;
  `disappeared` `:3799-3803` becomes `:3845-3849`; the udev hotplug match
  `:3886-3902` becomes `:3932-3948`; `drmModeGetResources failed`
  `:3941-3945` becomes `:3987-3991`; `weston_launcher_close` `:4073` becomes `:4119`;
  `session_notify` `:4091-4096` becomes `:4137-4142`; `drm_device_is_kms()` `:4149`
  becomes `:4195` (its `weston_launcher_open` `:4162` becomes `:4208`, CRTC/connector/encoder
  test `:4170-4172` becomes `:4216-4218`, fd/id/filename/devnum `:4187-4191` becomes `:4233-4237`);
  `find_primary_gpu()` `:4214` becomes `:4260`, `:4222-4228` becomes `:4268-4274`;
  `open_specific_drm_device()` `:4292` becomes `:4338`, `:4296` becomes `:4342`;
  `initializing drm backend` `:4571` becomes `:4617`; format `:4600-4603` becomes `:4646-4649`;
  `weston_launcher_connect()` `:4611-4614` becomes `:4657-4660`; udev `:4618-4622`
  becomes `:4664-4668`; device lookup `:4627-4635` becomes `:4673-4681`;
  `init_kms_caps()` call `:4637` becomes `:4683`; renderer choice `:4648-4657`
  becomes `:4694-4703`; `weston_setup_vt_switch_bindings` `:4691` becomes `:4737`;
  `drmModeGetResources` `:4693` becomes `:4739`; `failed to create input devices`
  `:4713` becomes `:4759`; faked zpos `:4726` becomes `:4772`; cursor cap `:4730-4731`
  becomes `:4776-4777`; DRM event source `:4735` becomes `:4781`; udev monitor
  `:4738-4752` becomes `:4784-4798`; config defaults `:4852-4856` becomes `:4898-4902`.
- **Changed**: none of the cited functions. The only changed code is in
  the writeback screenshot path, which the note does not cite and the pixman
  output on a lessee fd does not use (**inferred**).

Not reread at 15.0.2: `compositor.c` (row 24, `:9956`), `launcher-util.c` (rows
21, 46), `state-propose.c` (row 19), and `drm-gbm.c` (row 33). Those citations
stay at their 15.0.0 numbers and are **not measured** for 15.0.2. The conclusions
of the note carry over to 15.0.2 for the files compared. Whether the AGL patches
change any of these lines is the job of `scripts/check-agl-weston15-patches.sh`.
