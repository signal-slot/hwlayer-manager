# Weston 15.0.x with the AGL drm-lease patches: tag, build needs, and the OK3572-C userland

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date: 2026-12-20. Desk work on the host, no board, nothing built for aarch64. Part of WP5-07
(portability evidence only; it counts toward no milestone: not M1, M2 or M3). It feeds the build item
that follows (cross-build Weston plus `libdlmclient` into a private prefix).

Tags: **read from source (2026-12-20)**, **observed 2026-12-20** (only where the 2026-12-20 preflight
is quoted), **inferred**, **not measured**. The board side is
`docs/observed/ok3572-c-coexistence-2026-12-20/preflight.md`
(rows are named by their "Fact" column) and its raw
`preflight.txt` (sections are named by their
`===` headers). Earlier notes: `docs/weston-14.0.2-lease-client-source.md`,
`docs/agl-drm-lease-patches-source.md`, `docs/agl-weston-version-source.md`,
`docs/agl-compositor-lease-source.md`, `docs/dlm-aarch64.md`, `docs/buildroot-weston-lease-source.md`.

## 1. Sources and pins

All read from source (2026-12-20); nothing was fetched into the repository.

| Item | Value |
|---|---|
| meta-agl (AGL Gerrit `AGL/meta-agl`) | `3cb893411904a7fe1ff27e9c76011c8210f012ce`, "agl-compositor: Update SRCREV", author date 2026-11-25. Resolved from the 12-hex prefix in a clone; the object exists |
| Layer `meta-agl-drm-lease` | `LAYERSERIES_COMPAT_agl-drm-lease = "wrynose"`, `LAYERDEPENDS = "core"` (`conf/layer.conf`) |
| Weston bbappend | `meta-agl-drm-lease/recipes-graphics/weston/weston_15.0.%.bbappend` (requires `weston_agl-drm-lease.inc` when `AGL_FEATURES` has `agl-drm-lease`) |
| What the `.inc` does | `SRC_URI:append` of three patches; `PACKAGECONFIG[drm-lease] = "-Ddrm-lease=true,-Ddrm-lease=false,drm-lease-manager"`; `PACKAGECONFIG:append = " drm-lease"` |
| Weston upstream (`https://gitlab.freedesktop.org/wayland/weston`) tags 15.0.x | `15.0.0` = `c9c305121cfb3427182eaf3761961094b1196b99` (2026-02-19), `15.0.1` = `a4939fd123f509766e60b2d310d801b215c9822d`, `15.0.2` = `de09947fc128d4c7af3d8e292a1044a812aee954` (2026-11-02). Tags `15.0.91`, `15.0.92`, `15.0.93` (`06783643c38e59083fea66216ea451661e9680e1`, `9fa40e3431d850b470c9bb8203127c46df23d0bf`, `f970a16dc84e49a9367001754bc94d4abb24387f`) are pre-releases of the next major (their `meson.build` says `15.0.91`..`15.0.93`), not 15.0.x point releases |
| drm-lease-manager pin in the layer | `drm-lease-manager_git.bb`: `SRCREV = "e9cd6b5c03f707709310b0ab91e9b9da41c296e5"` (2026-03-30), `PV = "0.2+git${SRCPV}"`, `DEPENDS = "libdrm libcheck fff tomlc99"` |

**There is no single tag in meta-agl.** Read from source (2026-12-20): the bbappend is named with the
wildcard `weston_15.0.%`; meta-agl at this commit carries no Weston recipe, no `PV`, no `SRCREV` and no
`PREFERRED_VERSION_weston` for Weston 15 (searched `*.inc`, `*.conf`, `*.bb*`). The exact point release
comes from the OE-core / meta-openembedded revision in the AGL manifest, which is outside meta-agl and
was **not read**. So "the recipe's PV/SRCREV is the source of truth" cannot name a tag; the bbappend only
fixes the series `15.0.x`. The tag below is therefore chosen by the apply test (section 2) and by being
the newest 15.0.x (inferred; not proven to be what AGL builds). The AGL core layer's own Weston bbappend
for the same series (`meta-agl-core/.../weston_15.%.bbappend`, `weston_15_aglcore.inc`) adds two more
patches (`0001-clients-Handle-missing-pointer_surface-...`, `0001-compositor-Allow-occluded-surfaces-...`)
and package splits; they are not drm-lease patches and were **not** apply-tested.

**drm-lease-manager pin versus the repository's pin.** Read from source (2026-12-20):
`scripts/build-dlm-aarch64.sh` pins `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`. The layer's `SRCREV`
`e9cd6b5c...` is an ancestor of it, and the only commit in between is `68c4875` "Add DRM Lease Manager
Configuration Guide" (2026-08-28), which changes `doc/configuration-guide.md` only (146 inserted lines,
nothing under `libdlmclient/`). So the repository's pin is source-identical to the layer's for the client
library and the daemon.

## 2. Patch apply results

Method (read from source, 2026-12-20): `git apply --check` of each patch alone on a clean worktree of
the tag, then (for `15.0.0`, `15.0.1`, `15.0.2`) a real `git apply` of the three in the recipe's order
(0001-backend-drm, 0002-Add-DRM-lease-support, 0001-compositor). Patch files taken from meta-agl
`3cb893411904a7fe1ff27e9c76011c8210f012ce`, directory `meta-agl-drm-lease/recipes-graphics/weston/weston/`.
No fuzz or offsets are possible with `git apply`; "ok" is exact.

| Patch | 15.0.0 | 15.0.1 | 15.0.2 | 15.0.91 / .92 / .93 (next-major pre-releases) |
|---|---|---|---|---|
| `0001-backend-drm-Add-method-to-import-DRM-fd.patch` | ok | ok | ok | **fails** (`include/libweston/backend-drm.h:266`, `libweston/backend-drm/drm.c:4141`) |
| `0002-Add-DRM-lease-support.patch` | ok | ok | ok | **fails** (`frontend/main.c:753`, `meson_options.txt:112`) |
| `0001-compositor-do-not-request-repaint-in-output_enable.patch` | ok | ok | ok | ok |
| series in recipe order | ok | ok | ok | not applicable |

- Read from source (2026-12-20): one warning only, "trailing whitespace" at line 130 of patch 0001
  (`drm_device_is_kms(struct drm_backend *b, struct drm_device *device, `); harmless.
- Read from source (2026-12-20): the failures on `15.0.9x` are in files `main.c`/`drm.c`/`backend-drm.h`
  /`meson_options.txt` that changed after the 15.0 branch, which fits the layer series `weston_15.0.%`
  (inferred reason; the failing hunks were not analysed further).
- Contrast with the earlier finding (`docs/weston-14.0.2-lease-client-source.md`): the same patches fail on
  14.0.2; they are written for the 15.0 series (this table is the positive confirmation, read from source).

**Tag to use: `15.0.2`, `de09947fc128d4c7af3d8e292a1044a812aee954`** (inferred choice: newest 15.0.x,
all three patches apply; `15.0.0` and `15.0.1` also apply if a version closer to what AGL would build is
wanted).

## 3. What the patches change (read from source, 2026-12-20, applied to 15.0.2)

Files touched: `frontend/main.c`, `frontend/meson.build`, `include/libweston/backend-drm.h`,
`libweston/backend-drm/drm.c`, `libweston/compositor.c`, `meson_options.txt`, plus new
`frontend/drm-lease.c` and `frontend/drm-lease.h`.

- Meson: new option `drm-lease` (boolean, default false). When true, `frontend/meson.build` adds
  `dependency('libdlmclient')` to the frontend deps, compiles `drm-lease.c` and sets
  `BUILD_DRM_LEASE_CLIENT`. The header is included as `<dlmclient.h>`; the pkg-config file of the
  drm-lease-manager tree (`name: 'libdlmclient'`, `subdirs: ['libdlmclient']`) supplies the include
  directory.
- API used (`frontend/drm-lease.c`): `dlm_get_lease(name)`, `dlm_lease_fd(lease)`, `dlm_release_lease(lease)`.
  These three exist in the pinned `libdlmclient` (`docs/dlm-client-api-source.md`).
- Command line: new `--drm-lease=<lease name>` (for example `card0-HDMI-A-1`; the daemon names leases
  `card0-<connector>`), shown in `--help` only when built with the option.
- Backend: new `int device_fd` in `struct weston_drm_backend_config` (default -1 in
  `config_init_to_defaults`); `drm_backend_create` takes `import_drm_device_fd()` when `device_fd > 0`,
  else the old `--drm-device` / heuristics path.
- **Answer: does Weston as a dlm lessee open `/dev/dri/card0`?** Read from source: no. With
  `device_fd > 0` the DRM backend does not call `weston_launcher_open` for the card; it `fstat`s the
  leased fd (must be a character device), builds a udev device with `udev_device_new_from_devnum` from
  `st_rdev`, and runs `drmModeGetResources` on the leased fd. The path `drm_device_is_kms` (which opens
  the card by name through the launcher) is only used for the non-fd route. Two inferred caveats: the
  lease fd is a character device with the card's `st_rdev` (the AGL design relies on it; not tested
  here), and the udev lookup needs `/sys` but not a running udevd (udev properties would be missing;
  not measured).
- **Answer: is a seat needed?** Read from source: yes for the build and at run time, even with a leased
  fd. In 15.0.2 `libweston/launcher-util.c` lists exactly one launcher, `launcher_libseat_iface` (the
  "direct" launcher that the board's Weston 14.0.2 logged, observed 2026-12-20 in preflight row "How
  Weston opens the card", no longer exists). `drm_backend_create` calls `weston_launcher_connect(...)`
  unconditionally and fails when it returns NULL; the same launcher opens `/dev/input/event*` for libinput.
  `libseat >= 0.4` is a hard `dependency()` in `libweston/meson.build` when `backend-drm` is on.
  The `sync_drm` argument is not used by the libseat launcher, and no `drmSetMaster`/`drmDropMaster` call
  exists in `libweston/` (grepped), so the lessee does not touch DRM master itself.
- **Answer: seat without seatd, input without devices.** Read from source (libseat 0.9.3 at
  `92b1617c50f710699b3a6db6b0cd8197bf3f62ca`, `libseat/libseat.c`, `libseat/backend/noop.c`): libseat always
  compiles a `noop` backend; it is selected only by the environment variable `LIBSEAT_BACKEND=noop`
  (automatic probing skips it). The noop backend opens the device path directly with `open()` and
  reports the seat enabled at once, so no seatd or logind is needed. At least one real backend must be
  compiled in (`#error` otherwise), so libseat is built with the seatd *client* backend
  (`-Dlibseat-seatd=enabled`) and the server off (`-Dserver=disabled`; option names read from
  `meson_options.txt`, the combination was **not configured**). Input: `--continue-without-input` exists in
  15.0.2 (`frontend/main.c:762`, `4224`, `4253`; it clears `require_input`); `libinput-seat.c:308`
  tolerates zero devices only then. `weston.ini` `[core] require-input=false` has the same effect
  (`main.c:5539`). So Weston can run with no input devices and with no seatd, given `LIBSEAT_BACKEND=noop`
  (read from source; not run).
- Defect in the AGL patch (read from source, 2026-12-20): `get_drm_lease()` declares `int drm_fd;`
  uninitialised and returns it unconditionally; if `dlm_get_lease()` returns NULL (daemon not running or
  no such lease) `drm_fd` is read uninitialised, and `drm_lease` is stored as NULL. With `device_fd > 0`
  tested later, a garbage positive value would make the backend take the import path on a bogus fd; a
  garbage value <= 0 gives the old path (opens `card0` itself, which would be wrong for a lessee).
  Inferred consequence: the session must start the daemon first and must check the Weston log line
  `Could not get DRM lease`. A local one-line fix (`int drm_fd = -1;`) is a separate patch of ours, not an
  AGL patch; whether to carry it is for the build item.
- `0001-compositor-do-not-request-repaint-in-output_enable.patch` touches `libweston/compositor.c`
  (3 lines); it is independent of leases.
- Atomic: the 15.0.2 DRM backend still has a non-atomic path (`device->atomic_modeset` is tested all
  through `drm.c`, `kms.c`); the image's vendor kernel log said "DRM: does not support atomic modesetting"
  for the factory Weston 14 (observed 2026-12-20, preflight row "Backend capabilities in log"). Whether a
  lease fd offers atomic on this kernel is **not measured**.

## 4. Build needs of Weston 15.0.2 (read from `meson.build` / `meson_options.txt` at the tag)

All "required" statements are read from source (2026-12-20) at `de09947fc128d4c7af3d8e292a1044a812aee954`.

| Need | Minimum / constraint | Where | Needed for a minimal pixman-only DRM build? |
|---|---|---|---|
| meson | `>= 0.63.0`; `c_std=gnu11`; languages `c` and `cpp` (a C++ compiler is configured) | `meson.build:1-10` | yes |
| wayland-server, wayland-client | `>= 1.22.0` | `meson.build` | yes |
| wayland-scanner (host/native) | any; `< 1.14.91` special-cased | `protocol/meson.build:1,76` | yes (build tool, runs on the build host) |
| wayland-protocols | `>= 1.46`, fallback subproject `wayland-protocols` | `protocol/meson.build:4` | yes (build-time data only). A fallback needs a wrap that is **not** in `subprojects/` (only `aml`, `display-info`, `neatvnc`, `perfetto` wraps exist), so install >= 1.46 on the host |
| wayland-cursor | part of wayland client package, no version | `clients/meson.build:31` | yes: `clients/` is always configured (only `resize-pool` is tested at its top) |
| pixman-1 | `>= 0.25.2` | `meson.build` | yes |
| xkbcommon | `>= 0.5.0` (`>= 1.8.0` with libinput `>= 1.26.0` enables compose/kana) | `meson.build` | yes |
| libinput | `>= 1.2.0` | `meson.build` | yes (frontend dep and `libinput-seat.c`) |
| libevdev | any | `meson.build` | yes |
| libudev | `>= 136` | `libweston/meson.build`, `backend-drm/meson.build` | yes |
| libdrm | `>= 2.4.108` | `meson.build` | yes |
| libdisplay-info | `>= 0.2.0, < 0.4.0`; subproject fallback `subprojects/display-info.wrap` | `meson.build` | yes (hard `required: true`) |
| libseat | `>= 0.4`, hard when `backend-drm` | `libweston/meson.build:192` | yes (see section 3) |
| libdlmclient | no version test; header `<dlmclient.h>`, pkg-config name `libdlmclient`; commit `68c48758...` | patched `frontend/meson.build` | yes, with `-Ddrm-lease=true` |
| cairo, libpng | any; unconditional `dependency()` in `shared/meson.build:53-54` (`cairo-shared` static lib, also used by `renderer-borders`) | `shared/meson.build` | **yes: not removable by any option** |
| pango, pangocairo, fontconfig, glib | `required: false` | `shared/meson.build:59-65` | no (used if present; leave absent) |
| libjpeg, libwebp | required unless `-Dimage-jpeg=false`, `-Dimage-webp=false` | `shared/meson.build:69-86` | no with the options below |
| lcms2 (`>= 2.9`) | `required: false` for the core; `color-lcms` plugin errors if the option is on and lcms is missing | `libweston/color-lcms/meson.build:9` | no with `-Dcolor-management-lcms=false` |
| EGL, GBM, Mali, GL | needed only with `renderer-gl` | `meson.build` | no with `-Drenderer-gl=false` |
| Vulkan, glslang | only with `renderer-vulkan` | `meson.build` | no with `-Drenderer-vulkan=false` |
| PAM (`backend-vnc`), libsystemd, pipewire, gstreamer, lua, xwayland | only with their options | `libweston/meson.build:107`, `frontend/meson.build:105`, others | no with options below |

Glibc symbol versions: read from source only as far as this: the sources use plain POSIX/Linux APIs (no
`memfd_create` wrapper dependence beyond what wayland provides, `dlopen` for modules, `pthread`); no glibc
version is named anywhere in the Weston or patch sources. The real symbol-version floor of the result
can only be read from the built objects (`objdump -T`), which is the build item's job
(**not measured**).

### Meson options for a minimal build (read from `meson_options.txt` at the tag)

```
-Dbackend-drm=true -Dbackend-default=drm
-Dbackend-headless=false -Dbackend-wayland=false -Dbackend-x11=false
-Dbackend-rdp=false -Dbackend-vnc=false -Dbackend-pipewire=false
-Drenderer-gl=false -Drenderer-vulkan=false
-Dxwayland=false -Dpipewire=false -Dremoting=false -Dsystemd=false
-Dcolor-management-lcms=false -Dimage-jpeg=false -Dimage-webp=false
-Dshell-desktop=false -Dshell-ivi=false -Dshell-lua=false -Dshell-kiosk=true
-Ddeprecated-shell-fullscreen=false -Ddeprecated-screenshare=false
-Dtools=[] -Ddemo-clients=false -Dsimple-clients=shm
-Dwcap-decode=false -Dresize-pool=false -Dtests=false -Ddoc=false
-Ddrm-lease=true
```

Notes (read from source): `-Ddeprecated-backend-drm-screencast-vaapi` defaults false. With
`backend-default=drm` the native backend is drm (`meson.build` errors if it is not built). Shell choice:
`shell-kiosk` is the smallest shell with no helper client (`desktop-shell` would also need the
`weston-desktop-shell` client and its cairo/pango use); it is selected at run time with `--shell=kiosk`
(`frontend/main.c:5349` has a `shell` option; the exact accepted name/path was not read and should be
confirmed in the build item). A client to put on the lessee output is `weston-simple-shm` (from
`-Dsimple-clients=shm`, wayland-client only). `-Dtests=false` removes the test and `check`-style deps.
The option string was **not** configured with meson (no meson on the machine that wrote this note; not
measured).

## 5. Needs versus the board (OK3572-C userland, 2026-12-20 preflight)

The preflight observed only library *names* (from `strings`, no `readelf`/`ldd` on the board) and file
names of shared objects, plus the Weston log. Versions come from file names where they carry one.
"Row" = row of `preflight.md`; "sec" = `===` section of `preflight.txt`.

| Need (Weston 15.0.2 build) | Required | Board has | Source on board side | Verdict |
|---|---|---|---|---|
| wayland client/server | `>= 1.22.0` | `libwayland-client.so.0.23.1`, `libwayland-server.so.0.23.1` (file names; wayland 1.23.1 inferred from the libtool version) | sec `wayland-lease-protocol-strings`; row "Wayland drm-lease protocol"; observed 2026-12-20 | **new enough** (version inferred from file name). Only the runtime libs; `wayland-scanner` and `wayland-protocols >= 1.46` are host build tools, not on the board |
| wayland-cursor | any | not listed | not measured | not measured (only needed by `clients/`; link statically or bundle) |
| libdrm | `>= 2.4.108` | `libdrm.so.2.124.0` (libdrm 2.4.124 inferred from file name) | sec `drm-device-lib`; row "drm-backend link"; observed 2026-12-20 | **new enough** (inferred from file name). Matches the 2.4.123 the repository builds `drm-lease-manager` against |
| pixman-1 | `>= 0.25.2` | `libpixman-1.so.0` | row "drm-backend link"; sec `shared-lib-names-in-libweston` | present; version **not measured**; the weston 14 libweston on the board needs it, so assumed new enough (inferred) |
| xkbcommon | `>= 0.5.0` | `libxkbcommon.so.0` | sec `shared-lib-names-in-libweston` | present; version not measured (inferred new enough because Weston 14 links it) |
| libinput | `>= 1.2.0` | `libinput.so.10` | row "drm-backend link" | present; every libinput 1.x has soname `.10`, so the version is **not measured**; inferred new enough |
| libudev | `>= 136` | `libudev.so.1` | row "drm-backend link" | present, new enough (soname `.1` is all current systemd/eudev) (inferred) |
| libdisplay-info | `>= 0.2.0, < 0.4.0` | `libdisplay-info.so.2` | row "drm-backend link" | present; soname `.2` is inferred to mean 0.2.x, which is inside the range; **not measured** |
| libevdev | any | not listed | not measured | **not measured** (Weston 14 frontend uses it; the frontend library list was not extracted: only `drm-backend.so` and `libweston` were) |
| libseat | `>= 0.4` | none; no seatd script, "Trying direct launcher...", `using /dev/dri/card0` | row "How Weston opens the card", row "Weston processes, start" (`S49weston`, no seatd script) ; observed 2026-12-20 | **missing** -> build libseat into the private prefix (noop backend at run time) |
| libdlmclient | `68c48758...` | none, no `*dlm*` file on the board | row "libdlmclient / drm-lease-manager on board"; sec `find-dlm-names`; observed 2026-12-20 | **missing** -> build (static is enough) |
| drm-lease-manager daemon | same commit | none | same row | **missing** -> build (the repository already does: `scripts/build-dlm-aarch64.sh`) |
| cairo, libpng | any | not listed | not measured | **not measured** -> build/bundle (cannot be turned off) |
| pango, fontconfig, glib | not needed | not listed | not measured | not needed |
| lcms2 | not needed with `-Dcolor-management-lcms=false` | `color-lcms.so` exists in Weston 14 | sec `weston-binary-libs`/module list | not needed |
| EGL/GBM/Mali | not needed (pixman only) | `libmali.so.1`, `libmali-hook.so.1`, `librga.so.2` in the Weston 14 backend | row "drm-backend link" | not needed |
| libc | glibc (the board binaries list `libc.so.6`) | `libc.so.6`; **version not measured** | row "drm-backend link" | present, version **not measured** (Buildroot 2025.02.7, row "Image, kernel, uptime"; a glibc 2.40-class libc is expected for that Buildroot but that is from memory and **inferred, unverified**) |
| libgcc_s / libstdc++ | libgcc_s only if shared; libstdc++ not needed unless a `cpp` object is linked | not listed | not measured | not measured; link `-static-libgcc` |
| Kernel DRM | lessee fd of a leased DRM master; `DRM_CLIENT_CAP_UNIVERSAL_PLANES` etc. | Linux 6.12.58, vendor kernel; permission bypass `CONFIG_DRM_IGNORE_IOTCL_PERMIT` (from `docs/observed/ok3572-c-coexistence-2026-12-20.md`) | row "Image, kernel, uptime" | present; whether a lease works without the bypass is the open item (not measured) |
| Display seat/input | seat via libseat, input optional | no seatd/logind; inputs `event0`, `event3`, `event4` exist | rows "How Weston opens the card", "Outputs Weston drives" (log lines) | seat: **missing**, handled by `LIBSEAT_BACKEND=noop`; input: optional by `--continue-without-input` |

**Must be built into a private prefix** (everything else is on the board): libseat (client, noop backend
usable), libdlmclient, drm-lease-manager, cairo, libpng, wayland-cursor (from wayland; see below),
Weston 15.0.2 itself. **Probably also**: libevdev (not measured) and, to be independent of the board's
unmeasured versions, libwayland (1.23.1 is present, so a private copy is optional but protects against
the ABI of `wayland-cursor`), pixman, libxkbcommon, libinput and libdisplay-info as private static or
`rpath` copies. The conservative decision for the first build is to build **all** of them privately
(see the plan), because their versions are not measured on the board and only file names exist.

## 6. Recommended build plan for the next item

1. **Source pins (full hashes):** Weston `15.0.2` = `de09947fc128d4c7af3d8e292a1044a812aee954`; patches
   from meta-agl `3cb893411904a7fe1ff27e9c76011c8210f012ce` (the three files of section 2, order:
   0001-backend-drm, 0002-Add-DRM-lease-support, 0001-compositor-do-not-request-repaint); drm-lease-manager
   `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` (already in `scripts/build-dlm-aarch64.sh`); libseat 0.9.3
   `92b1617c50f710699b3a6db6b0cd8197bf3f62ca` (head of the clone when read; the tag was not checked, so
   pin this hash). Dependencies with unmeasured board versions (pixman, xkbcommon, libinput, libevdev,
   libdisplay-info `0.3.x`, cairo, libpng, wayland 1.23.1 with wayland-protocols `>= 1.46`) need hash pins
   in the build script too; none was pinned here.
2. **Own patch (optional):** `int drm_fd = -1;` in `frontend/drm-lease.c` (section 3). Keep it separate
   from the three AGL patches and record it as ours.
3. **Link style:** a fully static Weston is not possible: libweston loads `drm-backend.so` with `dlopen`
   (the `libweston-14` layout on the board shows the same module scheme), and musl-static binaries cannot
   `dlopen` glibc modules. Build **shared libweston + modules** (default), dynamic against glibc, with
   the private libraries as shared objects in the same private prefix and `-Wl,-rpath,'$ORIGIN/../lib'`
   (for the binary) and `$ORIGIN` for the modules (set `-Dlibexecdir`/prefix so `LIBWESTON_MODULEDIR`
   points inside the prefix; `--backend=` takes a path or the compiled-in module dir). `libdlmclient` may
   stay static (`libdlmclient.a`, as the repository script already builds it; it needs no `dlopen`), and
   libseat can be linked statically into `libexec_weston`/libweston (not measured whether the meson
   `launcher-libseat` object can take a static libseat). The daemon is the existing static musl/glibc
   binary.
4. **glibc floor:** the board's glibc version was not measured. The build item must either (a) build against a
   sysroot at most as new as the board's glibc, and until the board's libc is read (a one-line check in the
   session's first minute: `strings /lib/libc.so.6 | grep 'GNU C Library'`, read-only) pick an old sysroot (for
   example a Debian oldstable arm64 sysroot, glibc 2.36 or lower, via the repository script's
   Debian-sysroot route), or (b) check `objdump -T` of every produced object against the board's libc
   afterwards. Record the highest `GLIBC_2.x` reference in the build doc. `-static-libgcc`; no libstdc++.
5. **Configure:** `-Dbuildtype=release` plus the option block of section 4; native `wayland-scanner`
   (same version as the target wayland) and `wayland-protocols >= 1.46` on the host; the cross file
   restricts `pkg-config` to the private prefix as `build-dlm-aarch64.sh` already does.
6. **Run (for the session item):** daemon with two leases; Weston as
   `LIBSEAT_BACKEND=noop weston --backend=drm --drm-lease=card0-DSI-1 --renderer=pixman
   --continue-without-input --shell=<kiosk> --socket=<name>`; first log checks: `libseat: session control
   granted`, no `Could not get DRM lease`, no `using /dev/dri/card0`. Whether the run still depends on the
   vendor kernel permission bypass is not answered by source (not measured).
7. **If a library of the table cannot be built or the glibc floor is above the board's libc:** record
   "blocked by the image" with the exact library or symbol.

## 7. What this note did not do

Nothing was built or run; `meson` was not invoked (no configure of the 15.0.2 tree, so the option block
is read from the option file, not tested); no board was touched; the libseat noop path was read, not run;
the aglcore bbappend patches were not apply-tested; the glibc version, the versions of pixman, xkbcommon,
libinput, libevdev, libdisplay-info, cairo and libpng on the board were not measured.
