# agl-compositor: DRM lease support at a pinned tag

Everything here is **read from source (2026-11-30)** from a full clone of
`https://gerrit.automotivelinux.org/gerrit/src/agl-compositor`, checked out at
the tag below. Nothing was built or run. File:line refer to the tag.

## 1. Pin

- Read from source (2026-11-30): tag `unagi_21.0.4` (also spelt
  `unagi/21.0.4`; tag object `fef11027e8e215067235104be84181fb49a4251b`),
  the newest release tag by `git ls-remote --tags`. It peels to commit
  `cea35f44d1e60ed2d67c6556eba6b7777d5f66ce` (committed 2025-01-31). All the
  `unagi_21.0.x` tags peel to this same commit (read from source, 2026-11-30).
- Read from source (2026-11-30): `meson.build:3` project version `0.0.24`,
  the same version `docs/agl-weston-version-source.md` S3 reports for the
  `vimba` recipe. `docs/agl-weston-version-source.md` names the `vimba`
  branch, not a tag, so the newest release tag is used. Whether `vimba`
  builds this exact commit is not checked.
- Read from source (2026-11-30): the clone's default branch `master`
  (commit `443a81723facd02916522ec7ea774e87353a3b0c`) differs: it has
  `libweston_version = 'libweston-15'` and the lease code moved a few lines.
  Only the tag is used below, except where stated.

## 2. Answers

| # | Question | Finding | Tag |
|---|---|---|---|
| 1 | Does it lease itself, or link libweston's lease code? | Neither. It is a **lease client of drm-lease-manager**: `src/drm-lease.c:42` calls `dlm_get_lease(name)`, `:44` `dlm_lease_fd`, `:46` and `:65` `dlm_release_lease` (libdlmclient), and `:57` hands the fd to libweston's DRM backend as `config->device_fd`. No use of libweston's `wp_drm_lease_device_v1` / lease-grant code and no code that creates leases itself was found (grep `lease`, `wp_drm_lease`, `drm_lease_v1` over the whole tree: only `drm-lease.[ch]`, `compositor.c`, `ivi-compositor.h`, `meson.build`, `meson_options.txt`) | read from source (2026-11-30) |
| 2a | Coexistence with drm-lease-manager on one card | It does not expect to own the card: the commit message of `2218de5` says the option is "to use a DRM lease instead of a DRM device ... to operate alongside other applications output via a DRM lease". With the option unset (`drm-lease.c:35-38`) `device_fd = -1` and the DRM backend opens the device itself (`--drm-device`, `compositor.c:917`). Which connectors the lease holds is decided by drm-lease-manager, not here: no connector or plane selection in agl-compositor was found | read from source (2026-11-30) |
| 2b | Config keys | Meson: `drm-lease` boolean, default `false` (`meson_options.txt:26-31`); when true it adds `dependency('libdlmclient')` and defines `HAVE_DRM_LEASE` (`meson.build:163-165`). Command line: `--drm-lease=<name>` string (`compositor.c:918`, variable `:913`, passed at `:941`). Lease built out but option set: logs "Set drm lease option but drm lease feature is disabled." and fails (`drm-lease.c:70-73`). Lease not obtained: "Could not get DRM lease %s", returns -1 (`drm-lease.c:50`). No ini key mentioning lease was found (grep over `doc/`, `*.ini`, the README: none) | read from source (2026-11-30) |
| 3 | libweston version | `libweston-13` (`meson.build:14`) and `libweston-13-protocols >= 13` (`meson.build:68`). On `master` it is `libweston-15` | read from source (2026-11-30) |
| 4 | Licence of the files read | `COPYING` and `meson.build:10` (`license: 'MIT/Expat'`). `src/drm-lease.c:1-24` header: Copyright 2022 IGEL Co., Ltd., 2024 AISIN CORPORATION, MIT-style permission text (no SPDX line). `src/drm-lease.h` has no licence header. `compositor.c` and the other `src/*.c` read carry the Weston MIT text (22 of the `src`/`shared` files grepped have "Permission is hereby granted"; the exception is `src/drm-lease.h`) | read from source (2026-11-30) |

## 3. History

Read from source (2026-11-30): `git log -S drm_lease` shows one commit,
`2218de5d4581843f229f2327900d9e11ff65c738` "Add drm-lease support"
(author date 2024-05-03 per the commit; Bug-AGL SPEC-4889), based on a patch
by Damian Hobson-Garcia of IGEL.

## 4. Consequences for the lease route

- Inferred: agl-compositor is the compositor that has to coexist with the
  route in `docs/wp5-lease-route-sequence.md` only when it is started with
  `--drm-lease=<name>`; in that mode the lease name must exist in
  drm-lease-manager's configuration. Which names exist is
  `docs/dlm-service-config-source.md`, not read again here.
- Inferred: it consumes the whole leased fd as its DRM device, so a second
  lease for the harness has to be a different lease name from
  drm-lease-manager, not carved out inside agl-compositor.

## 5. Not found / not measured

- Not found: any use of `wp_drm_lease_device_v1`, any lease-related ini key,
  any code choosing connectors, planes or cards for the lease.
- Not found: any statement in this repository about running agl-compositor
  and a harness lease on the same card at once; only the commit message above.
- Not measured (2026-11-30): nothing was built or run, so no behaviour with
  drm-lease-manager is observed.
