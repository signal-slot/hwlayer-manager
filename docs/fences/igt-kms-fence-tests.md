# IGT KMS fence tests to mirror in the vkms test

Status: research note. It changes no code and no IGT test was run. Every claim
tagged **read from source** cites a file and line of the IGT tag below. Nothing
here is a hardware claim: the proposed mirrors run on the host (recorded
topologies) or in the vkms VM only. M1 to M3 are not claimed.

## 1. What was read

- Repository `https://gitlab.freedesktop.org/drm/igt-gpu-tools.git`, tag
  `v2.6`, commit `916c79cfb7675ca01607dcd821f8c49d4f633a6f` (annotated tag
  object `989cb8b9f334b3681b46f16ff7d49de179515c50`). **read from source**
- Files: `tests/kms_atomic.c`, `tests/kms_atomic_transition.c`,
  `tests/kms_explicit_fence.c`, `tests/kms_cursor_legacy.c`,
  `tests/kms_flip.c`, `lib/igt_kms.c`, `lib/sw_sync.c`.
- `tests/kms_cursor_legacy.c`: no `fence`, `sw_sync`, `IN_FENCE_FD` or
  `OUT_FENCE_PTR` anywhere. Not relevant. **read from source**
- `tests/kms_flip.c`: "fences" there are i915 GEM fence registers
  (`emit_fence_stress`, line 417). Not relevant. **read from source**
- `tests/kms_writeback.c` uses the connector's `WRITEBACK_OUT_FENCE_PTR`
  (`lib/igt_kms.c:760`); out of scope here (see `examples/writeback.rs`).
- IGT asserts what the kernel returns. It does not name kernel functions, so
  "expected answer" below is the value the test requires, not an independent
  reading of the kernel (that belongs to the `docs/fences/*-source.md` notes).

## 2. Fence helpers (all **read from source**)

| Helper | Where | Behaviour |
|---|---|---|
| `sw_sync_timeline_create()` | `lib/sw_sync.c:89` | Opens `/dev/sw_sync` (or the debugfs `sync/sw_sync`, `kernel_sw_sync_path`, line 60); one fd is one timeline. |
| `sw_sync_timeline_create_fence(tl, seqno)` | `lib/sw_sync.c:113`, ioctl `INT_SYNC_IOC_CREATE_FENCE` (line 58) | `sync_file` fd that signals when the timeline reaches `seqno`. |
| `sw_sync_timeline_inc(tl, n)` | `lib/sw_sync.c:136`, ioctl `INT_SYNC_IOC_INC` (line 59) | Advances the timeline; fences with `seqno <= value` signal. |
| `igt_require_sw_sync()` | `lib/sw_sync.c:263` | Skips the test when the kernel lacks sw_sync. |
| `sync_fence_status(fd)` | `lib/sw_sync.c:239` | `SYNC_IOC_FILE_INFO`; returns `info.status` (tests compare with `0` = unsignalled, `1` = signalled) or `-errno` if the ioctl fails. |
| `sync_fence_wait(fd, ms)` | `lib/sw_sync.c:151` | `poll(POLLIN)`: `0` signalled, `-ETIME` timeout, `-EINVAL` on `POLLERR`/`POLLNVAL`. |
| `igt_plane_set_fence_fd(plane, fd)` | `lib/igt_kms.c:5659` | Closes the old value and **dup()s** `fd` into `IN_FENCE_FD`; `-1` clears. After each atomic commit the helper closes and resets it to `-1` (`igt_kms.c:4903-4908`). |
| `igt_crtc_request_out_fence(crtc)` | `lib/igt_kms.c:5832` | Sets `OUT_FENCE_PTR` to `&crtc->out_fence_fd`. |
| post-commit check | `lib/igt_kms.c:4879-4882` | If `OUT_FENCE_PTR` was set, asserts `out_fence_fd >= 0`, then zeroes the pointer (per commit). |
| plane state compare | `tests/kms_atomic.c:145`, `lib/igt_kms.c:3861-3872` | `IN_FENCE_FD` is excluded from "state unchanged after a failed commit". |

## 3. Subtests using IN_FENCE_FD or OUT_FENCE_PTR (all **read from source**)

Subtests registered with `igt_subtest_with_dynamic` run one dynamic subtest
per pipe and output (`pipe-<crtc>-<output>`).

### 3.1 `kms_atomic`

**`plane-invalid-params-fence`** (`tests/kms_atomic.c:1662`, body
`plane_invalid_params_fence`, line 842). Needs sw_sync, one timeline.

- A, "invalid fence fd" (line 851): `IN_FENCE_FD` = the DRM fd itself (valid
  fd, not a `sync_file`). Commit must fail **`EINVAL`** and the plane state
  must be unchanged (`plane_commit_atomic_err`, line 205, asserts
  `-err == igt_display_try_commit2(...)`).
- B, "valid fence_fd but invalid CRTC" (lines 854-858): an unsignalled sw_sync
  fence at seqno 1, plane `CRTC_ID = ~0`. Commit must fail **`EINVAL`**; the
  error does not depend on the fence state.
- C (lines 861-864): timeline incremented (fence signalled), `CRTC_ID`
  restored: the commit must **succeed**.
- "Fence on a disabled plane": there is no subtest of that kind in the files
  read. Step B (fence with an invalid CRTC) is the nearest case. A fence on a
  plane that is being disabled is **not covered** by IGT v2.6 here.

**`crtc-invalid-params-fence`** (`tests/kms_atomic.c:1702`, body
`crtc_invalid_params_fence`, line 928). Needs sw_sync, one timeline.

- Bad `OUT_FENCE_PTR` (lines 939-967): pointer into an anonymous mapping that
  is `PROT_READ`, then `PROT_EXEC`, then `PROT_NONE`. Each commit must fail
  **`EFAULT`** (the kernel cannot store the fd).
- Unsignalled in-fence on the primary plane (line 970) plus `CRTC.ACTIVE = 0`
  without `ALLOW_MODESET` (line 973), a "not allowed prop on CRTC": commit
  with flags `0` must fail **`EINVAL`**; with the out-fence requested and
  `DRM_MODE_PAGE_FLIP_EVENT`, **`EINVAL`** again (lines 980-990).
- After `ACTIVE = 1`, `TEST_ONLY` must return `0`. Then `MODE_ID` set to an FB
  id (invalid prop) with the out-fence requested: flags `0` and
  `PAGE_FLIP_EVENT` must each fail **`EINVAL`**.
- "Successful TEST_ONLY with fences set" (line 1020 on): `MODE_ID` restored,
  in-fence and out-fence both set, `TEST_ONLY` must return `0` and afterwards
  `crtc->out_fence_fd == -1`: a TEST_ONLY commit returns **no** out-fence.
- Reset (lines 1026-1031): fences cleared, commit succeeds.
- Last case (lines 1033-1037): out-fence requested, **no** `PAGE_FLIP_EVENT`;
  the commit must succeed and `out_fence_fd != -1`: an out-fence works
  without a flip event.
- Fence source: sw_sync for the in-fence. The out-fence is never waited on.

### 3.2 `kms_atomic_transition` fencing variants

Table at `tests/kms_atomic_transition.c:1196-1240`, run through
`run_transition_test` (line 564). Fencing variants:
`plane-all-transition-fencing` (blocking),
`plane-all-transition-nonblocking-fencing`,
`plane-use-after-nonblocking-unbind-fencing` (non-blocking),
`plane-all-modeset-transition-fencing`,
`plane-all-modeset-transition-fencing-internal-panels` (blocking,
`ALLOW_MODESET`), `modeset-transition-fencing` (line 1234) and
`modeset-transition-nonblocking-fencing`.

What a fencing variant does:

- `prepare_fencing` (line 480): `igt_require_sw_sync()` and one sw_sync
  timeline per plane of the CRTC. With fencing the flags omit
  `DRM_MODE_PAGE_FLIP_EVENT`; without fencing they carry it (line 580).
- `atomic_commit` (line 517): when fencing, request the out-fence before every
  commit. A `TEST_ONLY | ALLOW_MODESET` probe also requests it (line 626) and
  only asserts that the failure is not an atomic-check failure.
- In-fences: `configure_fencing` (line 188, called from `wm_setup_plane`,
  line 257) makes a fence at the plane's next seqno, sets it as
  `IN_FENCE_FD`, closes the local fd and starts `fence_inc_thread` (line 177),
  which sleeps 5 ms and increments the timeline. Each in-fence is therefore
  **unsignalled when committed and signalled about 5 ms later by another
  thread**: a producer that finishes late.
- `wait_for_transition` (line 536). With fencing and a blocking commit it
  asserts `fd_completed(out_fence)` (a zero-timeout `poll` returning `> 0`,
  line 543): the out-fence is **already signalled when a blocking commit
  returns**. In all fenced cases it then asserts
  `sync_fence_wait(out_fence, 30000) == 0` (line 545).
- `plane-use-after-nonblocking-unbind-fencing` (`TRANSITION_AFTER_FREE`,
  lines 653-683): a non-blocking fenced commit disables planes and its
  out-fence fd is saved (line 665); a second commit using the same planes is
  made, and afterwards the saved out-fence must be signalled
  (`fd_completed`, line 679): a later commit on the same plane is ordered
  behind the earlier fenced commit.
- Modeset variants request the out-fence per CRTC of a multi-output commit
  (line 1011).
- Errno expectations: only "commit returns 0"; no `EINVAL` case here.

### 3.3 `kms_explicit_fence` (new in v2.6; the closest to SoW §7)

Subtest **`multiplane-atomic-fence-wait`** (`tests/kms_explicit_fence.c:405`,
body line 212).

- Setup: primary plus two overlay planes, three timelines, one fence each at
  seqno 1. `should_signal = { true, true, false }` (line 219): planes 0 and 1
  are signalled and `sync_fence_status == 1` is asserted; plane 2 stays
  unsignalled and `sync_fence_status == 0` is asserted (lines 267-275).
  `IN_FENCE_FD` on all three, overlay FBs swapped so the CRC shows a scanout
  change, `OUT_FENCE_PTR` requested.
- `DRM_MODE_ATOMIC_NONBLOCK` commit must return `0` (line 305).
- While plane 2's fence is pending: `sync_fence_status(out_fence) != 1`
  (line 315, message "driver did not wait for all IN_FENCEs"); after
  `igt_wait_for_vblank_count(crtc, 2)` the out-fence is still not signalled
  (line 327); the pipe CRC equals the one taken before the commit (line 334).
- Then plane 2's timeline is incremented: `sync_fence_wait(fence, 2000) == 0`,
  then `sync_fence_wait(out_fence, 2000) == 0` and
  `sync_fence_status(out_fence) == 1` (lines 342-350); the final CRC equals a
  reference taken from an unfenced commit of the same layout.
- An exit handler (`signal_pending_fences`) increments any timeline still
  holding an unsignalled fence so a failed assertion does not leave the
  kernel blocked.
- It is the only IGT v2.6 test of "nothing is shown until **all** in-fences
  signal, and the out-fence tracks the real update". It reads CRCs; a vkms
  mirror can use the flip event, the out-fence and a readback instead.

## 4. Summary

| IGT subtest | In-fence | Out-fence | Source | Asserted answer |
|---|---|---|---|---|
| `kms_atomic` subtest `plane-invalid-params-fence` A | DRM fd, not a sync_file | no | n/a | `EINVAL` |
| same, B | unsignalled, plane `CRTC_ID=~0` | no | sw_sync | `EINVAL` |
| same, C | signalled | no | sw_sync | commit `0` |
| `kms_atomic` subtest `crtc-invalid-params-fence`, bad pointer (3 mappings) | no | non-writable pointer | mmap | `EFAULT` |
| same, `ACTIVE=0` without modeset; bad `MODE_ID` | unsignalled (first) | with and without flip event | sw_sync | `EINVAL` |
| same, TEST_ONLY with both fences | yes | yes | sw_sync | `0`, `out_fence_fd == -1` |
| same, out-fence without flip event | no | yes | n/a | `0`, `out_fence_fd != -1` |
| `kms_atomic_transition@*-fencing` | unsignalled, signalled after 5 ms | yes | sw_sync + thread | `0`; blocking: out-fence already signalled; signals within 30 s |
| `...@plane-use-after-nonblocking-unbind-fencing` | same | yes, saved | sw_sync + thread | earlier out-fence signalled once the dependent commit returns |
| `kms_explicit_fence` subtest `multiplane-atomic-fence-wait` | 2 signalled, 1 unsignalled | yes | sw_sync | non-blocking commit `0`; out-fence status `0` and display unchanged while any in-fence pends; `1` after |

## 5. Where the task text and the source differ

- **"-1 for an unsignalled fence"**: not in the source. `sync_fence_status`
  gives `0` for unsignalled and `1` for signalled; a negative value is
  `-errno` of the ioctl (`lib/sw_sync.c:239`). The `-1` that does occur is
  `out_fence_fd == -1` ("no out-fence returned": TEST_ONLY or not requested)
  and `IN_FENCE_FD = -1` ("no fence").
- **"EINVAL for an out-fence pointer without a CRTC"**: not a test. IGT
  asserts `EFAULT` for a bad pointer and `EINVAL` for a valid pointer on an
  otherwise invalid commit. The "no CRTC" case is the plane test, step B.
- **Fence on a disabled plane**: no such subtest (section 3.1).
- **A fence that signals with an error, a fence that never signals, a fence
  on a plane with no FB**: none in IGT. SoW §7 needs them, so they are
  engine-owned tests, not IGT ports (mirror 21).

## 6. Proposed mirrors

Targets: `crates/composition-drm/tests/fence_recorded.rs` (host, recorded
topologies under `crates/composition-drm/tests/data`, no kernel) and
`crates/composition-drm/tests/vkms_fence.rs` (`#[ignore]`, run in the VM by
`scripts/vkms-vm-test.sh`). Both belong to item `drm-fence`; this note only
proposes names. Whether the VM kernel has `CONFIG_SW_SYNC` is not established
here; if it lacks it the vkms tests skip with a message, like
`igt_require_sw_sync`.

SoW §7 mapping: **U** no scanout of an unready buffer; **S** submitted;
**L** latched; **R** released.

### 6.1 `fence_recorded.rs` (host; only what the backend decides itself)

1. `fence_without_property_is_rejected`: on a recorded plane without
   `IN_FENCE_FD`, a frame with a fence is refused by `check` (`Rejected`),
   never ignored. IGT analogue: none. **U**.
2. `in_fence_fd_set_only_on_fenced_planes`: with the property present, the
   request carries `IN_FENCE_FD` for exactly the planes whose buffer has a
   fence. IGT: `igt_plane_set_fence_fd` per plane, `kms_explicit_fence`.
   **U**.
3. `unfenced_frame_request_unchanged`: no fence means no `IN_FENCE_FD` and no
   `OUT_FENCE_PTR`; the request equals today's. IGT: unfenced halves of
   `kms_atomic_transition`. Plan compatibility rule.
4. `out_fence_requested_only_where_crtc_lists_it`: `OUT_FENCE_PTR` appears
   only when the recorded CRTC lists it; otherwise no request and no error.
   IGT: `igt_crtc_request_out_fence`. **L**, **R**.
5. `test_only_uses_duplicate_of_fence_fd`: the `TEST_ONLY` check uses a
   duplicate and the real commit still has the fd (sync-fences §3.2). IGT:
   `igt_plane_set_fence_fd` dup()s (`igt_kms.c:5659`). **U**.
6. `test_only_request_expects_no_out_fence`: a `TEST_ONLY` request does not
   treat a missing out-fence as an error. IGT: `crtc-invalid-params-fence`,
   TEST_ONLY case. **S**.
7. `invalid_fence_fd_refused_before_ioctl`: `-1` or a closed fd given as a
   fence is refused as a backend error and never reaches the kernel. IGT:
   `plane-invalid-params-fence` A, decided in the backend. **U**.
8. `out_fence_slot_is_owned_writable_memory`: the `OUT_FENCE_PTR` value is the
   address of a live backend-owned slot for the whole ioctl. IGT: the `EFAULT`
   cases. **L**, **R**.
9. Run 1 to 4 on each recorded topology (`bcm2711`, `bcm2712`, `rk3588`) so
   per-SoC presence differences are covered. Expected presence comes from
   `docs/fences/property-presence.md` (item `fence-presence`).

### 6.2 `vkms_fence.rs` (`#[ignore]`, vkms VM)

Where vkms may answer differently from IGT's assertion, the test records the
observed answer in a comment instead of assuming IGT's.

10. `vkms_in_fence_not_a_sync_file_einval`: `IN_FENCE_FD` = DRM fd; `EINVAL`;
    previous frame still current. IGT: `plane-invalid-params-fence` A. **U**.
11. `vkms_in_fence_with_bad_crtc_einval`: unsignalled fence plus
    `CRTC_ID=~0`; `EINVAL`. IGT: B. **U**.
12. `vkms_in_fence_signalled_commits_ok`: fence signalled before the commit;
    commit succeeds, flip event arrives. IGT: C. **S**, **L**.
13. `vkms_in_fence_pending_defers_latch`: `NONBLOCK`, unsignalled fence,
    out-fence requested: commit returns `0` at once; no flip event and no
    out-fence signal while pending; previous frame stays on screen (readback).
    After the signal both arrive. IGT: `multiplane-atomic-fence-wait`,
    `plane-all-transition-nonblocking-fencing`. **U**, **S**, **L**. Answers
    sync-fences §7 question 2 for vkms only.
14. `vkms_in_fence_late_signal_blocking_commit`: blocking commit, fence
    signalled by another thread about 5 ms later; commit returns in bounded
    time and the out-fence is signalled on return. IGT:
    `plane-all-transition-fencing` (line 543). **L**.
15. `vkms_two_planes_one_pending_blocks_all`: one signalled and one
    unsignalled fence on two planes; nothing latches until the second
    signals. IGT: `multiplane-atomic-fence-wait`. **U**. Skip if vkms lacks a
    second plane.
16. `vkms_out_fence_without_flip_event`: out-fence requested without
    `PAGE_FLIP_EVENT`; commit succeeds; a valid fd is returned and signals.
    IGT: `crtc-invalid-params-fence`, last case. **L**, **R**.
17. `vkms_out_fence_test_only_returns_no_fd`: `TEST_ONLY` with an out-fence
    slot; result `0`, slot stays `-1`. IGT: same test. **S**.
18. `vkms_in_fence_on_inactive_crtc_einval`: unsignalled fence, `ACTIVE=0`
    without modeset; `EINVAL`, with and without out-fence and flip event.
    IGT: `crtc-invalid-params-fence`. **U**.
19. `vkms_out_fence_bad_pointer_efault`: non-writable `OUT_FENCE_PTR`;
    `EFAULT`. Needs a raw ioctl helper in the test because the backend owns
    the slot (mirror 8); lowest priority. IGT: same test. **L**, **R**.
20. `vkms_later_commit_ordered_after_fenced_commit`: after a non-blocking
    commit with a pending in-fence disables a plane, a second commit using
    that plane completes only after the first commit's out-fence signals;
    the first frame's buffer is not released before its replacement latched.
    IGT: `plane-use-after-nonblocking-unbind-fencing`. **U**, **R**.
21. `vkms_in_fence_error_status`: not in IGT. A fence that signals with an
    error needs a producer sw_sync cannot give; see
    `docs/fences/vkms-fence-sources.md` if it exists when this lands. Record
    the kernel's answer (commit result, flip event, out-fence status `< 0`).
    The expected outcome is unknown and must be recorded, not assumed; engine
    policy is in `docs/fences/timeout-policy.md`. **U**.

### 6.3 Not to mirror

- Modeset and internal-panel variants of `kms_atomic_transition`: they test
  driver modeset paths, not fence semantics.
- The plane-combination loops: the planner tests cover combinations; case 15
  is enough for fences.
- The CRC readout of `kms_explicit_fence`: use the flip event, out-fence
  status and readback unless vkms CRC is available in the VM.

## 7. Caveats

- Read from tag `v2.6` only; later IGT may add cases (`kms_explicit_fence`
  is already new in that tag).
- sw_sync availability in the vkms VM kernel is not established.
- This note contains no vkms or board result. M1 to M3 are not claimed.
