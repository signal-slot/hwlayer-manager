# Board cross-check: draft rows for files other plans are changing

Written 2026-11-29. This file holds drafts, not results. Plan #490 runs the first real-kernel cross-check of the planners (`composition_core::advise`, `Engine::plan` + `validate`) against libliftoff (pin `c4226a7` / v0.5.0, `libliftoff-tests-source.md`) with `TEST_ONLY` on a Raspberry Pi 5 (BCM2712 / HVS6) and a Verdin iMX95 (DPU). Nothing here is observed on a board. **No hardware milestone (M1, M2 or M3) is claimed**, and none of these rows counts toward one.

The files below are being changed by other plans (455, 470, 474, 475, 484), so this item changed none of them. Each section quotes the current neighbouring row (read at commit `7306ed7`, 2026-11-29) and gives the row or line to add or change. A later item applies them after the board reports exist and replaces every placeholder.

## Placeholders and tags

| Placeholder | Meaning | Filled by |
| --- | --- | --- |
| `pending: board-rpi5` | a value from the Raspberry Pi 5 run (counts, verdicts, date, kernel) | item `board-rpi5` |
| `pending: board-imx95` | a value from the Verdin iMX95 run | item `board-imx95` |
| `pending: board-comparison` | a value that combines both boards and the host rerun | item `board-comparison` |
| `not measured` | every timing in this file, until a dated report gives it | the three report items |

Evidence tags (dated 2026-11-29) keep the repository's wording: `observed <date>` (a board run, with the date of the report that records it), `observed host` (development host, never a hardware result), `read from source`, `inferred`, `not measured`, `host only`. Once filled, a board timing carries `observed <date>` and the report name; a timing a run did not take stays `not measured`. A figure from one board is never used for the other, and a host figure is never compared with a board figure without saying so.

## Source items and report paths

| Source item | Writes | Placeholder |
| --- | --- | --- |
| `board-rpi5` | `docs/liftoff-board-rpi5-<date>.md` (BCM2712 / HVS6; versions, origin labels, a table per frame, triage of each disagreement, dated timings) | `pending: board-rpi5` |
| `board-imx95` | `docs/liftoff-board-imx95-<date>.md` (Verdin iMX95 DPU; CRTCs 39/50, planes 31, 42, 51-83) | `pending: board-imx95` |
| `board-comparison` | `docs/liftoff-board-comparison-<date>.md` (the two boards against the host rerun `liftoff-crosscheck-rerun-2026-11-29.md`; which fake-kernel model rules the real `TEST_ONLY` contradicted, if any) | `pending: board-comparison` |

`<date>` is the date of the run. In the rows below the report is written as `liftoff-board-rpi5-*.md`, `liftoff-board-imx95-*.md` and `liftoff-board-comparison-*.md`.

Input of the plan: `wp5-04-crosscheck-plan.md` §5 items 2 (board frame list), 3 (`TEST_ONLY` verdicts for the generated frames) and 4 (libliftoff timing on a board). Item 1 of that section (zpos writability) is answered only if a board report says so: `pending: board-imx95`.

## docs/open-issues.md

Format: tables with columns `ID | Issue | Evidence | What would close it`. The WP5 rows keep their ids.

Current row (WP5-04):

```markdown
| WP5-04 | No cross-check of the planner against libliftoff on a shared topology; the observed i.MX95 topology (M1 WP0) is the natural input (W5-05, W5-06) | same, sections 4, 6 | Dev-only test harness over capability dumps; compare accepted frames |
```

Draft, replacing it (the host part is already described in the evidence index; keep that wording and add the board part):

```markdown
| WP5-04 | **Host done; board pending.** The cross-check against libliftoff `c4226a7` runs on a host against a fake libdrm and a Rust model of the kernel ([`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md), rerun 2026-11-29: [`liftoff-crosscheck-rerun-2026-11-29.md`](liftoff-crosscheck-rerun-2026-11-29.md); observed host). A real-device mode of the harness submits the same frame list to a real DRM device as `TEST_ONLY`. Raspberry Pi 5 (BCM2712): pending: board-rpi5 ([`liftoff-board-rpi5-*.md`](liftoff-board-rpi5-*.md)). Verdin iMX95: pending: board-imx95 ([`liftoff-board-imx95-*.md`](liftoff-board-imx95-*.md)). Which fake-kernel rules the kernel contradicted: pending: board-comparison ([`liftoff-board-comparison-*.md`](liftoff-board-comparison-*.md)). Counts toward no milestone | `docs/wp5-04-crosscheck-plan.md` §5 items 2-4; reports as listed | Board reports written and merged; the 156 / 177 i.MX95 core-only frames triaged against a real `TEST_ONLY` answer (pending: board-imx95); not in CI |
```

Current row (WP5-06):

```markdown
| WP5-06 | The SoW §4.1 justification for not reusing libliftoff is a desk argument, with no measurement of either planner on hardware (W5-08). No measured advantage is claimed | same, section 7 | Benchmarks from the M1 board runs plus the cross-check in WP5-04 |
```

Draft, replacing it (the first sentence stays true until a board report exists; the added text says what a run would and would not change):

```markdown
| WP5-06 | The SoW §4.1 justification for not reusing libliftoff is a desk argument. A first libliftoff and `advise` timing on a board is planned in the board cross-check (per-frame wall time of libliftoff's `TEST_ONLY` allocation, `advise` and `Engine::plan` + `validate` on one real device): RPi5 pending: board-rpi5, i.MX95 pending: board-imx95, comparison pending: board-comparison; every timing **not measured** until a dated report gives it. No measured advantage is claimed, and a timing of one planner on one board is not a benchmark package | same, section 7; `docs/wp5-04-crosscheck-plan.md` §4 (fairness rules) | The three reports; then benchmark evidence for the proposal (a later plan) |
```

Current row (X-04):

```markdown
| X-04 | Performance metrics are host-only: plane assignment time is measured by `plan_time` on a development host. Time from ready buffer to latch, end-to-end latency, dropped/late frames, CPU, memory, bandwidth and power are not measured anywhere in the committed docs; M1 produces the first board figures | `docs/host-metrics.md` ("Nothing here is a hardware result"); SoW §10 | Board measurements in `docs/m1-imx95-report.md`; bandwidth and power only if an instrument exists (record "not available" otherwise) |
```

Draft: no change to the row's text. Add to the Evidence cell only after the reports exist: `; plane-assignment wall time per frame on a real device: pending: board-rpi5, pending: board-imx95 (not measured until then)`.

Other rows that mention the cross-check (WP5-03 "not the libliftoff cross-check", WP5-09, X-02): no change drafted. X-02 (hardware integration tests) stays as it is: a `TEST_ONLY` run is not one of the SoW §10 hardware tests.

## README.md

Format: bullet list of links, `- `docs/<file>`: <one line>.`

Current lines:

```markdown
- [`docs/libliftoff-crosscheck.md`](docs/libliftoff-crosscheck.md): cross-checking the planner against libliftoff.
- [`docs/liftoff-crosscheck-report.md`](docs/liftoff-crosscheck-report.md): cross-check of the planner against libliftoff (WP5-04).
```

Draft: add after the second line, one line per report, only once the file exists (the link check, `scripts/check-doc-links.sh`, fails on a missing target):

```markdown
- [`docs/liftoff-board-rpi5-<date>.md`](docs/liftoff-board-rpi5-<date>.md): libliftoff and the planners against the kernel's `TEST_ONLY` on a Raspberry Pi 5 (pending: board-rpi5).
- [`docs/liftoff-board-imx95-<date>.md`](docs/liftoff-board-imx95-<date>.md): the same on the Verdin iMX95 (pending: board-imx95).
- [`docs/liftoff-board-comparison-<date>.md`](docs/liftoff-board-comparison-<date>.md): the two boards against the host rerun (pending: board-comparison).
```

Also, if the harness README is to be listed: `- `tools/liftoff-crosscheck/README.md`: the harness, fake and real-device modes.` (the README is changed by item `real-rust`; the line needs it to exist.)

## docs/wp5-evidence.md and docs/wp5-evidence-index.md

Format of `wp5-evidence.md`: tables `| # | Evidence the SoW asks for | What exists | Status |` (milestone sections) and `| Deliverable | What exists | Status |` (WP sections); its last section "Rules for adding a row's result" requires: a board result only after the recording document exists, with its date; host results stay **host only**; a figure of one board is not used for another; not measured instead of an estimate.

Current row (WP5, benchmark, board):

```markdown
| Benchmark evidence, board | Harness figures in [`m1-imx95-report.md`](m1-imx95-report.md) "Condition 7 fields" (2026-11-27). Plane assignment time on a board, M7 frame interval, M7 submit-to-latch, CPU and memory on the M7, display bandwidth and power: not measured ([`wp5-evidence-plan.md`](wp5-evidence-plan.md) … |
```

Draft: keep the row and append to "What exists", replaced by dated text after the reports:

```markdown
Planner and libliftoff `TEST_ONLY` cross-check on a real device: RPi5 [`liftoff-board-rpi5-*.md`](liftoff-board-rpi5-*.md) (pending: board-rpi5), iMX95 [`liftoff-board-imx95-*.md`](liftoff-board-imx95-*.md) (pending: board-imx95). Plane assignment wall time per frame: not measured.
```

Status stays `observed 2026-11-27 (harness figures only); not measured` until a report supplies a dated timing. Do not change the M1 or M3 rows: a `TEST_ONLY` run is not M1-4's "kernel `TEST_ONLY` refusal" evidence for the lease run unless a report says it was taken on the M1 setup, and it must not be entered as M1 evidence from this plan (M1-4 currently reads "A kernel `TEST_ONLY` refusal: not measured").

Current row (WP5-04 of `wp5-evidence-index.md`, table "open-issues WP5-01 to WP5-09", columns `id | deliverable | doc(s) on the tip | kind of evidence | date | still open | pending`):

```markdown
| WP5-04 | Cross-check of the planner against libliftoff | [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md); [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md); `tools/liftoff-crosscheck/` | observed host (libliftoff `c4226a7` against a fake libdrm; inputs are the recorded 2026-11-28 probe dump and synthetic topologies) | 2026-11-28 | Not run on board data; not in CI; counts toward no milestone; no rerun on the current tip recorded | rerun record; cross-check plan on board data (names not fixed) |
```

Draft, after the reports exist (the rerun record and the plan now exist, so drop them from "pending"):

```markdown
| WP5-04 | Cross-check of the planner against libliftoff | [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md); [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md); [`liftoff-crosscheck-rerun-2026-11-29.md`](liftoff-crosscheck-rerun-2026-11-29.md); [`liftoff-board-rpi5-*.md`](liftoff-board-rpi5-*.md); [`liftoff-board-imx95-*.md`](liftoff-board-imx95-*.md); [`liftoff-board-comparison-*.md`](liftoff-board-comparison-*.md); `tools/liftoff-crosscheck/` | observed host (fake libdrm, 2026-11-28 and 2026-11-29); observed on board `TEST_ONLY` answers: pending: board-rpi5, pending: board-imx95 | 2026-11-28 and 2026-11-29 (host); pending: board-comparison (board dates) | Not in CI; counts toward no milestone; disagreements not triaged until the reports say so | the WP5 compositor trial plan ([`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md)) |
```

Current row (WP5-06 of the index):

```markdown
| WP5-06 | SoW §4.1 justification for not reusing libliftoff | [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md); [`wp5-proposal.md`](wp5-proposal.md); [`host-metrics.md`](host-metrics.md) | observed host (cross-check counts, e.g. the step (f) table); read from source | 2026-11-28 | Still a desk argument; no measurement of either planner on hardware; every advantage is not measured | host timing record (name not fixed) |
```

Draft: add the three board reports to "doc(s) on the tip" once they exist; kind of evidence gains `observed <date> on board (planner and libliftoff timing per frame): pending: board-rpi5 / pending: board-imx95`; "still open" keeps `every advantage is not measured` unless the comparison note states a dated, fair figure with the frame count and the origin label; "pending" becomes `WP5-06 benchmark evidence for the proposal (later plan)`.

Row S-5 (SoW item "Benchmark evidence") in the index, current: `| S-5 | Benchmark evidence | `host-metrics.md` (plane assignment time, host); `m1-imx95-report.md` "Condition 7 fields"; `liftoff-crosscheck-report.md` | observed host (plan time, cross-check); observed on board (Linux harness figures only) | 2026-11-28 (host); 2026-11-27 (board harness) | Board plane assignment time, M7 figures, display bandwidth, power and any advantage over libliftoff: not measured. … |`. Draft: append the two board reports to the doc list, `; observed <date> (TEST_ONLY timing, planner and libliftoff)` to the kind, and the report dates to the date column, each `pending: board-rpi5` / `pending: board-imx95` until filled. Keep "not measured" for anything the reports do not time.

Row S-2 (current: `| S-2 | Identify overlap with Weston/libliftoff machinery; … | … | read from source; inferred; observed host (cross-check harness on a fake kernel model) | 2026-11-28 | No patch exists. …`): add `observed <date> on board (TEST_ONLY verdicts vs the planners): pending: board-comparison` to the kind and the comparison note to the docs.

## docs/wp5-proposal.md

Format: numbered argument points in §6, a measurement table in §6.4 (`what | value | tag | source`), and non-claims lists. Tags: recorded, host only, observed `<date>`, read from source, inferred, **not measured**.

Current row (§6.4 table):

```markdown
| libliftoff planning time, on host or board | — | **not measured** | — |
```

Draft, once the reports exist: replace with two rows. Until then the proposal stays unchanged.

```markdown
| libliftoff `TEST_ONLY` allocation wall time per frame, Raspberry Pi 5 | pending: board-rpi5 (not measured until then) | observed `<date>` (board-rpi5) or **not measured** | [`liftoff-board-rpi5-*.md`](liftoff-board-rpi5-*.md) | (draft 2026-11-29)
| libliftoff `TEST_ONLY` allocation wall time per frame, Verdin iMX95 | pending: board-imx95 (not measured until then) | observed `<date>` (board-imx95) or **not measured** | [`liftoff-board-imx95-*.md`](liftoff-board-imx95-*.md) |
```

Current §6.4 non-claim lines: `- fewer `TEST_ONLY` commits than libliftoff's per-node test: **not measured**;` and `- lower planning latency than libliftoff on any target: **not measured**;`. Draft: unchanged unless a report counts commits (the real-mode record has one TEST_ONLY count per planner per frame: pending: board-comparison) or gives a fair timing under the §4 fairness rules of the plan (pending: board-comparison).

Current text (§6 point 6 begins `**Host cross-check, 2026-11-28 (host only).** On a fake kernel model with libliftoff `c4226a7`, the two planners agree on the `fill`, `zperm`, `fmt`, `tie` and `alpha0` families …`) and §6.5: `**The i.MX95 core-only frames rest on an untested assumption.** On the observed i.MX95 plane set the engine accepted 156 (structural) and 177 (full) frames that libliftoff refused. All of them depend on the engine…`. Draft: add one sentence after each only once the reports say it: "On the board, `TEST_ONLY` accepted N of these frames (pending: board-imx95), so the assumption was [confirmed / contradicted] (pending: board-imx95); see `liftoff-board-imx95-*.md`." Likewise the `zpos on disjoint overlays` and `Search limit` bullets need the real verdict (pending: board-comparison). Decision D7 (strict opaque-blend rule, Lead L-1) gains the real-kernel answer for L-1 frames (pending: board-rpi5, pending: board-imx95).

Current line in "What is not done" (line starting `- the libliftoff cross-check (WP5-04). The host sweep exists (…). A board-backed comparison does not.`). Draft after the reports: `A board-backed comparison exists for the Raspberry Pi 5 (pending: board-rpi5) and the Verdin iMX95 (pending: board-imx95); counts toward no milestone.` Add the three reports to the references list next to `liftoff-crosscheck-report.md`.

## docs/platform-capabilities.md

Format: per platform, sections `observed`, `unsupported combinations`, `read from source`, `inferred`; tables `| Item | Finding | Basis |`; Basis strings such as `observed 2026-11-28, kernel 6.6.157-7.8.0`.

Current row (i.MX95 observed, zpos):

```markdown
| zpos | Mutable range 0..5 on every plane (not immutable). Values: overlays 1, primary 42 0 (match the source defaults); primary 31 is 5 (Weston state) | ob… |
```

Draft: add a row after it, only from the board-imx95 report:

```markdown
| zpos writes in a `TEST_ONLY` commit | A different zpos on planes 31 and 51..83 is accepted / refused by the kernel: pending: board-imx95 | observed `<date>`, kernel `<version>` (pending: board-imx95); not measured until then |
```

Current row (i.MX95 observed): `| Usable on the LVDS output | Primary 31 + 5 overlays = 6 planes on CRTC 39 | observed 2026-11-28, kernel 6.6.157-7.8.0 (that all six can be active at once i…`. Draft: no change unless the six-plane combos frame is accepted or refused by `TEST_ONLY`: then add a row `Six planes active in one TEST_ONLY commit | accepted / refused (pending: board-imx95) | observed <date>`.

Current text, BCM2712 section: the line under `### BCM2712, inferred`: `- Two hardware planes on one output work, as the harness showed. Whether more (up to 18 reach this CRTC) work together depends on display-list, LBM and UPM space, which only `TEST_ONLY` shows; …`. Draft: this is the sentence a real `TEST_ONLY` answers. Add to `### BCM2712, observed` a row `| TEST_ONLY on the cross-check frames | N of M accepted; plane counts where it refused: pending: board-rpi5 | observed <date>, kernel <version> (pending: board-rpi5) |` and, after the report, change the inferred line to say which count `TEST_ONLY` accepted. No change to the existing `observed 2026-11-28` rows.

Current text for AM62P: `Not researched yet. …`. No change: the AM62P is outside this plan.

Add to "Sources" only if a source note of another item is cited here (`liftoff-board-expect-bcm2712-source.md`, `liftoff-board-expect-imx95-source.md`): pending: those items' merge.

## docs/sow-traceability.md

Format (2026-11-29): table `| WP | Deliverable | Evidence files | Status |`; status values listed at the top: `observed <date>`, `host only`, `planned`, `not started`.

Current row (WP5 Upstreaming proposal) ends: `… `docs/liftoff-crosscheck-report.md` (the dated sweep report of 2026-11-28 and its replayable findings under `tools/liftoff-crosscheck/findings/`), `docs/weston-imx-lease.md` (desk, nothing run on a board); `docs/wp5-evidence-plan.md` … | not started (proposal); host only (design notes, advisory planner, cross-check sweep) |`.

Draft: add to the Evidence cell `docs/liftoff-crosscheck-rerun-2026-11-29.md` (host rerun), `docs/liftoff-board-rpi5-*.md`, `docs/liftoff-board-imx95-*.md`, `docs/liftoff-board-comparison-*.md` (board `TEST_ONLY` cross-check; pending: board-comparison); the Status cell changes to `not started (proposal); host only (design notes, advisory planner, cross-check sweep); observed <date> (TEST_ONLY answers on two boards, no composition result; pending: board-comparison)`.

Current row (WP5 Benchmark evidence) ends: `… no benchmark package from a clean checkout exists (`docs/open-issues.md` X-04, WP5-06) | host only (host metrics); observed 2026-11-27 (harness figures in the M1 report, not a benchmark package) |`. Draft: add the two board reports to the Evidence cell; the Status cell gains `; observed <date> (planner and libliftoff TEST_ONLY wall time per frame, one real device each; not a benchmark package; pending: board-rpi5, pending: board-imx95)` only if a report records a dated timing, otherwise `not measured`.

No change to the M1, M2, M3 or WP4 rows.

## scripts/check-*.sh

These gates are changed by other plans; this item changes none. The rows below are what the cross-check would need, if the owner wants a gate.

- `scripts/check-wp5-docs.sh`: it checks `docs/wp5-proposal.md` and `docs/wp5-demo.md` for a date in the first 10 lines and an evidence tag (`observed[^0-9]{0,4}<date>|read from source|inferred|not measured|host only`). Current line: `for f in docs/wp5-proposal.md docs/wp5-demo.md; do`. The proposal rows above keep it passing as long as each added board value carries `observed <date>` (2026-11-29 draft) or `not measured`. No change drafted.
- `scripts/check-wp5-dates.sh`: its default is `docs/wp5-*.md`, so it does not reach the `docs/liftoff-board-*.md` reports. Current line: `for f in "$root"/docs/wp5-*.md; do`. Draft (optional): add `"$root"/docs/liftoff-board-*.md` to the default list. Not needed if the report-lint script of this plan (item `report-lint`, `scripts/liftoff-report-lint.sh`, deliberately outside `check-*.sh`) is used.
- `scripts/check-wp5-claims.sh`: its default list ends `"$docs/liftoff-crosscheck-report.md"`, and `--sources` adds `libliftoff-api-mapping … advise-host-metrics`. Draft: add `liftoff-board-expect-bcm2712-source` and `liftoff-board-expect-imx95-source` to the `--sources` list (`for n in …`), and the three `liftoff-board-*` reports to the default list, so advantage and acceptance claims in them are linted. Applies after those files exist; the script skips a missing source with a message, but fails on a missing default file.
- `scripts/check-all.sh`: the table line `check-ffi-header:git check-liftoff-crosscheck:cargo,git \` already covers the harness. Draft: no change for the real mode, which needs no board in the host test (the fake backend). A new gate would be a line `check-liftoff-board:` only if the owner asks for one; none is drafted.
- `scripts/check-liftoff-crosscheck.sh`: it requires an empty `[workspace]` table in `tools/liftoff-crosscheck/Cargo.toml`, a crate that is not a root workspace member and no tracked libliftoff source (`alloc.c`, `plane.c`, `layer.c`, `device.c`, `output.c`, `libliftoff.h`). The real-device C target must keep those file names out of the tree (the aarch64 build fetches libliftoff at the pin). Draft: none, but the owner of `real-rust` and `liftoff-real-c` should run it before landing.
- `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh`: they scan added lines for addresses, host names, UART paths, serials and credentials. They need no change; every report must pass them (the plan's rule: no board address, host, user, serial path or credential in any file).
- `scripts/check-doc-links.sh` / `scripts/check-md-links.sh`: the draft rows above link to `liftoff-board-*-*.md` with a glob, which the checks cannot resolve. A later item replaces each glob with the real file name when it applies the row. In this file every draft and quoted row sits in a fenced block or inline code, so the checks skip it.

## What this file does not do

- It changes none of the files above and records no board result, no verdict and no timing: every timing is `not measured` and every board-dependent value is a placeholder.
- It claims no hardware milestone. M1, M2 and M3 are not touched, and the cross-check is outside them.
- It contains no board address, host name, serial path or credential.
