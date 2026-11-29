# Weston lease conflict: R1 against the lease source read (WP5)

Written 2026-11-29 for plan #470 item `weston-lease-conflict`. Neither
`docs/weston-release-read.md`, `docs/weston-lease-version-matrix.md`,
`docs/weston-imx-lease.md` nor `docs/wp5-proposal.md` is edited here.

## 0. Result

R1 and `docs/weston-drm-lease-source-read.md` agree, and a fresh read on
2026-11-29 confirms both: **upstream Weston `12.0.5` and `16.0.2` contain no
DRM lease code, no `wp_drm_lease_device_v1` and no lease meson option.** The
"conflict" of `docs/weston-lease-version-matrix.md` exists only because that
matrix was written before the source-read doc was merged. Weston is neither a
lease source nor a lessee in these two tags.

Method: `git clone` of `https://gitlab.freedesktop.org/wayland/weston.git`
into a scratch directory (not committed), then `git grep` at each tag.
`main` and other branches were **not** read.

## 1. Pinned commits

| Tag | Tag object | Commit (peeled tag, `git rev-parse`) | Tag |
|-----|------------|------------------------------------------|-----|
| `12.0.5` | `0a82a10b7a7ce9f8d53353bd882cff45ad83ce01` | `3d2cd9978c68c6338e902e9369266dbe8c4766c3` | read from source (2026-11-29, 12.0.5); tag object observed (2026-11-29) by `git ls-remote` |
| `16.0.2` | `41d888493b03573ee455d3079bef57d8a1502f29` | `530ae6c769d2fd55ea5157542654810be81a3193` | read from source (2026-11-29, 16.0.2); tag object observed (2026-11-29) by `git ls-remote` |

Both commits equal those of `docs/weston-release-read.md` and
`docs/weston-drm-lease-source-read.md` §1.

## 2. Findings

| # | Finding | Tag |
|---|---------|-----|
| F1 | A whole-word, case-insensitive `git grep` for `lease`, `leases`, `leasing`, `leased`, `drm-lease`, `drm_lease` over the tag, `po` excluded: **no hit** | read from source (2026-11-29, 12.0.5), read from source (2026-11-29, 16.0.2) |
| F2 | `git grep -i -E` for `drm.?lease`, `wp_drm`, `lessee`, `lessor`, `CreateLease`, `po` excluded: **no hit**. So `drm_lease`, `wp_drm_lease_device_v1`, any `wp_drm*` name and `drmModeCreateLease` do not occur | read from source (2026-11-29, 12.0.5), read from source (2026-11-29, 16.0.2) |
| F3 | Why R1 is not a miss: `lease` without word boundaries matches `release` and `please` (hundreds of lines, for example `drm_plane_release_color_pipelines` at `libweston/backend-drm/colorops.c:1282` in 16.0.2). Only the whole-word search is meaningful, and it is the one R1 and the source read used. No search error is found: R1 was right | read from source (2026-11-29, 16.0.2) |
| F4 | `protocol/` in 16.0.2 holds `ivi-application`, `ivi-hmi-controller`, `text-cursor-position`, `weston-content-protection`, `weston-debug`, `weston-desktop-shell`, `weston-direct-display`, `weston-output-capture`, `weston-test`, `weston-touch-calibration` (all `.xml`) and `meson.build`. No lease XML | read from source (2026-11-29, 16.0.2); the same ten files for 12.0.5 per `docs/weston-drm-lease-source-read.md` T3 |
| F5 | `libweston/backend-drm/` in 16.0.2: `colorops.[ch]`, `drm-gbm.c`, `drm-internal.h`, `drm-kms-enums.h`, `drm-virtual.c`, `drm.c`, `fb.c`, `kms-color.c`, `kms.c`, `libbacklight.[ch]`, `meson.build`, `modes.c`, `state-helpers.c`, `state-propose.c`. No lease file | read from source (2026-11-29, 16.0.2) |
| F6 | `meson_options.txt` has 36 `option(` entries in 12.0.5 and 34 in 16.0.2; neither contains the word `lease` (F1). So there is **no meson option** that controls lease support, and no `weston.ini` key | read from source (2026-11-29, 12.0.5), read from source (2026-11-29, 16.0.2) |
| F7 | The DRM backend opens the card with `weston_launcher_open` (`libweston/backend-drm/drm.c:3314` in 12.0.5, `:4375` in 16.0.2). `drmSetMaster`, `drmDropMaster` and `drmModeCreateLease` do not occur in `libweston` | read from source (2026-11-29, 12.0.5), read from source (2026-11-29, 16.0.2) |
| F8 | The backend reads the connector `non-desktop` property (`kms.c:322`, `modes.c:157-162`, `modes.c:772` in 16.0.2) and calls `weston_head_set_non_desktop`. That marks a head not to be used for the desktop; it creates no lease | read from source (2026-11-29, 16.0.2) |

## 3. Which statement holds

- **R1 holds.** It matches F1 to F3 on both tags. (read from source
  (2026-11-29))
- **`docs/weston-drm-lease-source-read.md` holds** in its K1 and T1 to T8
  results: the name `wp_drm_lease_device_v1` does not occur. Its K5 to K7
  (introducing version, option, keys) have the answer "none in these tags":
  there is no option or key to name. (read from source (2026-11-29))
- **The matrix's "Conflict to settle" is stale**: its premise (second doc not
  merged) no longer holds, and the two docs do not disagree. (observed
  (2026-11-29), by comparing the files on the tip)
- **Not settled:** whether `main` or any later release has lease support, and
  from which version. Not read.

## 4. Lessor or lessee: `docs/wp5-lease-route-sequence.md` B0

- B0 ("Weston has no lease source") is **confirmed for `12.0.5` and
  `16.0.2`**: F1, F2, F5 and F6. Weston also has no lessee code in them (F2:
  no `lessee`, no `CreateLease`, no `drm-lease` option). The only lessee code
  near Weston is AGL's `--drm-lease=<name>` patch for 13.0.x, which is not in
  either tag (read from source (other doc), `docs/weston-imx-lease.md` S7,
  S8).
- B0's last sentence ("Newer trees (`main`) were not searched") stays true.
  B0 must not be widened beyond these two tags.
- F7 backs B1: no explicit master call in the backend. That "master comes
  with the session" is still inferred.

## 5. Not read

- Weston `main`, other branches, tags `13.0.x` to `15.0.x`.
- The `wayland-protocols` XML of `drm-lease-v1` (B2 of the sequence doc stays
  inferred).
- Any Weston build on a board.

## Edits for proposal-refresh / weston-lease-matrix

- `weston-lease-matrix`: replace "Conflict to settle" with "settled
  2026-11-29: [weston-lease-conflict-source.md](weston-lease-conflict-source.md)
  reads both tags; no lease code". Drop "not merged" for
  `weston-drm-lease-source-read.md`.
- `weston-lease-matrix`: upstream cells for `12.0.5` and `16.0.2` may say
  "no lease code, no meson option, no protocol XML; read from source
  (2026-11-29)", with the commits of section 1. Add "`main`: not read".
- `proposal-refresh`: say "not in `12.0.5` or `16.0.2`", never "Weston has no
  lease support" without the tags. Cite F6 for "no meson option to enable".
- `docs/wp5-lease-route-sequence.md` B0: may cite this doc as a fresh read at
  the same commits; keep the `main` caveat.
- `docs/weston-release-read.md` R1: may add that a substring search finds only
  `release` and `please` noise (F3).
