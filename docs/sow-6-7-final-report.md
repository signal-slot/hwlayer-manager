# SoW §6/§7 coverage audit: final report

This is the final report of the plan that audited `SoW.md` §6 (items 1 to 7) and §7 (the eight bullets and the safety paragraph) requirement by requirement. The requirement-by-requirement audit is `docs/sow-6-7-coverage.md`; this file adds the rows that `docs/sow-traceability.md` and `docs/open-issues.md` should gain, and the commit audit of the plan's history. **A later plan is to fold sections A and B into those two files**, once the plans that hold them have merged; neither file is edited here.

Nothing below is measured on hardware. Every status is a host reading or a host test result. Where `docs/sow-6-7-coverage.md` and `3ec4792b:docs/sow-6-7-rows-draft.md` disagree, the coverage document is followed. No board address, host or credential appears in this file. Test paths are relative to `crates/`: `fake/` is `composition-fake/tests/`, `core/` is `composition-core/tests/`, `ffi-static/` is `composition-ffi-staticlib/tests/`, `ffi/` is `composition-ffi/tests/`, `trace/` is `composition-trace/tests/`. Code paths such as `planner.rs` are under `crates/composition-core/src/`.

## A. Rows for `docs/sow-traceability.md`

Proposed new section "Planning, validation, buffer, synchronization and failure semantics (SoW §6, §7)", placed after the §9 milestone tables, with the intro line: "SoW §6 and §7 are audited requirement by requirement in `docs/sow-6-7-coverage.md`; every status is host evidence, nothing is a board result." The columns follow that file's deliverable tables (`WP | Deliverable | Evidence in the repository | Status`), with the SoW item id in the first column and the audit's status word at the start of the last. Status words: *covered by host test*, *partly covered*, *not covered*, *needs hardware*. At this tip: 6.1 to 6.5 and 7.1 to 7.3 are covered by host test; 6.6, 6.7, 7.4, 7.5, 7.6, 7.8 and 7.S are partly covered; 7.7 needs hardware; no row is "not covered". The S67 ids refer to section B.

| SoW | Requirement | Evidence in the repository | Status |
| --- | --- | --- | --- |
| 6.1 | Accept a frame with zero or more ordered layers and their requirements | Code: `types.rs::Frame`, `types.rs::Layer`, `planner.rs::plan_into` (layer limit `MAX_LAYERS`, `PlanError::TooManyLayers`, `InvalidSource`, `InvalidDestination`, `UnknownBuffer`). Tests: `fake/planner.rs`, `fake/malformed_frames.rs`, `fake/sow6_frame_input.rs`, `core/sow6_input_limits.rs`, `ffi-static/sow6_c_plan.rs` | covered by host test |
| 6.2 | Decide direct scanout or hardware-plane assignment per layer | Code: `planner.rs::plan_into` (bounded backtracking, `Assignment`, `Plan`), `advise.rs::advise` (direct versus composed advice, `Placement`). Tests: `fake/planner.rs`, `core/planner_props.rs`, `fake/advise_vs_plan.rs`, `fake/sow6_full_hw_preference.rs`, `core/sow6_search_bounds.rs`, `core/sow6_advise_core.rs`, `ffi-static/sow6_c_plan.rs` | covered by host test. Default search limits find the 10-layer frame (`b2e13d0c`). Which assignment real hardware accepts is 6.5 and SoW §5. |
| 6.3 | Respect plane constraints (type, scalers, formats, modifiers, alpha, rotation, clipping, resources) | Code: `planner.rs::RejectReasons` (OUTPUT, FORMAT, SCALING, SOURCE_SIZE, ALPHA, BLEND, TRANSFORM, FULL_OUTPUT, Z_ORDER, RESOURCE, IN_USE), `caps.rs` (plane caps, shared-resource groups, zpos), `planner.rs` clip step (`PlanError::CannotClip`), `types.rs::BlendMode`, `types.rs::Transform`. Tests: `fake/planner.rs`, `fake/rotation.rs`, `fake/sow6_constraint_matrix.rs`, `fake/sow7_buffer_validation.rs`, `core/sow6_assignment_invariants.rs`, `core/fixed_props.rs`, `core/caps_props.rs`, `ffi-static/sow6_c_constraints.rs` | covered by host test. Alignment, colour space/range and bandwidth are backend-check only (pinned as such); a real controller's verdict is not measured (S67-10). |
| 6.4 | Prefer a fully hardware-composed frame; no energy or bandwidth promise | Code: `planner.rs::plan_into` (a plan assigns every layer to a plane or fails; the search takes the first accepted candidate), `advise.rs::advise` (composition of the remaining layers only when no plan exists), `limits.rs`. Tests: `fake/planner.rs`, `core/planner_props.rs`, `fake/advise_scenes.rs`, `fake/sow6_full_hw_preference.rs`, `core/sow6_advise_core.rs`, `ffi-static/sow6_c_plan.rs` | covered by host test. No ranking, so no optimality is promised. Energy and bandwidth: not measured, no claim made. |
| 6.5 | Backend-specific final validation | Code: `backend.rs::DisplayBackend::check`, `planner.rs::Verdict` (Accept, TryNext, GiveUp), `engine.rs::plan_frame` (maps `BackendError::Rejected` to TryNext, other errors to GiveUp), `planner.rs::PlanError::BackendRejected`, `composition-fake/src/lib.rs::set_check_hook`, `check_count`. Tests: `fake/engine.rs`, `fake/planner.rs`, `core/planner_props.rs`, `fake/trace.rs`, `fake/sow6_backend_validation.rs`, `fake/sow6_unmet_report.rs`, `fake/sow7_backend_reset.rs`, `core/sow6_engine_stub_backend.rs`, `core/sow6_search_bounds.rs`, `ffi-static/sow6_c_backend_check.rs` | covered by host test. Open, small: planner accepting on exactly the N-th candidate versus one less (S67-11). The real `TEST_ONLY` result on a board is not measured (S67-10). |
| 6.6 | Explicit report of unmet constraints | Code: `planner.rs::PlanError::NoPlane { layer, reasons: RejectReasons }`, `planner.rs::BackendRejected`, `planner.rs::LimitExceeded`, `advise.rs::Blocker`, `advise.rs::explain_layer` (per-plane static reasons of one layer). Tests: `fake/engine.rs`, `fake/planner.rs`, `fake/advise_scenes.rs`, `fake/sow6_unmet_report.rs`, `core/sow6_reject_reasons.rs`, `fake/sow6_unmet_multilayer.rs`, `ffi-static/sow6_c_unmet.rs`, `ffi-static/sow6_c_reject.rs`, `trace/sow6_plan_events.rs`; `docs/sow-6-7-coverage.md` 6.6 | partly covered. `NoPlane` names one layer, the deepest; the multi-layer test is ignored (`fake/sow6_unmet_multilayer.rs`); `BackendRejected` carries a count only (S67-01). |
| 6.7 | Protected or priority layers kept, otherwise the frame is rejected (no silent weakening) | Code: `planner.rs::plan_into` (all-or-nothing: no layer is dropped or demoted; returns `NoPlane` or `BackendRejected`), `types.rs::Layer::z_order`. There is no protected or priority flag in `Layer`, `Frame` or the C header; a priority layer is expressed as the top `z_order`. Tests: `fake/planner.rs`, `fake/sow6_unmet_report.rs`, `fake/sow6_priority_policy.rs`, `fake/sow6_priority_refusal.rs`, `core/sow6_priority_core.rs`, `core/sow7_fixed_safety_core.rs`, `ffi-static/sow6_c_noweaken.rs` | partly covered. No protected or priority field in `Layer`; reject-whole holds by construction (S67-02). |
| 7.1 | No scanout of an unready buffer | Code: `presentation.rs::BufferState` (Writable, Ready, Submitted, Scanning), `begin_write`, `finish_write`, `finish_write_pending`, `check_submit` (`PresentError::BufferNotReady`), `readiness.rs::ReadinessState`, `engine.rs::finish_write_pending`, `readiness_failed`, `set_readiness_timeout`, `composition-fake/src/lib.rs::set_waits_for_readiness`, `signal_token`. Tests: `fake/engine.rs`, `fake/readiness.rs`, `fake/event_order.rs`, `core/presentation_model.rs`, `fake/sow7_unready_scanout.rs`, `core/sow7_presentation_states.rs`, `fake/sow7_stale_producer.rs`, `fake/readiness_sow7_unready.rs`, `ffi-static/sow7_c_readiness.rs` | covered by host test. A real fence or GPU signal honoured by a real display is not measured (S67-10). |
| 7.2 | No reuse of a displayed or pending buffer before release | Code: `presentation.rs::BufferState`, `PresentError::BufferInUse`, `BufferNotWritable`, `DisplayEvent::Released`, `engine.rs::begin_write`, `unregister_buffer`. Tests: `fake/lifecycle.rs`, `fake/engine.rs`, `fake/rotation.rs`, `fake/event_order.rs`, `fake/soak.rs`, `fake/trace_counts.rs`, `fake/sow7_buffer_reuse.rs`, `core/sow7_drop_reset_core.rs`, `ffi-static/sow7_c_buffer_reuse.rs` | covered by host test. Whether hardware has finished reading at release is not measured (S67-10). |
| 7.3 | Accepted, presented and released are distinct events | Code: `presentation.rs::DisplayEvent` (`Presented`, `Released`; "accepted" is the `Ok(SubmissionId)` return of `engine.rs::commit`), `presentation.rs::submit`, `latched`. Tests: `fake/engine.rs`, `fake/event_order.rs`, `fake/trace.rs`, `ffi-static/c_api.rs`, `ffi-static/event_order.rs`, `fake/sow7_delayed_vsync.rs`, `core/sow7_presentation_states.rs`, `fake/sow7_trace_events.rs`, `ffi-static/sow7_c_events.rs` | covered by host test |
| 7.4 | Dropped or overwritten pending frames are observable | Code: `presentation.rs::DisplayEvent::Dropped`, `submit_with` (replacement), `reset`, `trace.rs::DropReason` (Replaced, DeviceLost). Tests: `fake/engine.rs`, `fake/rotation.rs`, `fake/trace.rs`, `fake/trace_counts.rs`, `core/presentation_model.rs`, `fake/lifecycle.rs`, `fake/sow7_delayed_vsync.rs`, `core/sow7_presentation_states.rs`, `fake/sow7_missing_latch.rs`, `fake/sow7_backend_reset.rs`, `trace/sow7_failure_events.rs`, `fake/sow7_dropped_frames.rs`, `core/sow7_drop_reset_core.rs`, `core/sow7_drop_queue_full.rs`, `core/sow7_event_queue.rs`, `ffi-static/sow7_c_dropped.rs`, `ffi-static/sow7_c_events.rs`, `core/sow7_core_trace.rs` | partly covered. Two trace gaps are ignored tests in `trace/sow7_failure_events.rs` (S67-03). Not through the C ABI: a drop caused by device loss or output removal. |
| 7.5 | Behaviour on VSYNC, missing latch, commit failure, hotplug, modeset, lease revocation, stale producers and reset | Code: VSYNC: `composition-fake/src/lib.rs::vsync`, `vsync_in_next_commit`, `vsync_after_next_commit`; missing interrupt: `engine.rs::set_latch_timeout`, `advance_time`, `presentation.rs::report_overdue`, `DisplayEvent::LatchTimeout`; commit failure: `composition-fake/src/lib.rs::fail_next_commits`, `backend.rs::BackendError`; hotplug and modeset: `backend.rs::BackendEvent::CapabilitiesChanged`, `engine.rs::StalePlan`, `composition-fake/src/lib.rs::set_capabilities`; lease revocation and reset: `BackendEvent::DeviceLost`, `lose_device`, `restore`, `presentation.rs::reset`; stale producers: `engine.rs::set_readiness_timeout`, `readiness.rs::ReadinessState::TimedOut`. Tests: `fake/engine.rs`, `fake/trace.rs`, `core/presentation_model.rs`, `fake/rotation.rs`, `fake/trace_counts.rs`, `fake/lifecycle.rs`, `fake/event_order.rs`, `fake/readiness.rs`, `fake/sow7_commit_failure.rs`, `fake/sow7_delayed_vsync.rs`, `fake/sow7_missing_latch.rs`, `fake/sow7_backend_reset.rs`, `fake/sow7_stale_producer.rs`, `fake/sow7_output_isolation.rs`, `fake/sow7_trace_events.rs`, `core/sow7_presentation_states.rs`, `fake/sow3_reconfiguration.rs`, `core/sow7_latch_race_core.rs`, `core/sow7_latch_timeout_race_core.rs`, `ffi-static/sow7_c_failures.rs` | partly covered. Hotplug covered (fix-hotplug-v3). Open: full-queue ordering (S67-04), `CE_ERR_DEVICE_LOST` commit does not reset (S67-05), no hard latch timeout (S67-06), device loss during `check` (S67-07), failed commit has no `DisplayEvent` (S67-12). Real vblank, `EACCES`, lease revocation not measured (S67-10). |
| 7.6 | How format, premultiplication, pitch and memory layout are validated | Code: `types.rs::BufferInfo` (`size`, `format`, `modifier`; **no pitch field**), `types.rs::PixelFormat`, `Modifier`, `BlendMode`, `planner.rs::RejectReasons::FORMAT`, `BLEND`, `ALPHA`, `caps.rs` (per-plane formats and modifiers, blend mask), `presentation.rs::register` (stores the info, checks nothing about it). Tests: `fake/planner.rs`, `fake/malformed_frames.rs`, `core/m2_scene.rs`, `fake/sow7_buffer_validation.rs`, `core/sow7_buffer_descriptor.rs`, `fake/sow7_pitch_layout.rs`, `ffi-static/sow7_c_buffer_validation.rs`; `docs/buffer-validation.md` | partly covered. Pitch and memory layout not modelled (`BufferInfo` has no pitch); BV-G1 and BV-G5 are owner decisions (S67-08). Real controller limits not measured (S67-10). |
| 7.7 | MCU memory protection, cache clean/invalidate, DMA visibility and producer trust | Code: none beyond documentation; engine side: `engine.rs::finish_write_pending` and `readiness.rs` (the producer signals readiness; the engine does not clean caches). MCU data: `backends/twoplane/` (not edited here), `docs/twoplane-backend.md`, `docs/imx95-m7-fb-memory.md`, `docs/imx95-m7-memory-map.md`, `docs/m3-am62p-risks.md`. The desk note is `docs/mcu-memory-trust.md`. Tests (model only, nothing on memory protection): `core/mcu_candidates.rs`, `fake/malformed_frames.rs`, `core/sow7_fixed_safety_core.rs`, `ffi-static/sow7_c_mcu_fixed.rs`; `docs/mcu-memory-trust.md` | needs hardware. Host part: none beyond the fixed-planner model; **not measured** on any board. Desk note only; memory protection, cache, DMA and trust on AM62P R5F and i.MX95 M7 are not measured on any board (S67-10). |
| 7.8 | Deterministic fallback on producer failure | Code: `engine.rs::readiness_failed`, `set_readiness_timeout`, `DisplayEvent::DeviceLost`, `reset`, `engine.rs::StalePlan`. Tests: `fake/engine.rs`, `fake/lifecycle.rs`, `fake/readiness.rs`, `fake/trace_counts.rs`, `fake/sow7_stale_producer.rs`, `fake/sow7_backend_reset.rs`, `core/sow7_presentation_states.rs`, `core/sow7_readiness_core.rs`, `core/sow7_latch_timeout_race_core.rs`, `fake/readiness_sow7_unready.rs`, `fake/readiness_multilayer.rs`, `fake/sow7_multilayer_token_fail.rs`, `ffi-static/sow7_c_readiness.rs`; `docs/sow7-failure-policy.md` | partly covered. Policy in `docs/sow7-failure-policy.md`. Open: readiness timeout and failure-plus-latch for a multi-layer frame (S67-07); owner crash outside the engine, not measured. |
| 7.S | Safety paragraph: requested priority versus enforced ownership | Code: Engine side: `types.rs::Layer::z_order` is the only priority input; `planner.rs` never claims protection. Platform side: `docs/twoplane-backend.md`, `docs/m3-am62p-risks.md`, `docs/wp4-difference-matrix.md`. The tag and scope of the R5F safety-plane evidence is for `docs/mcu-memory-trust.md`. Tests: `fake/sow6_unmet_report.rs`, `core/sow7_fixed_safety_core.rs`, `ffi-static/sow7_c_mcu_fixed.rs`, `fake/sow7_safety_combined.rs`; `docs/priority-vs-ownership.md`, `docs/mcu-memory-trust.md` | partly covered. Requested-placement half covered on the host. No protected flag (S67-02). Enforced ownership and an R5F plane surviving an A53 crash: not measured, M3 board result (S67-10). |

## B. Rows for `docs/open-issues.md`

Proposed new section "Cross-cutting: SoW §6 and §7 gaps (S67)", in that file's shape (`ID | Issue | Evidence | What would close it`), next to the §10 cross-cutting table. The ids S67-01 to S67-14 do not collide with X-01 to X-09. Intro line to add: "Nothing below was verified on hardware." Rows S67-01 to S67-13 follow the draft in `3ec4792b:docs/sow-6-7-rows-draft.md`, reconciled with the coverage document; S67-14 is added for the one row marked *needs hardware* (7.7).

| ID | Issue | Evidence | What would close it |
| --- | --- | --- | --- |
| S67-01 | §6.6: `NoPlane` holds one layer and one reason set, so a frame with several unmet layers reports only the deepest. `BackendRejected` carries a candidate count, no reasons. Open owner decision on the report shape | `fake/sow6_unmet_multilayer.rs` (ignored `expected_report_names_every_failing_layer_with_its_own_reasons`), `fake/sow6_unmet_report.rs`, `core/sow6_reject_reasons.rs`, `ffi-static/sow6_c_unmet.rs`, `ffi-static/sow6_c_reject.rs`; coverage row 6.6 | Owner decision on the report shape, then collect `(layer, reasons)` per layer and un-ignore. Host-testable once decided |
| S67-02 | §6.7 and §7.S: no protected or priority marking in `Layer`, `Frame` or the C header; `z_order` is the only ordering, and there is no fallback path. Kept-or-rejected holds by construction and is pinned by host tests | `fake/sow6_priority_policy.rs`, `fake/sow6_priority_refusal.rs`, `core/sow6_priority_core.rs`, `core/sow7_fixed_safety_core.rs`, `ffi-static/sow6_c_noweaken.rs`; coverage rows 6.7, 7.S | API decision for a marking with a distinct rejection reason (touches the C header, plan 474's area) |
| S67-03 | §7.4/§7.5: no trace event for a producer timeout or for per-output hotplug. Blocked on match arms in `m2scene` and `tools/drm-harness`, which open plans own | `trace/sow7_failure_events.rs` (ignored `gap_producer_timeout_has_no_trace_event`, `gap_per_output_hotplug_has_no_trace_event`); coverage row 7.4 | Add the trace variants and the arms once those plans have merged, then un-ignore |
| S67-04 | §7.5: when the event queue is too full as an output vanishes, `CapabilitiesChanged` can come before that output's `Dropped`/`Released`, which follow on a later `poll_event`. No test | coverage row 7.5 (a); caveat of fix-hotplug-v3; `fake/sow7_backend_reset.rs`, `fake/sow7_output_isolation.rs` (hotplug itself) | A host test with a full queue, or a fix of the ordering. Host-testable |
| S67-05 | §7.5: a commit returning `CE_ERR_DEVICE_LOST` does not reset the engine | `ffi-static/sow7_c_failures.rs` (`commit_device_lost`); coverage row 7.5 (b) | Owner decision on the C behaviour |
| S67-06 | §7.5: the engine has no hard latch timeout that drops a submission; `LatchTimeout` is a report only | `core/sow7_latch_timeout_race_core.rs`, `core/sow7_latch_race_core.rs`, `fake/sow7_missing_latch.rs`; coverage rows 7.5 (d), 7.8 | Decide whether the SoW wants one; a separate feature |
| S67-07 | §7.5/§7.8: not tested: a device loss during `check` with several outputs pending or a token outstanding; a readiness timeout (not a failure) on a pending multi-layer submission; a failure and a latch queued in one poll for a multi-layer frame | coverage rows 7.5 (c), 7.8; `fake/sow7_multilayer_token_fail.rs` (explicit failure only), `core/sow7_readiness_core.rs` | Host tests on the fake. Host-testable |
| S67-08 | §7.6: `BufferInfo` has no pitch, offset or plane layout, so the engine cannot validate them (`BV-G1`..`BV-G4`); the fake has no import path (`BV-G7`). `BV-G1` and `BV-G5` are owner decisions; rejecting zero-size buffers at registration is the only core-only partial fix and changes behaviour | `fake/sow7_pitch_layout.rs`, `fake/sow7_buffer_validation.rs`, `core/sow7_buffer_descriptor.rs`, `ffi-static/sow7_c_buffer_validation.rs`, `docs/buffer-validation.md`; coverage row 7.6 | Owner decision; correct BV-G1 text (a zero-size buffer already fails at planning as `InvalidSource`); a new `MODIFIER` reason bit needs coordination with plan 474 |
| S67-09 | §6.2: the forward check ignores resource-group capacity, so a frame that fails only on group capacity can still need many steps. No step count was taken after the fix, and other frame shapes are not measured | `fake/sow6_full_hw_preference.rs`, `core/sow6_search_bounds.rs`; coverage row 6.2 | Measure group-heavy frames and record the step counts |
| S67-10 | Hardware parts of §6.3, §6.4, §6.5, §7.1, §7.2, §7.5, §7.6, §7.7 and §7.S: a real controller's verdict on alignment, colour and bandwidth, the real `TEST_ONLY` result, a real fence, hardware having finished reading at release, real vblank, `EACCES` after losing DRM master, hotplug, modeset and lease revocation, energy and bandwidth figures, MCU memory protection, cache, DMA and trust on AM62P R5F and i.MX95 M7, and an R5F safety plane surviving an A53 crash. All not measured | `docs/sow-6-7-hardware-cases.md`, `docs/mcu-memory-trust.md`, `docs/priority-vs-ownership.md`, `docs/open-issues.md` X-02 and M2-04; coverage rows 7.7, 7.S | M1 to M3 board runs with dated numbers; the R5F run, if claimed, labelled as evidence of that configuration only. Not measured |
| S67-11 | §6.5: no boundary test that the planner accepts on exactly the N-th backend candidate versus one less | coverage row 6.5; `fake/sow6_backend_validation.rs`, `core/sow6_engine_stub_backend.rs` | A small host test on the fake or the stub backend. Host-testable |
| S67-12 | §7.5: a failed commit has no `DisplayEvent`, and a readiness failure or timeout has no trace entry of its own (see S67-03). Recorded as found | coverage row 7.5 (e), (f); `fake/sow7_commit_failure.rs`, `ffi-static/sow7_c_failures.rs` | Owner decision whether a failed commit needs an event; if so, an API change |
| S67-13 | Coverage doc gap: `core/sow6_planner_same_input.rs` (planner and `Engine::validate` are deterministic for the same input; rows 6.2 and 6.4) is in the tree but not in `docs/sow-6-7-coverage.md`, so it is not in any row's evidence cell here | `core/sow6_planner_same_input.rs` (commit db56593f) | Add it to the coverage doc rows 6.2 and 6.4 first, then to the matching evidence cells here. Documentation only |
| S67-14 | §7.7 (the one row marked *needs hardware*): MCU memory protection, cache clean/invalidate, DMA visibility and shared-memory producer trust on the AM62P R5F and i.MX95 M7 paths. The engine does not clean caches; only a desk note exists. **Not measured on any board** | `docs/mcu-memory-trust.md` (tagged desk note), `docs/sow-6-7-hardware-cases.md`, `crates/composition-core/tests/sow7_fixed_safety_core.rs`, `crates/composition-ffi-staticlib/tests/sow7_c_mcu_fixed.rs` (planner model only); coverage row 7.7 | M2 and M3 board runs with dated results on both platforms; until then the row stays *needs hardware* |

Notes on the rows the plan was asked to name:

- **BV-G1 and BV-G5 (buffer validation), owner decision:** S67-08. `BufferInfo` has no pitch, offset or plane layout, so the engine cannot validate them. BV-G1 (unknown fourcc and chroma-aligned sizes) and BV-G5 (a modifier mismatch told apart from a format mismatch) need a decision before any code changes. Rejecting zero-size buffers at registration is the only core-only partial fix and changes behaviour; a zero-size buffer already fails at planning with `InvalidSource`, which `docs/buffer-validation.md` BV-G1 should say.
- **Hard latch timeout that drops a submission, owner decision:** S67-06. `LatchTimeout` is a report only; whether the SoW wants the engine to drop a submission whose latch never arrives is a feature decision.
- **§6.6 report names only the first unmet layer:** S67-01 (`NoPlane` holds one layer and one reason set; the deepest layer is named; an ignored test records the wanted report).
- **Trace events for readiness failure, timeout and output loss:** S67-03 and S67-12. They are blocked: they need match arms in `m2scene.rs` and `tools/drm-harness/src/trace.rs`, which plans 455 and 457 hold. Two ignored tests in `trace/sow7_failure_events.rs` pin the gap.
- **Rows marked *needs hardware*:** 7.7 only, S67-14; the hardware-only residue of other rows is S67-10.

## C. Commit audit and secrets scan

The rule under audit: this plan does not touch `docs/sow-traceability.md`, `docs/open-issues.md`, `docs/testing.md`, `docs/glossary.md`, `docs/sync-fences.md`, `docs/platform-capabilities.md`, `crates/composition-drm/**`, `tools/drm-harness/**`, `backends/twoplane/**`, `crates/composition-ffi/**` or `include/composition_engine.h`.

### C.1 Which ref and which commits

- **Ref used:** `HEAD` of this workspace (commit `612477a0`, the integration tip the plan's items were merged into). `git for-each-ref` shows no integration branch in this clone (no ref name contains "integration"); it holds only the read-only copies under `refs/connected/origin/`, which were not used.
- **Range.** The literal range "after `b52d663f`" holds only two commits (`561e91bc`, `612477a0`; neither touches the plan's paths), because the plan's items were merged before `b52d663f` (`a3f8ff71` is an ancestor of it). So the audit uses the range `57b27a01..HEAD` (`57b27a01` is the commit just before the plan's first test commits, `48f274f2` and `27e2f8fd`, in `git log` order). The selection is the non-merge commits in that range that touch `sow6_*` or `sow7_*` files, `docs/sow-6-7-*.md`, `docs/sow7-failure-policy.md`, `docs/mcu-memory-trust.md`, `crates/composition-core/src/**` or `crates/composition-fake/**`: **224 commits**.
- This selection is wider than "the plan's own commits". It also catches commits of other plans that happened to touch `crates/composition-fake/` (see C.2: four of the five hits are of that kind). Both groups are reported.

### C.2 Result: five commits touch a forbidden path

| Commit | Touched | Of this plan? |
| --- | --- | --- |
| `a3f8ff71` core: removing an output drops its pending submission and releases its buffers | `crates/composition-ffi/tests/sow3_limit_errors.rs` | yes (item fix-hotplug-v3) |
| `208423e6` drm: Rk3588 transform claim is exactly the measured rotation set | `crates/composition-drm/**` (examples, `src/profile/rk3588.rs`, tests) | no; DRM plan. Matched only through `crates/composition-fake/tests/rk3588_rotation_mask.rs` |
| `fcc68113` drm: Rk3588 transform claim matches the measured rotation set | `crates/composition-drm/**` | no; DRM plan. Matched through the same fake test |
| `52dbfb79` drm: request OUT_FENCE_PTR on real commits where the CRTC lists it | `crates/composition-drm/**` | no; DRM/fence plan. Matched through `crates/composition-fake/tests/sow_scope_guard.rs` |
| `354a76dc` drm: add DriverProfile::Imx8mpLcdifv3 (i.MX8M Plus LCDIFv3) | `crates/composition-drm/**`, `tools/drm-harness/src/session.rs` | no; DRM plan. Matched through `crates/composition-fake/examples/profile_table.rs` |

The other 219 commits touch no forbidden path. The full table is C.5.

### C.3 `a3f8ff71` in detail

Read from `git show a3f8ff71`.

- **What it changed.** Eleven files: `crates/composition-core/src/engine.rs` and `presentation.rs` (the fix: removing an output now drops that output's pending submission, releases its buffers and ignores the old flip's late latch; no public API, no heap, no dependency, `#![forbid(unsafe_code)]` kept); seven test files of `crates/composition-fake/tests/` and `crates/composition-ffi-staticlib/tests/sow7_c_failures.rs`, moved to the new behaviour; `.gitignore` (`/target` became `target/`); and **one file under a forbidden path: `crates/composition-ffi/tests/sow3_limit_errors.rs`**.
- **Test-only?** The edit to `crates/composition-ffi/tests/sow3_limit_errors.rs` is test-only: it changes a file under `tests/`, with no change to any non-test code in `crates/composition-ffi/`. The commit as a whole is not test-only (it fixes the core), but its only forbidden-path file is that test.
- **`crates/composition-ffi/src/**`:** not touched. `git show --name-only a3f8ff71` lists no path under it.
- **`include/composition_engine.h`:** not touched (and not `crates/composition-ffi/include/composition_engine.h` either).
- **Why it was needed.** Before the change the engine kept one slot per output until device loss, so a backend that renamed an output on a capabilities change could push the engine to `CE_ERR_TOO_MANY_OUTPUTS`. The test `a_fifth_output_is_too_many_outputs_and_the_engine_stays_usable` asserted exactly that (`CE_ERR_TOO_MANY_OUTPUTS` for output id 20, and a drained event list that merely contained `CAPABILITIES_CHANGED`). After the core's output-removal change a vanished output frees its slot, so those assertions went stale: output 20 now gets `CE_OK`, and the drained events are Dropped, Released and CapabilitiesChanged. The test became `a_renamed_output_takes_the_slot_of_the_output_that_went_away`, and the old limit check was kept as an ignored gap test, `too_many_outputs_is_reachable`, because the code has no trigger in the C ABI any more.
- **Recorded exception.** Git history cannot be rewritten here, and a revert would itself be another commit to that path. The edit therefore stays, and it is recorded as a **test-only exception** to the rule: one test file under `crates/composition-ffi/tests/`, made because a core fix made an assertion stale. It is not an FFI source or header change. Plan 474 (fences in the FFI and DRM layers) should expect this file to differ from its base.
- **Not verified:** nobody was asked; the exception was accepted on the planner's judgement because no owner answer arrived.

The four DRM commits in C.2 are not part of this plan's items; they show up only because of the audit's path filter. They change `crates/composition-drm/**` (and, for one, `tools/drm-harness/src/session.rs`), so they are outside the rule's allowance whoever owns them; this report records that they are not this plan's work and does not judge them.

### C.4 Scan for addresses and credentials

Scope: the 239 files that the 224 commits added or changed (all exist at `HEAD`). Patterns: IPv4 addresses, IPv6 addresses, host names (`.local`, `.lan`, `.corp`, `.internal`, `.ts.net`), `user@host` logins, serial numbers, `/dev/tty*` paths, and credential words (`password`, `passwd`, `api key`, `secret`, private-key and `ssh-` markers). Values are not repeated here.

- IPv4 addresses: **0 files**.
- IPv6 addresses: **0 files**.
- Host names: **0 files**.
- `user@host` logins: **0 files**.
- `/dev/tty*` paths: **0 files**.
- Credential words: **3 files**, all prose that states the rule itself (`CONTRIBUTING.md`, `SECURITY.md`, and `docs/sow-6-7-hardware-cases.md`, which says it names no board address, host, serial number or credential). No value follows any of those words.
- Serial numbers: **2 files**, prose of the same kind (a statement that none appears). No serial value.
- `scripts/check-no-farm-ids.sh` run on exactly these 239 files: exit 0 (clean).
- `scripts/check-no-farm-ids.sh` on the whole tree exits 1 on one file outside these 239, `scripts/liftoff-report-lint.test.sh`. That file builds its fake private names from pieces at run time, as a self-test fixture of a linter; it is not part of this plan's commits and holds no real identifier that this audit could see. It is noted for the owner of that script, not changed here.

**Nothing found beyond the test-only FFI test edit** in `a3f8ff71`: no FFI source or header change, no address, host, serial, UART path or credential in the plan's files. The `.gitignore` change in the same commit is outside the plan's paths and harmless.

### C.5 All 224 commits

Hash, subject and whether the commit touched a forbidden path (range `57b27a01..HEAD`, non-merge, the path selection of C.1).

| Commit | Subject | Touched a forbidden path |
| --- | --- | --- |
| `3c9e2e1e` | docs: refresh sow-6-7-rows-draft against the refreshed coverage doc | no |
| `ff1fa818` | docs/sow-6-7-coverage: refresh all 16 rows against the merged tests and fixes; add proposed traceability and open-issues rows | no |
| `feb7c4de` | fake test: SoW §3.3 buffer metadata is immutable after validate | no |
| `b2e13d0c` | planner: cut branches where a later layer has no free compatible plane | no |
| `0d2d3787` | docs: failure policy §8 follows the merged output-removal behaviour | no |
| `e76d5eb3` | composition-core test: §7.4 replacement on a full event queue is refused, drop reported once after drain | no |
| `a3f8ff71` | core: removing an output drops its pending submission and releases its buffers | **yes** (1 file) |
| `208423e6` | drm: Rk3588 transform claim is exactly the measured rotation set | **yes** (10 files) |
| `1667b612` | C ABI test: §7.4 dropped frames observable through the staticlib, with a tally | no |
| `4a25cc76` | composition-fake: advise on the i.MX95 DPU profile (read-from-source data, host only) | no |
| `e42b383f` | tests: pin the SoW §12 repository tree against the real crates, examples, tests and docs | no |
| `7473a2c3` | composition-fake: host test recording advise candidates()/backend_checks() on dense scenes | no |
| `29fa0c86` | Core test: §7 latch timeout racing a late latch (at most 3 tests, time-b… (turn 1) | no |
| `fcc68113` | drm: Rk3588 transform claim matches the measured rotation set | **yes** (10 files) |
| `a1fd2080` | composition-core: test §7.4 full event queue while frames are dropped | no |
| `5de1beaa` | test: §7.8 failed token on one layer of a pending multi-layer frame | no |
| `2d58c4a7` | test: SoW §3 fixed/priority layers fail clearly or are reported, never dropped (host) | no |
| `f4bc06de` | composition-fake: host tests for §6.7 priority layers through backend refusal, advise and present | no |
| `1e07f405` | test: §7.4 dropped frames observable through the staticlib (C ABI) | no |
| `3bd60dc0` | composition-fake: WP0 Later scenarios planned on the BCM2712 model | no |
| `4275e24b` | composition-fake: WP0 Later scenes on a model of the i.MX95 DPU topology | no |
| `643c21a8` | test: one readiness token covering buffers on two outputs (SoW §3.3) | no |
| `f0f56637` | docs/mcu-memory-trust.md: check SoW.md citations outside Section 0 | no |
| `05cfea61` | docs: sow7-failure-policy.md, the §7 failure policy as one contract | no |
| `4d786a7c` | planner: max_downscale is not applied to an unscaled axis | no |
| `8ad16eb8` | engine: readiness when an output is removed on the fake backend (narrow) | no |
| `f9c3d438` | docs/mcu-memory-trust.md: Section 0 tags checked against SoW.md | no |
| `52dbfb79` | drm: request OUT_FENCE_PTR on real commits where the CRTC lists it | **yes** (6 files) |
| `36c591ee` | composition-core: test bounded planner search limits | no |
| `613a6892` | composition-core: fix a stale comment in sow7_latch_race_core | no |
| `6c58bc0f` | composition-core: test that a queued latch wins over a readiness failure | no |
| `4a585f9c` | engine: readiness tests for a replaced buffer failing late on the fake backend | no |
| `a81f6b12` | docs: mcu-memory-trust i.MX95 tags checked against repository docs | no |
| `08e9d9af` | sow7_output_isolation: record why the hotplug fix stays unapplied | no |
| `4436536b` | Scene replay: add the stateful column to the plane-set change count (turn 1) | no |
| `c9ff36c2` | fake tests: fuzz of the stateful advisor over the fake topologies | no |
| `1f150daa` | tests: staticlib §7.2 no buffer reuse before release | no |
| `a56f345c` | test: SoW §6.7 priority layers kept or frame rejected with a reason | no |
| `e53f0865` | composition-fake: empty frame and return to layers test on the modelled STM32MP257 topology | no |
| `c66d9bc9` | docs: mcu-memory-trust AM62P tags checked against repository docs | no |
| `cd91d85c` | engine: test unregistering a buffer whose readiness is pending on the fake backend | no |
| `13a420a6` | engine: a latch after a readiness timeout follows the submitted frame | no |
| `8d0f66a8` | tests: staticlib §6.3 plane constraints as a C caller sees them | no |
| `adfbeba6` | composition-fake: AM62P eight-frame trace records match the engine counters (host test) | no |
| `c3c89604` | engine: a replaced buffer's readiness fails late on the fake backend (narrow) | no |
| `90bd621e` | Fake-backend test: a layer moving on, partly off and fully off screen ac… (turn 1) | no |
| `5453b231` | engine: readiness tests for layers on the fallback path on the fake backend | no |
| `af284f77` | composition-fake: zero-size, 1x1, 2x2 and full-screen layers on the modelled STM32MP257 planes | no |
| `5d5f80dc` | composition-fake: test that AM62P releases match latched submissions | no |
| `40a31b26` | Fake-backend test: flip and Latched counts on the recorded HVS5/HVS6 topologies | no |
| `32726c20` | core: advise_with_memory, the stateful advisor on the shared candidate loop | no |
| `ceb7c51e` | engine: readiness tokens signalled out of order on the fake backend | no |
| `542300ee` | composition-ffi-staticlib: test backend final validation through the C ABI | no |
| `d2247c5e` | Fake-backend test: combined transforms (180+reflect, reflect-x+reflect-y… (turn 1) | no |
| `8363d1be` | engine: pending readiness across an output mode change on the fake backend | no |
| `dbbf192a` | engine: runnable readiness-token example on the fake backend | no |
| `196678d3` | engine: readiness while an output is connected on the fake backend | no |
| `117144e1` | Fake test: STM32MP257 A6 candidate path, refused validate after an unpolled loss keeps buffers Scanning | no |
| `417aa0b7` | engine: test pending readiness on hidden layers on the fake backend | no |
| `5e97ad4a` | fake topology test: model coverage-only blend caps like the Stm32Ltdc profile | no |
| `d8e18fc5` | Fake test: modelled STM32MP257 session C Q1 plane assignment (twoplane default, swap-z, plane alpha) | no |
| `39f84939` | composition-fake: replace_pending=true flip/Latched mapping on the recor… (turn 2) | no |
| `40bd75b9` | composition-fake: trial_advise example prints advice in the compositor-trial table form | no |
| `1adca5d3` | composition-fake: bcm2712_cursor_use pins when the planner uses the HVS6 extra plane (model, HVS Q5 engine side) | no |
| `a1e9c99b` | composition-fake: pin planner zpos assignment on the recorded RK3588 two-port topology | no |
| `5d7c014d` | composition-fake: zpos values the planner assigns on the recorded RK3588… (turn 1) | no |
| `9385f979` | tests: staticlib C ABI test for SoW 6.7, reject or keep, never weaken | no |
| `d1f36be7` | C ABI test: §6.6 unmet-constraint report through the staticlib (small) (turn 1) | no |
| `58fe6481` | composition-fake: AM62P safety plane while the producer plane is disabled and re-enabled | no |
| `3fb0af9d` | docs: fold the merged §6/§7 tests into sow-6-7-coverage | no |
| `c67e8a67` | engine: readiness tests for output removal on the fake backend | no |
| `f6de01ae` | composition-ffi-staticlib: test fixed-capacity rejection through the C ABI | no |
| `0f226d4e` | composition-ffi-staticlib: test buffer descriptor validation through the C ABI | no |
| `8d0f1595` | composition-ffi-staticlib: test buffer release ordering through the C ABI | no |
| `ceecfd16` | engine: readiness while layers are reordered or moved on the fake backend | no |
| `619b7334` | composition-fake: AM62P two-plane topology refuses scenes it cannot place | no |
| `9876e530` | composition-fake: host tests for YUV formats other than NV12 under an ARGB UI layer | no |
| `c55b69f9` | composition-fake: seeded churn test around priority layers (WP0 Later) | no |
| `4654b58d` | engine: buffer reuse and release events with readiness tokens on the fake backend | no |
| `2a3161bf` | fake: example printing the imx95_m7_engine app's scenes for diffing | no |
| `a3e9600a` | engine: readiness soak test on the fake backend | no |
| `58654815` | composition-fake: producer crash/restart and seeded recovery cycles (SoW 7 stale producers) | no |
| `362a7704` | composition-fake: WP0 Later scenes planned on the BCM2712 topology | no |
| `7d45789b` | engine: WP0 video+UI, priority and stale-producer host tests (fake backend) | no |
| `8858e0e7` | engine: commit failure while buffers carry readiness tokens on the fake backend | no |
| `4ff548d1` | engine: SoW §7 unready-scanout scenarios with readiness tokens on the fake backend | no |
| `8b1b840a` | test(ffi-staticlib): SoW 7.1/7.8 readiness and producer-failure fallback through the C API | no |
| `79706394` | test(ffi-staticlib): SoW 7.5 commit failure, missing latch and reset through the C API | no |
| `8fda0a6c` | test: C ABI §6.1/§6.2/§6.4 frame input, direct scanout and full-hardware plans through the staticlib | no (no timing; not measured) |
| `8ec79915` | fake: host tests pin SoW §3.3 behaviour | no |
| `354a76dc` | drm: add DriverProfile::Imx8mpLcdifv3 (i.MX8M Plus LCDIFv3) | **yes** (5 files) |
| `36198051` | test: pin the stateless advise baseline next to the fake Engine | no |
| `0cdb72a2` | composition-fake: AM62P commits vs latches vs releases test (host) | no |
| `7c050d2d` | test: C ABI reject report and reject-not-weaken (SoW 6.6, 6.7) | no |
| `5d79cce9` | test(ffi-staticlib): SoW §7.3/§7.4 accepted, presented, released and dropped through the C API | no |
| `ab6a40c6` | docs: draft SoW §6/§7 rows for the traceability and open-issues files | no |
| `92702666` | engine: callers that never use readiness tokens see today's behaviour on the fake backend | no |
| `0202c7ea` | engine: readiness on the AM62P safety and recovery fake scenarios | no |
| `1c7108eb` | engine: host measurement of the readiness check overhead on the fake backend | no |
| `c820c12b` | planner: host test that the search respects SearchLimits (SoW 6) | no |
| `d42cf95a` | composition-core: seeded invariant test for accepted assignments and rejections (SoW §6.3) | no |
| `18b27295` | composition-fake: multi-layer unmet-constraint report tests (SoW 6.6) | no |
| `739a1faa` | fake: host tests that no layer is silently dropped (SoW §6.7) | no |
| `64f02ca6` | core: caller-owned stateful advise memory (no loop yet) | no |
| `8347aa2a` | fake: STM32MP257 commit rejection and fallback test | no |
| `d6dcee33` | composition-fake: RK3588 rotation/reflect requests against the profile transform mask | no |
| `6298b109` | engine: several buffers sharing one readiness token on the fake backend | no |
| `18defacb` | engine: late or unknown readiness signals change nothing on the fake backend | no |
| `a3be033b` | engine: advise output does not depend on readiness on the fake backend | no |
| `93a27ecd` | composition-fake: advise_json example printing advise() as JSON Lines, with a host test | no |
| `d781a053` | Fake-backend test: one STM32MP257 plane held by another domain (RIF-like… (turn 2) | no |
| `db5f60ef` | Fake-backend test: zpos order and swap-z on the modelled STM32MP257 planes | no |
| `1b6520ad` | engine: readiness timeout becomes an observable drop on the fake backend (turn 1) | no |
| `b3531f3e` | engine: rustdoc examples for the readiness token | no |
| `2bf584c2` | tests: advise over a leased plane subset (WP5-07 lease route) | no |
| `c44d5fc8` | composition-core: rustdoc example and advisory note on advise() | no |
| `a72d2717` | composition-trace: SoW §6 planning events survive format/parse | no |
| `7d543291` | advise: share the candidate loop through a crate-private helper | no |
| `48caeb9b` | engine: readiness cases from the sync-fences §3.1 review | no |
| `c90ff3c2` | composition-core: fixed two-plane planner keeps the protected layer or rejects (6.7, 7.S) | no |
| `e3a6e4b7` | composition-core: test advise agrees with the planner on direct scanout (SoW 6.2, 6.4) | no |
| `a9f31a34` | composition-core: test that §7.4/§7.5 failures reach the Trace hook | no |
| `50d2b044` | composition-core: pin bounded event queue behaviour (SoW §7.4) | no |
| `d0b26c47` | composition-core: Presentation drop, replace, reset and latch-overdue tests (SoW 7.4/7.5) | no |
| `ca6a6cd9` | composition-core: test §7.6 buffer descriptor validation as found | no |
| `41220092` | docs: SoW 6/7 cases that need hardware, for the M1-M3 board plans | no |
| `444e8d6e` | composition-fake: SoW §7 safety paragraph under combined failures (host simulation) | no |
| `db56593f` | core test: planner and Engine::validate are deterministic (SoW §6) | no |
| `9490f9f8` | core tests: §7.8 readiness fallback at core level | no |
| `b2d2896d` | composition-core: Engine with a scripted stub backend: check verdicts, commit failure (SoW §6.5, §7.5) | no |
| `c209a816` | composition-fake: pin SoW 7.6 pitch/layout behaviour as found (tests only) | no |
| `81296d56` | core: tests for §6.1/§6.3 input and capacity limits at the boundary | no |
| `a2e1ca11` | composition-core: test the SoW 6.6 reject-reason report of the planner | no |
| `ba321895` | composition-core: planner tests for SoW 6.7 priority layers kept or frame rejected | no |
| `cb6df4b7` | Host test: §7.4 dropped/overwritten pending frames are observable (turn 1) | no |
| `06428c06` | fake: a token failure withdraws the commit even if the token signalled at the fake | no |
| `484c7f9c` | composition-fake: frame-sequence fuzz harness for the stateful advisor (stateless baseline) | no |
| `93a85101` | Scene replay harness: stateless plane-set change count over recorded sce… (turn 1) | no |
| `f9789af7` | fake: golden pins of stateless advice per topology | no |
| `54b7f60f` | engine: every readiness error kind is observable on the fake backend | no |
| `f5fdc8c8` | engine: readiness under each commit and present mode of the fake backend | no |
| `cf1bfd93` | engine: readiness across several outputs on the fake backend | no |
| `84366f5b` | Host test: fallback reporting and pre-composition only where supported (SoW §3 diagram, §1) | no |
| `1fa61292` | test: SoW §3.3 input readiness synchronization on the fake backend | no |
| `befeedaf` | Host test: buffer state transitions and no premature reuse (turn 1) | no |
| `72c2f372` | composition-fake: test every engine call after device loss | no |
| `c8517fa4` | composition-fake: test that a backend's final check rejects a plan cleanly | no |
| `330c56f5` | composition-fake: AM62P DSS two-plane topology test from the source docs (host model) | no |
| `b514af50` | composition-fake: NV12 alignment test on the modelled STM32MP257 planes (inferred) | no |
| `86a812b0` | composition-fake: STM32MP257 modeset test (1920x1080 to 1280x720 and back, inferred model) | no |
| `f0a8939a` | Fake-backend test: long deterministic frame sequence on the modelled STM… (turn 1) | no |
| `b409184d` | engine: trace of pending, signalled, failed and timed-out readiness on the fake backend | no |
| `d01d4904` | engine: readiness tokens with a busy nonblocking commit on the fake backend | no |
| `e98162f5` | Fake-backend test: more layers than LTDC planes (4 to 6 layers on 3 plan… (turn 1) | no |
| `34ee2bf7` | Fake-backend test: a layer switching format (XRGB8888 to NV12 and back) … (turn 1) | no |
| `0c03d68d` | Fake-backend test: premultiplied vs coverage layers on the modelled STM3… (turn 1) | no |
| `3e4caadb` | Fake-backend test: two apps sharing the three modelled STM32MP257 planes (turn 1) | no |
| `c7ba4a2e` | composition-fake: cursor-plane test on the modelled STM32MP257 topology | no |
| `e5ce41f0` | fake: STM32MP257 pending-flip pacing tests | no |
| `842100e0` | fake: STM32MP257 buffer release order tests | no |
| `fe226800` | fake: STM32MP257 transform placement tests (host baseline for Q6) | no |
| `728b4d66` | Fake-backend test: connector disconnect/reconnect on the modelled STM32M… (turn 1) | no |
| `19172114` | composition-fake: inferred two-output STM32MP257 model test (WP5-07) | no |
| `c91df55f` | composition-fake: advise() per output over two outputs that share a plane pool | no |
| `4d4fe48f` | test: SoW §3.3 a Plan is bound to its frame and output; engine-identity gaps recorded | no |
| `0153fc38` | test: SoW §3.1 outputs and commit behavior capabilities on the fake backend | no |
| `776c8b8a` | test: SoW §1 Objective 3, validate before commit with no side effects on the fake backend | no |
| `9ab24714` | test: SoW §1 Objective 2 direct scanout and multiple overlays on the fake backend | no |
| `5318324a` | test: SoW §3.1 layer model fields (z-order, blend, alpha, format, modifier) through plan and fake backend | no |
| `e70882b6` | composition-fake: test engine behaviour across an output reconfiguration | no |
| `a51013ec` | composition-fake: test that desired, submitted, latched and released states stay distinct | no |
| `0524533b` | composition-fake: test each capability dimension of SoW §3.1 in isolation | no |
| `e60a69c9` | composition-fake: test readiness and latch timeout boundaries and cancellation | no |
| `1808f557` | composition-fake: test buffer registration and immutable buffer metadata | no |
| `a00d9efc` | composition-fake: test that the core's capacity limits hold at their maxima | no |
| `2b974934` | Host tests for SoW §10 bullet 1 on the fake backend (turn 1) | no |
| `994353fc` | Static guard test for SoW §2 out-of-scope and bounded-core rules (turn 1) | no |
| `d843398c` | engine: readiness timeout and latch timeout together on the fake backend | no |
| `9a8e1ff3` | Fake-backend test: linear-only modifiers on the modelled STM32MP257 plan… (turn 1) | no |
| `7b56e1db` | fake: STM32MP257 unchanged-frame and damage tests | no |
| `3983cac4` | composition-fake: host test of the A6 recovery FAIL shape on the STM32MP257 topology | no |
| `a06ef723` | engine: readiness tokens through modeset and recovery on the fake backend | no |
| `091fc344` | composition-fake: app stop/restart test on the modelled STM32MP257 topology | no |
| `6f30bd3a` | fake: host tests for frame input (SoW §6.1) | no |
| `53ef8f17` | engine: exhaustive host test of the presentation state machine (SoW §7) | no |
| `c804a149` | engine: baseline tests for producer-declared readiness without fences | no |
| `aa3fd5c0` | engine: removing a layer whose buffer is pending on the fake backend | no |
| `b57fc61a` | engine: pending buffer replaced by a newer one on the fake backend | no |
| `130ec9a1` | engine: randomized readiness invariants on the fake backend | no |
| `c5956699` | engine: event order with pending readiness on the fake backend (turn 1) | no |
| `492406e6` | engine: readiness token reuse and many-frame stress on the fake backend | no |
| `b3918cff` | composition-fake: HVS5/HVS6 window pressure past the recorded plane counts | no |
| `0d94c1ab` | composition-fake: plane-34 scaling test on the modelled STM32MP257 topology | no |
| `c4b69fb6` | composition-fake: HVS5/HVS6 rotation and reflect requests against the pr… (turn 1) | no |
| `ab2ab1e5` | composition-fake: HVS5 extra planes per CRTC on the recorded topology | no |
| `11e95353` | composition-fake: overlay flip and Latched counts on the recorded RK3588… (turn 1) | no |
| `a14ab7d6` | composition-trace: round-trip test for SoW 7 failure events | no |
| `9e2e4cd0` | fake: host tests that failure paths are visible in the trace (SoW §7) | no |
| `07beeffb` | composition-fake: test that a Plan goes stale after device loss, capability and resource changes | no |
| `34184f53` | composition-fake: test per-output event order and order across device loss | no |
| `8d4f79f7` | composition-fake/tests: pin SoW §3.1 buffer states, state distinction and priority-layer failure | no |
| `c21cd7c4` | composition-fake: host tests pinning SoW §2 principles (sow_principles) | no |
| `a3d73e8e` | Fake-backend test: plane alpha on the modelled STM32MP257 planes | no |
| `0e3b45d7` | engine: readiness across several layers of one frame (fake backend tests) | no |
| `91b9c744` | composition-fake: engine trace events on the modelled STM32MP257 topology (X-03 host baseline) | no |
| `f3d7a267` | composition-fake: host tests for delayed and irregular VSYNC (SoW §7.5) | no |
| `60906d20` | composition-fake: host test for SoW §7.5 atomic commit failure | no |
| `4cc37cfb` | composition-fake: host tests for cross-output failure isolation (SoW 7.5) | no |
| `2304f284` | fake: host tests that the planner finds a full hardware assignment (SoW §6.2/§6.4) | no |
| `bbf93f04` | engine: readiness scenarios on the recorded topologies | no |
| `7045644c` | composition-fake: host test for SoW 7.2, no reuse of displayed or pending buffers | no |
| `34775976` | fake: host tests for backend final validation (SoW §6.5) | no |
| `99f9bf64` | fake: host constraint matrix for the planner (SoW §6.3) | no |
| `925e1c73` | composition-fake: AM62P safety layer stays on when the other producer fails (M3-03, host simulation) | no |
| `6a1f4e70` | composition-fake: AM62P producer restart and recovery scenarios (host simulation) | no |
| `fef48455` | fake: seeded lifecycle sequences never scan out an unready buffer (SoW §7) | no |
| `66abf121` | fake: host tests for buffer format/premultiplication validation (SoW §7) | no |
| `6484c7a7` | fake: host tests for a latch that never arrives (SoW §7) | no |
| `e44054c7` | fake: host tests for the unmet-constraint report (SoW §6.6) | no |
| `be61b608` | docs: MCU memory-trust desk note for AM62P R5F and i.MX95 M7 | no |
| `493bf291` | docs: SoW §6/§7 coverage audit | no |
| `b6db345a` | composition-fake: profile_table example and generated docs/driver-profile-table.md | no |
| `27e2f8fd` | fake: host tests for stale producers and fallback (SoW §7) | no |
| `48f274f2` | fake: host tests for backend reset, hotplug and lease revocation (SoW §7) | no |
