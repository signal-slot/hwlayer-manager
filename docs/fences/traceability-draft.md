# Draft: fence rows for sow-traceability and open-issues

Proposed text, not applied. `docs/sow-traceability.md`, `docs/open-issues.md` and `docs/sync-fences.md` are unchanged by this file. The fence-docs item copies the blocks below, so each is exact and small.

Evidence tags: **host** (a host test or build on a development machine), **vkms** (a test that runs inside the vkms VM, a virtual kernel driver, not hardware), **read from source** (read in this tree at commit `013eba4`, 2026-11-29; the rows of §1 to §3 were re-read at commit d0bbcde, 2026-12-01, not run). Nothing here is hardware evidence. **M1, M2 and M3 are not claimed.** The i.MX95 in-fence board check belongs to plan 453 (its design, `docs/fences/imx95-board-check-design.md`, is read from source and is a design only).

## 1. State at this tree (read from source)

| Piece | State | Evidence |
| --- | --- | --- |
| Core readiness token (§3.1) | merged | `crates/composition-core/src/readiness.rs`; host tests `crates/composition-fake/tests/readiness.rs` (pending refuses submit, signalled allows it, failed and timed-out become a refusal or a `Dropped` event, frames without tokens unchanged) and `crates/composition-fake/tests/sow7_unready_scanout.rs` (seeded sequences never scan out an unready buffer) |
| DRM `IN_FENCE_FD` properties (§3.2, first half) | merged | `crates/composition-drm/src/fence.rs`; host tests `crates/composition-drm/tests/fence_recorded.rs` on the recorded topologies; vkms tests `crates/composition-drm/tests/vkms_fence.rs` (three `#[ignore]` tests, need root and vkms) |
| DRM backend honouring core tokens (drm-glue) | merged: `DrmBackend` implements `waits_for_readiness`, `set_readiness`, `clear_readiness`, `readiness_failed` (`crates/composition-drm/src/lib.rs`); host tests `fence_readiness_acquire.rs`, `fence_token_lifetime.rs` | read from source; host |
| `OUT_FENCE_PTR` requested at commit | merged: requested on every real commit where the CRTC lists it, never on `TEST_ONLY` checks; `DrmBackend::require_out_fence` only adds the refusal of frames on a CRTC without it; the descriptor is read through `composition_fd::OutFenceSlot`. Host tests `crates/composition-drm/tests/fence_out_request.rs`. `#[ignore]` vkms test `crates/composition-drm/tests/vkms_outfence.rs` commits with it; vkms result: not run (no dated result recorded in the repository) | read from source; host |
| Out-fence to the caller | `DrmBackend::out_fence` / `take_out_fence` hand out the descriptor until the commit latches; no engine event and no C function carries it. Host tests of the descriptor lifetime: `crates/composition-drm/tests/outfence_lifetime.rs` (`at_most_one_out_fence_per_output`, `a_newer_commit_replaces_and_closes_the_older_fence`, `take_hands_over_ownership_and_leaves_none`, `the_latch_closes_an_untaken_fence`, `outputs_are_independent`, `a_failed_commit_keeps_the_previous_fence`, `dropping_the_bookkeeping_closes_every_kept_fence`) | read from source; host |
| C ABI (§3.4, ffi-fence) | merged: `ce_finish_write_ready`, `ce_buffer_readiness`, `ce_readiness_signalled`, `ce_readiness_failed`, `ce_set_readiness_timeout`, `ce_set_readiness_ops` in `crates/composition-ffi/src/lib.rs` and `crates/composition-ffi/include/composition_engine.h`; C test `crates/composition-ffi-staticlib/tests/c/fence.c`; Rust tests `crates/composition-ffi/tests/readiness.rs`. No out-fence function | host; read from source |
| vkms run result | the `#[ignore]` tests exist; no run result is recorded in this tree | read from source |

## 2. `docs/sow-traceability.md`: new rows

The file has no row for SoW §4.1 or §7 today (the nearest is M1-5). Add these to the work-package table after the WP1 rows. M1-5 stays as is.

### 2.1 SoW §4.1, "synchronization fences where supported"

```
| SoW §4.1 | Synchronization fences where supported (DRM backend) | `docs/sync-fences.md` §3.2; `crates/composition-drm/src/fence.rs` (`IN_FENCE_FD` per plane and `OUT_FENCE_PTR` per CRTC requested on a real commit wherever the CRTC lists `OUT_FENCE_PTR`, never on `TEST_ONLY`; `require_out_fence` is not an opt-in and only turns a missing property into a backend error, in `crates/composition-drm/src/outfence.rs`; a fence on a plane without the property is refused); core tokens become acquire fences (`DrmBackend::set_readiness`); C tokens in `crates/composition-ffi`; `crates/composition-drm/tests/fence_recorded.rs` and `fence_out_request.rs` (recorded topologies); `crates/composition-drm/tests/vkms_fence.rs` and `vkms_outfence.rs` (`#[ignore]`, vkms only); `docs/fences/property-presence.md`, `docs/fences/vkms-source.md`. **Not done:** an out-fence C function, a host test of `take_out_fence` (only `vkms_outfence.rs` calls it) | host only (property assembly, refusals); vkms (in-fence and out-fence commit tests exist; their run result is not recorded here); no board evidence, M1 not claimed; the i.MX95 in-fence check belongs to plan 453 |
```

### 2.2 SoW §7, "no scanout of a partially rendered/unready buffer"

```
| SoW §7 | No scanout of an unready buffer | `crates/composition-core/src/readiness.rs` (`ReadyToken`, `ReadinessState`; `no_std`, no dependencies); `Engine::finish_write_pending`, `readiness_signalled`, `readiness_failed`, `set_readiness_timeout`; `crates/composition-fake/tests/readiness.rs` (a pending token refuses submit with `BufferNotReady`; a signalled one allows it; failed and timed-out tokens are a refusal or a `Dropped` event; callers without tokens unchanged); `crates/composition-fake/tests/sow7_unready_scanout.rs`; the DRM backend takes tokens as acquire fences (`fence_readiness_acquire.rs`) and the C ABI carries them (`fence.c`, `crates/composition-ffi/tests/readiness.rs`) | host only (fake backend); no board evidence |
```

### 2.3 SoW §7, "separate submitted / latched / released events"

Fences change this only by a clause. Keep M1-5 and add:

```
| SoW §7 | Submitted, latched and released are separate events | as M1-5 (`presentation.rs`, `event_order.rs`, `trace.rs`); with readiness: `crates/composition-fake/tests/readiness.rs` (a waiting backend latches only after the token signals; a timeout reports `Dropped`, never `Presented`; a buffer is never released twice). `Released` stays event-based (emitted at the replacing latch). **Not built:** a released event driven by `OUT_FENCE_PTR`: the DRM backend requests it and `DrmBackend::take_out_fence` hands the descriptor to the caller, but no engine event or C function carries it (read from source) | host only (fake backend); no kernel vblank timestamp and no board evidence |
```

Change nothing in the status legend or in the M1-5 evidence cell.

## 3. `docs/open-issues.md`: entries

No entry mentions fences today. X-03 (traces) and X-04 (performance) name `latched` / `released` and latency but not fences. WP5-06 is about libliftoff and is unaffected.

| Entry | Action | Proposed text |
| --- | --- | --- |
| New **X-08** (next free cross-cutting id; check the table before copying, plans 461 and 470 may take it) | **add** | `Fences are host and vkms tested only. The core readiness token and the DRM IN_FENCE_FD / OUT_FENCE_PTR properties are merged and host tested on recorded topologies (host); the vkms in-fence tests are #[ignore] and their run result is not recorded here (vkms). Not done: an out-fence event or C function, a vkms test with OUT_FENCE_PTR, a Zephyr/MCU readiness source. DRM waiting on core tokens and the C token are merged and host tested. No board has run an in-fence; M1, M2 and M3 are not claimed. The i.MX95 in-fence check is plan 453.` Evidence: `docs/fences/traceability-draft.md` §1. Closes when plan 453 records an in-fence commit on the board. |
| **X-03** | **narrow** (append one sentence) | `With fences: OUT_FENCE_PTR is requested and the descriptor reaches the Rust caller, but no engine event or trace record is fence-based yet; see X-08.` |
| **X-04** | **narrow** (append one sentence) | `The cost of the readiness check and of fence waits is not measured on any board; see X-08.` | <!-- claims-ok -->
| M2-04 | **leave** | Its gap is the Zephyr VSYNC/latch signal, not fences. |
| WP5-06 | **leave** | libliftoff justification, unrelated. |

No entry is closed: nothing the fence work did resolves an existing open issue.

## 4. Constraints for the copy

- Keep each added cell tagged as above; do not drop "no board evidence".
- drm-glue and ffi-fence have merged and the **Pending** sentences are replaced; re-check the file names against the tree before copying.
- Write no hardware number and no M1 to M3 status anywhere in the copy.
