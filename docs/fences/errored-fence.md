# Errored acquire fences across the driver source reads

Date: 2026-11-29. Cross-reference of the notes in `docs/fences/`. It reads
only files of this repository; no kernel source was read for it. Tags:
`read from source (<note>)` means the cited note says it was read from source;
`inferred` is a conclusion drawn here from the notes. No claim concerns a
board, timing, or milestones M1 to M3.

## 1. The question

When the acquire fence of a buffer (`IN_FENCE_FD`) signals with an error
(`dma_fence` error status set) instead of success, what does an atomic commit
do? And what should the engine do with that buffer, given that
[sync-fences §3.1](../sync-fences.md) wants a timeout or error to become an
observable drop or refusal?

## 2. What each note says

| Note | What it says about errored fences | Tag as written there |
|---|---|---|
| [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md) §1 | `drm_atomic_helper_wait_for_fences` checks only the return of `dma_fence_wait`, not the fence's own error status; whether an errored fence is shown is not decided in that function. Open list: "where does the kernel decide not to show the frame, if anywhere? Not found in the files read." | read from source (code path); consequence for scanout inferred |
| [vkms-source.md](vkms-source.md) §8 | Claimed "`dma_fence_wait` returns the fence error in `drm_atomic_helper_wait_for_fences`, so a blocking commit would fail". **Corrected** by [vkms-errored-fence-source.md](vkms-errored-fence-source.md) (v6.6, v7.3.6): `dma_fence_wait` returns 0 for a fence signalled with an error, the blocking ioctl returns 0 and the frame is committed (event sent, out-fence signalled without error); only a signal during a pending wait fails it (`-ERESTARTSYS`). | read from source (wait and call chain); ioctl outcome inferred, not measured |
| [imx95-dpu-source.md](imx95-dpu-source.md) | No row on an errored fence. It says the driver never reads `plane_state->fence`, the wait is the core helper's, and the wait has no timeout. Check 7 of its test list covers a fence that never signals, not one that errors. | read from source (wait location, no driver use of the fence) |
| [syncobj-vs-syncfile.md](syncobj-vs-syncfile.md) | A sync_file reports per-fence status (active, signalled, negative error). Risk line: a sync_file that signals with an error must become an observable refusal or drop (§3.2 failure behaviour). | status values: read from source; the risk line: inferred |
| [ffi-abi-design.md](ffi-abi-design.md) | A failed or timed-out token is refused at `ce_present` (`CE_ERR_READY_FAILED` / `_TIMEOUT`) or, if it failed after submit, reported as `CE_EVENT_DROPPED`. Whether the core uses `Dropped` or a new variant is "to confirm". | design |
| [imx95-board-check-design.md](imx95-board-check-design.md) F3 | F3a needs an errored fence; it says the atomic helpers "may still run the commit", in which case frame B is shown, and that outcome is a FAIL against the design. BLOCKED if no source can signal an error. Its open point 8 asks whether a source can. | inferred (kernel outcome); design |
| [igt-kms-fence-tests.md](igt-kms-fence-tests.md) §5, mirror 21 | IGT has no errored-fence subtest; the expected outcome "is unknown and must be recorded, not assumed". `sw_sync` cannot give such a fence. | read from source (absence in IGT); outcome unknown |
| [test-matrix.md](test-matrix.md) | Rows for §3.1 timeout/error, §3.2 failure, §5 device gone, §6 errored entry: errored fence "unknown" on vkms. | planned (test plan, not a result) |
| [vc4-source.md](vc4-source.md) | not covered | not covered |
| [property-presence.md](property-presence.md) | not covered | not covered |

## 3. Agreement and differences

Agree (read from source in the notes):

- The fence is waited for in the DRM core's atomic helper, not in the driver
  ([imx8mp-lcdif-source.md](imx8mp-lcdif-source.md), [imx95-dpu-source.md](imx95-dpu-source.md)).
  No note found a driver reading the fence's error status. The i.MX95 note
  says its driver never reads `plane_state->fence`; the LCDIF note says the
  wait is the core's.
- None of the notes found a place where the kernel decides, by itself, not to
  show a frame because its fence errored (LCDIF: "not found in the files
  read"; i.MX95 and vc4: silent). That the commit therefore proceeds is
  inferred, not read.
- The design wants refusal or non-display ([sync-fences §3.2](../sync-fences.md),
  [syncobj-vs-syncfile.md](syncobj-vs-syncfile.md), [imx95-board-check-design.md](imx95-board-check-design.md)).

Differ or silent:

- **What the wait returns for an errored fence.** The LCDIF note says only the
  wait result is checked, not the fence's error status, and leaves the outcome
  open. The vkms note says the wait returns the fence error and a blocking
  commit would fail. These are two readings of the same helper. Neither note
  has both statements traced to code. **Open, inferred**: they may be
  compatible (wait result versus fence status) or one may be wrong.
- **Blocking versus nonblocking.** The wait runs in the ioctl for blocking
  commits and in the worker for nonblocking ones ([imx95-dpu-source.md](imx95-dpu-source.md),
  [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md), both read from source). No
  note says what the caller sees in the nonblocking case (inferred: the ioctl
  has returned already, so an error could only show in the flip event, the
  out-fence status, or not at all).
- **Out-fence of a commit that waited on an errored fence**: not covered by
  any note.
- **vc4, property-presence, and the other driver notes**: silent.
- **Implicit fences** (merged into the same `state->fence` per
  [imx95-dpu-source.md](imx95-dpu-source.md)): not covered; whether an error
  from a producer's write fence is treated like an explicit one is unknown.

## 4. Open points (all inferred)

For `drm-core-source.md` (not yet in this tree; written by another item):

1. What `drm_atomic_helper_wait_for_fences` returns and does for a fence with
   an error status, and who sees it (ioctl return, ignored, logged).
2. Whether any core step after the wait (`commit_tail`, `commit_planes`,
   `cleanup_planes`) tests the fence error before programming hardware.
3. Blocking versus nonblocking: where, if anywhere, the error reaches user
   space.
4. The out-fence and flip event of such a commit.
5. Whether implicit (dma_resv) fences are treated like explicit ones.
6. How to resolve the LCDIF/vkms difference in section 3 by tracing both
   statements to code.

For the engine policy (drop versus refusal):

1. Before submit, the readiness token already gives a refusal (a failed token
   is refused until the buffer is written again, per `readiness.rs` in
   `crates/composition-core/src`, read from source). After a waiting backend
   holds the submission, it is reported as `DisplayEvent::Dropped` (same file).
   Inferred: an errored acquire fence seen by the backend before commit maps to
   the refusal; one seen only after commit could only be a drop.
2. Inferred: since the kernel may not refuse the frame itself (section 3), the
   backend cannot rely on the commit failing; it would have to inspect the
   fence status itself before commit. Whether that is possible without a wait
   is not covered by any note.
3. Whether the previous frame stays shown and its buffer is held when the
   kernel shows the errored frame anyway: unknown.
4. Whether `Dropped` and the refusal error carry the cause apart from a plain
   timeout: [ffi-abi-design.md](ffi-abi-design.md) leaves it "to confirm".
