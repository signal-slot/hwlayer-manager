# BCM2711 HVS5 plane arithmetic from the vc4 source (partial, HVS5 counterpart of Q5)

HVS5 counterpart of [`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md). It reads how
many planes the vc4 driver creates and of which types, and compares them with
[BCM2711 section](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal) (observed 2026-11-28) and
[BCM2711 section](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal) (observed 2026-11-28). No board was used for this document.

Source: raspberrypi/linux, branch `rpi-6.18.y`, commit
`16ae2649dcfadf9d81445b1177a3191efa3cb82e`. Files are under `drivers/gpu/drm/vc4/`; a line number
without a file name is in `vc4_plane.c`. Fetched as raw text from raw.githubusercontent.com on
2026-11-29 UTC.

Tags: **read from source** (file:line at 16ae2649) · **inferred** · **observed** (date as the
observed file gives it, 2026-11-28).

**Scope limit (what was read).** A shallow `git fetch` was refused, so single raw files were
downloaded instead (2026-11-29 UTC): `vc4_plane.c`, `vc4_crtc.c`, `vc4_hvs.c`, `vc4_drv.c`,
`vc4_drv.h`, `vc4_regs.h`. Line numbers below refer to those files at 16ae2649 (file named per row). Not read:
`vc4_txp.c`, `vc4_kms.c`, and the BCM2711 device tree.
Those leave the TXP unit count and the numeric dlist size open (section 4).

## 1. Plane creation — read from source

| # | Statement | Where | Tag |
|---|---|---|---|
| S1 | `vc4_plane_init(dev, type, possible_crtcs)` hands `type` and `possible_crtcs` to `drmm_universal_plane_alloc` | `vc4_plane.c:2848-2881` | read from source |
| S2 | The same function adds alpha, blend (none/premultiplied/coverage), rotation (ROTATE_0 default; ROTATE_0, ROTATE_180, REFLECT_X, REFLECT_Y), colour encoding/range and scaling filter properties to every plane, whatever its type | `vc4_plane.c:2891-2913` | read from source |
| S3 | Only a Primary gets an immutable zpos property (value 0) from `vc4_plane_init` | `vc4_plane.c:2918-2919` | read from source |
| S4 | HVS5 (`gen >= VC4_GEN_5`) uses the `vc5_plane_helper_funcs`; formats flagged `hvs6_only` are dropped when `gen < VC4_GEN_6_C`, so HVS5 and HVS6 differ only in the format list and the helper table | `vc4_plane.c:2867-2889` | read from source |
| S5 | `VC4_NUM_OVERLAY_PLANES` = 16, `VC4_NUM_TXP_OVERLAY_PLANES` = 32 | `vc4_plane.c:2924-2925` | read from source |
| S6 | `vc4_plane_create_additional_planes` scans the CRTCs and stops (`break`) at the first one with `feeds_txp`; `non_txp_crtc_mask` is the all-CRTC mask minus that CRTC | `vc4_plane.c:2927-2945` | read from source |
| S7 | 16 Overlay planes are created with `possible_crtcs = non_txp_crtc_mask`; zpos initial `i + 1`, range 1..17. A failed allocation is skipped (`continue`) | `vc4_plane.c:2956-2969` | read from source |
| S8 | 32 Overlay planes are created with `possible_crtcs = drm_crtc_mask(txp_crtc)`; zpos initial `i + 1`, range 1..33 | `vc4_plane.c:2971-2984` | read from source |
| S9 | One Cursor-type plane per CRTC (`drm_for_each_crtc`), `possible_crtcs` = that CRTC only, assigned as `crtc->cursor`; zpos initial 17, range 1..17. It is created after the overlays so it has the highest plane id of its group | `vc4_plane.c:2986-3001` | read from source |
| S10 | The source comment says the plane count is arbitrary ("we're not limited by a set number of physical registers, just the space in the HVS (16k) and how small a plane can be (28 bytes)") | `vc4_plane.c:2947-2955` | read from source |
| S11 | `vc4_crtc_init` creates one Primary per CRTC (`vc4_plane_init(drm, DRM_PLANE_TYPE_PRIMARY, 0)`) and passes it to `drmm_crtc_init_with_planes` | `vc4_crtc.c:1472-1494`, `vc4_crtc.c:1444` | read from source |
| S12 | BCM2711 has five pixelvalve data tables: pv0 (`pixelvalve-0`, hvs_output 0), pv1 (`pixelvalve-1`, hvs_output 3), pv2 (`pixelvalve-2`, hvs_output 4), pv3 (`pixelvalve-3`, hvs_output 1), pv4 (`pixelvalve-4`, hvs_output 5), matched by `brcm,bcm2711-pixelvalve0..4` | `vc4_crtc.c:1263-1330`, `vc4_crtc.c:1372-1376` | read from source |
| S13 | The pixelvalve bind calls `vc4_crtc_init(..., false)`, so a pixelvalve CRTC never has `feeds_txp`; only the TXP driver (`vc4_txp.c`, not read) can set it | `vc4_crtc.c:1523-1525` | read from source |
| S14 | `vc4_plane_create_additional_planes` runs from the DRM bind only when `!vc4->firmware_kms`, after the components are bound | `vc4_drv.c:426-430` | read from source |
| S15 | The HVS has three channels: `HVS_NUM_CHANNELS` = 3 | `vc4_drv.h:330` | read from source |

## 2. Derived arithmetic for BCM2711 — inferred

The recorded CRTC count is 6 (`bcm2711-cm4-topology.md`, observed 2026-11-28: txp, pixelvalve-0..4). Taking
that count and S5-S9 plus S11:

| Group | Count | possible CRTCs | Type | Basis |
|---|---|---|---|---|
| Primaries | 6 (five pixelvalves S12 plus the TXP CRTC) | own CRTC | Primary | S11, S12 |
| Shared overlays | 16 | every CRTC except the first TXP CRTC | Overlay | S6, S7 |
| TXP overlays | 32 | the first TXP CRTC only | Overlay | S6, S8 |
| Cursors | 6 | own CRTC | Cursor | S9 |
| **Total** | 6 + 16 + 32 + 6 = **60** | | | |

Per CRTC reachable planes: the TXP CRTC 1 + 32 + 1 = 34; each of the five pixelvalve CRTCs
1 + 16 + 1 = 18 (so the DSI CRTC `pixelvalve-1` has 18 usable planes). — inferred

Five pixelvalve CRTCs is read from source (S12, S13); the sixth CRTC (the recorded `txp`) comes from
`vc4_txp.c`, which was not read, so one TXP CRTC is inferred from the single recorded `txp` CRTC.

## 3. Comparison with the recorded topology

| Item | Derived (§2) | Recorded | Result |
|---|---|---|---|
| Total planes | 60 | 60 kernel planes (`bcm2711-cm4.md`, "Topology", observed 2026-11-28) | agree |
| Primaries | 6 | 6 (ids 48, 67, 79, 91, 103, 115; observed 2026-11-28) | agree |
| Shared overlays on the DSI CRTC | 16 | "16 shared overlays plus its primary" (`bcm2711-cm4.md`); probe kept 10 because of `MAX_PLANES` = 16 | agree; the 10 is probe's cut |
| Cursors | 6, type Cursor | "and a cursor, inferred" in the recorded file; the raw type of the extra planes was not dumped | consistent, type from source only |
| zpos: Primary | immutable 0 (S3) | fixed 0 (observed 2026-11-28) | agree |
| zpos: overlays | range 1..17 (S7) | range 1..=17 (observed 2026-11-28, probe's derived reading) | agree |
| Rotation property | exists, mask ROTATE_0/180/REFLECT_X/REFLECT_Y (S2) | `rotation=1` current value only; mask unread | consistent, mask not cross-checked |
| Alpha, blend modes | present on every plane (S2) | present on all 16 planes probe reports | agree |

The recorded 60 equals the arithmetic only if the cursor planes are counted as in S9. — inferred

## 4. Per-frame limits

| Item | What the source says | Tag |
|---|---|---|
| Per-plane dlist | Each plane state keeps its own dlist (`dlist_count`, doubling growth, minimum 4 words); the plane's word count is returned to the caller | read from source (`vc4_plane.c:469-484`, `vc4_plane.c:2521-2527`) |
| LBM need | Zero without vertical scaling; otherwise `pix_per_line * 8` (TPZ) or `* 16`, rounded up to 128 on HVS5 (64 otherwise) and divided by 4 pixels per word on HVS5 (2 otherwise) | read from source (`vc4_plane.c:802-849`) |
| LBM allocation | A plane that needs LBM takes an `ida` handle ("Out of lbm_handles" on failure) and a `drm_mm_insert_node_generic` from `hvs->lbm_mm`; failure returns an error from the plane check ("Failed to allocate LBM entry") | read from source (`vc4_plane.c:1140-1164`) |
| HVS5 LBM size align | `lbm_size = ALIGN(lbm_size, 64)` for gen 5 | read from source (`vc4_plane.c:1110-1111`) |
| HVS5 dlist memory | gen 4/5: the dlist allocator starts at `HVS_BOOTLOADER_DLIST_END` with size `(SCALER_DLIST_SIZE >> 2) - HVS_BOOTLOADER_DLIST_END` words. The comments say "just 128b out of our 16K". `SCALER_DLIST_SIZE` = 0x4000 bytes (`vc4_regs.h:549`) and `HVS_BOOTLOADER_DLIST_END` = 32 (`vc4_regs.h:1079`), so the pool is 4096 - 32 = 4064 32-bit words (computed) | read from source (`vc4_hvs.c:1641-1642`, `vc4_hvs.c:1635-1640`, `vc4_hvs.c:1682-1684`) |
| HVS5 LBM pool | `lbm_size` = 60 * SZ_1K words ("60k words of 4x12-bit pixels") for `VC4_GEN_5`; the pool is one global `drm_mm` shared by all planes ("we just allocate globally") | read from source (`vc4_hvs.c:1698-1701`, `vc4_hvs.c:1686-1690`, `vc4_hvs.c:1717`) |
| LBM handles | `VC4_NUM_LBM_HANDLES` = 64 (array of 65 entries, index 0 unused) | read from source (`vc4_drv.h:304`, `vc4_drv.h:365`) |
| Per-CRTC dlist budget | No per-CRTC dlist limit appears in the files read: one shared `dlist_mm` for all channels | inferred (`vc4_hvs.c:1670`) |
| Number of planes per frame | No count limit is enforced in plane creation; the practical limit is dlist memory and LBM (S10) | inferred |
| TXP unit count and `feeds_txp` on BCM2711 | not read (`vc4_txp.c`, device tree) | open |

Consequence (inferred): vertical scaling costs LBM, so the number of simultaneously
vertical-scaled planes is bounded by the 60K-word pool and 64 handles; the bound itself is a
runtime `TEST_ONLY` question.

## 5. What remains

Read `vc4_txp.c` (does BCM2711 bind one TXP with `feeds_txp` true, giving the sixth CRTC),
`vc4_regs.h` (`SCALER_DLIST_SIZE`) and the BCM2711 device tree.
