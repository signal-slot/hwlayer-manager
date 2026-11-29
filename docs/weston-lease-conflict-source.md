# Weston lease conflict: R1 against the lease source read (WP5)

Written 2026-11-29 for plan #470 item `weston-lease-conflict`. Neither
`docs/weston-release-read.md`, `docs/weston-lease-version-matrix.md`,
`docs/weston-imx-lease.md` nor `docs/wp5-proposal.md` is edited here.

## 0. Status: pins observed; the clone was refused, so no new source read

The item asked for a clone of `https://gitlab.freedesktop.org/wayland/weston.git`
at `12.0.5` and `16.0.2` and a fresh grep. On 2026-11-29 the worker's
permission layer refused `git clone` (full, and `--bare --filter=blob:none
--depth 1`). `git ls-remote` worked. So:

- **No line in this doc is "read from source (2026-11-29)".** Nothing here is
  a new grep of a Weston tree.
- Section 1 is **observed (2026-11-29)** (`git ls-remote`).
- Sections 2 and 3 restate reads made by other docs on 2026-11-28, each tagged
  **read from source (other doc)** with the doc and row.
- The settlement in section 3 is **inferred** from those reads. The fresh
  grep of section 5 is **not read**.

## 1. Tag and commit pins

| Tag | Tag object | Target commit | Tag |
|-----|------------|---------------|-----|
| `12.0.5` | `0a82a10b7a7ce9f8d53353bd882cff45ad83ce01` | `3d2cd9978c68c6338e902e9369266dbe8c4766c3` | observed (2026-11-29), `git ls-remote` of the Weston URL, peeled `^{}` ref |
| `16.0.2` | `41d888493b03573ee455d3079bef57d8a1502f29` | `530ae6c769d2fd55ea5157542654810be81a3193` | observed (2026-11-29), same command |

Both commits equal the ones in `docs/weston-release-read.md` (rows of its
tag table) and `docs/weston-drm-lease-source-read.md` §1.

## 2. What the two docs say

| Doc | Statement | Tag |
|-----|-----------|-----|
| `docs/weston-release-read.md` R1 | Whole-word search for `lease`, `leases`, `leasing`, `leased`, `drm-lease`, `drm_lease` over both trees (`*.po` excluded): no hit | read from source (other doc), 2026-11-28, `530ae6c`, `3d2cd99` |
| `docs/weston-drm-lease-source-read.md` T1 to T8 | Same search on `12.0.5` and `16.0.2`: no hit. Also `drm.?lease` and `wp_drm`: no hit. `protocol/` holds ten Weston XML files plus `meson.build`, no lease XML. `libweston/backend-drm/` has no lease file. `meson_options.txt` has 36 (`12.0.5`) and 34 (`16.0.2`) options, no `lease` word | read from source (other doc), 2026-11-28, `3d2cd99` and `530ae6c` |
| `docs/weston-drm-lease-source-read.md` K4 to K7 | Which version introduced `wp_drm_lease_device_v1`, the meson option and the `weston.ini` keys: not established | not read (other doc) |
| `docs/weston-lease-version-matrix.md` "Conflict to settle" | Describes the second doc as "not merged" | stale: the doc is now on the tip (checked 2026-11-29) |
| `docs/weston-lease-history-source.md` | Does not exist on the tip (checked 2026-11-29) | observed (2026-11-29) |

## 3. Which statement holds

- **There is no conflict on the tip.** The matrix wrote its conflict when the
  lease source read was not merged. That doc is now merged, and its T1 to T8
  repeat R1's result first hand on both tags. Both docs say: no lease code in
  `12.0.5` or `16.0.2`. (read from source (other doc); the agreement itself is
  observed (2026-11-29) by comparing the files)
- **R1 and the source read are not independent.** The same author line used
  the same search terms on the same commits, so agreement is a repeat, not a
  second method. (inferred)
- **No cause of an R1 miss is found.** A miss would need the feature under a
  spelling R1 did not search. R1's terms plus T2's `drm.?lease` and `wp_drm`
  cover `drm-lease`, `drm_lease`, `lease` and `wp_drm_lease_device_v1`. No
  search error is identified. (inferred)
- **What stays open:** the search was on text. A fresh `git grep` and `git
  ls-tree` at the pins, and a read of `main`, have not been done by this item
  (not read). If a lease implementation existed in either tag, both earlier
  searches would have to be wrong; nothing in the repository suggests that.
- **The statement that holds, until section 5 is run:** upstream Weston
  `12.0.5` and `16.0.2` have no `wp_drm_lease_device_v1` support. (inferred
  from two 2026-11-28 reads of the same commits)

## 4. Lessor or lessee, and `docs/wp5-lease-route-sequence.md` B0

- B0 says Weston "has no lease source". It cites R1 and `docs/weston-imx-lease.md`
  S3 to S5, and says newer trees were not searched. That is consistent with
  section 3: **B0 is not contradicted**, but it is not confirmed by a new code
  read either. (inferred)
- Lessee: the only lease code seen near Weston is AGL's `--drm-lease=<name>`
  client patch (13.0.x, `Upstream-Status: Pending`), where Weston takes an fd
  from `drm-lease-manager`. It is not in either tag. (read from source (other
  doc), `docs/weston-imx-lease.md` S7, S8)
- The B0 wording "no lease source" is a claim about these two tags. It must
  not be widened to "Weston cannot be a lease source", since `main` was not
  read and K5 to K7 are open. (inferred)

## 5. What a worker allowed to clone must run (not run here)

1. `git clone` Weston; `git rev-parse 12.0.5^{commit} 16.0.2^{commit}` must
   print the two commits of section 1.
2. At each tag: `git grep -n -i -E 'drm.?lease|wp_drm|lease'` and `git
   ls-tree -r --name-only <tag> | grep -i lease`; read `meson_options.txt`,
   `libweston/backend-drm/meson.build`, `protocol/meson.build`.
3. On `main` (record commit and date): `git log -S wp_drm_lease_device_v1
   --reverse`, then `git tag --contains <commit>` for the first release (K5).
4. Tag each result `read from source (date, tag)`; fill K4 to K7.

## Edits for proposal-refresh / weston-lease-matrix

- `weston-lease-matrix`: replace the "Conflict to settle" section with "no
  conflict on the tip: both docs say no lease code in `12.0.5` and `16.0.2`"
  and drop "not merged" for `weston-drm-lease-source-read.md`.
- `weston-lease-matrix`: keep the two upstream cells at "no lease code (read
  from source (2026-11-28))", and add that `main` is not read.
- `proposal-refresh`: do not write that Weston has built-in lease support, and
  do not write that it lacks it on `main`. Say "not in `12.0.5` or `16.0.2`".
- `proposal-refresh` / `docs/wp5-lease-route-sequence.md` B0: narrow the
  wording to the two tags.
- All: if a later worker can clone, section 5 turns this doc's inferred rows
  into read-from-source rows.
