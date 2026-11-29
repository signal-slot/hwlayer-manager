# WP5-06 board benchmark method

**Proposal.** Nothing in this note was run. It claims no number and no result, and it is not a hardware milestone. It was written on 2026-11-29 for the roadmap step after plan #490 (the WP5 compositor trial, `docs/wp5-compositor-trial-plan.md`, then WP5-06 benchmark evidence for `docs/wp5-proposal.md`).

Tags: **read from source** (a repository file, named), **proposal**, **observed YYYY-MM-DD** (only in a report that carries the run), **not measured**. Every timing in a report is tagged observed with its date, or it is marked not measured. This note has no timing, so none is dated.

Read: `docs/board-metrics.md` (definitions, session recipe, "not measured" discipline), `docs/advise-host-metrics.md` (what the `advise` host figure timed and its limits), `docs/wp5-bench-package-run.md` (host package run), `docs/host-metrics.md`, `docs/wp5-04-crosscheck-plan.md` §4 (fair comparison rules) and §5 item 4.

## 1. What the real-device mode times

The `real` mode of `tools/liftoff-crosscheck` (plan #490 item 1; interface owned by the items `real-rust` and `liftoff-real-c`, so the field names below are a **proposal** to be matched to the actual result file) runs three planners on the same frame against one real DRM device. For each frame it records the assignment of each planner, the kernel's `TEST_ONLY` verdict, and a wall time. The wall times of interest:

| Timer | What is inside it | What is not inside it |
| --- | --- | --- |
| `t_liftoff` | libliftoff output apply: `liftoff_output_apply` including every `TEST_ONLY` atomic commit libliftoff issues itself, with timeout `INT64_MAX` (`docs/wp5-04-crosscheck-plan.md` §4) | frame setup (buffer and layer creation), the final verdict commit if the driver issues one separately |
| `t_advise` | `composition_core::advise` with the real `TEST_ONLY` check as its callback (one ioctl per check; the count is `Advice::backend_checks()`) | the same frame's verdict commit |
| `t_engine` | `Engine::plan` plus `Engine::validate` (the validate step issues the real check for the chosen plan) | as above |
| `t_verdict` | one `TEST_ONLY` commit of the assignment the planner returned, for the recorded kernel verdict | it is a recorded result, not a planner time; it is not added to the planner timers |

Also recorded per frame, because they explain a time: the number of `TEST_ONLY` ioctls each planner issued (libliftoff's count comes from the C driver's wrapper around the commit call; the others from `backend_checks()` and the engine's counter), and the result class (all placed, partial, refused).

A `TEST_ONLY` commit is a kernel call whose cost depends on the driver and on what the commit changes. Because of that, the **ioctl count and the time per ioctl are reported next to every total**. A planner that issues fewer commits is not thereby faster per commit, and the reverse.

The host-only `advise` figure (`docs/advise-host-metrics.md`) used an accept-all check. It is a different quantity from `t_advise` (real check) and is never merged with it.

## 2. Fairness rule set

Each rule is a **proposal**; a report states for each rule whether it was followed, and a deviation is written next to the figure it affects.

1. **Same frames.** All three planners get the identical frame file from `frames/board/` (same layer order, rectangles, formats, plane alpha, rotation) in the identical run. The commit hash of the frame files and of the harness is in the report. Frames are never regenerated between planners.
2. **Same device state.** Before each timed sample the device is brought to one stated state: the CRTC is as found by the session (not enabled by the harness, unless the session recipe says so), no previous planner's plane state left in a pending commit, and property values the harness sets (for example `zpos`) are reset to the values read at session start. The state read at start (card index, display unit, kernel) is recorded in the report. Weston or the text console is left as found and is never stopped other than by the rules of `docs/imx95-board.md` or the board's own rules.
3. **Fresh device per frame or not.** Two variants, both reported, never mixed:
   - **fresh**: a new `drmOpen`, a new `liftoff_device`, a new `Engine` per sample. It includes libliftoff's setup scan and is the cost of a one-shot caller. libliftoff's device and layers are rebuilt each sample, and `advise` and `Engine` get a new capability set from a fresh read of the DRM resources.
   - **warm**: one device, one libliftoff device, one capability set for all samples of the run; only layers are rebuilt per sample. libliftoff keeps its plane-allocation memory between outputs apply calls, which can make later samples cheaper than the first; the first sample after the warm-up is not special-cased, so the variant measures a compositor's steady state.
   The variant is in the table header. libliftoff's own cache across applies is a property to state, not to remove.
4. **Warm-up.** At least a tenth of the iteration count, discarded, per frame per planner, done in the same order as the timed samples. Warm-up samples are not in any statistic. A report says how many were discarded.
5. **Iteration count.** At least 200 timed samples per frame per planner, for each variant, so that a p99 is the 198th-or-higher ordered value rather than the maximum. A frame measured with fewer is marked and has no p99. The count used is in the report. A planner whose `TEST_ONLY` call is slow enough that the count cannot be reached on the session's time budget uses a lower count and says so.
6. **Statistics.** Median and p99 per frame per planner (nearest rank, as `scripts/trace-to-metrics.py` does for its p95), plus min and max listed but not compared. Never a mean alone. Medians are compared, maxima are not (`docs/host-metrics.md`). Outliers are not removed; they are counted (samples above a stated multiple of the median, for example 10x) and listed.
7. **Run order randomised.** Within a run the order of (frame, planner) samples is shuffled with a recorded seed, so that thermal drift, a background daemon or the DRM driver's own state cannot favour the planner that always runs first. Samples are interleaved, not run planner by planner. The seed is in the report so a run can be repeated in the same order. The shuffle covers the warm-up samples too.
8. **Several runs.** At least three runs per session, as in `docs/board-metrics.md`; the report gives each run and then the median across runs and the min-to-max spread. A single bad run is listed, not averaged away. A host figure and board figure never share a run.
9. **CPU governor and frequency recorded.** Before and after each run: the cpufreq governor and the current frequency of each online core (`scaling_governor`, `scaling_cur_freq`), `nproc`, and the load average. The governor is not changed unless the board's rules allow it; if it cannot be set to a fixed frequency the report says "frequency not fixed" and the variance is read with that in mind. A change of frequency during a run is noted. If the files cannot be read, the field is "not available", not omitted.
10. **Clock.** `CLOCK_MONOTONIC`, read around the call only, the same clock function for the three planners, with its overhead not subtracted but stated as not measured or measured by a dated empty-call sample.
11. **One planner per process thread, no parallel load.** Nothing else of the session runs during timed samples (no capture, no logging to a slow console). Logs are written after the run.
12. **Verdict recorded once per frame, outside the timers.** The `TEST_ONLY` verdict of each planner's assignment is taken after its timed samples, and it is checked that all samples of one frame produced the same assignment. A frame where assignments differ between samples is reported as unstable and its timings are not tabulated as comparable.
13. **Same timeout and same search limits.** libliftoff timeout `INT64_MAX`; `advise` and `Engine` with their default limits; any change is in the report.

## 3. What may not be compared

- **Host against board.** A host time and a board time are different machines, clocks, kernels and drivers. They are never put in one column, one ratio or one sentence of the form "faster than". The host rerun's figures stay in their own table with their date.
- **Pipe-model times against real-kernel times.** In the fake harness libliftoff's test commits are answered by a Rust model over a pipe, so its time includes pipe round trips (`docs/wp5-04-crosscheck-plan.md` §4). The fake-backend times and the real-kernel `TEST_ONLY` times are separate data sets. The same holds for `Engine::validate` with the fake `check` (`docs/host-metrics.md`, `docs/wp5-bench-package-run.md`): it is a planner-only quantity.
- **`advise` with an accept-all check against libliftoff with a real kernel**, or the reverse. The check must be the same kind on both sides in a compared pair: real against real, model against model.
- **A board against another board.** The RPi5 (BCM2712, vc4/HVS6) and the Verdin iMX95 (DPU) have different plane sets and different `TEST_ONLY` cost. Each board has its table; a comparison is of the three planners on one board.
- **Fresh variant against warm variant.**
- **Planner time against assignment quality.** A faster planner that places fewer layers is not "better" or "worse"; the placement count and verdict go in the same row.
- **Anything for latency to light, bandwidth or power:** not measured (`docs/board-metrics.md` (g), (h)).
- **Metrics of `m2scene` (commit to latched, CPU, memory)** with the planner timers: different quantities (`docs/board-metrics.md`), reported in their own page if taken.

Nothing here supports a milestone, and an observed time says nothing about M1, M2 or M3.

## 4. How a Weston-trial measurement would add to it

The compositor trial (`docs/wp5-compositor-trial-plan.md`) runs Weston as it is, on the Verdin iMX95, and compares its plane assignment with `advise`. If a timing is wanted from it, it adds a **separate column set**, never a replacement:

- **What can be added** (proposal, only if the trial finds a source for it): the per-frame assignment Weston chose and, if Weston's debug output or a state dump exposes it, the number of `TEST_ONLY` attempts it made. Timing from Weston's own log is a **third kind** of timing: a compositor's repaint loop including renderer fallback, not an isolated planner call. It is tagged "Weston repaint, observed DATE", and it is not put against `t_liftoff`, `t_advise` or `t_engine` figures.
- **What stays the same:** the frame description is Weston's real scene (from the trial), recorded as a frame file; the same frame is then replayed through the three planners in `real` mode under §2. The pair "Weston's assignment" and "the three planners' assignments for that frame" is a comparison of assignments and verdicts, not of time.
- **Constraints from the trial plan:** Weston is not reconfigured; no changed unit; the display is handed over for the shortest time; Weston is restored and its state confirmed (`docs/wp5-compositor-trial-plan.md` §5 and §7).
- **If no timing source exists** in Weston's output, the Weston time is "not measured". That is an acceptable result.

## 5. Report template

One report per board per date. File name proposal: `docs/liftoff-bench-<soc>-<YYYY-MM-DD>.md`. It carries no board address, host name, user, serial path or credential. Every timing cell is `value unit (observed YYYY-MM-DD)` or `not measured`.

```
# <board>: planner timing report, <YYYY-MM-DD>

Status line: board measurement; not a milestone; no number is a
specification or a claim about another board or the host.

## Versions and origin
| item | value | origin label |
| harness commit | | |
| frame files commit | | |
| libliftoff pin | c4226a7 / v0.5.0 | |
| libdrm version | | |
| kernel (uname -r) | | observed DATE |
| DRM driver / card index / display unit | | observed DATE |
| topology origin | | |
| build | cross or native, compiler, release profile | |

## Conditions (observed DATE)
- state as found (compositor or console), left as found: yes/no, how confirmed
- cpufreq governor and frequency, before / after, per run; or not available
- nproc, load average before / after
- variant: fresh | warm; warm-up discarded; timed samples per frame;
  runs; shuffle seed; clock; outlier threshold and count

## Frames: assignment and verdict (one table per variant)
| frame | libliftoff placed/composed | advise placed/composed | engine placed/refused | kernel TEST_ONLY verdict for each | class |

## Frames: timing (observed DATE; one table per variant)
| frame | planner | ioctls | median | p99 | min | max | outliers | stable assignment |
Per-run rows first; then median across runs and min-to-max spread.

## Disagreements and triage
One entry per frame where assignments or verdicts differ: both
assignments, kernel verdict, triage class (harness, model rule
contradicted by kernel, planner constraint gap, driver behaviour,
unexplained), and the source tag for the explanation.

## Not measured
At least: latency to light, bandwidth, power, host-to-board comparison,
any frame or planner not run, any timing without a date.

## Restore
Display state before and after; what was confirmed and how.
```

Cells with no measurement read `not measured`; they are not left empty, not zero and not estimated.

## 6. Wording limits for any report built on this method

Allowed: "on frame F, planner P took M (observed DATE) with N ioctls, in variant V". Not allowed: "faster", "better", "lighter", any ratio across boards or against the host, any statement on other kernels or scenes, any upstream-acceptance claim (not measured, as in `docs/wp5-04-crosscheck-plan.md` §7).

## 7. Open points of the proposal

- The result-file field names of the `real` mode were not read when this was written; §1 and §5 must be matched to them.
- Whether the 200-sample floor is affordable on the Verdin lease (short lease, Weston stopped for the shortest time) is open; if not, the fresh variant may be run with fewer samples and p99 omitted by rule 5.
- Whether libliftoff's per-device plane-allocation memory is treated as warm-only is a decision for the owner.
- Whether CPU governor control is allowed on each board is not checked here.

## 8. Rows the excluded files would need (not edited here)

For a later item that applies them:

- `docs/wp5-evidence*.md`: a WP5-06 row "planner timing on boards: method proposed in `docs/wp5-06-benchmark-method.md` (proposal); board figures: see the dated board reports, or not measured if no run".
- `docs/wp5-proposal.md`: the WP5-06 deliverable text should cite this note as the method and keep the claims "not measured" until a dated report exists.
- `docs/open-issues.md`: X-04 (performance metrics): add that the planner timing method is proposed here, no figure yet.
- `docs/sow-traceability.md`: SoW §10 performance metrics row: "method proposed (`docs/wp5-06-benchmark-method.md`); figures pending board runs".
- `docs/platform-capabilities.md`, `README.md`, `scripts/check-*.sh`: no row needed for this note; a gate for the report template's tags could be added later by its owner.
