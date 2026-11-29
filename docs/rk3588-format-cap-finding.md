# RK3588 Q1 finding: what MAX_FORMATS=32 cuts from the recorded IN_FORMATS

Written 2026-11-29 (host UTC) for the owner. It answers RK Q1 of
[rk3588-backend-design.md](rk3588-backend-design.md) §7 from merged material
only. No board was used. This plan does **not** change `MAX_FORMATS`,
`MAX_PLANES`, `profile.rs` or any test; the decision is the owner's (§5).

Tags: **observed** (with the recording's date, host UTC), **read from
source**, **inferred** (arithmetic or reasoning from the first two).

## 1. Inputs

- Recording: the NanoPC-T6 session
  [rk3588-vop2-session-2026-11-28.md](rk3588-vop2-session-2026-11-28.md).
  Each Cluster plane lists 14 formats x 9 modifiers; each Esmart plane lists
  21 formats x 1 modifier. observed 2026-11-28
- The fixtures are constants inside
  `crates/composition-drm/tests/rk3588_format_cap.rs` and
  `rk3588_format_order.rs` (no file under `tests/data` is used). The blob order
  is modifier-major. read from source
- `MAX_FORMATS = 32` (`crates/composition-core/src/limits.rs:15`). read from source
- The backend stable-sorts pairs so linear comes first, then keeps
  `take(MAX_FORMATS)` (`crates/composition-drm/src/lib.rs:536-538`). read from source
- The Cluster modifiers are the nine `format_modifiers_afbc` entries, none of
  them linear ([rk3588-vop2-formats-source.md](rk3588-vop2-formats-source.md)).
  read from source

## 2. Cluster planes (33, 39, 45, 51; identical lists)

| Item | Value | Tag |
|---|---|---|
| Pairs listed | 126 (14 formats x 9 AFBC modifiers) | observed 2026-11-28 |
| Pairs kept under 32 | 32 | inferred (test `cluster_keeps_32_of_126_and_has_no_linear`) |
| Pairs cut | 94 | inferred |
| Linear pairs listed | 0 | observed 2026-11-28 |
| Linear first? | No: the list has no linear pair; AFBC `16x16` is at index 0 | observed 2026-11-28 |
| Backend sort effect | none (stable sort, nothing to move) | inferred (test `backend_sort_changes_nothing_for_cluster`) |

Kept pairs are the blob prefix: all 14 formats under `AFBC(16x16)`, all 14
under `AFBC(16x16|SPARSE)`, and 4 under `AFBC(16x16|YTR)` (XR30 XB30 XR24
AR24). inferred

| AFBC modifier | Pairs listed | Kept | Cut |
|---|---|---|---|
| `0x...01` 16x16 | 14 | 14 | 0 |
| `0x...41` 16x16\|SPARSE | 14 | 14 | 0 |
| `0x...11` 16x16\|YTR | 14 | 4 | 10 |
| `0x...81` 16x16\|CBR | 14 | 0 | 14 |
| `0x...51` 16x16\|YTR\|SPARSE | 14 | 0 | 14 |
| `0x...c1` 16x16\|SPARSE\|CBR | 14 | 0 | 14 |
| `0x...91` 16x16\|YTR\|CBR | 14 | 0 | 14 |
| `0x...d1` 16x16\|YTR\|SPARSE\|CBR | 14 | 0 | 14 |
| `0x...71` 16x16\|YTR\|SPLIT\|SPARSE | 14 | 0 | 14 |
| Total | 126 | 32 | 94 |

Which pairs are cut (inferred from the order above):

- AFBC variants: six of the nine modifiers (`CBR`, `YTR|SPARSE`,
  `SPARSE|CBR`, `YTR|CBR`, `YTR|SPARSE|CBR`, `YTR|SPLIT|SPARSE`) vanish
  entirely; `YTR` keeps 4 of 14.
- YUV (YU08, YU10, YUYV, Y210): the 8 YUV pairs under `16x16` and `SPARSE` are
  kept; the 28 YUV pairs under the other seven modifiers are cut (4 under
  `YTR`, 24 under the six hidden ones). The other 66 cut pairs are RGB.
- No format is lost: every one of the 14 formats keeps its plain
  `AFBC(16x16)` pair (test
  `cluster_cut_keeps_blob_prefix_and_hides_the_afbc_variants`). What is lost
  is the flag variants (YTR, CBR, SPLIT).

Linear is not listed, yet the kernel accepted linear on a Cluster plane in
TEST_ONLY for ten formats (observed 2026-11-28, same session, Q1). That
linear use cannot be expressed in `PlaneCaps::formats` because the list comes
from IN_FORMATS; the cap is not the cause, the missing listing is. inferred

## 3. Esmart planes (57, 63, 69, 75; identical lists)

| Item | Value | Tag |
|---|---|---|
| Pairs listed | 21 (21 formats x linear) | observed 2026-11-28 |
| Pairs kept under 32 | 21 | inferred (test `esmart_is_untouched_by_the_cap`) |
| Pairs cut | 0 (no AFBC listed, no YUV cut) | inferred |
| Linear first? | Yes: every pair is linear, linear at index 0 | observed 2026-11-28 |

## 4. What the Rk3588 profile keeps

- The profile runs after the cut and cannot restore pairs; its module doc
  records "only the first 32 pairs of a Cluster plane are kept"
  (`crates/composition-drm/src/profile/rk3588.rs:54-57`). read from source
- It classifies Cluster by "lists any AFBC modifier" (`rk3588.rs:19-22,104`),
  which still works on the kept 32 pairs because the plain `16x16` pair of
  every format survives. inferred
- So the profile sees on Cluster: 32 AFBC pairs from 3 of 9 modifiers (one
  only partly); on Esmart: all 21 linear pairs including NV12. inferred

Answer to RK Q1: **yes, the cap hides AFBC pairs on Cluster** (94 of 126, six
modifiers entirely). **No, linear is not first on Cluster: it is not listed.**
On Esmart nothing is hidden and linear is first.

## 5. Decision for the owner

`MAX_FORMATS` is **not changed by this plan.** Options (costed in
[format-modifier-set-option.md](format-modifier-set-option.md)):

1. Keep 32 and the order rule. Cluster keeps plain AFBC and two of the
   variants; flag variants (YTR/CBR/SPLIT) are unreachable for the planner.
   Cheapest; no ABI change.
2. Raise the cap (listing every Cluster pair needs at least 126). Largest
   per-plane array and ABI size.
3. A format-set x modifier-set representation per plane: lossless, but a new
   type and a C ABI change.

Open for the owner: whether the AFBC flag variants matter to a client at all
(inferred: a client needs one accepted pair per format, and the plain `16x16`
pair is accepted today). If not, option 1 is sufficient.
