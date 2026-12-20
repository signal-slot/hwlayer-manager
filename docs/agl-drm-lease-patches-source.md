# AGL `meta-agl-drm-lease`: Weston patches, read in full

Date: 2026-11-29. Desk work, no device. Closes the gap in row S8 of
`docs/weston-imx-lease.md` (only the first 170 lines of patch 0002 were read,
and the `drm.c` hunks of patch 0001 were not).

Tags used: **read from source (2026-11-29)** and **inferred**. Nothing here was
built, applied or run.

## Source that was read

- Layer: `meta-agl-drm-lease` of `meta-agl`, files under
  `recipes-graphics/weston/` and `recipes-graphics/drm-lease-manager/`, plus
  the layer `README.md`.
- **Caveat on the pin.** The task asked for tag `unagi_20.92.0`
  (`8611917335f6d1f5b29ea495c8f4c2c914183e8a`). This run could not reach the
  network. It read the existing checkout of the AGL `unagi` branch in the
  dependency cache, which is at commit
  `d0f97441e3fb909155e0547a5cbf8ae913db6175` (shallow clone, read from its
  `.git` files, 2026-11-29). That is the branch tip, not the tag. Whether the
  tag's patch files are byte-identical to these was then checked by git blob
  hash (read from source, 2026-11-29): the blob ids in the tag's tree
  (GitHub tree API for `8611917335f6`) equal the git blob hashes of the local
  files for all three Weston patches, `weston_13.0.%.bbappend`,
  `weston_agl-drm-lease.inc` and the layer `README.md`. So rows 1 to 13 and 22
  to 27 describe the tag's files exactly.
- **The daemon recipe differs.** `drm-lease-manager_git.bb` at the tag has blob
  `6a98bd2eadb4`; the local copy has `e25b22643cee`. The tag's recipe was
  then fetched from the raw file at the tag commit (read from source,
  2026-11-29). Its `SRCREV` is `8ec09a65cd5b390b3d24bfb6c7a73993a3d98a56`; the
  branch-tip recipe has `e8d3ddade5e1`. Section 6 uses the tag's value;
  everything else in that recipe is the same in both copies as read.

## 1. What the three patches are

| # | Item | Finding | Tag |
| --- | --- | --- | --- |
| 1 | Files in the Weston recipe directory | Three patches: `0001-backend-drm-Add-method-to-import-DRM-fd.patch` (192 lines), `0002-Add-DRM-lease-support.patch` (238 lines), `0001-compositor-do-not-request-repaint-in-output_enable.patch` (38 lines). All three are listed in `weston_agl-drm-lease.inc` `SRC_URI`. | read from source (2026-11-29) |
| 2 | Patch 0001 (`[PATCH 1/2]`), `include/libweston/backend-drm.h` | Adds `int device_fd` to `struct weston_drm_backend_config`. Comment: an opened DRM fd; if `<0` the backend opens a device with `specific_device` or heuristics. | read from source (2026-11-29) |
| 3 | Patch 0001, `libweston/backend-drm/drm.c` | Adds `#include <sys/stat.h>`. Splits `drm_device_is_kms()` in two. New `drm_backend_update_kms_device(b, device, udev_device, name, drm_fd)` does the KMS checks and stores `drm_fd`, `name` and the devnum in the device. `drm_device_is_kms()` now only opens the node through `weston_launcher_open()` and calls it, closing the fd on failure. New `import_drm_device_fd(b, fd)`: `fstat()`, require a character device, `udev_device_new_from_devnum(b->udev, 'c', st_rdev)`, then `drm_backend_update_kms_device(..., "imported DRM device fd", fd)`. In `drm_backend_create()` the choice becomes: `device_fd > 0` use `import_drm_device_fd()`, else `specific_device`, else the old search. | read from source (2026-11-29) |
| 4 | Patch 0002 (`[PATCH 2/2]`), new `compositor/drm-lease.c` and `drm-lease.h` | `get_drm_lease(&lease, name)` calls `dlm_get_lease(name)` then `dlm_lease_fd(lease)`. If the fd is `<0` it calls `dlm_release_lease()`. It logs `Could not get DRM lease <name>` on failure and returns the fd. `release_drm_lease(lease)` calls `dlm_release_lease()`. Without `BUILD_DRM_LEASE_CLIENT` the header defines stubs that return `-1`. | read from source (2026-11-29) **Weston 15 path:** `frontend/drm-lease.c` and `frontend/drm-lease.h` (the patch applies to tag 15.0.2 with these new files; `docs/agl-weston15-lease-build-source.md`) — read from source (2026-12-20), Weston 15.0.2 patch check; the patch was written for 13.x, where the files are in `compositor/`. |
| 5 | Patch 0002, `compositor/main.c` | Adds `struct dlm_lease *drm_lease` to `struct wet_compositor`. In `load_drm_backend()`: option `{ WESTON_OPTION_STRING, "drm-lease", 0, &drm_lease_name }`, then `config.device_fd = get_drm_lease(&wet->drm_lease, drm_lease_name)`. Frees `drm_lease_name` afterwards. Adds a `--drm-lease=lease` line to `usage()`. | read from source (2026-11-29) **Weston 15 path:** `frontend/main.c` (`compositor/main.c` is the 13.x name; the patch hunk applies to `frontend/main.c` on 15.0.0 to 15.0.2, and fails on 15.0.9x, `docs/agl-weston15-lease-build-source.md`) — read from source (2026-12-20), tag 15.0.0 for the file name (`docs/weston15-drm-backend-lease-fd-source.md`), tag 15.0.2 for the apply result. |
| 6 | Patch 0002, build files | `compositor/meson.build`: if option `drm-lease` is on, add `dependency('libdlmclient')`, `drm-lease.c`, and `BUILD_DRM_LEASE_CLIENT`. `meson_options.txt`: boolean `drm-lease`, default `false`. `libweston/backend-drm/drm.c`: `config_init_to_defaults()` sets `device_fd = -1`. | read from source (2026-11-29) **Weston 15 path:** `frontend/meson.build` instead of `compositor/meson.build`; `meson_options.txt` and `libweston/backend-drm/drm.c` keep their paths — read from source (2026-12-20), tag 15.0.2 (`docs/agl-weston15-lease-build-source.md`). |
| 7 | Patch 3 (`0001-compositor-do-not-request-repaint-in-output_enable`), `libweston/compositor.c` | In `weston_output_enable()` replaces `weston_output_damage()` by `weston_output_flush_damage_for_plane(output, &output->primary_plane, &output->region)`. This avoids a black first frame. It is about output start-up, not about leases. | read from source (2026-11-29) |

## 2. Options

| # | Item | Finding | Tag |
| --- | --- | --- | --- |
| 8 | Command line | One new option: `--drm-lease=<lease name>`, for example `card0-HDMI-A-1`. It is in `usage()` only when built with the lease client. It is parsed by the DRM backend loader. | read from source (2026-11-29) |
| 9 | `weston.ini` | No `weston.ini` key is added by the patches. | read from source (2026-11-29) |
| 10 | Build option | `-Ddrm-lease=true` (Meson). The recipe sets it through `PACKAGECONFIG[drm-lease]`, which is appended by default, with `drm-lease-manager` as the build dependency. The layer enables it when the AGL feature `agl-drm-lease` is on. | read from source (2026-11-29) |
| 11 | Lease names | The README says the daemon makes one lease per output connection, named `card0-<output name>`. | read from source (2026-11-29) |

## 3. How the fd reaches the DRM backend

| # | Item | Finding | Tag |
| --- | --- | --- | --- |
| 12 | Path | `weston --drm-lease=NAME` → `load_drm_backend()` → `get_drm_lease()` → `dlm_get_lease()` and `dlm_lease_fd()` (from `libdlmclient`) → `config.device_fd` → `drm_backend_create()` → `import_drm_device_fd()` → `drm_backend_update_kms_device()` → `device->drm.fd`. | read from source (2026-11-29) |
| 13 | Launcher | The launcher is bypassed for this fd. The compositor has already created its launcher before the backend is loaded, but the imported fd is never opened or closed through `weston_launcher_open()`. | read from source (2026-11-29) **Conflicts with Weston 15.0.0, which is not the 13.x tree read above:** `weston_launcher_connect()` is called inside `drm_backend_create()` (`libweston/backend-drm/drm.c:4611`), before the device lookup and not conditional on the fd, and teardown still calls `weston_launcher_close()` on the fd (`drm.c:4073`). The launcher is therefore not created before the backend, and a seat is still needed with an imported fd — read from source (2026-12-20), Weston tag 15.0.0, `libweston/backend-drm/drm.c` (`docs/weston15-drm-backend-lease-fd-source.md` rows 3 and 22). Whether the AGL patch changes that call is **inferred** not to be the case; the 13.x reading above stays as originally read. |
| 14 | Failure case | If the lease is not obtained, `get_drm_lease()` returns `-1` when no name is given, and `-1` when the fd is bad (but see row 15 for a NULL lease). `device_fd` stays `<0`, and Weston falls back to the normal device search. So a wrong lease name does not stop Weston; it may take the whole device instead. | read from source (2026-11-29) for the fall-through; the consequence is inferred |
| 15 | Bug candidate: uninitialised fd | In `get_drm_lease()` the local `drm_fd` is only assigned when `dlm_get_lease()` returns non-NULL. If it returns NULL, `drm_fd` is read uninitialised. | read from source (2026-11-29); the effect is inferred |
| 16 | Bug candidate: `> 0` test | `drm_backend_create()` tests `device_fd > 0`, but the header comment says `<0` means "open a device". Fd `0` is treated as "not set". | read from source (2026-11-29) |
| 17 | Bug candidate: header definitions | When the lease client is not built, `drm-lease.h` defines non-static functions in a header and has no include guard. | read from source (2026-11-29) |

## 4. Revoke and loss

| # | Item | Finding | Tag |
| --- | --- | --- | --- |
| 18 | Handler | The three patches contain no code that reacts to a revoked or lost lease. There is no new use of `drmModeGetResources` failure, no `uevent` or lease-revoke hook, and no restart logic. | read from source (2026-11-29) |
| 19 | Release | `release_drm_lease()` is defined, but no patch calls it. `wet->drm_lease` is stored and never read again in the patches. So the lease is released only when the process exits and the kernel closes the fd. | read from source (2026-11-29) |
| 20 | What Weston does on loss | With no handler, a revoked lease shows up as DRM calls failing on the imported fd. What Weston's DRM backend then does was not read. | inferred; not read |
| 21 | Daemon side | What `drm-lease-manager` does on revoke is in `docs/dlm-aarch64.md`, not here. | inferred (pointer only) |

## 5. Version, status, authors, licence

| # | Item | Finding | Tag |
| --- | --- | --- | --- |
| 22 | Weston version | The Weston bbappend in this checkout is `weston_13.0.%.bbappend`, so the patches target Weston 13.0.x. The hunk context (for example `WESTON_OPTION_STRING ... additional-devices`, `weston_output_flush_damage_for_plane`) is consistent with that. The i.MX95 image's Weston is a separate question (WP5-01). | read from source (2026-11-29) for the bbappend; applying them to other versions is inferred |
| 23 | `Upstream-Status` | `Pending` in all three patches. | read from source (2026-11-29) |
| 24 | Authors (`From:`) | Patches 0001 and 0002 (lease): Marius Vlad, Collabora, dated 2024-05-02. Output-enable patch: Marius Vlad, dated 2024-05-04. | read from source (2026-11-29) |
| 25 | `Signed-off-by` | Lease patches: Marius Vlad (Collabora) and Damian Hobson-Garcia (IGEL). Output-enable patch: Michael Tretter (Pengutronix) and Marius Vlad (Collabora). | read from source (2026-11-29) |
| 26 | Licence of the patch content | The new files `drm-lease.c` and `drm-lease.h` carry a header "Copyright © 2021 IGEL Co., Ltd." with the MIT (Expat) permission text, the same text as Weston's own files. The edits to existing Weston files take the licence of those files. The patch files have no `SPDX` line of their own. | read from source (2026-11-29) for the header text; that the existing-file edits are under Weston's licence is inferred |
| 27 | Layer licence | `LICENSE` at the layer root says components are a mix of MIT and GPLv2, with details in two licence files. The layer's recipes were not checked one by one. | read from source (2026-11-29) |

## 6. The daemon recipe

| # | Item | Finding | Tag |
| --- | --- | --- | --- |
| 28 | `drm-lease-manager_git.bb` | `LICENSE = "Apache-2.0"`, source from the AGL Gerrit `src/drm-lease-manager`, `PV = "0.2+git..."`, `SRCREV = 8ec09a65cd5b390b3d24bfb6c7a73993a3d98a56` (at the tag), built with Meson, systemd unit installed, package `libdlmclient` split out. | read from source (2026-11-29) |
| 29 | Pin in `docs/dlm-aarch64.md` | The pin there is `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, version `0.1.0` in `meson.build`. **It does not match the recipe's `SRCREV`.** The recipe says `PV 0.2`; the pin says `0.1.0`. | read from source (2026-11-29) |
| 30 | Ancestry | Whether `8ec09a6` is before or after `68c4875` was **not checked**: the local daemon checkout does not hold the `8ec09a6` object (nor the branch-tip `e8d3dda`). | not measured |
| 31 | Consequence | The daemon that was cross-built is not proven to be the one AGL ships. Behaviour read for `68c4875` may differ from `8ec09a6`. | inferred |
| 32 | README | The layer README: the daemon must be the only process that opens the DRM device; `systemctl start drm-lease-manager`; one lease per connection; `weston --drm-lease=card0-HDMI-A-1`; `kmscube -L -D<lease name>`; tested on Renesas R-Car Gen3 only. | read from source (2026-11-29) |
| 33 | `drm-lease-manager-init.bb` | Installs `drm-lease-manager.ini` for the machine under `/etc/xdg/drm-lease-manager`; `LICENSE = "MIT"`. | read from source (2026-11-29) |

## 7. What this means for offering work to Weston or AGL

| # | Claim | Tag |
| --- | --- | --- |
| 34 | The lease route already exists on the client side as AGL patches. A new Weston lease patch would duplicate it. The better offer is a review of these patches, not a second implementation. | inferred |
| 35 | These patches have been `Upstream-Status: Pending` since 2024-05 (patch dates). A re-offer should check whether Collabora or IGEL have sent them on, and use their wording and sign-offs. That check was not done. | inferred; not checked |
| 36 | The `device_fd` idea in patch 0001 keeps resource management out of libweston. It is the natural hook for our lease route: our harness does not need Weston changes if Weston gets the fd this way. | inferred |
| 37 | Rows 15 to 17 are small, clear defects in the patches. Reporting them to the authors is a low-cost, useful contribution that makes no claim about our planner. | inferred |
| 38 | The advisory planner (`composition_core::advise`, `ce_advise`) is a separate offer. Nothing in these patches touches plane assignment, so there is no overlap and no dependency on them. | inferred |
| 39 | Any patch of ours to Weston needs a human `Signed-off-by`. Patch authors above are people who signed; an AI-authored patch cannot carry that sign-off. The owner decides. Weston's own contribution rules were not read in this item. | inferred; Weston rules not read |
| 40 | No upstream acceptance is promised or implied by any row. | inferred |

## Open items

1. Done 2026-11-29: tag recipe read; its `SRCREV` differs from the pin (rows 28 to 31).
2. Fetch `8ec09a6` of `drm-lease-manager` and decide which daemon commit the demo pins (rows 29 to 31).
3. Read Weston's DRM backend for what happens when the leased fd stops working (row 20).
