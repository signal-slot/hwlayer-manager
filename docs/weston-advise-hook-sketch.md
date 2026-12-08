# Sketch: where Weston's DRM backend could consult `advise` (bounded)

Date: 2026-11-29. This is a design sketch **for the owner**. It is not a patch,
it is not an upstream submission, and it predicts no acceptance by Weston.
Weston's human sign-off rules apply to any real contribution
([`wp5-proposal.md`](wp5-proposal.md) §3.1).

## 0. Sources and tags

- **Not read this session:** the Weston clone at tag `16.0.2` was refused
  (network clone needed approval), so no Weston source file was read for this
  sketch. Every Weston fact below is **recorded** from
  [`weston-release-read.md`](weston-release-read.md), which read tag `16.0.2`
  (commit `530ae6c769d2fd55ea5157542654810be81a3193`) and tag `12.0.5`
  (commit `3d2cd9978c68c6338e902e9369266dbe8c4766c3`) on 2026-11-28
  (read from source there, 2026-11-28). Line numbers are not repeated here.
- The `advise` side is recorded from
  [`advisory-planner-design.md`](advisory-planner-design.md) (§5, §6; read from
  source in that note, 2026-11-28).
- Everything else is **inferred**. Benefits are **not measured**.
- Licence headers: [`weston-licence-headers-source.md`](weston-licence-headers-source.md)
  found all 15 `.c`/`.h` files of `libweston/backend-drm` at 16.0.2 carry the
  MIT permission text and none another licence (read from source, 2026-11-29;
  no legal conclusion drawn there). Licence of a Weston patch: MIT, see
  [`wp5-proposal.md`](wp5-proposal.md).

## 1. What Weston 16.0.2 does (recorded, read from source 2026-11-28)

- `drm_assign_planes` (`libweston/backend-drm/state-propose.c`) tries reuse of
  the prior state, then planes-only, then mixed, then renderer-and-cursor.
  It ends with `assert(state)`: Weston never refuses a frame.
- `drm_output_propose_state` walks `paint_node_z_order_list` top to bottom.
  The first plane that takes a node wins; there is no backtracking and no cost
  ranking. In mixed mode each placement gets an atomic `TEST_ONLY`.
- Nodes without a plane go to the primary plane (the renderer buffer).
- The per-output plane list is built at output enable in `drm.c` (P10 there).

## 2. Candidate hook points (inferred)

| # | Where | Idea | Cost / risk (inferred) |
| --- | --- | --- | --- |
| H1 | Inside `drm_output_propose_state`, per mode | Replace the greedy walk with `ce_advise`; keep the final `TEST_ONLY` | Largest patch; touches the mode logic and reuse |
| H2 | New first step in `drm_assign_planes`. At 16.0.2 (read from source 2026-11-28) that is before the reuse step; at 12.0.5 there is no reuse step (read from source 2026-12-01, [`weston-kms-modes-release-read.md`](weston-kms-modes-release-read.md) P1), so the hook goes before the planes-only try | Ask `advise`; if `is_direct()` or the run is accepted by Weston's own test, use it; else run the existing code unchanged | Smallest surface; the old path stays the fallback |
| H3 | Debug-only call after Weston has chosen | Call `advise`, log `blocker`/`reasons` per view next to Weston's choice; change nothing | No behaviour change; the safest first step |

Recommendation (inferred): H3 first, H2 only if the owner wants behaviour
change. H1 is not recommended. <TBD: whether the renderer-and-cursor step
interacts with a result from H2; needs reading `drm_assign_planes` in full.>
Version split: at 16.0.2 the reuse bit (`DRM_MAX_REUSE_FAILURES`) is a further
open interaction with H2 (read from source 2026-11-28; interaction not
checked). At 12.0.5 there is no reuse step, so that question does not arise
(read from source 2026-12-01, `weston-kms-modes-release-read.md` P1).

## 3. Data mapping (inferred)

| Weston | `ce_advise` input | Note |
| --- | --- | --- |
| per-output plane list and plane properties | `ce_capabilities` | Built once at output enable; <TBD: exact property table to reuse> |
| paint nodes, top to bottom | `ce_layer[]` in stacking order | Weston has no `MAX_LAYERS = 16` bound; more nodes need a pre-limit |
| FB format and modifier, size | `ce_buffer_entry` | Weston already keeps a per-FB plane mask |
| existing atomic `TEST_ONLY` | `check` callback | Same role as in advisory-planner-design §5 step 3 |
| renderer output format | `compose` target | The renderer buffer sits on the primary plane |

## 4. Mismatches and fallback (inferred, from weston-release-read §7)

- `advise` composes one contiguous run at its own place in the stack; Weston's
  renderer buffer sits on the primary plane at the lowest zpos.
- 12.0.5 cannot place a plane below the renderer buffer; 16.0.2 can, with
  opaque underlays and a hole punched by the renderer.
- Weston has no resource-group model; `advise` has one, so the two may
  disagree on shared scalers and fetch units. Which is right is not settled.
- `advise` does not know Weston policy (damage, power, surfaces it will not
  promote) or solid-colour background handling.
- **Fallback rule:** on any `Budget` or `Backend` blocker, on
  `AdviceError`, on more nodes than `advise` accepts, or on any disagreement
  at the final `TEST_ONLY`, drop the advice and run Weston's own walk. The
  hook may never make a frame fail.

## 5. Not settled (owner / later reading)

- <TBD: how a C library dependency or vendored staticlib would be accepted into
  Weston's meson build; Weston is C and `composition-ffi` is Rust.>
- <TBD: whether the board Weston (12.0.4 per M1 report) could take such a patch.>
- Benefit: fewer composed views, fewer `TEST_ONLY` calls, better debug output
  are all **not measured**. Cost of one `advise` call on a board: **not measured**.
- No Weston maintainer was contacted; interest is unknown.
