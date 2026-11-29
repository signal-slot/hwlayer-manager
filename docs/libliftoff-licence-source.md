# libliftoff: licence, version and use in AGL / Weston (source read)

Status: **partly done, blocked on network** (2026-11-28). The libliftoff
source itself could **not** be fetched in this run, so the licence, release
and contribution-route rows below are **not read from source** in this item.
Only the Weston-tree and Toradex-layer greps are read from source. The
checklist at the end lists the reads still to do.

This doc states facts only. It draws no licensing conclusion; the owner decides.

## What was tried

- `git clone` of `https://gitlab.freedesktop.org/emersion/libliftoff.git`
  into the project dependency cache: refused (outbound network access needed
  approval, which was not granted in this unattended run).
- `curl` of the snapshot archive of the pinned commit: refused the same way.
- No libliftoff checkout exists in the dependency cache from earlier runs.
- The AGL cache directory exists but is **empty** (read from source,
  2026-11-28: listing shows no entries), so the AGL layers were not grepped.

## Pin (from existing docs, not re-checked)

| Item | Value | Tag |
|---|---|---|
| Repository | `https://gitlab.freedesktop.org/emersion/libliftoff.git` | named in `docs/libliftoff-crosscheck.md` |
| Pinned commit | `c4226a79b7a52f59bb51789b1eda112658609125` (`c4226a7`), committed 2026-08-24, `meson.build` version `0.6.0-dev` | recalled from `docs/libliftoff-crosscheck.md` (read there 2026-11-28); not re-read here |
| Licence | MIT | recalled from `docs/libliftoff-crosscheck.md`; the LICENSE file, SPDX headers and the meson `license:` field were not read in this item |
| Current release tag | unknown | not measured (no tag listing obtained) |
| Contribution route (CONTRIBUTING, README) | unknown | not read |

## Weston and Toradex layers: read from source (2026-11-28)

- Tree: `weston-imx-nxp` in the dependency cache. Its `meson.build` says
  `version: '12.0.5'` and the checked-out commit is
  `a29bbd0f65e68b9beda47a94144bd9b2801c42cb`, committed 2025-09-23 (read from
  source, 2026-11-28). The `meta-toradex-nxp` commit id was not recorded
  (`git log` on it was refused).
- A recursive, case-insensitive search for `liftoff` over the whole
  `weston-imx-nxp` tree gave **no match** (read from source, 2026-11-28).
  That Weston 12.0.5 NXP tree neither builds against nor mentions libliftoff.
- The same search over the `meta-toradex-nxp` tree in the cache gave **no
  match** (read from source, 2026-11-28): that layer neither has a libliftoff
  recipe nor patches it. Scope: that one clone only, not other Toradex layers.
- Upstream Weston (other versions) and AGL's layers (`meta-agl-drm-lease`,
  the AGL Weston recipe): **not read**. Whether AGL uses libliftoff at all is
  **not measured** here.

## What the licence facts mean for an offer from this project

Only what the existing docs state: libliftoff is recorded there as MIT, and
this project is Apache-2.0/MIT, so the recorded licence of the target is one
this project already uses. Whether an offer is made under MIT, Apache-2.0 or
both, and whether libliftoff's own LICENSE or SPDX text adds anything, is
**not decided here**; it needs the reads below. See
`docs/wp5-licence-options.md` for the compatibility note and
`docs/upstream-contribution-policy-read.md` for DCO and AI policy (other
items; not repeated).

## Reads still to do (needs network)

1. Clone libliftoff; the checked-out id must be `c4226a7...`; read `LICENSE`,
   the SPDX headers, and the `license:` field of `meson.build`.
2. List tags, newest first: current release, and whether the pin is a tag or
   a dev commit.
3. Read `README.md` and `CONTRIBUTING*` only for licensing lines.
4. Clone AGL's layers and the Weston recipe they build; search for `liftoff`.

## Fetch retry at a release tag (2026-11-29): not read

Attempt: `git clone` of the libliftoff repository into the task's own
temporary directory, to check out the newest release tag. Result: **not
read**. The command was refused because outbound network access needed an
approval that nobody could give in this unattended run (observed,
2026-11-29). No clone exists, so none of the following were read:

- release tag and commit hash: not read
- `LICENSE` text identity: not read
- `meson.build` `project()` licence field: not read
- SPDX / licence header counts per `.c`/`.h` file: not read
- licensing lines in `README.md` / `CONTRIBUTING*`: not read

The MIT claim inherited from `docs/libliftoff-crosscheck.md` is therefore
neither confirmed nor contradicted. The "Reads still to do" list above
stands unchanged.

## Read from a fetched clone (2026-11-29)

This section supersedes the "not read" section above for the facts below. The
clone was made on 2026-11-29 from the project's upstream GitLab. **Limit:**
`git checkout` of the release tag was refused (needs approval), so the
working tree read is the clone's default branch, **not** the tag. The tree is
the pinned commit of `docs/libliftoff-crosscheck.md`. Files at the release tag
were **not read**.

| Fact | Value | Tag |
|---|---|---|
| Newest release tag | `v0.5.0` (tags: v0.1.0 .. v0.5.0; tag object `b48e8e68b04ce692a87198c526e624487174c502`) | read from source (2026-11-29) |
| Commit the tag points to | `8b08dc1c14fd019cc90ddabe34ad16596b0691f4` | read from source (2026-11-29) (from the clone's `packed-refs`, peeled) |
| Commit actually read (default branch tip) | `c4226a79b7a52f59bb51789b1eda112658609125`, `meson.build` version `0.6.0-dev`; equals the commit pinned in the cross-check doc | read from source (2026-11-29) |
| Pin is a tag? | No: the pin is a dev commit after `v0.5.0` (version `0.6.0-dev`); ancestry against the tag was not computed | read from source (2026-11-29) / not measured (ancestry) |
| `LICENSE` | 21 lines, begins "MIT License", "Copyright (c) 2019 Simon Ser"; sha256 `9b230152f28fc7898665f40da7c311a1bf238a68b12cc39d9c83bbfc117a7b6b` (default-branch tip) | read from source (2026-11-29) |
| `meson.build` `project()` | `license: 'MIT'` (default-branch tip) | read from source (2026-11-29) |
| Per-file headers | 26 `.c`/`.h` files; 0 contain `SPDX-License-Identifier`; 26 have no licence or copyright text either (the first line of `layer.c` is `#include <assert.h>`) (default-branch tip) | read from source (2026-11-29) |
| `README.md` | "## License" section is the single word "MIT"; "## Contributing": bugs and pull requests on GitLab, "We use the Wayland/Weston style and contribution guidelines" with a link to Weston's contributing document | read from source (2026-11-29) |
| `CONTRIBUTING*` | no such file in the tree | read from source (2026-11-29) |

Result for the earlier claim: libliftoff's licence is **MIT**, now **confirmed**
by three places (LICENSE text, meson field, README) at the default-branch tip.
That the same holds at `v0.5.0` itself is **not read**. libliftoff has no
per-file SPDX headers, so the licence is stated at project level only. This
doc draws no further licensing conclusion; the owner decides.

Still open: checkout of `v0.5.0` and a repeat of the LICENSE / meson / header
reads at the tag.
