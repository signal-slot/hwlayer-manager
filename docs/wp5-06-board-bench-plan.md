# WP5-06 plan: benchmarks of `advise` on board data

Written 2026-11-29 from the repository at the commit it was committed on. **This is a plan only. Nothing was run for this page: no board, no host benchmark, no libliftoff.** Every board figure and every advantage over libliftoff is **not measured**. This page quotes no figure of its own; where it names an existing figure it points to the record that holds it. It closes nothing in `docs/open-issues.md`.

Tags: **observed** (with date, as recorded in the named doc), **read from source** (file named), **inferred**, **proposal**, **not measured**. The page holds no addresses, hosts, users, serial paths or credentials; `<board>` means the ssh destination from the farm lease.

Sources read for this page, 2026-11-29: `docs/wp5-evidence-plan.md` §2, §3, §4; `docs/wp5-gap-analysis.md` (W5-06 and §8 line on the §4.1 justification); `docs/wp5-04-crosscheck-plan.md` §1–§4; `docs/wp5-bench-package-run.md`; `docs/advise-host-metrics.md`; `docs/driver-profile-table.md`; `crates/composition-drm/src/profile.rs` (the `DriverProfile` variants).

## 1. What exists and what is missing

| Item | Status |
| --- | --- |
| Host timing of `composition_core::advise` on fake 2/4/8-plane controllers | observed 2026-11-28, host only (`docs/advise-host-metrics.md`, `docs/wp5-bench-package-run.md`); not a board figure |
| `DriverProfile` capability data in the repository | read from source: `Generic`, `Imx95Dpu`, `Stm32Ltdc`, `Rk3588Vop2`, `Vc4Hvs5`, `Vc4Hvs6` (`docs/driver-profile-table.md`) |
| Any timing of `advise` on a board | **not measured** |
| Any timing of `advise` plus a real `TEST_ONLY` check | **not measured** (the host record says so) |
| Any libliftoff timing, host or board | **not measured** |
| A board-side program that times `advise` | missing: the host timing is an example of `composition-fake`; no aarch64 build of it was run (`docs/advise-host-metrics.md`, "Limits") |
| A libliftoff side in the cross-check harness, or an `advise` side | missing (`docs/wp5-04-crosscheck-plan.md` §2 item 1, §3.4); this plan depends on that work item |

The host figures are one machine, unpinned, one run (`docs/wp5-bench-package-run.md`, "Reading the figures"). They show an order of magnitude for the algorithm on that host and nothing for a board.

## 2. Capability data per board

Two sources of capability data exist for a board, and the benchmark must say which one a row used:

- **Recorded KMS data**: a `probe --raw` dump of the board, the real plane list, formats and zpos (observed, dated as recorded: 2026-11-28 for the dumps named below).
- **`DriverProfile` data**: the extra limits that KMS does not show (scaling, resource groups), read from driver source, partly observed. The profile is applied on top of the KMS data.

| Board | Recorded KMS data | `DriverProfile` | Status of the input |
| --- | --- | --- | --- |
| Verdin iMX95 | `docs/imx95-probe-2026-11-28.txt` and `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`: 7 planes, 2 CRTCs, one connector (observed 2026-11-28 per `docs/wp5-04-crosscheck-plan.md` §1) | `Imx95Dpu`: six active planes across both streams, FetchYUV and scaler groups (read from source; the groups are never visible through KMS) | usable now; the primary board of M1 |
| RK3588 (NanoPC-T6) | probe dump and hand-written topology under `tools/liftoff-crosscheck/` (observed 2026-11-28, recorded) | `Rk3588Vop2` | usable as recorded; no engine backend on that board, so a board run would use the DRM backend and `advise` only |
| STM32MP257F-DK | probe dump and topology under `tools/liftoff-crosscheck/` (observed 2026-11-28, recorded) | `Stm32Ltdc` | usable as recorded |
| BCM2711 (CM4) | probe dump `fixtures/bcm2711-cm4.probe.txt`; the cross-check converter refuses it (no per-plane format list) | `Vc4Hvs5` | the `advise` side can read KMS directly on the board; the libliftoff comparison cannot use the dump until the converter is fixed |
| BCM2712 (Pi 5) | probe dump `fixtures/bcm2712.probe.txt`; same converter limit | `Vc4Hvs6` | same as BCM2711 |
| Synthetic six-plane stream | `tools/liftoff-crosscheck/fixtures/imx95-synthetic.xcheck` | `Imx95Dpu` | **synthetic**; never reported as a board row |

Rule (proposal): the **primary** benchmark is the Verdin iMX95, because it is the SoW's M1 board and the only one with M1 timings of the engine (`docs/m1-imx95-report.md`, observed 2026-11-27/28). Other boards are optional portability rows and follow the iMX95 result. The AM62P is not planned here (issue #12 owns it); the evidence plan §4 says the same.

## 3. Scenes

All scenes are layer sets for one output at the output's recorded mode. Where a scene imitates an M1 run it is written as a frame file (`tools/liftoff-crosscheck/frames/imx95-m1.xcheck`, a proposal of `docs/wp5-04-crosscheck-plan.md` §3.3, not yet written). Anything taken by assumption is marked synthetic in the file.

| Scene set | Content | Why |
| --- | --- | --- |
| S1 M1 frames | `two-planes`, `rotate`/`move`, `alpha-plane`, `alpha-pixel` (imitating the M1 runs) | the scenes the M1 report already ran on the board |
| S2 combos | the 16 accepted and 4 refused `combos` cases of M1, as far as `docs/m1-imx95/logs/combos.log` and the harness source give their rectangles | ties `advise` to cases where `TEST_ONLY` has an observed answer |
| S3 size sweep | 1, 2, 4, 6, 8 layers (plane-count of the board and beyond), plain / scaled / NV12 / alpha mix, same style as `plan_time` | scaling of cost with layer count, the dimension the host record shows |
| S4 generated frames | the 450 frames (observed 2026-11-28) of the cross-check sweep (`GEN_VERSION=1`, same seed and file name) on the board's topology | the same frames libliftoff will see; makes the two reports line up frame by frame |

Each scene is run in both modes of `advise_bench`: `planes-only` (no composition target) and `compose-allowed` (one ARGB8888 composition target). The mode, the profile and the scene id are written on every result row.

## 4. What is timed

Two measurements, kept in separate columns and never added up or compared as one scale:

- **T-A: `advise` alone.** `composition_core::advise` with an accept-all check (`|_, _| Verdict::Accept`), as in the host example. Shows the planner's own cost on the board's CPU. No ioctl.
- **T-B: `advise` plus test-commit.** `advise` where the check callback is the DRM backend's `TEST_ONLY` atomic commit on the board (the backend check count is `Advice::backend_checks()`). Timed as a whole call. Report also the number of backend checks per call, so the cost per check can be separated by arithmetic and not by guessing. On the iMX95 the M1 report already holds `Engine::validate` (`TEST_ONLY`) timings (observed 2026-11-28); those are a different call and are not reused as T-B.

Not timed in this plan: composition itself (the GPU or CPU pass for the layers `advise` reports for composition), scan-out latency, and anything after the real commit. Those are M-2a/M-2b of `docs/m2-comparison-plan.md` and stay with the WP5 metrics table of the evidence plan.

**Clock** (proposal): `std::time::Instant` around one call, which on Linux is `CLOCK_MONOTONIC`; that is what the host example and the harness use (read from source: `tools/drm-harness/src/session.rs`, `producer.rs`; `docs/advise-host-metrics.md` "What is timed"). The board record states the clock's resolution as read by `clock_getres` on that board, observed on the day. If the resolution is coarser than a tenth of the smallest median expected, the plan switches to timing batches of calls and dividing, and says so. This has not been checked on any board. CPU frequency governor, thermal state and the other load on the board (Weston stopped or running) are recorded with each run; the board rules of `docs/imx95-board.md` and the evidence plan §1.6 hold.

## 5. Runs and statistics

- Warm-up of one tenth of the iterations, discarded, as in the host example.
- Iterations per case: proposal, 20 000 for T-A (as the host record) and fewer for T-B if a case takes long; the number is set at the first board run, then fixed and written into the result (evidence plan §2: "N set at the first run").
- Repeats: proposal, at least three separate sessions on different days or boots, each one a dated record; an earlier record is never edited into a later one.
- Reported per case: median, p99, max, and the count of calls above a bound set after the first run. Min is optional. No single best run, no mean alone.
- The `max` values on the host were dominated by outliers and were not investigated (`docs/wp5-bench-package-run.md`); the board record states the same caveat if it recurs, and does not hide outliers.
- Host and board figures stay in separate tables. A host figure is never a board figure and a figure from one board is never used for another (evidence plan §3).

## 6. Comparison with libliftoff on the same data

Prerequisite: the `advise` side and the partial-result reading of libliftoff in the harness (`docs/wp5-04-crosscheck-plan.md` §3.4), at libliftoff `c4226a7` (read from source, `docs/liftoff-crosscheck-report.md`). Until then no comparison exists.

- **Same inputs**: the same topology file (from a board dump) and the same frames of §3, fed to both sides.
- **Quality, host, deterministic**: per frame the outcome classes of the 3.4 proposal (`same-split`, `advise-more-planes`, `liftoff-more-planes`, mirrors, `invalid-assignment`), under the `structural` and `full` model settings. Valid on a host; says nothing about hardware by itself.
- **Quality on the board**: replay each side's assignment through a real `TEST_ONLY` commit on the board. A placement the kernel refuses is a result for that side. Needs libliftoff built for aarch64 and linked with real libdrm; neither exists in the repository today (not built, not run).
- **Time**: libliftoff's own cost, `liftoff_output_apply` with the `TEST_ONLY` commit per call, timed with the same clock and the same iteration rules as T-B. Not a like-for-like with T-A: libliftoff has no check-free mode. Compare T-B with libliftoff's total, and report the number of `TEST_ONLY` commits each side made, because that count is what the timings mostly follow (inferred, not measured).
- **State**: libliftoff keeps layer and output state between calls; `advise` is stateless today (`docs/advisory-planner-design.md`, `docs/engine-advise-stateful-design.md`). The two are timed in the first-call (cold) and repeated-frame (warm) forms; a stateless `advise` is not credited with a saving it does not claim.
- **Memory and size**: footprint of the offered code is recorded separately (`docs/advise-footprint.md`); libliftoff's footprint on aarch64 is not measured.

Every sentence of the SoW §4.1 justification that says the engine is faster, lighter, better at plane use or easier to port is **not measured** until these rows exist, and stays so in `docs/wp5-proposal.md`. A result where libliftoff is as good or better is reported with the same weight.

## 7. Pass/fail reporting format

There is no pass threshold today: every threshold would be invented, so none is set here (evidence plan §3: bounds set after a first run). The reporting format is fixed so results can be checked mechanically later.

One result file per session, first line as in the evidence plan §2 convention:

```
SCENARIO bench-advise-<board> PASS|FAIL|BLOCKED|NOT-RUN
```

followed by key-value header lines (commit hash, `Cargo.lock` hash, rustc, board kernel and image, date, clock and `clock_getres`, governor, Weston state, iterations, repeats), then one row per case:

```
board profile scene mode metric(T-A|T-B|liftoff) result iterations median_ns p99_ns max_ns backend_checks outliers_above_bound
```

Verdict rules (proposal):

- `PASS` = the session ran to the end on a clean, checked commit, every row has its fields, every `advise` call returned a result of a known class, every assignment replayed through `TEST_ONLY` was accepted by the kernel, and the board was restored. `PASS` says the **benchmark ran**; it does not say `advise` is fast or better than libliftoff. Those need separate stated comparisons.
- `FAIL` = a row is missing, an `advise` assignment was refused by the kernel, a result class was unexpected, or the commit was not clean.
- `BLOCKED` = the board, image or tool needed was not available; the reason is written.
- `NOT-RUN` = nothing was started.

Each row's tag is observed (with the run's date, YYYY-MM-DD) only when the board printed it that day; all else is `not measured`. A dated record goes through `.github/ISSUE_TEMPLATE/board-result.md`, one per run. Logs are scanned with `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh` before commit.

## 8. Boards and tools needed

| Need | For |
| --- | --- |
| Verdin iMX95 with Linux image, ssh, the lease through the farm, M1 closed first (evidence plan §1.1) | primary T-A, T-B, libliftoff rows |
| A KMS-capable output on the iMX95 (the M1 panel) with Weston stopped and restored per `docs/imx95-board.md` | T-B and `TEST_ONLY` replay |
| An aarch64 build of the timing program (a new example or harness mode; none exists) and of libliftoff with libdrm (via a cross toolchain; not built) | all board rows |
| Harness changes: `advise` side, partial libliftoff reading, board frames file | the comparison (work item of `docs/wp5-04-crosscheck-plan.md`) |
| Optional: reTerminal CM4, Pi 5, NanoPC-T6, STM32MP257F-DK | portability rows; converter fix needed for the BCM dumps |
| A result writer and trace format (X-02, X-03) | mechanical checking; until then rows are read by hand and the record says so |

A board that is busy is not taken by this plan; the work requests it through the farm like any other task.

## 9. Owner decisions that affect this plan

- Whether any board benchmark is wanted before the WP5-03 decisions (what is offered, in what form). The plan stands without them, but a stateful `Engine::advise` would change T-A and T-B and require a re-run.
- Whether libliftoff may be cross-compiled and run on the iMX95 for the comparison (its licence is MIT, read from source; the project's own licence question is `docs/wp5-proposal.md` and `docs/wp5-licence-options.md`).
- Thresholds for `PASS` of any comparison claim: set by the owner after a first run, not before.

## 10. What this page does not show

- No run of any kind. Every board figure, every libliftoff figure and every claimed advantage (speed, plane use, assignment quality, footprint on a board) is **not measured**.
- No acceptance or interest by any upstream project is claimed or promised.
