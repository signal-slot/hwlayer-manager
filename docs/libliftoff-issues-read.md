# libliftoff issues and commits read (2026-11-29)

Purpose: find public discussion in `emersion/libliftoff` (issues, merge requests and commit log) on allocation time, search pruning, `TEST_ONLY` commit counts, priority handling and missing driver knowledge, and say which advantages claimed for `advise` ([`wp5-proposal.md`](wp5-proposal.md) §6.4, [`advisory-planner-design.md`](advisory-planner-design.md)) each item touches.

An issue or commit message is a statement by its author. It is not a measurement made here. Every advantage of `advise` named below stays **not measured**.

## What was read

| Source | How | Tag |
|---|---|---|
| Issue list of `emersion/libliftoff` (73 issues, states opened and closed, issue numbers 1 to 87) | GitLab REST API, one page of 100, fetched 2026-11-29. Titles, states, dates and descriptions read. Comment threads were **not** read | read from source (2026-11-29) |
| Merge requests of `emersion/libliftoff` (49 MRs, numbers 32 to 100) | GitLab REST API, one page of 100, fetched 2026-11-29. Titles, states, dates and descriptions read. Comment threads were **not** read | read from source (2026-11-29) |
| Commit log of a clone of `https://gitlab.freedesktop.org/emersion/libliftoff.git` | `git log` on the clone, HEAD `c4226a79b7a52f59bb51789b1eda112658609125` (the commit pinned in [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md)), committed 2026-08-24. Subjects searched for test-only, alloc, prune, timeout, heuristic, driver, bench, plane. Bodies read for the ten commits listed below | read from source (2026-11-29) |

## Relevant issues

State is the state on 2026-11-29. "Date" is the creation date. Authors are public usernames.

| # | Title | State | Date | What it says (paraphrase) | Tag |
|---|---|---|---|---|---|
| 8 | Basic brute-force plane allocation | closed | 2019-09-08 | The first scheme tries layer-to-plane combinations, allocated plane first so the primary plane is found first | read from source (2026-11-29) |
| 11 | Heuristic to choose a better ordering for test-only atomic commits | opened | 2019-09-08 | Plane allocation is called NP-complete, the worst case tries every solution, an ordering heuristic could find the best one sooner | read from source (2026-11-29) |
| 12 | Check format & modifier | closed | 2019-09-08 | Checking format before a test commit may avoid commits, but the author doubted it saves an ioctl and wanted to check that it improves performance | read from source (2026-11-29) |
| 16 | Benchmarks | opened | 2019-09-15 | Asks for benchmarks to judge optimisations and catch regressions. Description is one line; 8 comments, not read | read from source (2026-11-29) |
| 10 | Allow user to choose which planes to hand over to the library | closed | 2019-09-08 | The user may want planes kept away from the library, for manual configuration or leasing | read from source (2026-11-29) |
| 20 | Allow the compositor to provide some priorities | closed | 2019-10-02 | The compositor may prefer the focused window's layer on a plane | read from source (2026-11-29) |
| 22 | Prioritize layers that get updated more frequently | closed | 2019-10-06 | Prefer a plane for a layer that updates often, since it saves blits | read from source (2026-11-29) |
| 79 | Prefer fewer planes which are frequently updated over more planes which are less frequently updated | opened | 2024-05-21 | A follow-up on update-frequency priority, pointing at an MR discussion that was not read | read from source (2026-11-29) |
| 35 | Be fair when splitting planes across CRTCs | opened | 2019-11-24 | Allocation is per output, so all planes go to the first output | read from source (2026-11-29) |
| 18 | Ignore layers completely hidden behind other opaque layers | opened | 2019-09-24 | Hidden-layer pruning needs a way to know a layer is opaque | read from source (2026-11-29) |
| 24 | Prune layers hidden behind other layers | opened | 2019-10-11 | Same idea, with an opaque-region hint from the compositor | read from source (2026-11-29) |
| 31 | Prune layers outside of the viewport | opened | 2019-10-15 | Needs the viewport, perhaps from `drmModeGetCrtc` | read from source (2026-11-29) |
| 27 | Driver-specific plugins | opened | 2019-10-12 | Test-only commits make the optimum hard to find; driver plugins could find a better allocation | read from source (2026-11-29) |
| 51 | atomic req test nor driver db would be able to cover all the embedded device | closed | 2020-09-27 | An embedded user says the problem is whether layers work together while sharing limited resources, not whether one layer fits one plane | read from source (2026-11-29) |
| 78 | ALLOC_TIMEOUT_NSEC too short for AMDGPU | closed | 2024-05-12 | A 1 ms hard-coded allocation timeout is too short when AMDGPU commits are slow; it should not be hard-coded | read from source (2026-11-29) |
| 54 | Unclear when a layer needs composition | closed | 2020-12-05 | The API gives no clear answer on which layers need composition | read from source (2026-11-29) |
| 82 | New logging functions | closed | 2024-08-12 | Title only read; logging API change | read from source (2026-11-29) |
| 86 | Presence of composition layer forces liftoff_output_needs_composition | closed | 2025-05-20 | `liftoff_output_needs_composition()` counted the composition layer, reported as a bug | read from source (2026-11-29) |
| 37 | Skip setting properties that haven't changed | opened | 2019-12-20 | Repeated test commits set the same values again, which need not be done | read from source (2026-11-29) |
| 53 | Incremental SRC_* changes | opened | 2020-12-05 | A `SRC_*` change need not force a re-allocation, except when scaling is switched on or off | read from source (2026-11-29) |
| 87 | Raspberry Pi 4 - Only 2 Planes? | opened | 2025-07-27 | A user on a Pi 4 sees only 2 of 4 layers assigned and asks whether that is expected | read from source (2026-11-29) |

## Relevant merge requests

Issue and MR numbers are separate series on GitLab. "MR !n" below is a merge request, "#n" above is an issue. State is the state on 2026-11-29. "Date" is the creation date.

| MR | Title | State | Date | What it says (paraphrase) | Tag |
|---|---|---|---|---|---|
| !63 | Add a deadline for liftoff_output_apply | merged | 2021-09-30 | libliftoff should not take too long; refers to issue 16 | read from source (2026-11-29) |
| !80 | Add option to set timeout for liftoff_output_apply() | merged | 2024-05-14 | Makes the 1 ms deadline configurable (same as commit `35c06e8`) | read from source (2026-11-29) |
| !81 | Bail out based on remaining compatible planes | merged | 2024-05-15 | Prunes a branch that cannot beat the best score (commit `8d45eea`) | read from source (2026-11-29) |
| !89 | Improvements to best possible score handling | merged | 2025-01-20 | Reduces test commits when there are many planes and few layers | read from source (2026-11-29) |
| !88 | bench: Add options for composition and debug logs | merged | 2025-01-20 | Extends the benchmark tool | read from source (2026-11-29) |
| !90 | Draft: Rough prototype of hardware benchmark | opened | 2025-01-21 | A benchmark on a real DRM device with a shim counting commits and commit time; 3 comments | read from source (2026-11-29) |
| !91 | Draft: alloc optimisation: fits_without_composition | closed | 2025-01-23 | Stop exploring solutions with a pointless composition layer once all overlays fit | read from source (2026-11-29) |
| !98 | Draft: alloc: optimise case when composition not needed | opened | 2025-05-21 | The search is inefficient when composition is not needed and there are many planes and layers | read from source (2026-11-29) |
| !95 | alloc: Speed up is_layer_allocated() | merged | 2025-05-12 | Allocation hot spot (commit `49aec6b`) | read from source (2026-11-29) |
| !96 | alloc: optimise calculate_best_possible_score | merged | 2025-05-13 | Allocation hot spot (commit `a55e28b`) | read from source (2026-11-29) |
| !92 | test: Disable alloc deadline on tests | merged | 2025-03-05 | Deadline caused spurious CI failures (commit `343a7d0`) | read from source (2026-11-29) |
| !87 | Add force_scanout layers which override deadline | closed | 2024-12-16 | Some layers must be on a plane, such as a cursor for wlroots; hitting the deadline first gives an invalid result; 3 comments | read from source (2026-11-29) |
| !56 | Allow to choose which planes are managed by libliftoff | merged | 2021-02-23 | The leasing and manual-configuration case (commit `562f8b0`) | read from source (2026-11-29) |
| !100 | Add liftoff_layer_set_allowed_planes | opened | 2026-11-18 | A layer can need plane state the library does not know about, such as a colour pipeline with a matrix on only some planes; the user lists allowed planes. Draws on issue 85 | read from source (2026-11-29) |
| !82 | Handle planes with legacy format list | opened | 2024-11-16 | Reject a framebuffer early when its format is not in the plane's legacy list | read from source (2026-11-29) |
| !73 | alloc: check FB format and modifier | merged | 2023-02-09 | Format and modifier check before the test commit (commit `944ff20`) | read from source (2026-11-29) |
| !71 | Add API to query candidate planes | merged | 2023-02-06 | Public query of candidate planes (commit `6e8998c`) | read from source (2026-11-29) |
| !85 | Only commit planes on the appropriate output | opened | 2024-11-28 | `liftoff_output_apply()` sets properties on planes of other outputs, which pulls their CRTCs into the commit | read from source (2026-11-29) |
| !86 | Planes aren't actually freed until page-flip | opened | 2024-12-04 | A disabled plane is not free on another CRTC until page-flip, which gives EBUSY with several outputs; 24 comments | read from source (2026-11-29) |
| !65 | Add kernel tracing instrumentation | opened | 2021-10-01 | No description | read from source (2026-11-29) |

Issue #85 "KMS color pipeline" (opened 2025-05-15) and issue #84 "Mechanism to wait for page-flip before reusing plane on different CRTC" (opened 2024-12-03) were read by title only. Issue #85 is the one !100 refers to.

## Relevant commits (clone at `c4226a7`)

| Commit | Date | Subject | What the message says (paraphrase) | Tag |
|---|---|---|---|---|
| `d84c37a` | 2023-12-21 | Break ASAP if best possible score is hit | Stops as soon as the best possible score is reached. The message reports `bench -p 15 -l 14` going from 105 to 14 test commits | read from source (2026-11-29) |
| `4cd2c4d` | 2023-12-20 | Best possible score with more planes than layers | The message reports `bench -p 15 -l 5` going from 340390 to 15 test commits | read from source (2026-11-29) |
| `8d45eea` | 2024-05-15 | Bail out based on remaining compatible planes | Prunes a branch that cannot beat the best score so far | read from source (2026-11-29) |
| `35c06e8` | 2024-05-14 | Add option to set timeout for liftoff_output_apply() | The 1 ms default may be too short or too long; the compositor decides. Closes issue 78 | read from source (2026-11-29) |
| `343a7d0` | 2025-03-05 | test: Disable alloc deadline on tests | The deadline caused spurious CI failures on a busy runner | read from source (2026-11-29) |
| `49aec6b` | 2025-05-12 | alloc: Speed up is_layer_allocated() | The message says gprof showed 50% of time there in one case with many planes | read from source (2026-11-29) |
| `a55e28b` | 2025-05-13 | alloc: optimise calculate_best_possible_score | The message says allocation time, excluding test commits, roughly halves | read from source (2026-11-29) |
| `aa30b8f` | 2021-09-30 | Log number of atomic test-only commits | Subject only: the count is logged | read from source (2026-11-29) |
| `562f8b0` | 2021-02-23 | Allow to choose which planes are managed by libliftoff | Closes issue 10 (the leasing case) | read from source (2026-11-29) |
| `ef868e4` | 2023-10-02 | Consider intersections when deciding reallocation | Avoids reallocation on plane moves, such as a moving cursor | read from source (2026-11-29) |

The figures in the table are the commit authors' own, on their benchmark and machine. They were not reproduced here.

## Which advantages of `advise` each item touches

All advantages are **not measured**. "Touches" means the item bears on the claim. It does not support or refute it.

| Advantage (proposal §6.4 and design note) | Items that touch it | What the item changes for the claim |
|---|---|---|
| Fewer `TEST_ONLY` commits than libliftoff's per-node test | issues 11, 12, 16; MRs !81, !89, !90, !91, !98; commits `d84c37a`, `4cd2c4d`, `8d45eea`, `aa30b8f`. MR !90 (a hardware benchmark counting commits) is still a draft | libliftoff has already added early exit and pruning, and reports large drops in test commits on its own benchmark. A comparison against a libliftoff before those commits would be out of date. The claim has to be compared with the current library. **not measured** |
| Lower planning latency than libliftoff | issue 78; MRs !63, !80, !87, !95, !96; commits `35c06e8`, `49aec6b`, `a55e28b`. MR !87 (closed) says a deadline hit can leave an invalid result for layers that must be on a plane | libliftoff has a 1 ms default deadline, made configurable, and reports faster allocation in 2025. Any latency claim has to name the commit it compares with. **not measured** |
| Lower CPU, memory or power in a compositor | commits `49aec6b`, `a55e28b`; issues 37, 53; commit `ef868e4` | The messages report CPU hot spots and avoided reallocation. They give no memory or power figure. **not measured** |
| Shared hardware modelled before the kernel is asked (`DriverProfile`) | issues 27, 51, 85; MRs !82, !100 | MR !100 (open, 2026-11-18) adds a per-layer allowed-plane list so the compositor can pass plane knowledge the library lacks, which is the same kind of gap. Maintainers and users describe the same gap: test commits cannot find the best allocation and shared resources are not modelled. This shows the gap is known. It does not show that `DriverProfile` closes it. **not measured** |
| Typed refusal reasons | issues 54, 82, 86; commit `aa30b8f` | The API's needs-composition answer has been unclear and logging was reworked. No typed reasons are discussed in what was read. **not measured** |
| Bounded search with `LimitExceeded` (a point against `advise`, proposal §6.2) | issue 78; commits `35c06e8`, `343a7d0` | libliftoff also bounds search, by time, and found that fixed value too short on one driver. A node-count limit has a different failure mode. Neither was compared. **not measured** |
| Priorities and plane subsets (lease route, coexistence) | issues 10, 20, 22, 35, 79; MRs !56, !85, !86, !100; commit `562f8b0`. Multi-output plane sharing (!85, !86, 24 comments on !86) is open in libliftoff | libliftoff can manage a subset of planes since 2021, so the leased-subset case is not new to it. Compositor priorities were discussed and issue 22 is closed; issues 35 and 79 are open. **not measured** |
| Plane count per Raspberry Pi 4 style hardware | issue 87 | One report of a Pi 4 giving 2 assigned layers. Cause not read | **not measured** |

## What this read does not cover

- Comment threads of issues and merge requests, except their counts, were not read. Issue 79 points at an MR discussion that was not seen.
- Only the first 100 entries of each list were fetched. Both lists were shorter than that (73 issues, 49 MRs).
- The commit-message figures were not reproduced. [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md) covers allocation answers on a host model, not time.
- Nothing is posted upstream and no other document is changed.
