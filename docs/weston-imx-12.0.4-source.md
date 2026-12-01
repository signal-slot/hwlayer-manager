# NXP weston-imx 12.0.4 read from source: lease, plane and master code (WP5-01, WP5-02)

This is a **source read, not a board result**. Read on 2026-12-01 from a
shallow git clone; nothing was built, run or measured and no board was
touched. It closes the open part of row O8 of `docs/weston-imx-lease.md`
("12.0.4.imx not read from source") as far as source can. The question
whether the image's Weston really is this commit stays with the board
observation of 2026-11-28 in that doc. It edits neither
`docs/weston-imx-lease.md` nor `docs/weston-imx-nxp-read.md`.

Tag used on every row: **read from source (2026-12-01)**. Anything else is
named as *inferred* or *not measured*.

## 1. What was read (pin)

Clone of `https://github.com/nxp-imx/weston-imx.git`, branch
`weston-imx-12.0.4` (depth 300), plus branch `weston-imx-12.0.5` fetched into
the same clone for the diff.

| Label | Commit | Commit date | Note |
| --- | --- | --- | --- |
| **NXP 12.0.4** | `de7f8df4b4275e9bb345cacab6962d1a490d9eab` | 2024-10-14 (author date 2024-08-19) | `meson.build` line 3: `version: '12.0.4'`. Subject: "LF-13078 backend-drm: fix drm plane repeated picked when do state propose". Source: <https://github.com/nxp-imx/weston-imx/tree/de7f8df4b4275e9bb345cacab6962d1a490d9eab> |
| NXP 12.0.5 | `a29bbd0f65e68b9beda47a94144bd9b2801c42cb` | 2025-09-23 | The commit `docs/weston-imx-nxp-read.md` read. Source: <https://github.com/nxp-imx/weston-imx/tree/a29bbd0f65e68b9beda47a94144bd9b2801c42cb> |

`de7f8df` is **not** an ancestor of `a29bbd0` in this clone (`git merge-base`
returns `2886a62fb0106a370b5ebbc18a6a7f0197aa91d1`, dated 2024-04-23), so the
two NXP branches are not a linear history. The comparison below is therefore a
tree diff (`git diff de7f8df a29bbd0`), not a commit walk. A commit count
between them (`rev-list de7f8df..a29bbd0` = 83) is a count of branch-side
commits, not a measure of change size. | read from source (2026-12-01)

## 2. Lease code: none at 12.0.4

| # | Search (tree at `de7f8df`) | Result | Tag |
| --- | --- | --- | --- |
| A1 | whole-word, case-insensitive `lease`, `leases`, `leasing`, `leased`, `drm-lease`, `drm_lease` over the whole tree (`.git` and `*.po` excluded) | no match | read from source (2026-12-01) |
| A2 | `wp_drm_lease`, `drm_lease`, `drmModeCreateLease` under `libweston/` and `protocol/` | no match | read from source (2026-12-01) |
| A3 | `drmSetMaster`, `drmDropMaster` under `libweston/` | one match: `libweston/backend-drm/kms.c:1548` (`drmSetMaster`). No `drmDropMaster` | read from source (2026-12-01) |
| A4 | `lease` as a plain substring | not searched separately. The whole-word search A1 would miss a name such as `drmlease` or `lessee`; those spellings were not searched | not read |

Conclusion: NXP weston-imx 12.0.4 has no DRM lease support: no
`wp_drm_lease_device_v1` global, no lease request, no `drmModeCreateLease`.
That matches the 12.0.5 result in `docs/weston-imx-nxp-read.md` §1. A Weston
build from this source cannot hand a connector to a lessee by itself. The
route in this project (`drm-lease-manager` run next to the compositor) is a
separate question that this read does not touch. | read from source (2026-12-01)

## 3. `git diff de7f8df..a29bbd0 -- libweston/backend-drm/`

The diff is **empty**. The tree object of `libweston/backend-drm` is the same
at both commits (`d942166afc9cff2f67da18ef3e4ee0b0343de6be`), and so is the
one of `include/libweston/backend-drm.h` blob
(`881db4fe3fdc0336d642ac78e2741c8ac85b8229`). So nothing in the DRM backend
touches plane assignment, master handling or leasing differently between 12.0.4
and 12.0.5. Every DRM-backend finding of `docs/weston-imx-nxp-read.md` about
the backend therefore carries over by identity, and the line numbers in that
doc equal those in §4. | read from source (2026-12-01)

The whole-tree diff is small: 5 files, +18 −5 lines.

| File | Change | Tag |
| --- | --- | --- |
| `meson.build` | `version: '12.0.4'` to `'12.0.5'` | read from source (2026-12-01) |
| `libweston/renderer-g2d/g2d-renderer.c` | +9 −3: read format `PIXMAN_x8r8g8b8` when `g2d_hardware_available == 1` (else `a8r8g8b8`); `has_bind_display` instead of `bind_display`; a Y-flip condition under `ENABLE_IMXG2D` | read from source (2026-12-01) |
| `libweston/screenshooter.c` | +4 | read from source (2026-12-01) |
| `libweston/input.c` | +1 (`weston_view_update_transform(view)`) | read from source (2026-12-01) |
| `shared/config-parser.c` | +3 −1: a `"none"` modifier string handled as an `else if` that sets `mod = 0` | read from source (2026-12-01) |

None of these is plane assignment, master handling or leasing. The
`g2d-renderer.c`, `screenshooter.c`, `input.c` and `config-parser.c` hunks were
read only as diffs, not in context. | read from source (2026-12-01)

## 4. Findings L2 and H5 to H7 of `docs/weston-imx-nxp-read.md` at 12.0.4

Paths are relative to the tree root; `backend-drm/` is `libweston/backend-drm/`.
Line numbers are at `de7f8df`.

| Finding | Holds at 12.0.4? | file:line at 12.0.4 | Tag |
| --- | --- | --- | --- |
| **L2** `drmSetMaster` is the only master call in `libweston/`; before an atomic commit it tests `drmGetMagic`/`drmAuthMagic` and calls `drmSetMaster` if that fails | **Yes**, unchanged. Only match for `drmSetMaster`/`drmDropMaster` in `libweston/`; the comment reads "drm master was set by systemd in PM test, try to set the master back." The call sits directly before `drmModeAtomicCommit` | `backend-drm/kms.c:1544-1551` (`drmSetMaster` at `:1548`, commit at `:1550`) | read from source (2026-12-01) |
| **H5a** `dtrc_table_ofs` plane property written for overlay planes with a non-linear FB modifier | **Yes** | property table `backend-drm/kms.c:104`; write `:1381-1386` (condition: `fb->dtrc_meta != plane->dtrc_meta`, overlay plane, `modifier != DRM_FORMAT_MOD_LINEAR`) | read from source (2026-12-01) |
| **H5b** DTRC meta carried from dmabuf into the FB | **Yes** | `backend-drm/fb.c:471`; request `add_dtrc_meta` in `linux-dmabuf.c:351-378` | read from source (2026-12-01) |
| **H5c** format table adds `DRM_FORMAT_MOD_LINEAR` for the plane's formats | **Yes** at the line given. Line 595 is inside the per-format loop at `:590-597` and adds `DRM_FORMAT_MOD_LINEAR` to each format. Whether the "instead of `DRM_FORMAT_MOD_INVALID` where a plane lists no modifiers" part holds was not re-derived here (the surrounding code beyond the loop was not read) | `backend-drm/kms.c:590-597` | read from source (2026-12-01) |
| **H6a** primary plane gets `IN_FENCE_FD` from the GBM surface or G2D | **Yes** | fence taken `backend-drm/kms.c:1189-1198` (GBM `:1192-1193`, G2D `:1197`); written `:1354-1361`; property name `:95` | read from source (2026-12-01) |
| **H6b** HDR10 metadata via `zwp_hdr10_metadata_v1` written to the connector blob | **Yes** | global created `backend-drm/drm.c:4198-4200`, handlers `:3847-3915`; connector property `HDR_OUTPUT_METADATA` `backend-drm/kms.c:185`, written `:1255-1261` and `:1304-1307`, blob freed `:1590-1592` | read from source (2026-12-01) |
| **H6c** HDCP updates and HDR changes add `DRM_MODE_ATOMIC_ALLOW_MODESET` | **Yes** | HDR `backend-drm/kms.c:1261`; HDCP `:1296`, `:1308` (other ALLOW_MODESET sites at `:1207`, `:1212`, `:1526` are DPMS, writeback and the modeset path) | read from source (2026-12-01) |
| **H7** legacy path: asserts of source/destination equal to the mode size removed | **Yes in effect, with a correction of wording.** `drm_output_apply_state_legacy` has only asserts `src_x == 0`, `src_y == 0`, `dest_x == 0`, `dest_y == 0` and `in_fence_fd == -1`. No assert compares the primary's size with the mode size. Whether upstream has such asserts was not re-read here (that is the 12.0.5 doc's comparison) | `backend-drm/kms.c:842-847` | read from source (2026-12-01) |

Row L2 and the rows H5 to H7 hold at 12.0.4 because §3 shows the backend tree is
identical at both commits; the table above is a re-read of the lines, not only
that inference. | read from source (2026-12-01)

## 5. What was not read

- Upstream Weston at the base of 12.0.4 (the two branches share only
  `2886a62`); this doc compares NXP 12.0.4 with NXP 12.0.5, not with upstream.
  The upstream comparison of `docs/weston-imx-nxp-read.md` is against upstream
  12.0.5.
- Plane assignment logic itself (`backend-drm/state-propose.c`): not opened.
  Only the identity of the tree with 12.0.5 is claimed for it. Commit subjects
  such as `LF-13078` and `f3d203c` / `e24c814` (plane assignment, underlay) were
  seen in `git log`, not their diffs.
- The body of `libweston/renderer-g2d/g2d-renderer.c`, `linux-dmabuf.c`
  beyond the lines in §4, and every non-DRM backend.
- The Yocto recipe, patches and configure options of the image: whether the
  image's package is built from this branch is **not established by this
  read**. The image's own `weston --version` and package name are the board
  observation in `docs/weston-imx-lease.md` (2026-11-28); matching `12.0.4`
  there with `meson.build` here is *inferred*, not shown (no commit hash was
  read on the board).
- Runtime behaviour of any of this: **not measured**.

## 6. How O8 of `docs/weston-imx-lease.md` should be updated

For the owner of that file (this item does not edit it):

- Replace "not read from source" in O8 with: NXP weston-imx branch
  `weston-imx-12.0.4` at `de7f8df4b4275e9bb345cacab6962d1a490d9eab`
  (`meson.build` `12.0.4`) was read on 2026-12-01 (this file); it has no lease
  code (§2, search A1/A2), and `libweston/backend-drm` is byte-identical to
  12.0.5 (§3), so S3's findings, L2 included, apply to it (§4).
- Keep the caveat that the link between the image's `12.0.4.imx` and this
  commit is *inferred* (§5), and that behaviour on the board stays
  *not measured* by this read.
- Do not turn "no lease support in the source" into a statement about the
  image's build or its lease route; that needs the board observation.
