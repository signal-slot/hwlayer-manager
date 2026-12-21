# RK3572 VOP2: rotation and reflection with tiled and RFBC buffers, and the plane format-count limit (finding C2, read from source, 2026-12-20)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read 2026-12-20 on a host. No board was used and no device was touched. This note is the
source reading that finding C2 of
[`rk3572-ok3572c.xcheck`](../crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c.xcheck)
(`XC`) asked for ([`wp5-trial-scenes-ok3572.md`](wp5-trial-scenes-ok3572.md) §5 and §6). It
answers two questions: (a) which rotation and reflection modes the RK3572 VOP2 accepts with
tiled and RFBC/AFBC modifiers; (b) what the engine's `MAX_FORMATS` limits and whether the
RK3572 plane format lists exceed it. It complements
[`rk3572-vop2-atomic-check-source.md`](rk3572-vop2-atomic-check-source.md) (rows R1-R3 and
finding C3) and [`rk3572-display-source.md`](rk3572-display-source.md). It is portability
evidence only and makes no M1, M2 or M3 claim. It changes neither the xcheck nor any scene.

Tags: **read from source** (a statement about a file at the pinned commit, with line numbers
counted on that copy), **inferred** (reasoning across source rows, or from a source row plus a
quoted board fact), **observed** (a dated board fact quoted from an existing record; this note
adds none), **not measured**.

## 1. Kernel and source pin

- Kernel the board reports: `6.12.58`, the Forlinx vendor kernel (observed 2026-12-19,
  [`board-regression-ok3572-c-2026-12-19.md`](board-regression-ok3572-c-2026-12-19.md)).
- Tree read: Rockchip vendor kernel `rockchip-linux/kernel`, branch `develop-6.12`, commit
  `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`
  (<https://github.com/rockchip-linux/kernel/tree/470f9dccbdc42e7b8a824d0a5c5640a10e9457d2>),
  the pin of [`rk3572-vop2-atomic-check-source.md`](rk3572-vop2-atomic-check-source.md) §1 and
  [`rk3572-display-source.md`](rk3572-display-source.md). Its Makefile says 6.12.69, newer than the
  board's 6.12.58. Forlinx's own tree (`OK3572-linux-source`, `kernel-6.12`) was **not
  fetched**; whether it equals this commit in the files below is **not measured**.
- Files fetched per file at that commit into `$CONNECTED_DEPS_DIR/rk3572-c2/`; line counts
  and sha256 (first 16 hex) equal those of the atomic-check note (read from source):

  | Short | File (under `drivers/gpu/drm/rockchip/`) | Lines | sha256 (first 16) |
  |---|---|---|---|
  | `V2C` | `rockchip_drm_vop2.c` | 20194 | `d98722fab93691d8` |
  | `REG` | `rockchip_vop2_reg.c` | 7591 | `d52e1faab40ddb8f` |
  | `RDV` | `rockchip_drm_drv.c` | 3465 | `f48094bd680570dc` |

- Engine files (repository, commit `f92184afe7132379cdc1a136568b4762d80f8605`): `LIM` =
  `crates/composition-core/src/limits.rs`, `CAPS` = `crates/composition-core/src/caps.rs`,
  `XR` = `tools/liftoff-crosscheck/src/xcheck.rs`.
- DRM core checks are not read here (same limit as the atomic-check note).

## 2. Which modifiers the RK3572 Clusters accept

- The four Cluster windows (Cluster0-win0/win1, Cluster1-win0/win1) use
  `format_modifiers_afbc_tiled_for_rk3572` and `supported_rotations = REFLECT_X | REFLECT_Y`
  (`REG:5258`/`5260`, `5293`/`5294`, `5323`/`5325`, `5356`/`5357`). Read from source.
- That list (`REG:378-455`) holds: 8 AFBC 32x8 split variants, 8 AFBC 32x8 non-split
  variants, one RFBC 64x4 (`ROCKCHIP_RFBC_BLOCK_SIZE_64x4`), two Rockchip tiled 4x4 modes (mode0,
  mode1; the 8x8 tiled mode of the older list is not in it), and linear: **20 modifiers**
  before the `INVALID` terminator. Read from source.
- The Esmart windows use `format_modifiers` (`REG:5189`, `5223`; list at `REG:249-252`), which
  is linear only, with `REFLECT_Y` (`REG:5192`, `5226`). Read from source. So the question
  below concerns the Clusters only.

## 3. (a) Rotation and reflection, by buffer kind

The plane atomic check is `vop2_plane_atomic_check` (`V2C:7610`). The kind of a buffer is
decided from `fb->modifier` and the plane's own modifier list:

- `rockchip_drm_is_afbc` (`RDV:643-659`) and `rockchip_drm_is_rfbc` (`RDV:661-677`) are true
  only if the modifier is of that family **and** in `plane->modifiers`; `rockchip_tiled`
  (`V2C:3080-3095`) likewise. Read from source.
- `afbc_en` is set for AFBC **or RFBC** (`V2C:7745-7748`): RFBC takes the AFBC branch.
  `tiled_en` is set for tiled modifiers (`V2C:7750-7751`); AFBC/RFBC with tiled is refused
  (`V2C:7752-7757`). Read from source.

Rules, in the order the code applies them:

| # | Rule | Source |
|---|---|---|
| T1 | The `rotation` property carries `ROTATE_0` plus the window's set only (`REFLECT_X`, `REFLECT_Y` on the Clusters), so `ROTATE_90/180/270` is refused at property set on every RK3572 window. The check still tests 90 and 270 (`V2C:7669-7677`) but they are unreachable | `V2C:18232-18234`, `REG:5260` etc. |
| T2 | **Linear Cluster buffer**: `REFLECT_X` (and 90/270) refused, `-EINVAL`, "Unsupported linear rotation". `REFLECT_Y` accepted | `V2C:7785-7792` |
| T3 | **AFBC buffer** (any of the 16 AFBC 32x8 variants): no reflection refusal; `REFLECT_X`, `REFLECT_Y` and both accepted by the atomic check | no rule in `V2C:7610-7830` for `afbc_en`; T2 is skipped because `afbc_en` is true (`V2C:7786`) |
| T4 | **RFBC 64x4 buffer**: same as AFBC (it sets `afbc_en`, `V2C:7745-7748`), so `REFLECT_X` and `REFLECT_Y` pass T2 and T5. No RFBC-specific rotation refusal exists in the atomic check (grep of `RFBC` in `V2C`: only `3238`, `3273`, `6899`, `8501`; none refuses) | `V2C:7745-7748`, `V2C:7786`, `V2C:7794` |
| T5 | **Tiled buffer** (Rockchip tiled 4x4 mode0/mode1) on a Cluster: **every** reflection refused, `REFLECT_X`, `REFLECT_Y` and 90/270, `-EINVAL`, "Unsupported x/y mirror or rotation ... tiled format" | `V2C:7794-7800` |
| T6 | An AFBC/RFBC buffer with `REFLECT_X` whose pitch (in pixels) is not a multiple of the block width (32 for AFBC 32x8, 64 for RFBC) only prints `DRM_ERROR` in the atomic-update path; it does **not** return an error, so `TEST_ONLY` is not affected (not a refusal) | `V2C:8515-8519` |
| T7 | Splice mode (only above the VP output width limit, not 1080p) refuses X mirror and rotation; unchanged from the atomic-check note R4 | `V2C:6985-7020` (as cited in [`rk3572-vop2-atomic-check-source.md`](rk3572-vop2-atomic-check-source.md) §4.3) |

Result table, per Cluster plane (149, 167), read from source:

| Buffer | `REFLECT_Y` | `REFLECT_X` | 90/180/270 |
|---|---|---|---|
| linear | accepted | refused (T2) | refused (T1) |
| AFBC 32x8 | accepted | accepted | refused (T1) |
| RFBC 64x4 | accepted | accepted | refused (T1) |
| tiled 4x4 | refused (T5) | refused (T5) | refused (T1) |

Non-Cluster windows (Esmart, Msmart, Cursor): `REFLECT_Y` only and linear only (§2), so there
is no tiled or RFBC case; the window-level `REFLECT_X` is refused at property set (T1).

Limits of this reading:

- It is the atomic check only. Whether the hardware renders a reflected RFBC buffer correctly
  is **not measured**; the code programs `xmirror`/`ymirror` into the AFBC registers for both
  AFBC and RFBC (`V2C:8550-8551`), which says the path exists (read from source), not that it
  works.
- The same pin and the same Forlinx caveat as §1: a refusal the board shows and this note does
  not predict would point at a difference between the trees.
- No `TEST_ONLY` was run with a rotation on any buffer kind. The observed 2026-12-14 session
  ([`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md)) covers scaling and modifiers, not
  reflection (as stated in [`wp5-trial-scenes-ok3572.md`](wp5-trial-scenes-ok3572.md) §6).

## 4. (b) `MAX_FORMATS` and the RK3572 format lists

What the limit is and where it bites (read from source):

- `MAX_FORMATS: usize = 32`, "Maximum number of format/modifier pairs per plane" (`LIM:14-15`).
  `PlaneCaps.formats` is a `FixedVec<FormatModifier, MAX_FORMATS>` (`CAPS:84`). The limit is on
  **pairs** (fourcc, modifier), not on formats.
- The xcheck reader refuses a plane with a 33rd `format` line with an `ErrorKind::Limit`
  ("formats per plane", `XR:988-995`); its module header says a file the engine's limits
  cannot represent is an error, never truncated (`XR:7`). So a fuller list cannot be written
  into the xcheck without an engine change.
- The engine therefore cannot represent the full list, and the probe's own cut at 32 pairs
  per plane (xcheck header lines 21-23) is the reason the Clusters carry six AFBC pairs
  (`0x800000000000022`) and not the whole blob.

Whether the RK3572 lists exceed it:

- Cluster format array `formats_for_rk3576_cluster` has **27 formats** (`REG:78-106`). With
  20 modifiers (§2) the upper bound is 27 x 20 = 540 pairs. Read from source.
- The modifier filter `rockchip_vop2_mod_supported` (`V2C:3102-3151`) refuses `Y210` unless the
  modifier is AFBC or RFBC (`V2C:3129-3133`), so `Y210` is lost with linear and with the two
  tiled modes: 540 - 3 = **537**. That equals the 537 pairs per Cluster observed in the
  2026-12-14 IN_FORMATS blob (`rk3572-vop2-session-2026-12-14/props-before.txt`, quoted by
  [`wp5-trial-scenes-ok3572.md`](wp5-trial-scenes-ok3572.md) §5). Inferred (source arithmetic matching an
  observed count); the format-by-modifier detail was not compared pair by pair.
- 537 > 32: the Cluster lists exceed `MAX_FORMATS` by a factor of about 17. Even the
  **linear pairs alone** (27, minus none: `V2C:3135-3136` returns true for linear before any
  other test) plus six AFBC pairs come close to the cap, which is why planes 149 and 167
  already use all 32.
- The Esmart format list (`formats_for_vop3_esmart`) with one modifier: 30 linear formats on
  planes 59 and 106 (observed 2026-12-13, per the trial note §2), so it fits; the Clusters
  are the only RK3572 planes over the limit. The Msmart and Cursor lists were not counted
  here (observed 2026-12-13: 25 and 14 linear formats, within the cap).

## 5. What this says about finding C2

1. The two halves of C2 are independent. A bigger `MAX_FORMATS` (an engine decision, which
   this task must not take) would let the xcheck list every Cluster pair. It would not
   say *which transform is valid with which pair*.
2. The model's `transforms` mask is per plane and has no buffer condition. From §3 the
   truth for a Cluster is: flip_v with linear, AFBC and RFBC; flip_h with AFBC and RFBC only;
   neither with tiled. Any single mask per plane over-claims for one buffer kind: `normal,flip_v`
   over-claims for tiled (T5), `normal,flip_h,flip_v` over-claims for linear and tiled (T2,
   T5). The present `normal,flip_v` is correct for linear and AFBC/RFBC and wrong only for
   tiled buffers.
3. Listing the tiled pairs (even within a larger cap) beside the unconditional `flip_v`
   would re-create the C3-class over-claim: advice could put a Y-flipped tiled buffer on a
   Cluster and the kernel would refuse it (T5). Listing the RFBC pair is safe for
   reflection (T4) but its reflection is **not measured** on the board.
4. The count claim in the xcheck header ("these planes already use all 32") is correct as
   written; the "537 pairs" figure is confirmed by the arithmetic of §4.

## 6. Recommendation for the xcheck

Leave `rk3572-ok3572c.xcheck` as it is. Specifically:

- Keep `transforms=normal,flip_v` on planes 149 and 167. §3 shows it is right for linear,
  AFBC and RFBC buffers, which are all the buffers the trial scenes and the listed pairs can
  produce. Do **not** add `flip_h`: it would be valid for AFBC/RFBC only, and the model cannot
  say so (C3).
- Do **not** add tiled or RFBC pairs, and do not add flip modes for them, until the board
  confirms the modes (`TEST_ONLY` with `REFLECT_X` and `REFLECT_Y` on a linear, an AFBC, an
  RFBC and a tiled buffer on plane 149 or 167) and the engine has a decision on buffer-conditional
  transforms. This note's table is a prediction from one source tree, not a board fact.
- Close the "source reading" half of C2 with this note, and reword the C2 text in the xcheck
  header (a separate item) to say: the count limit is confirmed (537 > 32, §4); the tiled
  reflection refusal and the AFBC/RFBC acceptance are read from source (§3) and wait for a
  `TEST_ONLY` probe. C2 itself stays open for the engine decision on `MAX_FORMATS` and on
  buffer-conditional transforms.
- If a probe is run later, the minimum is 8 `TEST_ONLY` commits (4 buffer kinds x 2
  reflections) on one Cluster; expected results are the §3 table.
