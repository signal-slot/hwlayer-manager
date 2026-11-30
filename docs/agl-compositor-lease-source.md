# agl-compositor: DRM lease support at a pinned tag

Status: **not read.** The clone of agl-compositor could not be made in this
run, so none of the four questions below is answered from source. This file
records the pin and what is already known from `docs/agl-weston-version-source.md`,
and lists what a re-run has to read. Nothing here is inferred without a tag.

## 1. Pin

- Observed (2026-11-30): `git ls-remote --tags` of
  `https://gerrit.automotivelinux.org/gerrit/src/agl-compositor` answered.
  The newest release tag is `unagi_21.0.4` (also `unagi/21.0.4`; tag object
  `fef11027e8e215067235104be84181fb49a4251b`). Both unagi tag spellings and
  the other `unagi_21.0.x` tags peel to the same commit,
  `cea35f44d1e60ed2d67c6556eba6b7777d5f66ce`. The newest tag by version order
  is a different series from the `vimba` branch below: no `vimba` tag was
  listed.
- Read from source (2026-11-28), `docs/agl-weston-version-source.md` S3: the
  `vimba` recipe pins agl-compositor `AGL_COMPOSITOR_VERSION = "0.0.24"` and
  has `PACKAGECONFIG[drm-lease] = "-Ddrm-lease=true,-Ddrm-lease=false,drm-lease-manager"`.
  That doc names the `vimba` branch of `meta-agl`, not a tag; so the tag to
  read is `unagi_21.0.4` (the newest release tag, the fallback the task
  allows) and the commit above is the pin. Whether `vimba` matches it is not
  checked.
- Observed (2026-11-30): `git clone`, `git fetch` of the tag and the Gerrit
  gitiles view (`/plugins/gitiles/...`, HTTP 404) were all unavailable; the
  cgit host (`git.automotivelinux.org`) returned an anti-bot block page. The
  tree at the pin was therefore never opened.

## 2. The four questions

| # | Question | Answer | Tag |
|---|---|---|---|
| 1 | Does agl-compositor lease outputs itself, or link libweston's lease code? | not found (source not read) | not found |
| 2 | Coexistence with drm-lease-manager on one card; config keys in meson options or ini | not found. Only the recipe-level fact in S1 is known: a `drm-lease` meson option exists at the pinned recipe and depends on `drm-lease-manager` | not found (option name: read from source, 2026-11-28, recipe only) |
| 3 | libweston version built against | not found | not found |
| 4 | Licence of the files read, from headers | not found; no file was read | not found |

## 3. What a re-run has to do

1. Clone the repository, check out `unagi_21.0.4`, record
   `git rev-parse HEAD` and compare it with the commit in S1.
2. `grep -rn` for `drm_lease`, `lease`, `wp_drm_lease_device_v1`,
   `drm-lease-manager` over `src/`, `meson.build`, `meson_options.txt`, `doc/`
   and any `*.ini`, and `git log -S drm_lease`.
3. Read `meson.build` for the `dependency('libweston-...')` line, and the
   header of each file read for its licence.
4. Fill S2 with `read from source (date)` plus file:line for each finding.

## 4. Not measured

No behaviour of agl-compositor with or without drm-lease-manager was run
(not measured, 2026-11-30).
