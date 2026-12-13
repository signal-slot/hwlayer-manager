# Cross-check of the planner against libliftoff on the BCM2711 topologies: host sweep of 2026-12-08 (WP5-04)

Follows [the report of 2026-11-28](liftoff-crosscheck-report.md), which could not sweep the BCM2711 topology (`sweep topologies/bcm2711.xcheck` did not finish in 20 minutes; the converter refused the BCM dumps). The harness limits are fixed in `1eaa37d0` (per-frame budget, `zperm` thinning, `--formats-from`; see the [harness README](../tools/liftoff-crosscheck/README.md)). Plan: [`wp5-04-crosscheck-plan.md`](wp5-04-crosscheck-plan.md) §2 item 7. Design: [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md).

## What this is, and what it is not

- **No hardware claim.** Inputs are two hand-written topologies. A result says how the two planners treat that input under the harness's test-commit model (the fake kernel). It says nothing about what a Raspberry Pi 4, a CM4 or any kernel accepts.
- **Nothing ran on a board.** One Linux build host, libliftoff linked against the harness's fake libdrm.
- **Not in CI**, and **portability evidence outside M1-M3**: it counts toward no milestone.
- Timings are **dated host measurements** (2026-12-08), not hardware, and depend on the host and its load.

Tags as in [`platform-capabilities.md`](platform-capabilities.md): **observed** names where an input came from; **source** is read from libliftoff `c4226a7`, `crates/composition-core` or the harness; **inferred** is a conclusion from those. Outcome counts are harness output, not KMS observations.

## Versions (2026-12-08)

| Item | Value |
| --- | --- |
| Date | 2026-12-08 (UTC), runs started 21:22 UTC |
| Repository | `19d4cb8f` (harness fixes from `1eaa37d0`, Pi 4 topology from `7708590c`); no code changed by this item |
| libliftoff | `c4226a79b7a52f59bb51789b1eda112658609125` (`c4226a7`), fetched by `build-liftoff.sh` into `$CONNECTED_DEPS_DIR/libliftoff`, built in `$TMPDIR` (meson/ninja from a pip-bootstrapped venv under `$CONNECTED_DEPS_DIR`), not vendored |
| Host | x86_64 Linux 6.8, AMD Threadripper PRO 5975WX (8 vCPUs visible, 11 GB), rustc 1.100.1, GCC 13.3.0; the two sweeps ran concurrently on it |
| Generator | `GEN_VERSION=1`, seed `0x5eed11f70ffc4226` (default), 200 random samples (default), `edge=off`; same seed and family set (`fill`, `zperm`, `fmt`, `tie`, `alpha0`, `scale`, `rand`) as the 2026-11-28 report |
| Frame budget | 1000 ms per frame and side, wall clock on this host (printed in the sweep header) |
| Model settings | both per sweep: `structural` and `full` |

## Commands

From the repository root, then `tools/liftoff-crosscheck/`:

```sh
DRIVER=$(bash tools/liftoff-crosscheck/build-liftoff.sh | tail -1)
cd tools/liftoff-crosscheck
cargo build --release
./target/release/liftoff-crosscheck sweep topologies/bcm2711.xcheck      --driver "$DRIVER" --out "$TMPDIR/sweep-bcm2711"      --frame-budget-ms 1000
./target/release/liftoff-crosscheck sweep topologies/bcm2711-rpi4.xcheck --driver "$DRIVER" --out "$TMPDIR/sweep-bcm2711-rpi4" --frame-budget-ms 1000
```

No `--samples` or `--seed`: the defaults are the 2026-11-28 values. Each sweep runs both model settings.

## Result: both sweeps finish (2026-12-08)

| Input | Origin | Wall time, sweep (2026-12-08) | Exit |
| --- | --- | --- | --- |
| `topologies/bcm2711.xcheck` (CM4 DSI view) | **observed** 2026-11-28, `platform-capabilities.md` at `eab4162`; constraints **source** (`hvs-backend-design.md`) | 1397 s (23.3 min), 728 frames per setting, 19 frame sets | 0 |
| `topologies/bcm2711-rpi4.xcheck` (Raspberry Pi 4 view) | **observed** 2026-12-03, `linux-board-scenarios-rpi4-2026-12-03.md` and its raw logs; constraints **source** | 2490 s (41.5 min), 852 frames per setting, 22 frame sets; `zperm` thinned to 500 of 568 frames (cap 500, evenly spaced, deterministic) | 0 |

The 2026-11-28 run of the CM4 topology had not finished in 20 minutes; with the 1000 ms bound it finishes in 23.3 min. The wall time is dominated by frames on which libliftoff used its whole budget (below), so it scales with their number times 1 s (611 and 1219 timeout frames over both settings).

## Class counts (host run of 2026-12-08)

| Input | Setting | both-accept | both-reject | core-only | liftoff-only | not-compared(timeout:liftoff) | other | total |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| bcm2711 (CM4) | structural | 302 | 55 | 0 | 56 | 315 | 0 | 728 |
| bcm2711 (CM4) | full | 307 | 125 | 0 | 0 | 296 | 0 | 728 |
| bcm2711-rpi4 | structural | 200 | 0 | 0 | 34 | 618 | 0 | 852 |
| bcm2711-rpi4 | full | 210 | 41 | 0 | 0 | 601 | 0 | 852 |

`alpha0` frames are compared without their alpha-0 layers and are included (39 and 48 per setting). No frame was `unstable`, `invalid-assignment(...)` or `core-error(...)`; no frame was `timeout:core` or `timeout:both`.

By family (structural / full):

| Input | fill | zperm | fmt | tie | alpha0 | scale | rand |
| --- | --- | --- | --- | --- | --- | --- | --- |
| bcm2711 (CM4) | 13 frames, no difference, no timeout | 388 / 388 frames: 196 / 190 timeout:liftoff, rest agree | 64 both-accept | 12 both-accept | 39 agree | 12 liftoff-only / 12 both-reject | 200: 44 liftoff-only, 119 / 106 timeout:liftoff |
| bcm2711-rpi4 | 16 frames: 10 / 7 timeout:liftoff, rest both-accept | 500 / 500 frames: 426 / 420 timeout:liftoff, rest both-accept | 64 both-accept | 12 both-accept | 48: 21 / 20 timeout:liftoff, rest both-accept | 12 liftoff-only / 12 both-reject | 200: 22 liftoff-only, 161 / 154 timeout:liftoff |

## Frames that hit the bound

Every bound hit is on the libliftoff side: libliftoff reached its `timeout_ns` of 1000 ms (its search is exhaustive; `tests=` of the finding line gives the `TEST_ONLY` commits it made, from tens of thousands down to a few hundred, the model's pipe answers included). Core never used its budget on any frame. These frames are `not-compared(timeout:liftoff)`: neither an agreement nor a disagreement, and each is kept as a finding file for replay. The class is the one that the 2026-11-28 report called `skipped(deadline)`.

| Input (2026-12-08) | Side | Budget | Structural frames | Full frames | Families |
| --- | --- | --- | --- | --- | --- |
| bcm2711 (CM4) | liftoff | 1000 ms | 315 | 296 | `zperm`, `rand` (observed 2026-12-08) |
| bcm2711-rpi4 | liftoff | 1000 ms | 618 | 601 | `zperm`, `rand`, `fill`, `alpha0` (observed 2026-12-08) |

Frames by layer count (both settings together; the layer count is the number of planes in core's plan, from the findings): CM4: 5 layers 4, 6: 29, 7: 53, 8: 45, 9: 73, 10: 62, 11: 106, 12: 123, 13: 116 frames. Pi 4: 5: 15, 6: 45, 7: 62, 8: 73, 9: 81, 10: 93, 11: 101, 12: 104, 13: 108, 14: 117, 15: 137, 16: 124, 17: 19, 18: 140 frames. Of the 611 CM4 and 1219 Pi 4 frames, 62 and 26 have libliftoff answering accept (it found a full assignment, then did not finish its search before the deadline; the planes differ from core's) and the others have a libliftoff reject marked `deadline` (it was still searching). **Inferred** reading: with 12 to 16 compatible overlay planes, libliftoff's exhaustive search grows faster than 1 s allows from about 5 layers; a larger budget would move frames from this class into the four comparable classes but was not tried (not measured). Because a time bound depends on the host, a frame near the budget may fall on either side in another run.

Frames below 5 layers all finished within the budget.

## Triage of every core-only and liftoff-only class

No `core-only` frame exists in any of the four runs (the 2026-11-28 runs on other topologies had some under S7-3; here core never planned something libliftoff refused, on the frames that were compared). Verdicts as in design section 7: **expected (row)**, **artefact** or **lead**.

| Difference | Frames | Verdict | Check that classes it | Frame file (under `$TMPDIR/sweep-<topology>/<topology>/findings/`, `findings.txt` lists all) |
| --- | --- | --- | --- | --- |
| liftoff-only under `structural`, core `NoPlane { OUTPUT \| SCALING }` | CM4: 56 (`scale` 12, `rand` 44); all 56 carry that reason | **expected (S7-10)** | Gone under `full`: `full` has no liftoff-only frame, the 12 `scale` frames are both-reject and the 44 `rand` frames are both-reject or both-accept there (counts: `rand` structural 9 both-reject / full 65). Under `structural` core's profile is generic, so it has no scaler, while the model's `full` setting gives the same scaling knowledge to both | `bcm2711.observed.scale.0000.sa8578*.structural.xcheck`, `bcm2711.observed.rand.0000.*.structural.xcheck` |
| liftoff-only under `structural`, core `NoPlane { SCALING }` | Pi 4: 34 (`scale` 12, `rand` 22); all 34 carry that reason | **expected (S7-10)** | Same check: `full` has none, `scale` is both-reject, `rand` splits into 29 both-reject and 17 both-accept | `bcm2711-rpi4.observed.scale.0000.*.structural.xcheck`, `bcm2711-rpi4.observed.rand.0000.*.structural.xcheck` |
| `not-compared(timeout:liftoff)` | 611 CM4, 1219 Pi 4 (both settings) | **harness bound, not a difference** | Listed above; never counted as agree or disagree | the `findings/` files named `*.not-compared*` |

Nothing was classed **artefact** or **lead**. Both topologies have `zpos=1..17` ranges on most planes (10 of 16 CM4 planes, 15 of 16 Pi 4 planes; **source**: the topology files), the shape on which `core-only` frames of S7-3 arose in the 2026-11-28 runs; none arose here. No replay with pinned `zpos` was made, so why not is not investigated.

Because many `zperm` and `rand` frames are `timeout:liftoff`, the absence of `core-only` holds for the compared frames only. A `core-only` frame could hide among them.

## Converter output (optional step)

`convert fixtures/bcm2711-cm4.probe.txt --formats-from topologies/bcm2711.xcheck` ran and exited 0 on 2026-12-08: all 16 planes got their format lists from `bcm2711.xcheck`, and the origin names that file. It is `profile generic` with no constraints, so it is the structural setting's twin of the CM4 hand topology. It was **not swept**: it would repeat the 23-minute CM4 sweep without constraints, and the case seed depends on the file name. The BCM2712 pair was not run (outside this item).

## Draft rows for the open-plans' pages (not applied here)

For whoever edits [`open-issues.md`](open-issues.md) (WP5-04): "BCM2711 (CM4 view and Pi 4 view) host-swept with libliftoff `c4226a7`, 2026-12-08, 1000 ms budget: no core-only frame, structural liftoff-only frames all S7-10, 611 (CM4) and 1219 (Pi 4) frames `not-compared(timeout:liftoff)` over both settings; no hardware claim; `docs/liftoff-crosscheck-bcm2711-2026-12-08.md`."

## Not claimed

No board behaviour, no KMS result, no milestone evidence. On 2026-12-08 the 1000 ms bound made about 41-73 % of the frames incomparable on these 16-plane topologies; a different bound or host gives different counts of that class, and the comparable classes are a sample of the frame space (the `zperm` family of the Pi 4 is thinned to 500 of 568).
