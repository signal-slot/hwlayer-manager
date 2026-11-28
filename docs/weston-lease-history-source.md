# Weston lease-support history (`wp_drm_lease_device_v1`): never in Weston main's history

Written 2026-11-29 for plan #470 item `weston-lease-history-read`.

## 0. Status

- Clone: **observed (2026-11-29, worker)**: `git clone -q https://gitlab.freedesktop.org/wayland/weston.git`
  succeeded once the worker allowed that exact command. An earlier attempt on
  the same day was refused ("requires approval"), so this file was first written
  as "not read" and is now updated.
- Pinned Weston `main` commit: `c8d00e2a1dbc98f4a8fb6473a4b485ffce409f3a`,
  fetched 2026-11-29. read from source (2026-11-29, weston c8d00e2a1dbc): the
  clone's `.git/HEAD` is `ref: refs/heads/main` and that ref holds this id.
  Its `meson.build` says `version: '16.0.90'` (read from source (2026-11-29,
  weston c8d00e2a1dbc)).
- The first clone was deleted after a working-tree read (the `git -C` commands
  were refused then). After `git log` and `git rev-parse` were allowed, the same
  clone command was run again and the history searches in section 1a ran on
  the same `main` commit. `git tag --contains` was not run (no commit to
  give it, and `git tag` was not allowed).

## 1a. History searches (observed 2026-11-29)

| # | Command (run in the fresh clone) | Result | Tag |
| --- | --- | --- | --- |
| G1 | `git log -S wp_drm_lease_device_v1 --reverse --format='%H %ad %s' --date=short` | no output: no commit on `main`'s history adds or removes that string | read from source (2026-11-29, weston c8d00e2a1dbc) |
| G2 | `git log -S drm_lease --reverse --format='%H %ad %s' --date=short` (whole repo, not limited to `libweston/`) | no output | read from source (2026-11-29, weston c8d00e2a1dbc) |
| G3 | `git log -i -G'drm.?lease|wp_drm_lease'` | no output | read from source (2026-11-29, weston c8d00e2a1dbc) |
| G4 | `git log --all -S wp_drm_lease_device_v1` (all fetched refs) | no output | read from source (2026-11-29, weston c8d00e2a1dbc) |

So no commit, release tag or later change touching lease code exists in the
cloned history. Completeness check, observed 2026-11-29 in a fresh clone at the
same HEAD: `git rev-list --count HEAD` gave 11582 commits and
`git rev-parse --is-shallow-repository` gave `false`, so the search was not
limited by a shallow clone (read from source (2026-11-29, weston c8d00e2a1dbc)).

## 1. Findings from the main working tree

| # | Finding | Tag |
| --- | --- | --- |
| H1 | A recursive whole-word, case-insensitive search for `lease`, `leases`, `leasing`, `leased` over the clone (excluding `.git` and `po`) has **0 files with a hit**. Sanity check: a search for `non.desktop` does hit `libweston/backend.h`, `libweston/compositor.c`, `libweston/backend-drm/kms.c` | read from source (2026-11-29, weston c8d00e2a1dbc) |
| H2 | A search for `drm.?lease` and `wp_drm` over the same tree has **0 hits**. `wp_drm_lease_device_v1` does not occur at all | read from source (2026-11-29, weston c8d00e2a1dbc) |
| H3 | `protocol/` holds `ivi-application`, `ivi-hmi-controller`, `text-cursor-position`, `weston-content-protection`, `weston-debug`, `weston-desktop-shell`, `weston-direct-display`, `weston-fast-forward`, `weston-output-capture`, `weston-restricted-buffer`, `weston-test`, `weston-touch-calibration` (`.xml`) and `meson.build`. No lease XML. `protocol/meson.build` requires `wayland-protocols >= 1.47` | read from source (2026-11-29, weston c8d00e2a1dbc) |
| H4 | `meson_options.txt`, `meson.build`, `libweston/meson.build`, `libweston/backend-drm/meson.build` and `protocol/meson.build` contain no lease option or lease dependency (follows from H1) | read from source (2026-11-29, weston c8d00e2a1dbc) |
| H5 | Consequence: at this `main` commit there is **no built-in DRM lease support, no gating meson option, and no libdrm lease version requirement** in the tree. This agrees with the same absence read at `12.0.5` and `16.0.2` in `docs/weston-drm-lease-source-read.md` (T1 to T8, 2026-11-28) | read from source (2026-11-29, weston c8d00e2a1dbc) |

## 2. Questions of the item

| Question | Answer | Tag |
| --- | --- | --- |
| Commit that added `wp_drm_lease_device_v1` to Weston | None: the string is absent from `main` (H2) and `git log -S` finds no commit that adds or removes it (G1, G4) | read from source (2026-11-29, weston c8d00e2a1dbc) |
| Meson option and default | None exists in the tree (H4) | read from source (2026-11-29, weston c8d00e2a1dbc) |
| First release tag containing it | None: no commit adds it (G1), so no tag contains it. `12.0.5` and `16.0.2` trees have no lease code (H5 cites the 2026-11-28 reads) | read from source (2026-11-29, weston c8d00e2a1dbc); `git tag --contains` itself not run |
| Later changes to lease code | None (G1 to G4) | read from source (2026-11-29, weston c8d00e2a1dbc) |
| Does Weston's DRM backend consume `non-desktop` connectors without leasing | `libweston/backend-drm/kms.c` still references `non.desktop` | read from source (2026-11-29, weston c8d00e2a1dbc), only that the string occurs; its meaning not re-read |

## 3. Inference and board facts

- inferred: since `main`, `16.0.2` and `12.0.5` have no lease code, a Weston
  from upstream releases or a vendor fork that tracks them (NXP weston-imx,
  Toradex images) has no built-in `wp_drm_lease_device_v1` unless the vendor
  adds it by patch. The vendor patches are not read here (see
  `docs/weston-imx-lease.md` for those).
- Board facts are not measured here. No device was accessed.

## 4. Rerun

Re-clone and run the commands of section 1a. The clone was deleted after the read.

## For later items

- `proposal-refresh` and `weston-lease-matrix` can cite H1 to H5: upstream
  Weston `main` at `c8d00e2a1dbc` has no lease code, and neither do `12.0.5`
  and `16.0.2`. The lease route therefore stays with the AGL patches plus
  drm-lease-manager, not built-in Weston.
- They must not cite a "first release with lease support": none was found.
- `wp5-trace` must add a README.md link to this file if
  `scripts/check-readme-docs.sh` requires it; this item did not edit README.md.
- The clone was deleted after the read; re-clone to rerun section 4.
