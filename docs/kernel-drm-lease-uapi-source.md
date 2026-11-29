# Kernel DRM lease UAPI and lessee semantics, read from source

Date of reading: 2026-11-29. Purpose: WP5's lease route (drm-lease-manager
leases one connector/CRTC/planes to the harness while a compositor keeps the
rest). This page records what the kernel does, with file and function.

## Source pin

- Tree read: Linux stable, tag `v6.12.119`, commit
  `e2e4b92c2b2a3ae78423cb343951cb5d2241b405` (the tag object is
  `7ad34e69ae40f42ec83db9c90c9d7622a8ecd0e4`). Shallow sparse clone of
  `https://git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git`, read
  2026-11-29. `git describe --tags` in the clone gave `v6.12.119`.
- Files read: `drivers/gpu/drm/drm_lease.c`, `drm_mode_object.c`,
  `drm_plane.c`, `drm_ioctl.c`, `drm_crtc.c`, `drm_encoder.c`,
  `drm_mode_config.c`, `drm_atomic_uapi.c`, `include/uapi/drm/drm_mode.h`,
  `include/drm/drm_lease.h`, `Documentation/gpu/drm-uapi.rst`.
- An earlier pass read the Raspberry Pi fork `rpi-6.12.y` (6.12.119 base).
  `drm_lease.c`, `drm_mode_object.c`, `drm_ioctl.c`, `drm_crtc.c` and
  `drm_encoder.c` are byte-identical between the two; the three others differ
  in unrelated lines, with the lease lines at the same positions (checked
  2026-11-29 by `cmp` and `grep`).

Tag used below: `read from source (2026-11-29, linux v6.12.119 e2e4b92c)`,
abbreviated R.

## Answers

| # | Question | Answer | Tag | Where |
|---|----------|--------|-----|-------|
| 1 | Object types a lease may contain | CRTC, connector, plane only. Anything else gives `-EINVAL`. | R | `drm_mode_object_lease_required()` (drm_mode_object.c), checked in `fill_object_idr()` (drm_lease.c) |
| 2 | Required members | A lease with zero objects skips validation and is allowed (`struct drm_mode_create_lease` doc in drm_mode.h). Otherwise at least one CRTC and one connector, else `-EINVAL`. With universal planes enabled on the lessor's file, at least one plane too, else `-EINVAL`. | R | `validate_lease()` |
| 3 | CRTC primary plane when universal planes are off | Added implicitly: for each leased CRTC the primary plane and, if present, the cursor plane are inserted into the lease. | R | `fill_object_idr()` (`!universal_planes` branch) |
| 4 | Planes when universal planes are on | Not implicit. Planes must be listed explicitly; only the listed planes are leased. | R | `fill_object_idr()`, `validate_lease()` |
| 5 | Same object leased twice | To one lease: the second `idr_alloc()` of the same id fails, so the ioctl fails (the comment says `-EEXIST`; the call uses a one-id range, so the real code is likely `-ENOSPC`, **inferred**, not run). To a second lessee: `-EBUSY`, via `_drm_has_leased()`. Unknown id: `-ENOENT`. | R (code), inferred (errno of duplicate) | `drm_lease_create()`, `fill_object_idr()` |
| 6 | Who may call create | DRM master only (`DRM_MASTER` flag). A lessee cannot create sub-leases (`-EINVAL`). Needs `DRIVER_MODESET`, else `-EOPNOTSUPP`. Flags other than `O_CLOEXEC`/`O_NONBLOCK` give `-EINVAL`. | R | `drm_ioctls[]` (drm_ioctl.c), `drm_mode_create_lease_ioctl()` |
| 7 | What a lessee sees: GETRESOURCES | Only CRTCs and connectors it holds (`drm_lease_held()` per object). | R | `drm_mode_getresources()` (drm_mode_config.c) |
| 8 | What a lessee sees: GETPLANERESOURCES | Only planes it holds; without universal planes also only overlay planes. | R | `drm_mode_getplane_res()` (drm_plane.c) |
| 9 | Object lookup by a lessee | For CRTC, connector and plane ids not held, lookup returns NULL, so ioctls report not found (`-ENOENT`). Other types (FB, property, mode, encoder) need no lease. | R | `__drm_mode_object_find()` (drm_mode_object.c) |
| 10 | Encoder and possible_crtcs | Encoder `crtc_id` is reported only if the CRTC is held; `possible_crtcs` is filtered to held CRTCs, renumbered to the lessee's own CRTC order. | R | `drm_mode_getencoder()` (drm_encoder.c), `drm_lease_filter_crtcs()`, `drm_mode_getplane()` (drm_plane.c) |
| 11 | Lessor use of leased objects | The owner is always treated as holding every object (`_drm_lease_held_master()` returns true when `master->lessor` is NULL). The leased-object check runs only at create time, so the lessor is not blocked by code in `drm_lease.c`. Whether it is a good idea to drive a leased CRTC is not enforced by the kernel. The kernel does not serialise the two masters beyond normal modeset locks. | R | `_drm_lease_held_master()`, `_drm_has_leased()` |
| 12 | Change after creation | No change ioctl exists. The core ioctl table has CREATE, LIST_LESSEES, GET_LEASE and REVOKE_LEASE only. A lease is the id set fixed at create; the only mutation is emptying it by revoke. | R | `drm_ioctls[]` |
| 13 | Revoke | REVOKE_LEASE (master only) finds the lessee in the owner's idr (`-ENOENT` if unknown, `-EACCES` if this master is not its lessor) and empties its lease set and those of all its descendants. The lessee master and its fd stay open ("all references to it still work"). | R | `drm_mode_revoke_lease_ioctl()`, `_drm_lease_revoke()` |
| 14 | Lessee after revoke | Its lease set is empty, so every CRTC/connector/plane lookup fails (same as row 9) and the resource lists are empty. LIST_LESSEES omits revoked leases. GET_LEASE returns zero objects. | R | `_drm_lease_held_master()`, `drm_mode_list_lessees_ioctl()`, `drm_mode_get_lease_ioctl()` |
| 15 | Lessee closes | `drm_lease_destroy()` removes it from the owner's lessee idr and list and raises a sysfs lease event so the lessor re-checks the lessee list. | R | `drm_lease_destroy()` |
| 16 | Atomic commit and TEST_ONLY by a lessee | The atomic ioctl looks every object up with `drm_mode_object_find()`, so an object outside the lease gives `-ENOENT`, for TEST_ONLY too. With only leased objects, `DRM_MODE_ATOMIC_TEST_ONLY` runs `drm_atomic_check_only()` with no commit. TEST_ONLY together with a page-flip event is `-EINVAL`. Atomic needs `DRM_MASTER`, which the lessee file has. | R | `drm_mode_atomic_ioctl()` (drm_atomic_uapi.c) |
| 17 | Legacy paths | `SETCRTC` with a mode needs the primary plane held (`-EACCES`); disabling is allowed without it. Cursor and page-flip ioctls return `-EACCES` when the cursor or primary plane is not held. | R | `drm_mode_setcrtc()` (drm_crtc.c), `drm_mode_cursor_common()`, `drm_mode_page_flip_ioctl()` (drm_plane.c) |

## What this does not answer

- Behaviour of a specific driver (imx-lcdifv3 on i.MX95, vc4 on CM4) under a
  lease: **not read** here.
- Ioctl numbers (`drm.h`, not in the sparse set): **not read**. A disappeared
  device: create gives `ENODEV`, existing leases keep working
  (`drm-uapi.rst`, read from source 2026-11-29).
- Run-time behaviour on a board: **not measured**.
- That the `-EEXIST` comment in `drm_lease_create()` is wrong for duplicate
  ids: **inferred** from `idr_alloc()` semantics, not run.
