# Weston version and lease support across the images involved (matrix)

Written 2026-11-29 from the source docs merged in this repository on that
date. Nothing here was run, fetched or measured, and no board was touched.
Each cell repeats the tag and date of its source doc (**read from source**,
**inferred**, **not read**). A cell marked **not read** has a source doc that
is not merged yet; it says nothing about the image. Where two source docs
disagree, the conflict is named under the table.

## Matrix

| Image or source | Weston version | Where lease support comes from | Build option that enables it | Source doc and tag | Board observation |
|---|---|---|---|---|---|
| Upstream Weston 16.0.2 (tag target `530ae6c769d2fd55ea5157542654810be81a3193`) | 16.0.2. Read from source (2026-11-28) | None found: a whole-word search for lease terms over the tree had no hits (row R1). Read from source (2026-11-28). The dedicated read of the built-in `wp_drm_lease_device_v1` is **not read** (doc not merged) | None found. Read from source (2026-11-28) | [weston-release-read.md](weston-release-read.md) §2 row R1, read from source (2026-11-28). Dedicated lease read (`docs/weston-drm-lease-source-read.md`): **not read** | n/a (not an image on the board) |
| Upstream Weston 12.0.5 (tag target `3d2cd9978c68c6338e902e9369266dbe8c4766c3`) | 12.0.5. Read from source (2026-11-28) | None found, same search (row R1). Read from source (2026-11-28) | None found. Read from source (2026-11-28) | [weston-release-read.md](weston-release-read.md) §2 row R1, read from source (2026-11-28). Dedicated lease read: **not read** | n/a |
| NXP `weston-imx-12.0.5` (`a29bbd0f65e68b9beda47a94144bd9b2801c42cb`), selected by NXP `meta-imx` for `imx-nxp-bsp` | `meson.build` says 12.0.5 (recipe `12.0.5.imx`). Read from source (2026-11-28) | No lease code at this revision (0 hits, rows S3 to S5; also none at `weston-imx-14.0.2` and `weston-imx-15.0.1`). Read from source (2026-11-28). NXP's changes on top of upstream 12.0.5 beyond that search: **not read** (`docs/weston-imx-nxp-read.md` not merged) | No `lease` or `drm-lease` PACKAGECONFIG entry or meson option in the recipe; `kms` maps to `-Dbackend-drm=true`. Read from source (2026-11-28) | [weston-imx-lease.md](weston-imx-lease.md) rows L2 to L4 and S3 to S5, read from source (2026-11-28); [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md) §3, read from source (2026-11-28). Full NXP diff read: **not read** | n/a |
| Toradex BSP 7.8.0, Verdin iMX95 (layers `meta-toradex-nxp` `b0b9f0fd9d3e4854e3d764bcd2b383b337318f3a` and `meta-toradex-bsp-common` `8f13083c771e7187b61eb83e5ae216498e55864a`, branch heads on the read date) | Neither Toradex layer sets a Weston version or provider. Read from source (2026-11-28). The version on the image follows NXP's `weston_12.0.5.imx` only if the image uses the `imx-nxp-bsp` override: inferred (2026-11-28), not confirmed | None in the Toradex layers: no Weston recipe, no `lease` match; `weston-init.bbappend` only appends to `weston-init`. Read from source (2026-11-28) | None. `weston-init`'s PACKAGECONFIG is not the compositor's meson option set. Read from source (2026-11-28) | [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md) §2 and §3, read from source and inferred (2026-11-28); [weston-imx-lease.md](weston-imx-lease.md) row L8, inferred (2026-11-28). Torizon OS, `meta-freescale`, oe-core `weston` recipe and the 7.8.0 manifest: **not read** | See [weston-imx-lease.md](weston-imx-lease.md) L8 and the imx95-weston-version result |
| AGL `meta-agl` tag `unagi_20.92.0` (`8611917335f6d1f5b29ea495c8f4c2c914183e8a`), layer `meta-agl-drm-lease` | The bbappend applies to upstream-based Weston 13.0.x from OE-core, not `weston-imx`. Read from source (2026-11-28). Version AGL ships by default: **not read** (`docs/agl-weston-version-source.md` not merged) | AGL patches: a `--drm-lease=<name>` option; Weston is a lease **client** that takes an fd from `drm-lease-manager` through `libdlmclient`, not a Wayland lease protocol. Patch headers say `Upstream-Status: Pending`. Read from source (2026-11-28). Full patch read: **not read** (`docs/agl-drm-lease-patches-source.md` not merged) | The `agl-drm-lease` AGL feature enables the bbappend (row S7). Read from source (2026-11-28). `agl-compositor` has a `drm-lease` PACKAGECONFIG (`-Ddrm-lease=true`); it is not Weston and was not read further (row S10). Read from source (2026-11-28). How AGL configures Weston itself: **not read** | [weston-imx-lease.md](weston-imx-lease.md) §4 rows S7 to S10, read from source (2026-11-28); AGL version doc: **not read**. Applying the AGL patches to 12.0.5: not tested (row S11) | n/a |

## Conflict to settle

[weston-release-read.md](weston-release-read.md) row R1 records no lease hits
in upstream 16.0.2 and 12.0.5. The dedicated read of upstream's built-in lease
protocol (`docs/weston-drm-lease-source-read.md`) is not merged. Until it is,
the two upstream rows show only what R1 recorded. R1's search terms and the
newer read must be compared before any upstream cell is used in the WP5
proposal.

## What the matrix does not say

- No board fact: whether the Verdin iMX95 image runs `weston_12.0.5.imx`, what
  `weston --version` prints there and whether lease support is built in are
  not stated here. See the board-observation column.
- No claim that the AGL patches or any lease route work on any image of the
  table (not tested, row S11).
- Cells marked **not read** are gaps in this repository's reads, not findings.

## Sources

- [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md)
- [weston-imx-lease.md](weston-imx-lease.md) (not edited here)
- [weston-release-read.md](weston-release-read.md)
- Not merged at the date above, so not read: `docs/agl-weston-version-source.md`,
  `docs/weston-imx-nxp-read.md`, `docs/weston-drm-lease-source-read.md`.
