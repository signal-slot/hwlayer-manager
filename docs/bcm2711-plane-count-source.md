# BCM2711 HVS5 plane arithmetic from the vc4 source (partial, HVS5 counterpart of Q5)

HVS5 counterpart of [`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md). It reads how
many planes the vc4 driver creates and of which types, and compares them with
[`bcm2711-cm4-topology.md`](observed/bcm2711-cm4-topology.md) (observed 2026-11-28) and
[`bcm2711-cm4.md`](bcm2711-cm4.md). No board was used for this document.

Source: raspberrypi/linux, branch `rpi-6.18.y`, commit
`16ae2649dcfadf9d81445b1177a3191efa3cb82e`. All line numbers are lines of
`drivers/gpu/drm/vc4/vc4_plane.c` at that commit (fetched as raw text from
raw.githubusercontent.com on 2026-11-29 UTC).

Tags: **read from source** (file:line at 16ae2649) · **inferred** · **observed** (date as the
observed file gives it, 2026-11-28).

**Scope limit (what was not read).** Only `vc4_plane.c` could be downloaded: a shallow `git fetch`
was refused and the other raw-file downloads needed approval that was not given in time. Not read:
`vc4_crtc.c`, `vc4_hvs.c`, `vc4_drv.c`, `vc4_drv.h`, `vc4_regs.h`, `vc4_txp.c`, `vc4_kms.c`, and the
BCM2711 device tree. So the CRTC list for BCM2711, the HVS5 dlist memory size and the LBM pool size
are **not** read here; they are listed as open in section 4.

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
| S11 | One Primary per CRTC is created in `vc4_crtc.c`, not in this file. The BCM2712 read found `vc4_crtc_init` doing this; the same call for BCM2711 was not read here | not read here | inferred |

## 2. Derived arithmetic for BCM2711 — inferred

The recorded CRTC count is 6 (`bcm2711-cm4-topology.md`, observed 2026-11-28: txp, pixelvalve-0..4). Taking
that count and S5-S9 plus S11:

| Group | Count | possible CRTCs | Type | Basis |
|---|---|---|---|---|
| Primaries | 6 | own CRTC | Primary | S11 |
| Shared overlays | 16 | every CRTC except the first TXP CRTC | Overlay | S6, S7 |
| TXP overlays | 32 | the first TXP CRTC only | Overlay | S6, S8 |
| Cursors | 6 | own CRTC | Cursor | S9 |
| **Total** | 6 + 16 + 32 + 6 = **60** | | | |

Per CRTC reachable planes: the TXP CRTC 1 + 32 + 1 = 34; each of the five pixelvalve CRTCs
1 + 16 + 1 = 18 (so the DSI CRTC `pixelvalve-1` has 18 usable planes). — inferred

The number of CRTCs with `feeds_txp` on BCM2711 was not read; one TXP CRTC is inferred from the
single recorded `txp` CRTC.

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
| Total HVS5 dlist memory, LBM pool size, number of LBM handles, per-CRTC dlist budget | not read (`vc4_hvs.c`, `vc4_drv.h` not available) | open |
| BCM2711 CRTC list and `feeds_txp` count | not read (`vc4_crtc.c`, `vc4_txp.c`, device tree not available) | open |

Consequence (inferred): vertical scaling costs LBM, so the number of simultaneously
vertical-scaled planes is bounded by the LBM pool. The pool size has to come from `vc4_hvs.c`; the
bound itself is a runtime `TEST_ONLY` question.

## 5. What remains

Redo sections 1 and 4 with `vc4_crtc.c` (primary creation, CRTC list), `vc4_hvs.c` (dlist and LBM
sizes) and `vc4_drv.h` (handle counts) at the same commit, and put real line numbers on S11.
