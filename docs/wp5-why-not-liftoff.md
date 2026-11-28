# Why not reuse libliftoff: evidence table (SoW §4.1)

Date: 2026-11-28. Desk work: nothing was run, measured or posted for this page. It is a source table for the proposal refresh. It does not replace [`wp5-proposal.md`](wp5-proposal.md) §6, and it adds no claim that is not in the documents it names.

SoW §4.1 says: "Reuse existing established DRM/KMS or libliftoff concepts where advantageous, avoiding unnecessary duplicate algorithms." SoW §8 WP5 asks to "identify overlap with existing Weston/libliftoff machinery". The reasons below are the ones the proposal gives (§6.1, §6.4) for not reusing libliftoff as code. No upstream acceptance is promised or implied.

## Tags

- **observed, with its date (for example 2026-11-27)**: seen on a board on that date, as recorded in the named document.
- **host only, with its date**: seen on a development host on that date. Says nothing about a board.
- **read from source**: read in a named file at a named commit, as recorded in the named document.
- **inferred**: a conclusion drawn from the tagged rows of the named document.
- **not measured**: no record exists.

Where a "doc and section" cell cites the proposal, the proposal in turn cites the primary source named there. This page did not re-read the primary sources.

## Table

| # | Reason | Evidence that exists (doc, section) | Tag | What would settle it |
| --- | --- | --- | --- | --- |
| 1 | Different contract: libliftoff returns the best partial allocation and the caller composites the rest. The engine's planner places every layer on a plane or refuses the frame | [`wp5-proposal.md`](wp5-proposal.md) §6.1 point 1; [`wp5-gap-analysis.md`](wp5-gap-analysis.md) §4 | read from source (libliftoff `c4226a7` and this repository, 2026-11-28, as recorded) | Nothing more for the contract itself. Whether the difference matters to a compositor needs the compositor trial: not measured |
| 2 | Memory model: libliftoff allocates in every `liftoff_output_apply`. `composition-core` is `no_std`, has no dependencies and allocates nothing, so it builds for `thumbv7em-none-eabihf` | [`wp5-proposal.md`](wp5-proposal.md) §6.1 point 2; [`wp5-gap-analysis.md`](wp5-gap-analysis.md) §4 | read from source (2026-11-28, as recorded). That this blocks libliftoff on the SoW §5 MCU targets: inferred | Building libliftoff for `thumbv7em-none-eabihf`, or a recorded statement of its libc needs on those targets: not measured |
| 3 | Buffer lifecycle: libliftoff has no buffer, latch or release model beyond `FB_ID`. The engine tracks them | [`wp5-proposal.md`](wp5-proposal.md) §6.1 point 3; [`m1-imx95-report.md`](m1-imx95-report.md) Condition 5 | libliftoff side: read from source (as recorded). Engine side: observed 2026-11-27 on the Verdin iMX95, `rotate` with 3 buffers per plane, 3000 frames, 0 dropped, 0 missed vblanks, 5998 releases in order. It is not a comparison with libliftoff, which has no such part | Nothing to compare. Content read-back, a 2-buffer run and a kernel vblank timestamp are open items of the M1 report (Follow-ups): not measured |
| 4 | Named refusals: the engine reports a reason per refused layer. libliftoff gives none through its API | [`wp5-proposal.md`](wp5-proposal.md) §6.1 point 4; [`m1-imx95-report.md`](m1-imx95-report.md) Condition 4 | Engine side: observed 2026-11-27, `combos` accepted 16 frames and refused 4 in the planner with `OUTPUT \| IN_USE`, `SCALING`, `TRANSFORM`, `FORMAT`; 0 frames refused by `TEST_ONLY`. libliftoff side: read from source (as recorded) | A kernel `TEST_ONLY` refusal on the board (M1 Follow-ups, Condition 4). Whether libliftoff users want reasons: not measured |
| 5 | Shared hardware modelled before the kernel is asked: `DriverProfile::Imx95Dpu` holds resource groups that libliftoff does not model | [`wp5-proposal.md`](wp5-proposal.md) §6.1 point 5 and §1 row O3; [`m1-imx95-report.md`](m1-imx95-report.md) Condition 2 | Topology: observed 2026-11-28 (proposal O3). Resource-group values: read from source (driver 6.6.157-7.8.0), not measured on the board | A board test that shows the limits through `TEST_ONLY` commits. Fewer test commits than libliftoff's per-node test: not measured |
| 6 | Host cross-check agrees with libliftoff on the swept inputs, differences all classed, so the engine does not repeat libliftoff's answers by accident and misses no frame that libliftoff takes once shared hardware is modelled | [`wp5-proposal.md`](wp5-proposal.md) §6.1 point 6; [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md), "Summary per input and model setting" and "Triage of every difference"; [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md) (design) | host only 2026-11-28, on a fake kernel model with libliftoff `c4226a7`. The reading for the engine is inferred and holds within the harness only | The same sweep against a kernel on a board (WP5-04/06 on board data): not measured |
| 7 | The advisory planner `advise` answers libliftoff's question (planes plus a composed remainder) with a bounded, allocation-free search, as a separate library | [`wp5-proposal.md`](wp5-proposal.md) §4.1 last row; [`advise-host-metrics.md`](advise-host-metrics.md) | read from source (this repository, 2026-11-28). Host timing of `advise`: host only 2026-11-28 (for example 2 planes, 2 layers, `planes-only`: median 1543 ns). The host record says it is not a comparison with libliftoff | Running libliftoff on the same scenes, with a real `TEST_ONLY` check and `DriverProfile` data: not measured. Same answers as libliftoff on hardware: not measured |
| 8 | Fewer `TEST_ONLY` commits than libliftoff's per-node test | [`wp5-proposal.md`](wp5-proposal.md) §6.4 | not measured | Count `TEST_ONLY` commits of both planners on the same scenes on a board |
| 9 | Lower planning latency than libliftoff on any target | [`wp5-proposal.md`](wp5-proposal.md) §6.3 last row and §6.4; [`advise-host-metrics.md`](advise-host-metrics.md) "Limits of this record" | not measured. The only figures are for the engine's own planner (host only 2026-11-28; board `Engine::validate` observed 2026-11-27, median 135-142 µs, kernel included). No libliftoff time exists | Time libliftoff and `advise` on the same scenes, same host, then the same on the board |
| 10 | Lower CPU, memory or power in a compositor | [`wp5-proposal.md`](wp5-proposal.md) §6.4 | not measured | A compositor trial with both planners and a power or CPU record |
| 11 | More frames shown on planes on real i.MX95 hardware | [`wp5-proposal.md`](wp5-proposal.md) §6.2 (core-only frames) and §6.4; [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md), "Step (f)" | not measured. Host model only: on the observed i.MX95 plane set (input observed 2026-11-28) the engine accepted 156 (structural) and 177 (full) frames that libliftoff refused, all depending on restacking plane zpos. Whether the driver allows that in one atomic commit is not shown | A board commit that restacks plane zpos in one atomic request, `TEST_ONLY` first |
| 12 | A smaller footprint on an MCU than any alternative | [`wp5-proposal.md`](wp5-proposal.md) §6.4 | not measured. `size_of::<Advice>()` is pinned by a host test, not measured on a board | Link size of `advise` and of an alternative for `thumbv7em-none-eabihf`, then a board run |
| 13 | A compositor accepting `advise`'s output | [`wp5-proposal.md`](wp5-proposal.md) §6.4 (cites `advisory-planner-design.md` §7) | not measured | A compositor trial on hardware. Upstream acceptance is not promised and is not something this table can settle |

## Points that count the other way

Rows for completeness: the proposal gives these in §6.2, so the table does not read as one-sided.

| # | Point | Evidence that exists (doc, section) | Tag | What would settle it |
| --- | --- | --- | --- | --- |
| A | Search limit: on `search-effort` `eight-argb-two-nv12-late` the engine stopped with `LimitExceeded` under default limits while libliftoff gave an answer | [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md), "Triage of every difference" (S7-7) | host only 2026-11-28 | A decision on the default `SearchLimits`, then a rerun |
| B | zpos on disjoint overlays: libliftoff placed a frame that the engine refused with `Z_ORDER` (`calibration/zpos-disjoint-inverted`) | [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md), S7-2 | host only 2026-11-28 | Whether a kernel accepts the placement |
| C | Reuse between frames: libliftoff reuses the previous allocation, the engine's planner does not | [`wp5-gap-analysis.md`](wp5-gap-analysis.md) §4 | read from source (as recorded) | Stateful `advise` design: [`engine-advise-stateful-design.md`](engine-advise-stateful-design.md) |
| D | libliftoff takes any KMS property by name and its README says gamescope uses it in production on Steam Deck devices | [`wp5-proposal.md`](wp5-proposal.md) §6.2 | read from source (libliftoff `README.md` at `c4226a7`, 2026-11-28, as recorded) | Nothing for this project to settle |

## Not used

- `libliftoff-api-mapping.md` was not on the tip of the repository when this page was written, so nothing here rests on it. The proposal refresh can add it once it merges.
- [`m1-imx95-report.md`](m1-imx95-report.md) was read only. Another item is editing it, so the figures of rows 3 to 5 should be checked against its tip before they go into the proposal.
