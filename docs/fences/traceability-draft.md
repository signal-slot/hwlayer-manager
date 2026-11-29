# Draft: fence rows for sow-traceability and open-issues

Proposed text, not applied. `docs/sow-traceability.md`, `docs/open-issues.md` and `docs/sync-fences.md` are unchanged by this file. The fence-docs item copies the blocks below, so each is exact and small.

Evidence tags: **host** (a host test or build on a development machine), **vkms** (a test that runs inside the vkms VM, a virtual kernel driver, not hardware), **read from source** (read in this tree at commit `013eba4`, 2026-11-29, not run). Nothing here is hardware evidence. **M1, M2 and M3 are not claimed.** The i.MX95 in-fence board check belongs to plan 453 (its design, `docs/fences/imx95-board-check-design.md`, is read from source and is a design only).

## 1. State at this tree (read from source)

| Piece | State | Evidence |
| --- | --- | --- |
| Core readiness token (§3.1) | merged | `crates/composition-core/src/readiness.rs`; host tests `crates/composition-fake/tests/readiness.rs` (pending refuses submit, signalled allows it, failed and timed-out become a refusal or a `Dropped` event, frames without tokens unchanged) and `crates/composition-fake/tests/sow7_unready_scanout.rs` (seeded sequences never scan out an unready buffer) |
| DRM `IN_FENCE_FD` / `OUT_FENCE_PTR` properties (§3.2, first half) | merged | `crates/composition-drm/src/fence.rs`; host tests `crates/composition-drm/tests/fence_recorded.rs` on the recorded topologies; vkms tests `crates/composition-drm/tests/vkms_fence.rs` (two `#[ignore]` tests, need root and vkms) |
| DRM backend honouring core tokens (drm-glue) | **pending**: in review, not merged. `crates/composition-drm/src/lib.rs` has no `waits_for_readiness` | read from source |
| `OUT_FENCE_PTR` requested at commit | **not done**: `fence_recorded.rs` (`out_fence_ptr_is_reported_only_where_listed_and_never_requested`) pins that it is reported and never requested | read from source |
| C ABI (§3.4, ffi-fence) | **pending**: in review, not merged. No readiness symbol in `crates/composition-ffi/src/lib.rs` or the header `crates/composition-ffi/include/composition_engine.h`; `crates/composition-ffi-staticlib/tests/c` has `not_ready.c` (today's refusal) and no token test | read from source |
| vkms run result | the `#[ignore]` tests exist; no run result is recorded in this tree (item vkms-run) | read from source |

## 2. `docs/sow-traceability.md`: new rows

The file has no row for SoW §4.1 or §7 today (the nearest is M1-5). Add these to the work-package table after the WP1 rows. M1-5 stays as is.

### 2.1 SoW §4.1, "synchronization fences where supported"

```
| SoW §4.1 | Synchronization fences where supported (DRM backend) | `docs/sync-fences.md` §3.2; `crates/composition-drm/src/fence.rs` (`IN_FENCE_FD` per plane and `OUT_FENCE_PTR` per CRTC discovered by name and set only where listed; a fence on a plane without the property is refused); `crates/composition-drm/tests/fence_recorded.rs` (recorded topologies); `crates/composition-drm/tests/vkms_fence.rs` (`#[ignore]`, vkms only); `docs/fences/property-presence.md`, `docs/fences/vkms-source.md`. **Pending:** the backend does not yet wait on core readiness tokens (drm-glue), `OUT_FENCE_PTR` is never requested at commit, and the C ABI has no token (ffi-fence) | host only (property assembly, refusals); vkms (in-fence commit tests exist, run result not recorded here); no board evidence, M1 not claimed; the i.MX95 in-fence check belongs to plan 453 |
```

### 2.2 SoW §7, "no scanout of a partially rendered/unready buffer"

```
| SoW §7 | No scanout of an unready buffer | `crates/composition-core/src/readiness.rs` (`ReadyToken`, `ReadinessState`; `no_std`, no dependencies); `Engine::finish_write_pending`, `readiness_signalled`, `readiness_failed`, `set_readiness_timeout`; `crates/composition-fake/tests/readiness.rs` (a pending token refuses submit with `BufferNotReady`; a signalled one allows it; failed and timed-out tokens are a refusal or a `Dropped` event; callers without tokens unchanged); `crates/composition-fake/tests/sow7_unready_scanout.rs`. **Pending:** DRM wait (drm-glue) and C token (ffi-fence). Until they land, readiness on the DRM backend and over the C ABI is still the caller's promise | host only (fake backend); no board evidence |
```

### 2.3 SoW §7, "separate submitted / latched / released events"

Fences change this only by a clause. Keep M1-5 and add:

```
| SoW §7 | Submitted, latched and released are separate events | as M1-5 (`presentation.rs`, `event_order.rs`, `trace.rs`); with readiness: `crates/composition-fake/tests/readiness.rs` (a waiting backend latches only after the token signals; a timeout reports `Dropped`, never `Presented`; a buffer is never released twice). **Not built:** a released event from `OUT_FENCE_PTR` (the DRM backend does not request it) | host only (fake backend); no kernel vblank timestamp and no board evidence |
```

Change nothing in the status legend or in the M1-5 evidence cell.

## 3. `docs/open-issues.md`: entries

No entry mentions fences today. X-03 (traces) and X-04 (performance) name `latched` / `released` and latency but not fences. WP5-06 is about libliftoff and is unaffected.

| Entry | Action | Proposed text |
| --- | --- | --- |
| New **X-08** (next free cross-cutting id; check the table before copying, plans 461 and 470 may take it) | **add** | `Fences are host and vkms tested only. The core readiness token and the DRM IN_FENCE_FD / OUT_FENCE_PTR properties are merged and host tested on recorded topologies (host); the vkms in-fence tests are #[ignore] and their run result is not recorded here (vkms). Not done: DRM waiting on core tokens (drm-glue, pending), OUT_FENCE_PTR requested at commit, the C ABI token (ffi-fence, pending), a Zephyr/MCU readiness source. No board has run an in-fence; M1, M2 and M3 are not claimed. The i.MX95 in-fence check is plan 453.` Evidence: `docs/fences/traceability-draft.md` §1. Closes when plan 453 records an in-fence commit on the board. |
| **X-03** | **narrow** (append one sentence) | `With fences: no fence-based release event exists yet (OUT_FENCE_PTR is not requested); see X-08.` |
| **X-04** | **narrow** (append one sentence) | `The cost of the readiness check and of fence waits is not measured on any board; see X-08.` |
| M2-04 | **leave** | Its gap is the Zephyr VSYNC/latch signal, not fences. |
| WP5-06 | **leave** | libliftoff justification, unrelated. |

No entry is closed: nothing the fence work did resolves an existing open issue.

## 4. Constraints for the copy

- Keep each added cell tagged as above; do not drop "no board evidence".
- When drm-glue and ffi-fence merge, replace the **Pending** sentences by the test files they add, re-check the file names against the tree, and only then change the §2.2 wording.
- Write no hardware number and no M1 to M3 status anywhere in the copy.
