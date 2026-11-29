# WP5: checklist of open owner decisions

Date: 2026-11-30. Status: **index only; nothing is decided here.** Every row below is open. The table collects the owner decisions of six source documents and links to them for the options, the reasoning and the evidence. It does not repeat their text and it ranks no option. Nothing here promises that any upstream project would accept anything (SoW §8 WP5 gives no such promise).

Tags, as in [`platform-capabilities.md`](platform-capabilities.md): **observed**, **read from source**, **inferred**, **not measured**. The tag in the "Evidence status" column is the tag the source document gives for its own evidence, read from the source documents on 2026-11-30. This checklist did not re-verify it. Fit statements on licences are inferred and are not legal advice.

Source documents (read from source, repository tree of 2026-11-30):

- Proposal: [`wp5-proposal.md`](wp5-proposal.md) §7 (D1 to D9)
- Planner brief: [`wp5-03-decisions.md`](wp5-03-decisions.md) (items 1 to 14), on [`advisory-planner-design.md`](advisory-planner-design.md) §6
- Profile brief: [`wp5-09-profile-options.md`](wp5-09-profile-options.md)
- Licence note: [`wp5-licence-options.md`](wp5-licence-options.md)
- Stateful design: [`engine-advise-stateful-design.md`](engine-advise-stateful-design.md) §8 (Q1 to Q7)
- Contribution rules: [`upstream-contribution-policy-read.md`](upstream-contribution-policy-read.md)

"Same as" means the row is the same question as an earlier row; decide it once.

## 1. Gate decisions (proposal §7)

The proposal says it cannot go upstream before D1 to D3 and D9 are settled.

| Id | Question | Options | Source | Blocked until decided | Evidence status |
| --- | --- | --- | --- | --- | --- |
| D1 | Licence of anything offered as code | Keep Apache-2.0 (separate library only); MIT for the offered files; `Apache-2.0 OR MIT` for `composition-core` and `composition-ffi` | [proposal §7](wp5-proposal.md), [licence note §4 to §6](wp5-licence-options.md) | The libliftoff patch step and the Weston patch; any relicensing | Read from source (licence texts, repository files). Fit is inferred. No legal review |
| D2 | Copyright holder | Name the holder in `LICENSE` and `NOTICE` (a placeholder today) | [proposal §7](wp5-proposal.md), [licence note §6](wp5-licence-options.md) | D1; any relicensing | Read from source (`NOTICE`). Not decided |
| D3 | Sign-off policy and the human author | Adopt a DCO with a human `Signed-off-by` in `CONTRIBUTING.md`; name the human author and reviewer of upstream changes | [proposal §7](wp5-proposal.md), [contribution rules](upstream-contribution-policy-read.md) | Every upstream contact | Read from source: Weston `main` and tag `16.0.2` (2026-11-29); AGL wiki page only. Consequences are inferred |
| D4 | Whether `DriverProfile::Imx95Dpu` is offered | Project-local only; offered as data in an issue; not offered | [proposal §7](wp5-proposal.md), [profile brief §4 and §5](wp5-09-profile-options.md) | The proposal's second target row; see P1 to P4 | Read from source. The `TEST_ONLY` run of `profile_check` on the board is not run |
| D5 | Revisit the planner items the implementation took | The twelve "taken" items listed in the proposal | [proposal §7](wp5-proposal.md), [planner brief](wp5-03-decisions.md) | What O1 and O2 look like when offered | Read from source (code, host tests). Not measured on a board |
| D6 | The planner items left open | Stateful form; `Advice` to `Plan`; several buffers; a smaller capability input; board cross-check | [proposal §7](wp5-proposal.md), [planner brief](wp5-03-decisions.md) | A Weston hook; any engine-side offer | Same as D5. A board-backed cross-check does not exist |
| D7 | Lead L-1: keep the strict opaque-blend rule | Keep it; relax it to match libliftoff and the kernel | [proposal §7](wp5-proposal.md), [cross-check report](liftoff-crosscheck-report.md) | The text of the L-1 issue | Observed on the host sweep only. No board result |
| D8 | Rely on zpos restacking on i.MX95 | Wait for a board answer; restrict the profile to the current zpos | [proposal §7](wp5-proposal.md) | Any claim based on "Step (f)" | Not measured |
| D9 | Which target first, and whether to contact either | AGL report on the lease route; libliftoff issue; Weston RFC | [proposal §7](wp5-proposal.md) | All of the proposal's §4 and §5 | Board evidence exists for the lease route only. libliftoff: host data only. Weston: no evidence of benefit |

## 2. Planner decisions (WP5-03 brief, design §6)

D5 and D6 above are the proposal's summary of this group. The rows split them. Each is `Decision: open (owner)` in the source. Every row carries the brief's section 0 evidence: read from source (code and host tests); not measured on any board; no comparison with libliftoff or Weston.

| Id | Question | Options | Source | Blocked until decided | Evidence status |
| --- | --- | --- | --- | --- | --- |
| S1 | One composition buffer or several | One contiguous (current); `k` targets; subset search; a caller hint | [brief item 1](wp5-03-decisions.md) | Any change to the compose input, `AdviseOptions` and `ce_advice`, and so to `ce_abi_check_advise` | Tests assume one buffer. How often scenes need more is not measured |
| S2 | Advise only, or also a software compositor | Advise only (current); add a compositor | [brief item 2](wp5-03-decisions.md) | A pixel-handling module and new C entry points | Read from source (design note). Not measured |
| S3 | How the composed layers are chosen | Fewest layers, ties to the lowest run (current); per-layer weight; cost model | [brief item 3](wp5-03-decisions.md) | New fields in `Layer` and `ce_layer` | Tests cover the current rule. Ranking quality not measured |
| S4 | Which bad inputs fail the whole call | Current set; per layer and continue; fail on clip too | [brief item 4](wp5-03-decisions.md) | The `AdviceError`, `Blocker` and `ce_status` mapping | Read from source (named tests). Real callers not measured |
| S5 | New `RejectReasons` bits, or the separate `Blocker` enum | Separate enum (current); new bits and `CE_REJECT_*` | [brief item 5](wp5-03-decisions.md) | Changes to `plan` and `commit` consumers | Read from source. No consumer feedback |
| S6 | Stateless C form only, or also an engine form | Stateless (current); add `Engine::advise`; engine form only | [brief item 6](wp5-03-decisions.md), [stateful design](engine-advise-stateful-design.md) | The stateful design (Q1 to Q7); design §5 test 9 | Stateless form: read from source. The engine form does not exist. No board call |
| S7 | How the ABI is version-checked | Second check function (current); extra arguments with a bump; a version field per struct | [brief item 7](wp5-03-decisions.md); also Q6 | The `ce_abi_check` signature and every C caller, if changed | Read from source (header test). No external consumer recorded |
| S8 | Is advice deterministic | Deterministic (current); allow variation such as hysteresis | [brief item 8](wp5-03-decisions.md) | Depends on S6 | Read from source (`advice_is_deterministic`). Plane churn not measured |
| S9 | Relation of `Advice` to `Plan` | No conversion (current); a helper; `commit` accepts `Advice` | [brief item 9](wp5-03-decisions.md) | Changes to `Engine::commit` and `validate`, if the third option is taken | Read from source. No real commits |
| S10 | Must buffers be `Ready` | Not required (current); required | [brief item 10](wp5-03-decisions.md) | Applies only together with S6 | Read from source |
| S11 | Capability input for a caller without an engine | Caller's `&Capabilities` (current); a smaller plane-list form; a loader from KMS property dumps | [brief item 11](wp5-03-decisions.md) | Any non-engine integration | `DriverProfile::Imx95Dpu` values read from source. No integration attempt; not measured |
| S12 | Name and place of the function | `composition_core::advise` (current); renamed module; separate crate | [brief item 12](wp5-03-decisions.md) | CI and workspace changes, if a crate is added | Read from source |
| S13 | Result when the frame is refused and there is no composition target | `Ok` with every layer composed (current); an error; a new `Blocker` | [brief item 13](wp5-03-decisions.md) | A new status mapping and header comment | Read from source (named test) |
| S14 | Keep the five implementation choices (callback type, per-candidate step bounds, step-limit behaviour, `Blocker::Static` rule, duplicated `clip_to_output`) | Keep; change individually | [brief item 14](wp5-03-decisions.md) | The `advise` signature, `ce_advise` `check` semantics, the header | Read from source (named tests). Nothing on hardware |

Brief item 15 ("related decisions outside design §6") adds no new question: its WP5-05 entry is D1 and D3, its WP5-09 entry is D4, and its WP5-04/06 entry is roadmap work, not a decision (§7 below).

## 3. Profile data (WP5-09)

Same question as D4, split. The brief recommends and does not decide; its recommendation is not copied here.

| Id | Question | Options | Source | Blocked until decided | Evidence status |
| --- | --- | --- | --- | --- | --- |
| P1 | Keep `Imx95Dpu` project-local, or also write it out as offerable data | A alone; A plus B | [profile brief §4, §5](wp5-09-profile-options.md) | Any data file or issue text | Read from source. `profile_check` on the i.MX95 not run |
| P2 | If data is offered: format, kernel and revision conditions, maintainer | Not designed | [profile brief §4 option B](wp5-09-profile-options.md) | Option B | Not measured. Consumer not established |
| P3 | Whether to ask libliftoff's maintainers anything about a hook | Ask; do not ask | [profile brief §5](wp5-09-profile-options.md) | Option C; outward-facing, so the owner's | No consumer known; nothing asked |
| P4 | Whether to run `profile_check` on a board before values leave "read from source" | Run; not run | [profile brief §6](wp5-09-profile-options.md) | Relabelling any value; any claim of benefit | Not run, not measured (the brief lists seven missing-evidence rows) |

## 4. Licence and copyright (licence note)

D1 and D2 are the gate rows. These are the sub-questions the note puts first.

| Id | Question | Options | Source | Blocked until decided | Evidence status |
| --- | --- | --- | --- | --- | --- |
| L1 | Who holds the copyright in the offered files, and whether anyone else must agree | Not enumerated in the note | [licence note §6](wp5-licence-options.md) | Options A and B of the note; same as D2 | Read from source. Inferred; not legal advice |
| L2 | Relicense the offered parts under MIT, dual-licence `Apache-2.0 OR MIT`, or rewrite the planner in C under MIT | Options A, B, C of the note | [licence note §4, §5](wp5-licence-options.md) | The patch forms in the proposal; same as D1 | Inferred. No legal review |
| L3 | Whether the express Apache-2.0 patent grant matters for the offered copy | Accept its loss; keep it via dual licence | [licence note §3, §4](wp5-licence-options.md) | Options A and B of the note | Inferred. No patent concern is recorded in the repository (not measured) |
| L4 | Whether AI-assisted authorship of most commits affects the above, in the owner's jurisdiction and under upstream's AI rules | Not enumerated | [licence note §6](wp5-licence-options.md), [contribution rules](upstream-contribution-policy-read.md) | Any offer of code | Inferred. Not legal advice |

## 5. Stateful `Engine::advise` (design §8)

Roadmap item after WP5-03. The source tags its proposals inferred: there is no code for the stateful form.

| Id | Question | Options | Source | Blocked until decided | Evidence status |
| --- | --- | --- | --- | --- | --- |
| Q1 | Where the memory lives | Inside the engine (may grow `CE_ENGINE_SIZE`); a caller-owned block | [stateful design §3, §5, §8](engine-advise-stateful-design.md) | The stateful C ABI | Inferred. Not measured |
| Q2 | Layer identity | A side array of keys; a field in `Layer`. Also what a missing or mismatched key array does | [stateful design §3.1, §8](engine-advise-stateful-design.md) | Hysteresis tests; `ce_layer` if a field | Inferred |
| Q3 | Defaults and units of `hold_frames` and `refusal_ttl_frames` | Frames or time; values | [stateful design §3.3, §8](engine-advise-stateful-design.md) | The options struct defaults | Not measured; no data supports any value |
| Q4 | Plane stickiness inside a run | Wanted or not | [stateful design §3.2, §8](engine-advise-stateful-design.md) | A preference input in `planner.rs` | Inferred |
| Q5 | How a refusal from memory is reported | Same `Blocker::Backend`; a flag; a new variant | [stateful design §3.3, §8](engine-advise-stateful-design.md) | Whether `sizeof(ce_advice)` changes | Inferred |
| Q6 | Header versioning | Size-check functions only; add a `CE_ABI_VERSION` macro | [stateful design §5.1, §8](engine-advise-stateful-design.md) | A new header convention; same family as S7 | Inferred |
| Q7 | Whether engine `advise` replaces `Engine::validate` for compositors | Both stay (the note's choice); replace | [stateful design §8](engine-advise-stateful-design.md) | The engine API surface | Inferred |

Q1 to Q7 only matter if S6 is decided for an engine form; the stateful note §7 links each to a planner item.

## 6. Contribution rules (policy read)

The note states rules read from upstream files and what follows from them as inferred. These rows are the points it leaves to the owner or marks unknown.

| Id | Question | Options | Source | Blocked until decided | Evidence status |
| --- | --- | --- | --- | --- | --- |
| C1 | Who is the named human who reviews, signs off and submits any upstream change | Not enumerated | [contribution rules](upstream-contribution-policy-read.md) | Same as D3 | Weston rule read from source at one pinned `main` commit; the consequence is inferred |
| C2 | Whether an agent may be used at all to draft upstream text, given that the human must write the final commit message and comments | Not enumerated | [contribution rules](upstream-contribution-policy-read.md) | Any upstream text | Read from source (Weston `LLM-USAGE.md`, `AGENTS.md`). Application inferred |
| C3 | AGL Gerrit: does sign-off mean the DCO, does a CLA exist, is there an AI-authorship rule | Unknown; the note makes no statement | [contribution rules](upstream-contribution-policy-read.md) | The AGL report target of D9 | Not found in source (AGL docs home page and wiki, 2026-11-28); AGL Confluence and `meta-agl` licence files not read |
| C4 | Whether Weston `main`'s AI rules (`LLM-USAGE.md`, `AGENTS.md`) apply to a merge request based on tag `16.0.2`, which lacks them, and whether the DCO as worded covers AI-assisted code | Not enumerated; the note leaves it to the owner | [contribution rules, last section](upstream-contribution-policy-read.md) | Any Weston merge request (D9 Weston RFC) | Read from source at `16.0.2` and `main` (2026-11-29). Body of `DCO-1.1.txt`, Weston stable branches and freedesktop-wide AI pages not read |

## 7. Not in this checklist

- Any recommendation: the source documents set options out, and this index does not choose among them.
- Roadmap work that no source names as an owner decision (the libliftoff cross-check on board data, the benchmarks, the compositor trial).
- Any change to the source documents, `open-issues.md` or `sow-traceability.md`. If a source document changes after 2026-11-30, this table can be out of date: the source document wins.
