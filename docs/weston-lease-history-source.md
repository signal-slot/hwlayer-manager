# Weston lease-support history (`wp_drm_lease_device_v1`): clone refused, history not read

Written 2026-11-29 for plan #470 item `weston-lease-history-read`.
Nothing in this file was read from a Weston clone: the clone was refused.

## 0. Status

- Attempt (2026-11-29): `git clone https://gitlab.freedesktop.org/wayland/weston.git`
  into this task's `$TMPDIR`. **observed (2026-11-29, worker)**: the worker's
  permission layer answered "This command requires approval" and the clone did
  not run. Earlier attempts with `cd` plus `git clone`, and with `git clone -q`
  chained with `date`, were refused with similar messages. This is a worker
  permission block, not a server error. Not read: whether the server itself
  would have served the clone.
- Pinned Weston `main` commit id: **not read** (no clone exists, so no HEAD id
  and no fetch date).
- `docs/weston-drm-lease-source-read.md` records the same block on 2026-11-28
  and its later first-hand read of tags `12.0.5` and `16.0.2`. That file is not
  edited here.

## 1. Questions of the item and their status

| Question | Status |
| --- | --- |
| Commit(s) that added `wp_drm_lease_device_v1` support to the DRM backend | not read |
| Meson option gating it: name, default, libdrm version needed | not read |
| First release tag containing it | not read |
| Does `12.0.5` contain it | read-from-source status lives in `docs/weston-drm-lease-source-read.md`; not re-read here, so not read |
| Does `16.0.2` contain it | same: not read here |
| Later commits touching the lease code (fixes, renames, option changes) | not read |

## 2. Board and image facts

Not measured here. No board, device or image was accessed. What a vendor fork
(NXP weston-imx) or the Toradex image would contain: not read, and nothing is
inferred here, because no history was read to infer from.

## 3. Commands for whoever has clone access

```
git clone https://gitlab.freedesktop.org/wayland/weston.git
git -C weston rev-parse HEAD
git -C weston log -S wp_drm_lease_device_v1 --reverse --format='%H %ad %s' --date=short
git -C weston log -S drm_lease --reverse --format='%H %ad %s' --date=short -- libweston protocol meson.build meson_options.txt
git -C weston tag --contains <commit>
```

Their output is not read; no result is claimed.

## For later items

- `proposal-refresh` and `weston-lease-matrix` can cite nothing from this file
  about the first lease release. They can cite only that the history is
  **not read** as of 2026-11-29 and that the tag-level reads remain in
  `docs/weston-drm-lease-source-read.md`.
- `wp5-trace` must add a README.md link to this file if
  `scripts/check-readme-docs.sh` requires it; this item did not edit README.md.
- Re-run the item once a clone is permitted.
