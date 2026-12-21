# Weston 14.0.2: can it be a drm-lease-manager client? Source note

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date: 2026-12-20. Item `weston14-lease-client-source` of the WP5-07 coexistence plan (portability evidence only). **Host-only desk work: no board was accessed.** Nothing about the board is observed on this page. This page claims nothing about M1, M2 or M3.

Tags: **read from source (2026-12-20, file, commit)**, **inferred**, **not measured**. Nothing was built or run; the only command run on the sources was `git apply --check` (it does not change the tree).

## 1. Pins

| What | Pin | Tag |
| --- | --- | --- |
| Upstream Weston, `gitlab.freedesktop.org/wayland/weston`, tag `14.0.2` | commit `015b3b4d4c05da44a22349ea6e651d1a8f678c59` (`git rev-parse 14.0.2^{commit}`, commit date 2025-04-25) | read from source (2026-12-20, git metadata, `015b3b4d4c05`) |
| AGL `meta-agl` (`gerrit.automotivelinux.org/gerrit/AGL/meta-agl`), the pin of `docs/dlm-service-config-source.md` | commit `3cb893411904a7fe1ff27e9c76011c8210f012ce`, committed 2026-11-25 (`git log -1`) | read from source (2026-12-20, git metadata, `3cb893411904`) |
| Weston version on the OK3572-C factory image | `weston 14.0.2`, libweston-14, started by `/etc/init.d/S49weston` | observed 2026-12-19 in `docs/wp5-compositor-scout-ok3572-2026-12-19.md` (copied, not re-observed) |

Whether the board's Weston is the unmodified upstream 14.0.2 tag, or a vendor-patched build, is **not measured** (the version string says 14.0.2 only).

## 2. Finding (1): lease client code in Weston 14.0.2

All rows: checkout of tag `14.0.2`, commit `015b3b4d4c05`, files named.

| # | Check | Result | Tag |
| --- | --- | --- | --- |
| 1 | Case-insensitive search of `*.c`, `*.h`, `*.xml`, `meson.build`, `meson_options.txt`, `*.md`, `*.rst` for `dlm`, `drm-lease`, `drm_lease`, `libdlmclient` | No match anywhere in the tree. | read from source (2026-12-20, whole tree, `015b3b4d4c05`) |
| 2 | `--drm-lease` option | Not present. The DRM backend options in `load_drm_backend()` (`frontend/main.c`) are `seat`, `drm-device`, `additional-devices`, `current-mode`, `use-pixman`, `continue-without-input`. | read from source (2026-12-20, `frontend/main.c`, `015b3b4d4c05`) |
| 3 | `libdlmclient` dependency | None in any `meson.build`. | read from source (2026-12-20, `meson.build` files, `015b3b4d4c05`) |
| 4 | Lease meson option | `meson_options.txt` has no `drm-lease` option; its only DRM-related entries are the `backend-drm` and `backend-drm-screencast-vaapi` backends and the default backend choice. | read from source (2026-12-20, `meson_options.txt`, `015b3b4d4c05`) |
| 5 | Any lease word in the DRM backend, `libweston/backend-drm/` | The only matches for `lease` are `release` (buffer release, plane release); no DRM lease. | read from source (2026-12-20, `libweston/backend-drm/`, `015b3b4d4c05`) |
| 6 | How the DRM fd is obtained | `drm_device_is_kms()` opens the node through the launcher (`weston_launcher_open()`); `weston_drm_backend_config` ends with `additional_devices` and has no `device_fd`. So the DRM backend of 14.0.2 can only open a device node itself; it cannot take an fd from a lease manager. | read from source (2026-12-20, `libweston/backend-drm/drm.c`, `include/libweston/backend-drm.h`, `015b3b4d4c05`) |
| 7 | Consistency with earlier reads | `docs/weston-drm-lease-source-read.md` and `docs/weston-lease-conflict-source.md` found no lease code in 12.0.5 and 16.0.2; 14.0.2 lies between them and matches. | read from source (2026-12-20, 14.0.2 as above); the two earlier pages are cited, not re-read |
| 8 | Answer | Upstream Weston 14.0.2 has **no lease client**: no option, no dependency, no build switch. Without the AGL patches it cannot be a `drm-lease-manager` client. | inferred from rows 1 to 6 |

## 3. Finding (2): Weston as lessor (`wp_drm_lease_device_v1`)

| # | Check | Result | Tag |
| --- | --- | --- | --- |
| 9 | Search of the whole tree for `wp_drm_lease`, `drm-lease-v1`, `drm_lease_device` | No match. `protocol/` holds only Weston's own XML (`color-management-v1`, `ivi-*`, `weston-*`, `text-cursor-position`); the wayland-protocols stable/staging lease XML is not referenced by any `meson.build`. | read from source (2026-12-20, whole tree, `015b3b4d4c05`) |
| 10 | Answer | Weston 14.0.2 is **not a lessor** either. It does not offer `wp_drm_lease_device_v1` to Wayland clients. | inferred from row 9 |

## 4. Finding (3): the AGL Weston lease patches against 14.0.2

Files read from `meta-agl` commit `3cb893411904` under `meta-agl-drm-lease/recipes-graphics/weston/`.

| # | Item | Result | Tag |
| --- | --- | --- | --- |
| 11 | Weston version named | The recipe file is `weston_15.0.%.bbappend`: it requires `weston_agl-drm-lease.inc` when the AGL feature `agl-drm-lease` is on. So at this pin the patches target **Weston 15.0.x**. (`docs/agl-drm-lease-patches-source.md` row 22 read `weston_13.0.%.bbappend` in an older checkout; the layer moved its target since.) The three patch files are named in `weston_agl-drm-lease.inc` `SRC_URI`; the `.inc` sets `PACKAGECONFIG[drm-lease] = "-Ddrm-lease=true,-Ddrm-lease=false,drm-lease-manager"` and appends `drm-lease` by default. | read from source (2026-12-20, `weston_15.0.%.bbappend`, `weston_agl-drm-lease.inc`, `3cb893411904`) |
| 12 | Patch 1, `0001-backend-drm-Add-method-to-import-DRM-fd.patch` (adds `device_fd`, `import_drm_device_fd()`) | `git apply --check` on a clean 14.0.2 tree: **fails**, `error: patch failed: include/libweston/backend-drm.h:266`. The hunk's context ends the struct with `bool offload_blend_to_output;`; in 14.0.2 the struct ends with `char *additional_devices;`, so the context does not match. The `libweston/backend-drm/drm.c` hunks were not reached (git stops at the first failing file). | read from source (2026-12-20, `include/libweston/backend-drm.h`, `015b3b4d4c05`; patch from `3cb893411904`) |
| 13 | Patch 2, `0002-Add-DRM-lease-support.patch` (new `drm-lease.c/.h`, `--drm-lease`, meson option) | `git apply --check`: **fails**, `error: patch failed: frontend/main.c:4200`. Hunks 1 to 3 of `frontend/main.c` fit with offsets of -2, -3 and -13 lines; hunk 4 (in `load_drm_backend()`, which sits near line 3375 in 14.0.2, not near 4200) does not, because its context assumes a variable block that 14.0.2 does not have (`offload_blend_to_output` is absent). The `frontend/meson.build` hunk fits (offset -1) and the `drm.c` hunk fits (offset -652). The paths already use `frontend/`, which 14.0.2 has. | read from source (2026-12-20, `frontend/main.c`, `015b3b4d4c05`; patch from `3cb893411904`) |
| 14 | Patch 3, `0001-compositor-do-not-request-repaint-in-output_enable.patch` | `git apply --check`: passes (exit 0). It is not about leases (`docs/agl-drm-lease-patches-source.md` row 7). | read from source (2026-12-20, `libweston/compositor.c`, `015b3b4d4c05`) |
| 15 | Hunks 4 of patch 2 and the `backend-drm.h` hunk of patch 1 are small context mismatches, not design changes. The lease logic itself (`get_drm_lease()` via `libdlmclient`, `config.device_fd`, `import_drm_device_fd()`) rests on 14.0.2 APIs that exist (`weston_drm_backend_config`, `drm_backend_create()`, `drm_device_is_kms()`). Hand-porting would be needed; whether a port compiles and runs was **not tried**. | inferred from rows 12 and 13; not measured |
| 16 | `git apply --check` was run only against 14.0.2. Against 15.0.x (the pin's target) it was **not run** here. | not measured |
| 17 | Consequence for case (c) | The AGL patches do not apply as they are to 14.0.2, and in any case they would need a rebuilt Weston with `libdlmclient`. The factory image's Weston is therefore not a lease client unless the image's own build carries a vendor patch (see section 5 for the check). | inferred from rows 8, 12, 13 |

## 5. Finding (4): strings and checks for the board (read-only)

To be run read-only over ssh in the board session (not run here). Paths are the ones recorded on 2026-12-19; the backend is a plugin, `drm-backend.so`, found under the libweston-14 directory (read from source: `libweston/backend-drm/meson.build` builds plugin `drm-backend` and maps `drm-backend.so`, `015b3b4d4c05`).

| # | Check | What a lease-capable build would show | What 14.0.2 upstream shows (inferred from sections 2 to 4) |
| --- | --- | --- | --- |
| 18 | `ldd /usr/bin/weston` and `ldd` of `drm-backend.so`, each searched for `dlmclient` | `libdlmclient.so` listed | no `libdlmclient` line |
| 19 | `strings -a /usr/bin/weston` searched for `drm-lease` | the option name and the `--drm-lease=lease` usage line | no match |
| 20 | Same, searched for `Could not get DRM lease` | log text of `get_drm_lease()` | no match |
| 21 | Same, searched for `dlm_get_lease`, `dlm_lease_fd`, `dlm_release_lease` (undefined symbols; also `nm -D` if present) | the three symbols | no match |
| 22 | `strings -a` of `drm-backend.so`, searched for `imported DRM device fd` | the `import_drm_device_fd()` message | no match |
| 23 | `strings -a /usr/bin/weston` and the libweston shared object, searched for `wp_drm_lease_device_v1` and `drm_lease_device` | only if the build is a lessor | no match |
| 24 | `/usr/bin/weston --help` (read-only) searched for `drm-lease` | usage line present | no `drm-lease` line; the options of row 2 only |
| 25 | `ls` of the library directories for `libdlmclient*` | the library present | absent, unless the image ships it for another user |
| 26 | Filter | A missing `strings`, `ldd` or `nm` on the image is itself a finding: record it as not measured and do not install anything. `ldd` may run the binary's loader; if in doubt use `readelf -d` for the NEEDED list. | n/a |

All "what 14.0.2 upstream shows" cells are predictions. The board outcome of every check is **not measured**.

## 6. Summary

- Weston 14.0.2 (`015b3b4d4c05`) has no lease client code, no `--drm-lease`, no `libdlmclient` dependency, no lease meson option, and is not a lessor (read from source, 2026-12-20).
- The AGL patches at `meta-agl` `3cb893411904` target Weston 15.0.x and do not apply cleanly to 14.0.2 (patch 1 and patch 2 fail; patch 3 passes) (read from source, 2026-12-20).
- So, on the source read alone, the factory Weston is expected not to be a lease client. The board checks of section 5 are what could confirm it; until they are run it stays inferred.
