# WP5-06 board benchmark method

**Proposal.** Nothing in this note was run. It claims no number and no result, and it is not a hardware milestone. It was written on 2026-11-29 (and matched to the merged `real` subcommand on 2026-11-30) for the roadmap step after plan #490 (the WP5 compositor trial, `docs/wp5-compositor-trial-plan.md`, then WP5-06 benchmark evidence for `docs/wp5-proposal.md`).

Tags: **read from source** (a repository file, named), **proposal**, **observed YYYY-MM-DD** (only in a report that carries the run), **not measured**. Every timing in a report is tagged observed with its date, or it is marked not measured. This note has no timing, so none is dated.

Read: `docs/board-metrics.md` (definitions, session recipe, "not measured" discipline), `docs/advise-host-metrics.md` (what the `advise` host figure timed and its limits), `docs/wp5-bench-package-run.md` (host package run), `docs/host-metrics.md`, `docs/wp5-04-crosscheck-plan.md` §4 (fair comparison rules) and §5 item 4.

## 1. What the real-device mode times

The `real` subcommand of `tools/liftoff-crosscheck` (merged; `src/real.rs`, `tools/liftoff-crosscheck/README.md` section "Real device", `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`) runs the planners on the same frame file against one real DRM device. Its command line is `liftoff-crosscheck real <frames.xcheck> --device /dev/dri/cardN [--liftoff FILE] [--iterations N] --out FILE` (read from source: `src/main.rs`). libliftoff runs in a **separate process**, the C driver `liftoff-real-driver` (`--device`, `--register crtc|all`, `--timeout-ns N`, `--verbose`, `FILE.xcheck`); `real` only joins the driver's output file (`--liftoff`) by frame index. The two are run one after the other, not interleaved.

The field names below are the merged ones (read from source). Where this note assumed something the harness does not have, the row says **not in the harness yet** and §1.3 lists what a later item would add.

### 1.1 Timers and the merged field that carries each

| Timer | What is inside it | Merged field (result file `--out`) | What is not inside it |
| --- | --- | --- | --- |
| `t_liftoff` | `liftoff_output_apply` including every `TEST_ONLY` commit libliftoff issues, with timeout `--timeout-ns` (driver default 60 s; the `INT64_MAX` of `docs/wp5-04-crosscheck-plan.md` §4 is not the default, so a run passes it or states 60 s) | `liftoff_apply_ns` (one sample per frame, the driver's `apply_ns=`) | buffer, framebuffer and liftoff object setup and teardown; the final verdict commit |
| `t_advise` | `composition_core::advise` with the device's `TEST_ONLY` check as callback, plus the second planning of composed candidates (`advise_unmatched` counts those passed over) | `advise_median_ns`, `advise_p99_ns` over `--iterations N` | the frame's verdict commit |
| `t_engine` | `planner::plan` plus `Engine::validate` | `engine_median_ns`, `engine_p99_ns` over `--iterations N` | as above |
| `t_verdict` | one `TEST_ONLY` commit of libliftoff's final request | `liftoff_test_ns` (the driver's `test_ns=`), recorded once; the Rust planners have no equivalent field | not a planner time; never added to the planner timers |

Other fields per frame: assignments `liftoff_planes`, `advise_planes`, `engine_planes` (`layer:plane` or `-`); placed `liftoff_placed`, `advise_placed` (m/n); composed layers `liftoff_composed`, `advise_composed`; verdicts `liftoff=accept|reject:<errno>`, `advise=`, `plan=`, `engine=`; kernel refusals `advise_refusals`, `engine_refusals`; `class=` (`same-split`, `advise-more-planes`, `liftoff-more-planes`, `both-reject`, `verdict-disagree`, `not-compared(<reason>)`; it compares `advise` with libliftoff only, the engine has no class). Dates: the header line `# date:` (UTC) and `# timing:` ("observed <date>", the iteration count, the build profile). A time is that dated measurement and nothing more.

### 1.2 Assumed features: mapped or missing

| Assumed feature | Status | Where it is, or what is missing |
| --- | --- | --- |
| Ioctl count per planner | **partial** | `advise_checks` (= `Advice::backend_checks()`) exists. libliftoff: **not in the harness yet** (the driver prints no count of its commits; PROTOCOL-real.md has no such field). Engine: **not in the harness yet** (`engine_*` has refusals, no counter). No time per ioctl either. |
| Recorded shuffle seed, interleaved (frame, planner) order | **not in the harness yet** | `--seed` exists only for `sweep` (frame generator), not for `real`. `real` runs all `N` advise iterations of a frame, then all `N` engine iterations, then the next frame; libliftoff is in another process. No shuffle, no interleaving across planners, no seed in the header. |
| Fresh-versus-warm switch | **not in the harness yet** (fixed behaviour, no flag) | Rust side is warm: one `Engine` and one capability set for the whole run, only frame objects rebuilt per call (read from `real::run`). The C driver is fresh per frame: a new liftoff device, dumb buffers and framebuffers per frame, each frame run once (PROTOCOL-real.md, "Per frame"). Within one result file the two sides are different variants. There is no `--fresh`/`--warm` flag and no variant header line. |
| Warm-up count | **not in the harness yet** | No warm-up samples; the first iteration is in the statistics. |
| Sample count | **mapped** | `--iterations N` (default `real::DEFAULT_ITERATIONS`, 100; 0 is refused); header `# iterations:`. It applies to `advise` and the engine only. libliftoff has one sample per frame (`apply_ns`, `test_ns`), so no median or p99. Rule 5's 200 samples is reached for the Rust planners with `--iterations 200` or more; for libliftoff it needs the gap list. |
| Statistics | **partial** | Median and p99 (nearest rank) for `advise` and the engine. Min, max, outlier count and a median/spread across runs: **not in the harness yet** (rules 6 and 8; one `real` invocation is one run). |
| Per-frame "assignment stable across samples" flag | **mapped for the Rust planners** | `advise_stable=0\|1` and `engine_stable=0\|1` (same result in all iterations, refusals included). libliftoff: **not in the harness yet** (one sample, so the flag cannot exist). |
| Clock | **partial** | Rust: `std::time::Instant`. C driver: `CLOCK_MONOTONIC`. Two call paths; no empty-call overhead is recorded (not measured). |
| Device-state reset, CPU governor and frequency capture (rules 2, 9) | **not in the harness yet** | Not in the result file; a session script or the report would have to take them. |

The same-frames rule is met by giving both programs the same `.xcheck` file; the join refuses a driver output whose frame names do not match the file (README, "The C driver's output").

### 1.3 Gap list for a later item

Each gap is code in `tools/liftoff-crosscheck` or in the C driver, outside this note's item.

1. **Ioctl counts.** Count commit calls in the C driver (a wrapper around the commit, a new `ioctls=<n>` word on the frame line, with PROTOCOL-real.md and the regex of `selftest.sh` updated); a counter around the engine's check in `real`, written as `engine_checks=`.
2. **Repeated libliftoff samples.** `--iterations N` and a warm-up count in the driver, with median, p99, min, max and a `liftoff_stable` flag; or loop the driver from the session script and join the runs.
3. **Warm-up.** `--warmup N` in `real` (and the driver), discarded, not in any statistic, count in the header.
4. **Seed and interleaving.** A `--seed` for `real` and one scheduler that runs (frame, planner) samples in shuffled order. libliftoff is in another process, so the driver would take an order list on its command line, or get a loop mode that `real` drives line by line. The seed goes into the header.
5. **Fresh/warm switch.** `--variant fresh|warm` in both programs (a new `Engine` and capability read per sample against one per run; a new liftoff device per sample against one per run) and a `# variant:` header line.
6. **Statistics fields.** Min, max, outlier count above a stated multiple of the median, and an aggregate over runs (or a script that reads several result files).
7. **Session capture.** Governor, frequency, `nproc`, load average before and after each run, and the state-as-found check, in the session script or the header.
8. **Timeout.** Make `INT64_MAX` the driver default, or have the session script always pass `--timeout-ns`.

Until these exist, a report built from `real` says, for each rule of §2 whose row above reads "not in the harness yet", that the rule was not followed, and tabulates no time for it.

A `TEST_ONLY` commit is a kernel call whose cost depends on the driver and on what the commit changes. Because of that, the **ioctl count and the time per ioctl are reported next to every total**. A planner that issues fewer commits is not thereby faster per commit, and the reverse. (inferred, 2026-12-03; the cost of a `TEST_ONLY` commit on any driver is not measured)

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

One report per board per date. File name proposal: `docs/liftoff-bench-<soc>-<YYYY-MM-DD>.md`. It carries no board address, host name, user, serial path or credential. Every timing cell is `value unit (tag observed, date YYYY-MM-DD)` or `not measured`.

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
| kernel (uname -r) | | tag observed, with DATE |
| DRM driver / card index / display unit | | tag observed, with DATE |
| topology origin | | |
| build | cross or native, compiler, release profile | |

## Conditions (tag observed, with DATE)
- state as found (compositor or console), left as found: yes/no, how confirmed
- cpufreq governor and frequency, before / after, per run; or not available
- nproc, load average before / after
- variant: Rust side warm, C driver fresh (as merged; the header has no
  variant line); `--iterations N` (header `# iterations:`); libliftoff
  samples per frame (1 until §1.3 is done); warm-up: not in the harness
  yet; shuffle seed: not in the harness yet; runs; clock; outlier
  count: not in the harness yet

## Frames: assignment and verdict (one table per variant)
| frame | `liftoff_placed` / `liftoff_composed` | `advise_placed` / `advise_composed` | `engine_planes` / `engine_refusals` | `liftoff=`, `advise=`, `engine=` verdicts | `class` |

## Frames: timing (tag observed, with DATE; one table per variant)
| frame | planner | ioctls | median | p99 | min | max | outliers | stable assignment |
Source of each cell (§1.2): ioctls = `advise_checks` (advise only; the
others "not in the harness yet"); median and p99 = `*_median_ns` and
`*_p99_ns` (libliftoff: its one `liftoff_apply_ns`, labelled a single
sample, no p99); min, max, outliers = "not in the harness yet"; stable
= `advise_stable` / `engine_stable` (libliftoff: not in the harness yet).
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

Allowed: "on frame F, planner P took M (tag observed, with DATE) with N ioctls, in variant V". Not allowed: "faster", "better", "lighter", any ratio across boards or against the host, any statement on other kernels or scenes, any upstream-acceptance claim (not measured, as in `docs/wp5-04-crosscheck-plan.md` §7).

## 7. Open points of the proposal

- The field names of `real` were read on 2026-11-30 and §1 and §5 are matched to them; the gaps are in §1.3. Whether they are closed before the board runs is the planner's decision.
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
