# Patched Weston 15.0.2 on the OK3572-C: what it needs at run time beyond libraries

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read-from-source note for the coming OK3572-C session (plan #474, WP5-07: patched Weston as a
drm-lease-manager lessee on DSI-1, pixman renderer, run from a private prefix). Portability evidence only,
never M1, M2 or M3. No board was touched; nothing was built or run.

Tags: **read from source** (file:line at the pinned tag, read 2026-12-20), **observed 2026-12-20** (only
what `docs/observed/ok3572-c-coexistence-2026-12-20/preflight.md` / `preflight.txt` recorded),
**inferred**, **not measured**. Anything that depends on the board's filesystem is **not measured** unless
the preflight shows it.

## Sources read

| Source | Pin |
|---|---|
| Weston, `https://gitlab.freedesktop.org/wayland/weston`, tag `15.0.2` | `de09947fc128d4c7af3d8e292a1044a812aee954` (the tag pinned in `docs/agl-weston15-lease-build-source.md`), shallow clone in the dependency cache, **unpatched** |
| seatd/libseat 0.9.3, `https://git.sr.ht/~kennylevinsen/seatd` | `daa8196e10b180b8b0caeafa8e5f860eb1bd6706` (the pin of `docs/libseat-aarch64.md`) |

All Weston `file:line` below are the **unpatched 15.0.2** tree. The three AGL patches touch
`frontend/main.c`, `frontend/meson.build`, `libweston/backend-drm/drm.c`, `libweston/compositor.c`,
`include/libweston/backend-drm.h`, `meson_options.txt` and add `frontend/drm-lease.[ch]`
(`docs/agl-weston15-lease-build-source.md` section 3), so line numbers in those files shift by a few
lines in the patched tree. Nothing below was found in a file whose logic the patches change, except where
said (item 3, the DRM device open).

## 1. Finding modules in a prefix at another path

Read from source:

- Configured paths are baked in at build time: `meson.build:31-38` computes `dir_bin`, `dir_data`,
  `dir_lib`, `dir_libexec`, `dir_module_weston = dir_lib/weston` and
  `dir_module_libweston = dir_lib/libweston-15`; `meson.build:136-140` puts them into `config.h` as
  `BINDIR`, `DATADIR`, `LIBEXECDIR`, `MODULEDIR` (the shell and `wet_module_init` modules, e.g.
  `kiosk-shell.so`) and `LIBWESTON_MODULEDIR` (backends, `drm-backend.so`). The prefix is the build's
  `--prefix`; there is no run-time prefix variable.
- Module load: `weston_load_module()` (`libweston/compositor.c:10442-10484`). A name that does not start
  with `/` is first looked up in the module map (`:10453`), and only if that gives nothing becomes
  `"<module_dir>/<name>"` (`:10455-10456`). An absolute name is used as is (`:10458-10459`). The module is
  `dlopen`ed with `RTLD_NOW | RTLD_GLOBAL` (`:10473`); the log says `Loading module '<path>'` (`:10471`) and
  `Failed to load module: <dlerror>` (`:10475`).
- **`WESTON_MODULE_MAP`** (`libweston/compositor.c:10380-10425`): environment variable, entries
  `name=path` separated by `;`, "whitespace is significant". The lookup compares the whole `name`
  followed by `=`, so a name `drm-backend.so` is matched by the entry `drm-backend.so=<path>`.
  A path that does not fit the buffer (`PATH_MAX`) returns 0 and silently falls back to the baked
  directory (`:10413-10414`).
- The backend module name is `drm-backend.so` (`libweston/compositor.c:10626`, loaded at `:10661-10663`
  with `LIBWESTON_MODULEDIR`). The shell name is built as `<shell>-shell.so` unless it already contains
  `-shell.so` (`frontend/main.c:1010-1014`) and loaded with `MODULEDIR` (`:1017`); so `--shell=kiosk` loads
  `kiosk-shell.so`. The kiosk shell is built as `kiosk-shell` with `name_prefix: ''`, installed into
  `dir_module_weston` (`kiosk-shell/meson.build:14-21`), `install_rpath: '$ORIGIN'`.
- Other helpers use the same map: `wet_get_binary_path()` (`frontend/main.c:1028-1044`) is
  `WESTON_MODULE_MAP` first, then `BINDIR`/`LIBEXECDIR`. The kiosk shell does not call it (a grep of
  `kiosk-shell/kiosk-shell.c` for `libexec`/`bindir`/`spawn` found nothing), so no helper client such as
  `weston-keyboard` is started by it.
- **Shared libraries are a different problem from modules.** The `weston` executable has
  `install_rpath: dir_module_weston` (`frontend/meson.build:49`), i.e. the *configured* directory, and
  loads `libexec_weston.so` from there (`:28-37`, `install_dir: dir_module_weston`). That rpath does not
  follow a relocated prefix.

Inferred (not run, glibc/ld.so behaviour, not read here):

- At the relocated path `libexec_weston.so.0` and `libweston-15.so.0` are found only through
  `LD_LIBRARY_PATH` (or an `$ORIGIN`-style rpath set at build time). `drm-backend.so` and
  `kiosk-shell.so` have no rpath of the configured directory except `$ORIGIN` for the kiosk shell, but
  their `libweston-15.so` dependency is already loaded when they are `dlopen`ed, so the already-loaded
  soname satisfies it.
- Whether the build item set an rpath or a prefix that equals the run path is the build script's affair
  (`scripts/build-weston-lease-aarch64.sh`, not read or edited in this item); the session agent must read
  the build's `Loading module` lines (below) to see which path was really used.
- Safest set for a private prefix `$P`: `LD_LIBRARY_PATH=$P/lib:$P/lib/weston:$P/lib/libweston-15`, plus
  `WESTON_MODULE_MAP='drm-backend.so=$P/lib/libweston-15/drm-backend.so;kiosk-shell.so=$P/lib/weston/kiosk-shell.so'`
  (with `$P` expanded; no stray whitespace, `;` separator). The map is a belt: if the build prefix already
  equals `$P` both are redundant. The multiarch libdir name (`lib` vs `lib/aarch64-linux-gnu`) depends on
  the build's `--libdir`: **not measured** for this build.
- Check on the board (read the log, not guess): `Loading module '...'` must show paths under `$P`.

## 2. XDG_RUNTIME_DIR and the socket name

Read from source:

- Weston does not read `XDG_RUNTIME_DIR` itself to build the socket path; libwayland's
  `wl_display_add_socket()` does (`frontend/main.c:963` and `:977` call it; libwayland itself was **not
  read**, so "the socket is `$XDG_RUNTIME_DIR/<name>`" is inferred from the documented libwayland
  behaviour). Weston reads `XDG_RUNTIME_DIR` only to explain a failure: `verify_xdg_runtime_dir()`
  (`frontend/main.c:651-678`) is called only when `wl_display_add_socket` with an explicit non-absolute
  `--socket` name fails (`:963-966`). It then exits with `fatal: environment variable XDG_RUNTIME_DIR is
  not set` (`:634`, `:655-659`) when unset, or `... is set to "<dir>", which is not a directory` (`:637`,
  `:661-665`). A directory that is not mode 0700 or not owned by the user only warns (`:641`, `:667-676`).
- Socket name: with no `--socket`, Weston tries `wayland-1` to `wayland-32` in turn, takes the first free
  one and sets `WAYLAND_DISPLAY` in its own environment (`frontend/main.c:975-981`, `sprintf(name_candidate,
  "wayland-%d", i)`). **Not `wayland-0`.** With `--socket=NAME` (`-S`, option at `:5341`) it uses `NAME`
  and sets `WAYLAND_DISPLAY=NAME` (`:963-972`). An absolute `--socket` path skips the XDG check.
- `weston_choose_default_backend()` (`frontend/main.c:1250-1262`) picks the `wayland` backend when
  `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` is set and `x11` when `DISPLAY` is set, and only otherwise the
  native one. It runs only when neither `--backend` nor `[core] backend` is given (`:5487-5495`), and the
  repository's ini sets `backend=drm`, so this is a guard, not a need. A hand-started session from `ssh`
  should still `unset WAYLAND_DISPLAY WAYLAND_SOCKET DISPLAY`.
- A client started from another shell must get the same `XDG_RUNTIME_DIR` **and** the socket name
  (`WAYLAND_DISPLAY`), because Weston's `setenv` only reaches its own children (inferred from `setenv`
  semantics).

Observed 2026-12-20: the factory `S49weston` runs `. /etc/profile; mkdir -p $XDG_RUNTIME_DIR; chmod 0700
$XDG_RUNTIME_DIR` and then `/usr/bin/weston` (`preflight.txt:215-240`); the value of `XDG_RUNTIME_DIR`
comes from `/etc/profile.d/weston.sh`, whose text was **not** captured (not measured). The 2026-12-20
coexistence session used its own `XDG_RUNTIME_DIR=<workdir>/xdg` for a hand-started Weston
(`docs/observed/ok3572-c-coexistence-2026-12-20.md`, rows "On the board" and "Hand-started Weston").

Needed: a private directory the session user owns, `mkdir -p`, `chmod 0700`, on a filesystem that allows
Unix sockets (a `tmpfs` or an ordinary directory; the board's `/tmp` type is **not measured**). Use a fixed
`--socket=wayland-dsi` in the session so the client and the log name the same socket (a decision, not a
need).

## 3. libseat: builtin backend, `seatd-launch`, and root

Read from source (libseat 0.9.3 `daa8196e…`):

- Weston 15.0.2 always opens a seat: `drm_backend_create` calls `weston_launcher_connect(compositor,
  seat_id, true)` (`libweston/backend-drm/drm.c:4657`; `seat_id` is `default_seat`, overridden by
  `XDG_SEAT` at `:4610-4612` and by `--seat` at `:4614-4615`). The only launcher is libseat
  (`libweston/launcher-libseat.c`; `seat_open` calls `libseat_open_seat` at `:249`). On failure it logs
  `libseat: could not open seat` (`:251`) and the backend fails. On success `libseat: session control
  granted` (`:270`).
- Backend selection, `libseat/libseat.c:45-66`: `LIBSEAT_BACKEND=<name>` forces one of `seatd`, `logind`,
  `builtin`, `noop` (only those compiled in); an unknown name gives `No backend matched name` and
  `EINVAL`. With no variable it probes in the order seatd, logind, builtin and **skips `noop`**
  (`libseat/libseat.c:60-71`). The meson option `libseat-builtin` defaults to **disabled** (`meson_options.txt:3` of seatd); the
  repository's build enables it (`docs/libseat-aarch64.md`, "Build").
- **Builtin backend** (`libseat/backend/seatd.c:677-725`, `builtin_open_seat`): `socketpair` then `fork`;
  the child runs an embedded seatd server (`server_init`, `server_add_client`) in the same executable;
  the parent is the client. So no daemon, no socket file and no `seatd-launch`; **`seatd-launch`
  is not needed** for it (`seatd-launch` starts the separate `seatd` and sets `SEATD_SOCK`; the client
  reads `SEATD_SOCK`, default `SEATD_DEFAULTPATH`, `libseat/backend/seatd.c:55-57`).
- Builtin server defaults: the seat is `seat0` and **VT-bound** unless the environment has
  `SEATD_VTBOUND=0` (`seatd/server.c:42-45`). A VT-bound seat needs `/dev/tty0` to be openable and a
  readable current VT: `seat_update_vt` -> `terminal_open(0)` -> `open("/dev/tty0", O_RDWR | O_NOCTTY)`
  (`seatd/seat.c:68-75`, `common/terminal.c:135-140`, `:154-166`), and `seat_add_client` refuses the client
  with `Could not determine VT for client` (`EINVAL`) if the VT state cannot be read
  (`seatd/seat.c:212-217`). When it opens the client it also puts the VT in graphics mode with keyboard off
  (`vt_open`, `seatd/seat.c:77-87`, called at `:556`) and restores it on close (`vt_close`, `:91-99`).
  `SEATD_VTBOUND=0` avoids all of that (a non-VT-bound seat takes the first client, `seatd/seat.c:231-240`).
- Device opens through the seat: `seat_open_device` accepts only `/dev/input/event*`, `/dev/dri/*`
  (`common/drm.c:26`), wscons and hidraw paths (`seatd/seat.c:346-359`), opens them
  `O_RDWR | O_NOCTTY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK` (`:376`) and, for a DRM node, calls
  `drm_set_master` (`:391-394`; a failure is only logged). The seat server runs in the Weston
  process tree with Weston's uid, so it needs ordinary permission to open the node; **there is no
  privilege drop and no group check in the builtin server** (grep of `seatd/` found no `getgrnam`
  or credential test for the builtin pair; `seatd/seatd.c` has its own socket-permission logic for the
  separate server only — the builtin pair is a `socketpair`). **Inferred**: running as root suffices
  (root can open `/dev/input/event*` and `/dev/tty0`; kernel permission, not libseat, decides).
- `LIBSEAT_BACKEND=noop` (`libseat/backend/noop.c`, `docs/agl-weston15-lease-build-source.md` section 3):
  opens the path directly, reports the seat enabled at once, needs no tty and no seatd. This is what
  `scripts/ok3572-weston-lease-README.md` uses for the command line (read there, not edited here).
- Does the lessee need a seat at all for DRM? With the AGL patch the DRM device comes from the lease fd
  (`docs/weston15-drm-backend-lease-fd-source.md`; `docs/agl-weston15-lease-build-source.md` section 3),
  so the seat is used for the launcher connection and for input devices (`libinput-seat.c`). Because the
  card is not opened through the seat, `drm_set_master` is not called by seatd on `card0`, **inferred**
  from the patched `drm_backend_create` taking `import_drm_device_fd()` instead of `weston_launcher_open`
  for the card.
- Input: `libinput_udev_assign_seat(..., seat_id)` (`libweston/libinput-seat.c:375`). With no device found
  and `require_input` cleared the backend continues (`:308-311`). Clear it with `--continue-without-input`
  (`frontend/main.c:4221`) or `[core] require-input=false` (read in `docs/agl-weston15-lease-build-source.md`
  section 3 at `main.c:5539`). The udev seat property `ID_SEAT` decides which devices belong to `seat0`
  (hint in the log text at `:321`); a missing udev database leaving devices unassigned is **inferred** and
  **not measured**.

What this means on the board (all **not measured**, depends on its filesystem and kernel): whether
`/dev/tty0` exists and is openable by root; whether `/dev/input/event*` exist; whether the leased session
is on a VT that something else (the console getty) also uses. Order of preference for the session:
(a) `LIBSEAT_BACKEND=noop` (nothing to set up, as in the README), (b) `LIBSEAT_BACKEND=builtin` with
`SEATD_VTBOUND=0`, (c) `builtin` with the default VT binding only if `/dev/tty0` is there. Running as
root: **inferred sufficient** for (a) and (b); for (c) also needs a readable VT state (`VT_GETSTATE` on
`/dev/tty0`, kernel config `CONFIG_VT`, **not measured**).

## 4. xkbcommon keymap and data paths

Read from source (Weston):

- At start `weston_compositor_set_xkb_rule_names()` (`libweston/input.c:3953-3974`, called from
  `frontend/main.c:1202`) creates the context with `xkb_context_new(XKB_CONTEXT_NO_FLAGS)` (`:3957`) and
  fills `rules=evdev`, `model=pc105`, `layout=us` when the `[keyboard]` keys are absent
  (`:3966-3971`; keys `keymap_rules/model/layout/variant/options` at `frontend/main.c:1190-1200`).
  A context creation failure is `failed to create XKB context` and aborts (`:3958-3960`).
- **The keymap is compiled lazily, only when a keyboard exists**: `weston_seat_init_keyboard()`
  (`libweston/input.c:4114`) -> `weston_compositor_build_global_keymap()` (`:4070-4098`,
  `xkb_keymap_new_from_names` at `:4077`, error text `failed to compile global XKB keymap` + the tried
  names at `:4081-4086`). It is called from `libweston/libinput-device.c:1029` for a libinput device with
  `LIBINPUT_DEVICE_CAP_KEYBOARD`; a failure there returns NULL for the device (`:1029-1031`), i.e. that
  input device is dropped.
- Nothing else in `libweston/` or `frontend/` compiles a keymap at start (grep of `xkb_keymap_new_from_*`:
  only `input.c:4077`). The kiosk shell does not create a keyboard.

Inferred (libxkbcommon behaviour, **not read in this item**):

- `xkb_context_new` with no flags adds default include paths: `$XKB_CONFIG_ROOT` (if set), else the
  compile-time root `<datadir>/X11/xkb` of *the libxkbcommon build on the board*, plus per-user
  `$XDG_CONFIG_HOME/xkb`, `$HOME/.xkb` and `/etc/xkb`. `xkb_keymap_new_from_names` with rules `evdev`
  needs `rules/evdev`, then `keycodes/evdev`, `types/*`, `compat/*`, `symbols/pc` and `symbols/us`
  (pc105 model + us layout) from an xkeyboard-config tree. If none of it is found the compile fails and
  Weston logs the message above.
- Whether the board has `xkeyboard-config`: **not measured**. Observed 2026-12-20: only that
  `libxkbcommon.so.0` is linked by the factory Weston (`preflight.txt:545`); no `/usr/share/X11/xkb` listing
  was taken. The factory Weston showed `weston-keyboard` among its processes (`preflight.md`, row "Weston
  processes"), which is a hint for a working keyboard path on the factory image only, not a proof of the
  data directory.

How to get past a missing keymap, in the order of least change (decision: read-from-source reasoning; the
first needs no board file at all):

1. `--continue-without-input` (or `[core] require-input=false`) and **no keyboard device** reachable by
   the seat: no keymap is ever compiled (the path above). With `LIBSEAT_BACKEND=noop` Weston still scans
   `/dev/input` through libinput/udev, so a USB keyboard present on the board could still trigger the
   compile (inferred; **not measured**: which input devices the board has).
2. If a keyboard device is dropped because its keymap failed, Weston continues without it
   (`libinput-device.c:1029-1031`, plus `require_input=false`): **inferred**, not seen to run.
3. Carry a keymap tree in the prefix: `XKB_CONFIG_ROOT=$P/share/X11/xkb` with a copy of the
   xkeyboard-config files named above (host-side copy from a Debian/Ubuntu `xkb-data` package; a data
   copy of a few hundred KB; no build). Required **only** if (1) is not enough. The set of files that a
   `pc105`/`us` compile really opens is **not measured** (it should be tested on the host with
   `xkbcli compile-keymap --rmlvo` if that tool is present, **not run**).

## 5. Which client gives a visible DSI-1 picture

Read from source:

- **Kiosk background colour only** (no client): `kiosk_shell_output_recreate_background()`
  (`kiosk-shell/kiosk-shell.c:683-728`) creates one full-output opaque curtain per output
  (`curtain_params.a = 1.0`, `:710`), colour from `weston.ini` `[shell] background-color` (`:699-702`),
  default `0x00000000` = **black** (`:690`, `:702`). The value must be exactly `0` or 8 or 10 hex digits,
  e.g. `0xffff0000`, parsed with `strtoul(.., 16)` (`shared/config-parser.c:232-266`; alpha byte is ignored
  by the shell, which forces `a = 1.0`). So `[shell] background-color=0xff0000ff` paints a coloured
  DSI-1 with **no client at all**. That proves "the lessee scans out something", not that a client
  surface composites.
- **`weston-simple-shm`** (`clients/simple-shm.c`; built with `-Dsimple-clients=shm`, listed in
  `clients/meson.build:158`): needs only `wl_compositor`, `wl_shm` and `xdg_wm_base` (binds at
  `:758-769`, `assert(0)` without `wm_base`, `:456`) — no cairo, no font, no cursor, no keyboard.
  It creates a 256x256 xdg toplevel (`:430-453`, `create_window(display, 256, 256)` at `:959`),
  default format XRGB8888 (`:953-955`), paints an animated ring (`paint_pixels`, `:522-560`) and redraws
  every frame callback (`:700-720`). The kiosk shell makes the toplevel fullscreen on its output
  (`kiosk_shell_surface_set_fullscreen`, `kiosk-shell.c:301-309`, applied at `:426`, `:850`), so on
  a 1024x600 DSI-1 the picture is scaled/padded per the client's own configure handling (what exactly
  `simple-shm` draws at 1024x600 was not read; the animation is the visible proof). **This is the
  recommended picture client.**
- **`weston-terminal`** (`clients/meson.build:338-341`, option `-Dtools=['terminal']`): needs
  `dep_toytoolkit` (`clients/window.c`: cairo, wayland-cursor, the `frame.c` PNG decoration images), a
  font (`cairo_select_font_face` with `[terminal] font`, default family `monospace`,
  `clients/terminal.c:3163`, `:2989-2999`), and a shell (`execl(path, ...)`, `:3107`). It needs more than
  the repository's minimal build option string offers (`-Dtools=[]` in
  `docs/agl-weston15-lease-build-source.md` section 4), so it is **not** a candidate unless the build
  item adds it. Not recommended.
- Whether the factory userland also ships `weston-simple-shm` at `/usr/bin`: **not measured** (the
  factory build is 14.0.2, ABI-incompatible with the 15 prefix anyway; use the prefix's own binary).

Client environment: `XDG_RUNTIME_DIR` as in item 2, `WAYLAND_DISPLAY=<socket name>`; no `DISPLAY`. Start it
after the log shows the output enabled, **inferred** to avoid a race on the first frame. Stop it with
`kill`/`SIGINT` (simple-shm handles `SIGINT`, `:966`).

## 6. Fonts, cursor theme, data dirs

Read from source:

- **Compositor with kiosk shell, no client**: no font and no cursor theme is read by `weston` or
  `kiosk-shell.so` (grep of `kiosk-shell/` and the kiosk path in `frontend/` for `font`, `cursor`,
  `wl_cursor`: nothing). `WESTON_DATA_DIR` / `$DATADIR/weston` is read by `file_name_with_datadir()`
  (`shared/file-util.c:131-148`), whose callers (grep) are the X11 backend icon
  (`libweston/backend-x11/x11.c:1093`), `desktop-shell` client images (`clients/desktop-shell.c:861,1564`),
  the ivi client images, and the toolkit decoration PNGs in `shared/frame.c:361-409`. None is used by the
  DRM backend, the kiosk shell or `weston-simple-shm` (the latter does not link the toolkit,
  `clients/meson.build:158`). So the minimal build session needs **no data dir** (read from source).
- `create_cursors()` (`clients/window.c:1352-1395`): toolkit clients (`weston-terminal` and friends)
  call `wl_cursor_theme_load(theme, size, shm)`; on a missing theme it prints
  `could not load theme '...'` and continues without cursors (`:1379-1382`), env `XCURSOR_THEME`,
  `XCURSOR_SIZE`, or `weston.ini [shell] cursor-theme/cursor-size`. Not a blocker, and not used by
  `weston-simple-shm` (simple-shm has no `wl_cursor_theme_load`; grep of the file).
- `weston.ini` lookup (`shared/config-parser.c:68-117`): absolute `--config=<path>` is opened directly; a
  relative name is searched in `$XDG_CONFIG_HOME`, `$HOME/.config`, then each `$XDG_CONFIG_DIRS`
  (default `/etc/xdg`) `/weston/`. An explicit `--config` that cannot be read is fatal (`frontend/main.c:
  1289-1295`); `--no-config` skips it (`:5351`). **The factory `/etc/xdg/weston/weston.ini` exists on the
  board** (observed 2026-12-20, `preflight.md` row "weston.ini"), so a session that does not pass
  `--config` would silently read the factory file (mirror mode etc.). Always pass `--config=<abs path>`.
  Weston then also exports `WESTON_CONFIG_FILE` for its children (`:1284`; clients read it at
  `window.c:1366`).
- Fonts for a terminal client: `fontconfig` is `required: false` (`docs/agl-weston15-lease-build-source.md`
  section 4); the board's font files are **not measured** (`/tmp/fontconfig` existed on the board,
  observed 2026-12-20, `…coexistence-2026-12-20.md` row "/tmp before": that is a cache dir, not a font
  list).

Conclusion for the prefix (read from source): for kiosk shell + `weston-simple-shm`, the prefix carries
the executables, `libexec_weston`, `libweston-15`, the two modules, `libdlmclient`, `libseat` (when not
`noop`-only static) and nothing else: **no font, cursor theme or data directory**. Keymap data only if
item 4 route 3 is taken.

## Ordered environment and command block for the session agent

Everything below runs on the leased board, **after** the daemon has the leases. Variables in `<>` are the
session's own. This block is a proposal read from source; **no line was run**. Anything marked "(nm)" is
**not measured** (board filesystem or kernel). It does not replace the repository's runbook and
`scripts/ok3572-weston-lease-README.md` command line; if they differ, the runbook decides and the
difference goes in the session page.

```sh
# 0. Prefix and work dir (all paths private; nothing outside them is edited)
P=<prefix on the board>                # the unpacked private prefix
W=<workdir on the board>               # mktemp -d result
mkdir -p "$W/xdg" && chmod 0700 "$W/xdg"            # item 2; owner must be the user that runs weston

# 1. Sanity (no change): libs resolvable? loader and libc present (nm)
/lib/libc.so.6 | head -1                              # prints the glibc version (nm, docs/libseat-aarch64.md)
LD_LIBRARY_PATH=$P/lib:$P/lib/weston:$P/lib/libweston-15 \
  "$P/bin/weston" --version                           # item 1; must print weston 15.0.2

# 2. Stop the factory Weston only now (S49weston is stop = killall weston, preflight)
/etc/init.d/S49weston stop
# ... start drm-lease-manager with its two leases (dlm-lease-config, runbook), then:

# 3. Clean environment for the lessee
unset WAYLAND_DISPLAY WAYLAND_SOCKET WESTON_DRM_MIRROR WESTON_DRM_KEEP_RATIO
export XDG_RUNTIME_DIR="$W/xdg"
export LD_LIBRARY_PATH="$P/lib:$P/lib/weston:$P/lib/libweston-15${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export WESTON_MODULE_MAP="drm-backend.so=$P/lib/libweston-15/drm-backend.so;kiosk-shell.so=$P/lib/weston/kiosk-shell.so"
export DLM_RUNTIME_PATH="$W/dlm"                      # same value the daemon was started with
export LIBSEAT_BACKEND=noop                           # item 3 (a); fallback: LIBSEAT_BACKEND=builtin SEATD_VTBOUND=0

# 4. weston.ini: copy scripts/ok3572-weston-lease.ini to $W/weston-lease.ini, add for the picture:
#      [shell]
#      background-color=0xff0000ff      # item 5; blue, only if no client is wanted
#      [keyboard] stays absent; keymap not compiled without a keyboard device (item 4)

# 5. Start the patched Weston as lessee (lease name from the daemon TOML)
"$P/bin/weston" --config="$W/weston-lease.ini" --drm-lease=<dsi lease name> \
  --renderer=pixman --shell=kiosk --continue-without-input --socket=wayland-dsi \
  --log="$W/weston.log" &
# 6. Check the log before trusting it:
#    'Loading module' paths under $P; 'libseat: session control granted';
#    'using imported DRM device fd'  (and no 'Could not get DRM lease');
#    "Output 'DSI-1' enabled"; any 'failed to compile global XKB keymap' (item 4)
# 7. Picture client (item 5), same socket
WAYLAND_DISPLAY=wayland-dsi "$P/bin/weston-simple-shm" &
# 8. ... harness on HDMI-A-1 on its own lease, KVM judging, summary (the runbook), then:
kill %1 %2 2>/dev/null; wait                           # client, then Weston
# kill the daemon, remove "$W" and "$P" from the board, then:
/etc/init.d/S49weston start
```

Caveats for the block (all from the above): `--log=` is an option of 15.0.2 (`frontend/main.c:5348`, `log` option;
whether the log file is created by Weston or must pre-exist was not read: **not measured**); the lease name
is the `name` of the daemon's `[[lease]]`; the AGL defect of an uninitialised `drm_fd`
(`docs/agl-weston15-lease-build-source.md` section 3) means the daemon must be running before step 5.
The board state after the restore (Weston running over `ssh`) is the session's to record; this note does not
cover it.

## What was not done, and open points

- Nothing was built or run; **no board access**; no file other than this note was changed.
- Not read: libwayland (socket path), libxkbcommon (include paths, files needed), libinput, the board's
  `/etc/profile.d/weston.sh`, `/usr/share/X11/xkb` on the board, the build script's rpath/libdir choice.
- Points that only the board can settle (**not measured**): glibc version, `/dev/tty0`, input devices,
  `xkeyboard-config`, the board's `/tmp` file system type, libseat noop vs builtin success.
- Report for the planner: the session README (`scripts/ok3572-weston-lease-README.md`) and the runbook
  already choose `LIBSEAT_BACKEND=noop`; this note agrees with `noop` first and `builtin` with
  `SEATD_VTBOUND=0` second, and adds three things they may not carry: `WESTON_MODULE_MAP` / `LD_LIBRARY_PATH`
  for a relocated prefix, `--socket=` instead of the `wayland-1` default, and `[shell] background-color`
  as a client-free picture. `weston-simple-shm` is the proposed client; `weston-terminal` needs build options
  that the minimal option string removes.
