# Which fence rows can run on a one-plane card (i.MX 8M Nano EVK), read from source at `2f60b1b4`

Plan #491, item `fence-one-plane-src`. Source reading only: no board, no harness change. Every
claim is tagged **read from source** (code at tip `2f60b1b4`, 2026-12-25) or **inferred**. Paths are
under `tools/drm-harness/src/` unless noted.

The card: one primary plane (33), `zpos` immutable 0, no `alpha`, no `pixel blend mode`, 12 linear
formats, `IN_FENCE_FD` present (`docs/observed/imx8mn-probe-2026-12-24.md` "Planes", observed
2026-12-24). The first Nano run failed every A1-A6 row with `Plan(NoPlane { layer: 1, reasons:
IN_USE })` (`docs/board-regression-imx8m-nano-evk-2026-12-24.md:10,67`, observed 2026-12-24).

## Short result

- A one-layer frame mode **exists**: `--frame-layers 1` (default 2). It is accepted by `fence-hold`
  (F1), `fence-signal` (F2), `fence-timeout` (F4), `fences` and `readiness-latch` (F5)
  (`main.rs:590-591,734-742`, `fences.rs:172-222`, `readiness_latch.rs:885,1025`). read from source
- F3a (`fence-error`), F3b (`fence-badfd`) and both implicit-sync scenarios always plan two layers;
  `--frame-layers` is refused for the implicit ones and silently ignored for F3a/F3b
  (`fences.rs:212-221`, `main.rs:734-742`). read from source
- `--precompose` does **not** apply to any fence scenario: it is accepted only for `two-planes`,
  `rotate`, `revoke`, `modeset`, `recovery` (`precompose.rs:125,136-141`; `main.rs:786-788`).
  read from source
- The Q7 holder needs no display at all (`fence-source-check --hold`), plus a display variant that
  is `fence-hold --frame-layers 1`. Both can run on one plane.

## Per scenario

"Layers" is what the scenario hands to `Engine::validate`. "Expected on one plane" is for the Nano
card with `--fence-source galcore`.

| Scenario | Layers asked | Where | Expected on the one-plane card | Option that makes it fit | Tag |
|---|---|---|---|---|---|
| F1 `fence-hold` | 2 by default; 1 with `--frame-layers 1` | `hold` calls `setup_layers(s, NAME, fo.frame_layers)` and `blocked_frame_a` (`fences.rs:1534-1538`); specs `frame_specs` (`fences.rs:1214-1248`) | default: **NoPlane** (`validate: Plan(NoPlane { layer: 1 ... })`, reported as a **FAIL**, not BLOCKED: `setup_layers` returns `Err`, `end_of` maps it to `Verdict::Fail`, `fences.rs:1149-1171`). With `--frame-layers 1`: **runs**; frame A must land on the primary plane or it is BLOCKED (`fences.rs:1252-1270`), and B's buffer carries `IN_FENCE_FD` | `--frame-layers 1` | read from source |
| F2 `fence-signal` | 2 / 1 as F1 | `fences.rs:1584-1588` | as F1: NoPlane by default, **runs** with `--frame-layers 1` | `--frame-layers 1` | read from source |
| F3a `fence-error` | **always 2** | `error` calls `setup(s, NAME)` = `setup_layers(.., FrameLayers::Two)` (`fences.rs:1316-1318,1769-1774`); `for_scenario` forces Two (`fences.rs:212-221`) | With galcore it never reaches the planner: `prepare_error` runs first and `FenceGuard::fail` returns `None` for a source that cannot end a fence with an error, giving **BLOCKED** `no fence source that can signal an error` before any session or plane is touched (`fences.rs:658-676,681-695`; `blocked_by_source`, `fences.rs:634-641`). The help says galcore "cannot" (`main.rs:325-328`). So **BLOCKED**, same as on the X2 | none needed for galcore. A source that can fail a fence (panthor, v3d) is not present on this board | read from source (BLOCKED by source); the one-plane consequence for a failing source is inferred below |
| F3b `fence-badfd` (not in the requested rows, listed for completeness) | **always 2** | `badfd` -> `setup` (`fences.rs:1857`) | **NoPlane -> FAIL**, no source needed (`blocked_by_source` returns `None` for it, `fences.rs:636`). On the X2 it printed `FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT \| IN_USE })` (`docs/fences/in-fence-armadillo-x2-2026-12-23.md:37,54-56`, observed 2026-12-23) | **gap**: no one-layer form (see Gaps) | read from source |
| F4 `fence-timeout` | 2 / 1 | `fences.rs:1736-1739` | NoPlane by default; **runs** with `--frame-layers 1` | `--frame-layers 1` | read from source |
| F5 `readiness-latch` (three cases) | 2 / 1 per case | `run_case` calls `setup_layers(s, &name, layers)` and `blocked_frame_a` (`readiness_latch.rs:1012-1028`); layers passed from `fo.frame_layers` (`readiness_latch.rs:885`); one `fence_frame_layers` record per case (`readiness_latch.rs:803-806`) | NoPlane by default; **runs** with `--frame-layers 1` | `--frame-layers 1` | read from source |
| implicit-hold (`implicit-hold`) | **always 2** | `implicit_sync.rs:288-291` (`setup`) | **NoPlane -> FAIL** on this card; `--frame-layers` is refused for it at parse time (`main.rs:734-742`, test `main.rs:2035`) | **gap** (outside this plan's F1-F5/Q7 rows) | read from source |
| implicit-override | **always 2** | `implicit_sync.rs:336-341` | as implicit-hold | **gap** (same) | read from source |
| Q7 holder, display-free: `fence-source-check --fence-source galcore --hold N [--hold-ms MS]` | **0** layers, no DRM card, no master | `fences::run_check`/`fence_source_check_main` (`main.rs:380-391,1086-1125`; `fences.rs:901-986`) | **runs**; cannot hit NoPlane. A `kill -9` during the hold leaves the fences; ids are on `galcore_fence point=<P> signal_id=<ID>` lines | none needed | read from source |
| Q7 holder, display: `fence-hold --fence-source galcore --frame-layers 1 --hold-ms 60000` | 1 | as F1; this is the form of `docs/fences/kill-recovery-armadillo-x2-2026-12-24.md:157` | **runs** with `--frame-layers 1` (needs frame A on primary plane 33); NoPlane without it | `--frame-layers 1` | read from source |
| `galcore-release --signal-id <ID>...` | 0 (opens the galcore device only) | `main.rs:987-1100`, dispatched at `main.rs:1169` | **runs**; no DRM involvement | none needed | read from source |

`precompose` row for every scenario above: **no option exists** (`--precompose` is refused outside
the five A-row scenarios, `precompose.rs:136-141`). read from source

## How the earlier one-plane boards coped

Plane counts are from the pages themselves.

| Board / date | One plane? | Fence runs | How it coped | Tag |
|---|---|---|---|---|
| Armadillo-X2, 2026-12-22 | yes (`imx-drm`, LCDIF, primary 35 only) | F1, F2, F3b, F4 | all `FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT \| IN_USE })` (`in-fence-armadillo-x2-2026-12-22.md:196-200`); F3a BLOCKED by source. That is the failure the first Nano run repeated | observed 2026-12-22 (page); read from source here |
| Armadillo-X2, 2026-12-23 | yes | F1-F4 | built `--frame-layers 1` (item `harness-one-layer`) and re-ran with `--fence-source galcore --frame-layers 1`: F1, F2, F4 PASS on primary plane 35; F3a BLOCKED (galcore cannot end a fence with an error); F3b FAIL NoPlane (keeps two layers) (`in-fence-armadillo-x2-2026-12-23.md:24-25,37,54-56`) | observed 2026-12-23 |
| Armadillo-X2, 2026-12-24 (F5) | yes | `readiness-latch` three cases | `--frame-layers 1`: all three PASS, `layers=1 assigned=1 planes=35` (`readiness-latch-armadillo-x2-2026-12-24.md:3,37,75,124-129`) | observed 2026-12-24 |
| Armadillo-X2, 2026-12-24 (Q7) | yes | kill -9 during a `fence-hold` | `--frame-layers 1` for every display call; results kept apart from two-layer boards (`kill-recovery-armadillo-x2-2026-12-24.md:39-43,157`) | observed 2026-12-24 |
| Armadillo-X2, 2026-12-12 implicit-sync | yes | implicit-hold/override | BLOCKED `no fence source` (no galcore source then), so the two-layer plan was never reached (`implicit-sync-armadillo-x2-2026-12-12.md:9,64-65`) | observed 2026-12-12 |
| other boards (STM32MP257F-DK, Verdin AM62P, RPi, NanoPC-T6, OK3572-C, reTerminal) | not checked in this item | their fence pages use the two-layer default | I did not open their plane tables; the harness has no one-layer note for them. Not a claim that they have two planes | inferred (no claim) |

## Gaps (described, not implemented)

1. **F3b `fence-badfd` has no one-layer form.** It always uses `setup` (two layers) and
   `--frame-layers` does not reach it (`fences.rs:212-221,1857`). On the Nano it will FAIL with
   NoPlane before testing the bad descriptors, exactly as on the X2. It is not one of the plan's
   F1-F5 rows, so the board item can record it as NoPlane (expected), not as a bug of the card.
2. **F3a on a one-plane card with a failing source.** With galcore it is BLOCKED by source before
   planning, so the missing option does not matter on this board. With a source that can fail a
   fence it would hit `setup` with two layers and NoPlane. inferred
3. **implicit-hold / implicit-override** have no one-layer form, and `--frame-layers` is refused for
   them. They are outside the requested rows; with galcore they would FAIL with NoPlane on this
   card. inferred
4. **No `--precompose` or other single-layer route for any fence scenario.** `--precompose` is for
   the A-row scenarios only. The one-layer frame mode is the only mechanism, and it is a different
   frame shape (one full-screen buffer carrying both rectangles), so one-layer results are kept
   apart from two-layer ones, as the X2 pages do. read from source

## What this means for the Nano board items

- `fences-f1-f5`: pass `--frame-layers 1` with `--fence-source galcore` for F1, F2, F4 and F5
  (or `fences` for the group). Expect F3a BLOCKED (galcore cannot end a fence with an error) and,
  if run, F3b FAIL NoPlane. Check `fence_frame_layers ... layers=1` and one `kind=primary` plane
  (33) in each `assign` line; a `BLOCKED one-layer frame not on the primary plane` would mean the
  planner chose something else. Not hardware-proven here: inferred from the X2 pages.
- `q7-kill`: the display-free holder (`fence-source-check --hold N`) and the display form
  (`fence-hold --frame-layers 1`) both fit; recovery uses `galcore-release --signal-id`.
- Expected plan line on the Nano: `layers=1 assigned=1 planes=33` (inferred from the probe's
  plane id, observed 2026-12-24, and the X2 plan lines).

## Checks made

- `cargo fmt --all --check`: passes (2026-12-25).
- No code, board, or shared doc was touched.
