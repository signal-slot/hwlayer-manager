## 10-2a, 10-2b Fake-backend property and fuzz tests

> Fake-backend property/fuzz tests for malformed frame descriptions and adversarial event ordering.

| ID | Requirement | Where met | Status | Tag | Gap covered by |
|---|---|---|---|---|---|
| 10-2a | Fake-backend property/fuzz tests for malformed frame descriptions | `crates/composition-fake/tests/malformed.rs::fuzz_seed_1`, `crates/composition-fake/tests/malformed_frames.rs::malformed_frames_property_sweep`, `crates/composition-fake/tests/soak.rs::soak_keeps_the_invariants`, `crates/composition-fake/tests/advise_fuzz.rs::seeded_fuzz_of_advise`, `crates/composition-core/tests/advise_props.rs::input_errors_are_whole_call_and_call_no_check`, `crates/composition-ffi/tests/malformed.rs::random_descriptors_normal_backend`, `crates/composition-fake/tests/malformed.rs::each_defect_class_is_refused_explicitly` | met on host | read from source; 5b8a4a2e95822110722098975619379b692903df | — |
| 10-2b | Fake-backend property/fuzz tests for adversarial event ordering | `crates/composition-fake/tests/event_order.rs::random_event_order_keeps_the_invariants`, `crates/composition-fake/tests/soak.rs::soak_keeps_the_invariants`, `crates/composition-ffi/tests/random_sequences.rs::random_sequences_seed_1`, `crates/composition-fake/tests/event_order.rs::events_after_device_lost_are_errors_and_change_nothing`, `crates/composition-fake/tests/pending_busy.rs::backend_busy_is_reported_and_leaves_the_pending_frame_alone` | met on host | read from source; 5b8a4a2e95822110722098975619379b692903df | — |

### Evidence notes

**10-2a.** Read at commit 5b8a4a2e95822110722098975619379b692903df. The tests were not run for this audit, so the tag is `read from source`. The requirement is met on the host only, and this audit claims no hardware result.

Seeded-random tests, each with a fixed-seed generator and no dependency:
- `crates/composition-fake/tests/malformed.rs::fuzz_seed_1`, `::fuzz_seed_2` and `::fuzz_seed_3` (xorshift) check each frame against an independent oracle. The frames have zero or extreme sizes, unknown formats or buffers, extreme positions, duplicate z positions and too many layers. Invalid frames must be refused with an explicit error, and a valid frame must still commit afterwards.
- `crates/composition-fake/tests/malformed_frames.rs::malformed_frames_property_sweep` is a property sweep with the same SplitMix64 and seed conventions as `advise_fuzz.rs`.
- `crates/composition-fake/tests/advise_fuzz.rs::seeded_fuzz_of_advise` fuzzes `composition_core::advise` on fake topologies with mostly valid frames plus malformed ones (unknown ids, empty regions, too many layers). It checks that `advise` never panics, that input errors match a reference check, and that advice is repeatable.
- `crates/composition-fake/tests/soak.rs::soak_keeps_the_invariants` is a seeded soak that interleaves malformed frames with event disorder.
- `crates/composition-core/tests/advise_props.rs` has seeded properties of `advise` on random input. `input_errors_are_whole_call_and_call_no_check` is the malformed-input one. `crates/composition-core/tests/planner_props.rs` covers well-formed frames only, so it is not evidence for this row.
- `crates/composition-ffi/tests/malformed.rs::random_descriptors_normal_backend` and `::random_descriptors_garbage_and_empty_backends` are seeded random descriptors through the C ABI. The same file has about 40 hand-written cases (null arguments, out-of-range values), for example `::out_of_range_alpha_and_z_order_do_not_crash`.

Hand-written cases:
- `crates/composition-fake/tests/malformed.rs::each_defect_class_is_refused_explicitly` and `::bad_buffer_table_operations_are_refused_and_harmless`.
- `crates/composition-fake/tests/malformed_frames.rs::frames_over_the_layer_limit_are_refused_as_a_whole` and `::unknown_ids_are_named_in_their_errors`.

Related parser fuzzing, not frame descriptions:
- `crates/composition-trace/tests/parse_fuzz.rs` fuzzes the trace parser with mutations, truncations and arbitrary bytes. `crates/composition-trace/tests/malformed.rs` has one hand-written case per error kind.
- `crates/composition-drm/tests/parse_fuzz.rs::apply_on_random_capabilities` fuzzes `DriverProfile::apply` on inconsistent capabilities. Its own header notes that the pure parsers in `composition-drm` are private, so they are not fuzzed here.

Missing: no `cargo-fuzz` or coverage-guided target and no `proptest` (the crates have no such dependency, by design). Shrinking of failing cases is not done, and a failure prints the seed instead. DRM property blobs and `IN_FORMATS` parsing have no fuzz test. `docs/open-issues.md` row X-06 says "no further action here", and the planner-conflict items it names have merged.

**10-2b.** Read at the same commit, on the same terms (host only, not run for this audit).

Seeded-random tests:
- `crates/composition-fake/tests/event_order.rs::random_event_order_keeps_the_invariants` drives random buffer operations, frames, vertical blanks, spurious or duplicate latches, missing latches, device loss and recovery, capability changes and replacement of a pending frame. A model is checked after every step. Each buffer is `Released` exactly once, and only after the submissions holding it were retired.
- `crates/composition-fake/tests/soak.rs::soak_keeps_the_invariants` is a longer SplitMix64 run over a list of seeds, with the same model plus malformed frames.
- `crates/composition-ffi/tests/random_sequences.rs::random_sequences_seed_1`, `::random_sequences_seed_2`, `::random_sequences_seed_3` and `::random_sequences_seed_4` drive random `ce_*` call sequences through the C ABI. Invalid orders are part of the mix, and a buffer-table model is checked.

Hand-written adversarial cases:
- `crates/composition-fake/tests/event_order.rs`: `::spurious_latch_queued_before_a_commit_fails_it_without_side_effects`, `::events_after_device_lost_are_errors_and_change_nothing`, `::a_flood_of_events_is_neither_lost_nor_reordered`, `::latch_of_a_replaced_submission_is_not_the_new_one`, `::duplicate_latch_in_commit_does_not_fail_the_accepted_frame`, `::spurious_latches_in_commit_are_reported_after_its_events`, `::latch_on_another_output_with_the_new_id_is_not_the_commits_own`, `::commit_refuses_a_plan_made_stale_by_a_queued_capability_change` and `::present_plans_against_a_queued_capability_change`.
- `crates/composition-fake/tests/pending_busy.rs`: `::engine_refuses_second_frame_and_first_still_latches`, `::backend_busy_is_reported_and_leaves_the_pending_frame_alone` and `::retry_the_backend_accepts_replaces_and_never_presents_the_first`.
- `crates/composition-ffi/tests/malformed.rs::buffer_lifecycle_order_errors` and `::latch_with_the_wrong_submission`.

The events here are synthetic events of the fake backend. Real DRM event ordering (page-flip completion against lease loss) is covered by `crates/composition-drm/tests/lost_master.rs` and the board scenarios, which belong to the §4.1-5 and §10-3 rows, so this audit does not duplicate them. The §10-1 event-order unit row overlaps here (plan 482 item s10-unit). The plan 476, 477 and 481 audit files are not on main at this pin, so none is linked.

Missing: no randomised test reorders events of a real `composition-drm` backend (only the fake backend and the C ABI are fuzzed), so adversarial ordering on real hardware is not measured. Three ignored cases in `crates/composition-ffi/tests/malformed.rs` mark known `ce_engine_init` bugs about storage size and a NULL context. They concern initialisation, not event order.
