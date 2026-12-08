# IGT kms fence subtests to mirror in the vkms test

Host/vkms scope only. Nothing here is a hardware or M1 to M3 claim. Nothing
was run or built. Facts are tagged `read from source (IGT v2.6)`; the rest is
`inferred`.

## 1. Source and tag

- Tag: IGT `v2.6` on gitlab.freedesktop.org/drm/igt-gpu-tools, the tag the
  existing docs/fences notes already cite. That it is the newest tag is
  `inferred`; it was not re-listed.
- Files: `tests/kms_atomic.c` (1771 lines) and `tests/kms_atomic_transition.c`
  (1355 lines), from an earlier raw fetch of that tag. Both files
  were fetched again as raw files from the tag (HTTP 200, same line counts)
  and not kept in the tree. That fetch was used to re-check the subtest
  names and the `fencing` tables only; row details (errnos, fence
  sources) are carried from the earlier full read. No other IGT file was
  read.
- Every fence subtest in both files needs `sw_sync` (`igt_require_sw_sync()`
  or the `sw_sync.h` timeline helpers). read from source (IGT v2.6)

## 2. Subtests that set IN_FENCE_FD or OUT_FENCE_PTR

Dynamic subtests run once per CRTC/output pair (`pipe-<crtc>-<output>`).

### kms_atomic.c

| Subtest | What it commits | Expected result / errno | How the fence is produced |
| --- | --- | --- | --- |
| `plane-invalid-params-fence` | Primary plane: (a) `IN_FENCE_FD` set to the DRM device fd; (b) valid fence with `CRTC_ID = ~0`; (c) valid fence with the right CRTC | (a) `EINVAL`; (b) `EINVAL`; (c) succeeds | sw_sync timeline, fence at seqno 1; the timeline is incremented before commit (c). (a) uses the DRM fd, not a sync_file |
| `crtc-invalid-params-fence` | Primary plane + CRTC: `OUT_FENCE_PTR` pointing at three bad mappings (PROT_READ, PROT_EXEC, PROT_NONE); in-fence plus `ACTIVE=0`, with and without `OUT_FENCE_PTR` and `PAGE_FLIP_EVENT`; in-fence plus invalid `MODE_ID`; `TEST_ONLY` with both fences; then a real commit with only `OUT_FENCE_PTR` | bad pointers: `EFAULT`; `ACTIVE=0` with fences/flip event: `EINVAL`; invalid `MODE_ID`: `EINVAL`; `TEST_ONLY` with fences succeeds and leaves `out_fence_fd == -1`; the final commit succeeds and `out_fence_fd != -1` (no page-flip event needed) | In-fence: sw_sync timeline, fence at seqno 1, never signalled before the in-fence commits are issued. Out-fence: kernel writes it through `OUT_FENCE_PTR` |

### kms_atomic_transition.c

The `fencing` flag in the `transition_tests[]` and `modeset_tests[]` tables
adds fences to a transition; non-fencing siblings are left out.

| Subtest | What it commits | Expected result / errno | How the fence is produced |
| --- | --- | --- | --- |
| `plane-all-transition-fencing` | Plane-combination transitions (`TRANSITION_PLANES`), blocking | Commits succeed; out-fence is already signalled after the blocking commit (`fd_completed`), then `sync_fence_wait` 30 s returns 0 | In-fence per plane from a sw_sync timeline, signalled by a thread after `usleep(5000)`; out-fence via `OUT_FENCE_PTR` |
| `plane-all-transition-nonblocking-fencing` | Same, nonblocking | Succeeds; out-fence waited on up to 30 s; no completed-on-return check | Same |
| `plane-use-after-nonblocking-unbind-fencing` | `TRANSITION_AFTER_FREE`, nonblocking; checks a commit on a just-disabled plane completes first | Succeeds; out-fence signalled when waited (30 s) | Same |
| `plane-all-modeset-transition-fencing` | `TRANSITION_MODESET` with fences | Succeeds; blocking check on out-fence | Same |
| `plane-all-modeset-transition-fencing-internal-panels` | `TRANSITION_MODESET_FAST` with fences | Same | Same |
| `modeset-transition-fencing` | CRTC-enable combinations (`run_modeset_tests`), blocking, out-fence requested per CRTC | Succeeds; out-fence signalled on return, closed after check | Out-fence only via `OUT_FENCE_PTR`; this path sets no in-fence in the code read |
| `modeset-transition-nonblocking-fencing` | Same, nonblocking | Succeeds; out-fence waited on | Same |

The kms_atomic_transition rows assert success only; none expects an errno.
read from source (IGT v2.6). The modeset-transition rows set no in-fence in
the lines read (`igt_crtc_request_out_fence` only). I read the `fencing`
branches around lines 188 to 260, 480 to 560 and 1005 to 1015 and the
tables; I did not trace every call path, so "no in-fence" is `inferred`.

## 3. Coverage by our vkms test

Our tests are `a_descriptor_that_is_not_a_sync_file_is_refused_as_a_platform_error`,
`a_frame_with_a_signalled_in_fence_is_presented` and
`engine_presents_a_buffer_pending_on_an_imported_in_fence` in
`crates/composition-drm/tests/vkms_fence.rs` (read locally). The third commits
a buffer handed over with a signalled imported fence and refuses an unknown
token; for the IGT rows below it adds nothing beyond the signalled case. The file header
says it avoids `sw_sync`. Coverage judgements below are `inferred`.

| IGT subtest | Verdict |
| --- | --- |
| `plane-invalid-params-fence` | Part (a), a non-sync_file fd gives `EINVAL`: covered by the not-a-sync-file test. Part (b), valid fence with bad `CRTC_ID`: could mirror only with a fence source; the engine does not expose a bad CRTC id. Part (c), a signalled fence commits: covered by the signalled-syncobj test. The IGT fence source is sw_sync; ours is a syncobj export |
| `crtc-invalid-params-fence` | Not covered. The `EFAULT` bad-pointer cases cannot be mirrored: the backend owns the `OUT_FENCE_PTR` cell (`OutFenceSlot`) and never passes a caller pointer. The other part is covered on host: `TEST_ONLY` never carries `OUT_FENCE_PTR` (`fence_test_only.rs`: `a_test_only_request_never_requests_out_fence_ptr`) and a real commit requests it (`fence_out_request.rs`). The `ACTIVE=0` and invalid `MODE_ID` rows are outside the engine API |
| `plane-all-transition-fencing`, `-nonblocking-fencing`, `plane-use-after-nonblocking-unbind-fencing`, `plane-all-modeset-transition-fencing`, `-internal-panels` | Cannot: they need sw_sync to hold a fence unsignalled and signal it after a delay, and the first four need several planes. Not covered |
| `modeset-transition-fencing`, `modeset-transition-nonblocking-fencing` | Could mirror the out-fence part: commit a modeset and check the out-fence signals. The safe owner of the out-fence fd exists: `composition_fd::OutFenceSlot` (`crates/composition-fd/src/lib.rs:45`) holds the cell the kernel writes, and `OutFences` (`crates/composition-drm/src/outfence.rs`) takes the descriptor into an `OwnedFd`; the caller reads it with `DrmBackend::out_fence` or `take_out_fence` (`outfence.rs:202`, `:209`). No `unsafe` is needed in `composition-drm` for this. On a real commit the out-fence is requested wherever the CRTC lists `OUT_FENCE_PTR` and never on a test-only check (`outfence.rs:133-140`); `require_out_fence` only adds a `Rejected` refusal when the property is missing (`outfence.rs:127-130`, `:196`); the backend keeps at most one out-fence per output (`outfence.rs:21-26`). Tag: host. No hardware claim |

No row needs debugfs in the code read. inferred

## 4. Recommended subtests to mirror

All inferred.

1. `plane-invalid-params-fence` (a) and (c): already covered; keep as the
   reference for what the two existing tests mirror.
2. `crtc-invalid-params-fence`, last two steps: `TEST_ONLY` with fences
   returns no out-fence, and a plain commit with `OUT_FENCE_PTR` returns one
   without a flip event.
3. `modeset-transition-fencing`: out-fence on a modeset commit is signalled
   when a blocking commit returns.
4. `plane-all-transition-nonblocking-fencing`: wait up to 30 s on the
   out-fence of a nonblocking commit with an in-fence held back, if a
   sw_sync-free hold-back source exists in the VM.
