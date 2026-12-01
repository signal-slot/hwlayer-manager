# DRM core atomic uapi: IN_FENCE_FD and OUT_FENCE_PTR

How the Linux DRM core parses and validates the two atomic fence properties,
read from **one** kernel file: `drivers/gpu/drm/drm_atomic_uapi.c`. No other
kernel file was read, so everything that happens after this file hands over
(`drm_atomic_helper_wait_for_fences`, driver code, `drm_crtc_create_fence`,
`sync_file_get_fence`, `sync_file_create`) is marked *not read*.

This is a source reading only. Nothing here was run on a device, on vkms or on
the host, and no row is a hardware claim (M1 to M3 are not claimed). The
design is in [`../sync-fences.md`](../sync-fences.md); the failures the merged
code can produce are in [`error-catalogue.md`](error-catalogue.md).

## Source read

- File: `drivers/gpu/drm/drm_atomic_uapi.c`, 47241 bytes, from a Linux checkout
  in the dependency cache whose directory is named `linux-v6.18`.
- Version tag used below: **v6.18**. Caveat: the checkout has no readable git
  history or tags, so v6.18 comes from the directory name and was not
  confirmed against a tag or commit. Line numbers are those of this copy; a
  different 6.x point release may differ by a few lines.
- `docs/fences/drm-core-source.md` does not exist on this tip, so nothing is
  linked to it and nothing is left out because it is covered there. When it
  lands, reconcile the two.
- Tags: `read from source (v6.18)` and `inferred`. Line numbers are of
  `drm_atomic_uapi.c`.

## 1. IN_FENCE_FD on a plane

Handled in `drm_atomic_plane_set_property` (line 472), branch at line 488.
Read from source (v6.18):

1. If `state->fence` is already set, return `-EINVAL` (lines 489-490). A
   second `IN_FENCE_FD` for the same plane in one request is an error even if
   the first was a valid fd.
2. If the value, as signed 64-bit (`U642I64(val)`), is `-1`, return 0 and set
   nothing (lines 492-493). No fence, no wait, and the property is accepted.
3. Otherwise `state->fence = sync_file_get_fence(val)` (line 495). If that
   returns `NULL`, return `-EINVAL` (lines 496-497). A bad fd, a closed fd and
   an fd that is not a sync_file all end here as `EINVAL`. The file does not
   return `EBADF`. Why `sync_file_get_fence` returns `NULL` is in `sync_file.c`:
   *not read*.

Other facts, read from source (v6.18):

- The value is passed to `sync_file_get_fence` as is; the only special value is
  `-1`. Another negative number is not special-cased in this file.
- Readback: `drm_atomic_plane_get_property` returns `-1` for `IN_FENCE_FD`
  (lines 593-594). The property never reports a stored fence.
- The fence is kept in `drm_plane_state.fence`. Who waits on it is outside
  this file (the DOC comment at lines 1149-1153 says drivers take it from
  `drm_plane_state.fence`; the wait itself is *not read*).
- `TEST_ONLY`: the plane property handler does not look at the flags, so a
  `TEST_ONLY` commit parses the fd the same way, and a bad fd fails the
  commit with `EINVAL` there too. The DOC comment says that a `TEST_ONLY`
  request "will only check if the Sync File is a valid one" (lines
  1146-1147). Read from source (v6.18): the parse is the check. Whether the
  fence reference is released afterwards is in `drm_atomic_state_clear`,
  *not read*.
- Which planes have the property is decided where it is created, not here
  (*not read*); the recorded topologies in `crates/composition-drm/tests/data`
  are the evidence for that in this repository.

## 2. OUT_FENCE_PTR on a CRTC

### Parsing the property

`drm_atomic_crtc_set_property` (line 367), branch at line 410. Read from
source (v6.18):

1. `fence_ptr = u64_to_user_ptr(val)` (line 411): the value is the address of
   an `s32` in the caller's memory, not a fd.
2. A NULL pointer (value 0) returns 0 and requests no fence (lines 413-414).
   The property is accepted and ignored.
3. `put_user(-1, fence_ptr)`; a fault returns `-EFAULT` (lines 416-417). So
   the pointer is written with `-1` immediately while the properties are being
   parsed, before any check of the rest of the request. An unwritable pointer
   fails the whole ioctl with `EFAULT`, and the properties that follow in the
   same request are not parsed.
4. `set_out_fence_for_crtc` (line 321) stores the pointer in
   `state->crtcs[index].out_fence_ptr` (line 324). It overwrites an earlier
   pointer for the same CRTC; there is no duplicate check (unlike
   `IN_FENCE_FD`).
5. Readback: `drm_atomic_crtc_get_property` returns 0 (lines 455-456).

The same pattern exists for the writeback connector property
(`set_out_fence_for_connector`, lines 338-353, and the branch at lines
772-776): a NULL pointer is accepted and ignored, `put_user(-1)` failure is
`-EFAULT`. This file does not require the CRTC to be active or the plane to
have a framebuffer for the property to be accepted. Writeback connectors are
out of scope for the engine's display path; they are mentioned for the shared
code path only.

### Creating and installing the fd: `prepare_signaling`, `setup_out_fence`

`prepare_signaling` (line 1197) runs after all properties are parsed (call at
line 1529). Read from source (v6.18):

- With `DRM_MODE_ATOMIC_TEST_ONLY` it returns 0 at once (lines 1210-1211). No
  fence, no event, no fd is created.
- For each CRTC in the new state, `get_out_fence_for_crtc` (line 327) returns
  the stored pointer and clears it (lines 332-333).
- If `DRM_MODE_PAGE_FLIP_EVENT` is set or a pointer was given, a
  `drm_pending_vblank_event` is allocated (`create_vblank_event`, line 1221);
  failure is `-ENOMEM` (lines 1222-1223). So an out-fence request creates the
  same event object the page-flip event uses. The DOC comment says the same
  (lines 1168-1171).
- If a pointer was given: grow the `fence_state` array (`krealloc`, `-ENOMEM`
  on failure), `drm_crtc_create_fence(crtc)` (`-ENOMEM` if it returns NULL;
  the function is *not read*), then `setup_out_fence` (line 1180).
- `setup_out_fence`: `get_unused_fd_flags(O_CLOEXEC)`; its error is returned as
  is (for instance `-EMFILE`; the exact errno is in `fs/file.c`, *not read*).
  Then `put_user(fd, out_fence_ptr)`; a fault returns `-EFAULT` (lines
  1187-1188). Then `sync_file_create(fence)`; NULL is `-ENOMEM` (lines
  1190-1192). On any error here the caller does `dma_fence_put(fence)` and
  returns (lines 1261-1265).
- The fd number is written into user memory **here**, but the fd is **not
  installed** yet: it is only reserved. `fd_install` is in
  `complete_signaling` (line 1334).
- The fence is attached to the event: `crtc_state->event->base.fence = fence`
  (line 1267). That ties the out-fence to the same event that signals the
  page-flip completion; when and how it signals is in the helpers (*not read*;
  the second split of the plan covers `drm_atomic_helper.c`).
- After the CRTC loop, `-EINVAL` if `DRM_MODE_PAGE_FLIP_EVENT` was requested
  and no CRTC was in the state (lines 1314-1317). That is the event flag
  only, not the fence.

### When the fd is installed: `complete_signaling`

`drm_mode_atomic_ioctl` (line 1384) calls
`complete_signaling(..., !ret)` at `out:` (line 1546), after the commit
function returned. Read from source (v6.18):

- On success (`install_fds` true) it does `fd_install` for every reserved fd
  (lines 1332-1338). The caller's `s32` already holds the number. The fd
  becomes usable only after the commit call returned success; for a
  non-blocking commit that is when the commit was queued, not when it
  finished. Whether the fence is already signalled at that point is *not read*.
- The fd is created with `O_CLOEXEC` (line 1183). The caller owns it and must
  close it. Inferred: nothing in this file closes it later.

### Errors, summary

| errno | where | cause |
|---|---|---|
| `EFAULT` | `drm_atomic_crtc_set_property` (line 417) | `put_user(-1)` on the pointer failed |
| `EFAULT` | `setup_out_fence` (line 1188) | `put_user(fd)` failed (the pointer became unwritable between the two writes, for instance unmapped by another thread) |
| `ENOMEM` | `prepare_signaling` | event, array, fence or sync_file allocation |
| fd allocation error | `setup_out_fence` (line 1185) | no free fd; errno comes from `get_unused_fd_flags`, *not read* |
| `EINVAL` | `drm_mode_atomic_ioctl` (lines 1435-1440) | `TEST_ONLY` together with `PAGE_FLIP_EVENT` (see 3) |

`OUT_FENCE_PTR` itself returns no `EINVAL` in this file for a bad value:
the only value-dependent errors are `EFAULT`. The DOC comment says the commit
"fails if a invalid pointer is passed" (line 1163): read from source (v6.18),
that is the `EFAULT` above.

### TEST_ONLY

Read from source (v6.18): with `TEST_ONLY` and `OUT_FENCE_PTR` set, the commit
is **not** rejected for that. The property handler still runs, so the pointer
is validated and `-1` is written (lines 413-417). `prepare_signaling` then
returns early (line 1210), so no fence or fd is created, and
`drm_atomic_check_only` runs (line 1538). The pointer keeps `-1`, matching the
DOC comment (lines 1165-1166). A probe commit that carries `OUT_FENCE_PTR`
therefore tests only that the pointer is writable, not that the driver could
create a fence. Inferred: a `TEST_ONLY` check cannot tell a driver that fails
in `drm_crtc_create_fence` from one that does not.

## 3. Flags that reject or change fence handling

All in `drm_mode_atomic_ioctl`. Read from source (v6.18):

| flag | effect on fences | line |
|---|---|---|
| `DRM_MODE_ATOMIC_TEST_ONLY` + `DRM_MODE_PAGE_FLIP_EVENT` | `-EINVAL`, "page-flip event requested with test-only commit". Fires before any property is parsed, so a bad fd or pointer is not even reached | 1435-1440 |
| `DRM_MODE_ATOMIC_TEST_ONLY` alone | `OUT_FENCE_PTR`: accepted, written `-1`, no fence created. `IN_FENCE_FD`: parsed and checked as usual | 1210, 1538 |
| `DRM_MODE_PAGE_FLIP_ASYNC` | `-EINVAL` if `dev->mode_config.async_page_flip` is not set. Otherwise `async_flip` is passed to `drm_atomic_set_property`. See below | 1424-1432 |
| flags outside `DRM_MODE_ATOMIC_FLAGS` | `-EINVAL`, "invalid flag" | 1414-1417 |
| `reserved` field non-zero | `-EINVAL` | 1419-1422 |
| `DRM_MODE_ATOMIC_NONBLOCK` | no effect in this file on the fence setup; selects `drm_atomic_nonblocking_commit` (line 1540). The wait on the in-fence is in the helper, *not read* | 1539-1540 |

Async page flips and fences, read from source (v6.18): in
`drm_atomic_set_property`, for a plane with `async_flip` set, a property that
changed and is not `FB_ID`, `IN_FENCE_FD` or `FB_DAMAGE_CLIPS` ends the
property loop with the error (lines 1086-1091). So `IN_FENCE_FD` is one of the
three properties allowed in an async flip; this file does not reject it.
`OUT_FENCE_PTR` is a CRTC property and the async check shown at lines
1080-1105 is the plane branch; whether the CRTC branch applies an async rule to
`OUT_FENCE_PTR` was **not read** (the CRTC case of `drm_atomic_set_property` was
not opened). Do not conclude from this file that async plus out-fence is
accepted or refused.

No flag in this file makes `IN_FENCE_FD` fail by itself. Inferred: the
engine's path (non-async, with or without `NONBLOCK`) meets none of the
rejections above except through a wrong flag combination.

## 4. The out-fence when the commit fails

Read from source (v6.18), `complete_signaling` with `install_fds == false`
(lines 1341-1369), reached for any `ret != 0` from parsing, from
`prepare_signaling` or from the commit function:

1. For every CRTC in the new state, an event that has a fence or a `file_priv`
   is cancelled and freed (`drm_event_cancel_free`), and `crtc_state->event`
   is set to NULL (lines 1341-1352).
2. For each reserved out-fence: `fput` of the sync_file if one was created,
   `put_unused_fd` of the fd if it is `>= 0` (lines 1357-1361). The fd was
   never installed, so the caller never sees a usable descriptor.
3. `put_user(-1, out_fence_ptr)` for each (lines 1364-1366). If that fails, only
   a debug message is logged (`"Couldn't clear out_fence_ptr"`); the ioctl
   still returns the original error.
4. Result: on any failure the caller's `s32` holds `-1` (the DOC comment says
   the same, lines 1163-1165). Inferred: a caller must treat `-1` as "no
   fence", not as an error to handle separately, and must initialise the
   variable itself anyway, because `EFAULT` before the first `put_user` leaves
   it untouched.

Other facts:

- `-EDEADLK` from the commit function: after `complete_signaling` cleared
  the fds, `drm_atomic_state_clear` and `drm_modeset_backoff` run and the code
  jumps to `retry` (lines 1548-1552), where `fence_state` and `num_fences` are
  reset (lines 1453-1454). The properties are parsed again, so a new fd is
  reserved. The caller's pointer is written `-1` and later the new fd number.
  Read from source (v6.18). The `IN_FENCE_FD` fence is re-fetched by
  `sync_file_get_fence` on the re-parse after `drm_atomic_state_clear`; whether
  `state_clear` releases the old reference was *not read*.
- A commit that fails after the in-fence was parsed: this file does not
  consume or close the caller's fd. `sync_file_get_fence` takes its own
  reference (inferred from its name and from the fact that this file never
  calls `close` or `fput` on `val`; not read in `sync_file.c`). The caller's
  descriptor stays open and is the caller's to close.
- A fence that errors while waiting, or a fence that never signals, is not in
  this file. Out-fence signalling of a commit the kernel accepted is in the
  helper (*not read*).

## Mapping to the error catalogue

Rows of [`error-catalogue.md`](error-catalogue.md) (table A and B) and
`crates/composition-drm/src/fence.rs`. `fence.rs` currently documents that
`OUT_FENCE_PTR` is requested on real commits (not on `TEST_ONLY`) for an
output whose CRTC lists it (`crates/composition-drm/src/outfence.rs` module
doc; host tests `tests/fence_out_request.rs`, `tests/fence_test_only.rs`),
so the out-fence kernel errors below now have a path in the backend. The
mapping is inferred from the catalogue text and the `fence.rs` docs; the
catalogue is dated 2026-11-28 and this table is only as current as it is.

| Kernel error (this file) | Catalogue row | Note |
|---|---|---|
| `IN_FENCE_FD` bad or non-sync_file fd: `EINVAL` (lines 495-497) | A5 | The backend retests without fences and blames the fence: `Platform(EINVAL)` |
| `IN_FENCE_FD` bad fd reported as `EBADF` | A6 | Per this file the core returns `EINVAL`, not `EBADF`; `EBADF` would have to come from elsewhere (not read). A6 stays a defensive row |
| `IN_FENCE_FD` set to `-1` (accepted, no fence) | no row | The backend omits the property for unfenced planes instead of writing `-1` (inferred); A7 is the nearest, as a fence used once is not carried over |
| `IN_FENCE_FD` given twice for one plane: `EINVAL` (lines 489-490) | no row | Inferred: the backend writes one value per plane per request |
| `IN_FENCE_FD` on `TEST_ONLY`: same parse | A4 (duplicate for the check) | A5 also applies to the check, since a `TEST_ONLY` parses the fd |
| `OUT_FENCE_PTR` unwritable pointer: `EFAULT` (lines 417, 1188) | no row | The backend passes the address of a boxed `composition_fd::OutFenceSlot` that lives across the ioctl, so a bad pointer from the backend is not expected (`outfence.rs`, "Ownership"). Not determined from the code: how a kernel `EFAULT` would be reported beyond the usual commit-error mapping; no test names it |
| `OUT_FENCE_PTR` allocation or fd errors: `ENOMEM`, fd allocation (`EMFILE`-like) | no row | Not determined from the code: `outfence.rs` says a refused commit "goes through the backend's usual mapping" and adds no `BackendError` variant. `fence_refusal` (`fence.rs`) only re-tests when in-fences are present and the errno is in the refused class, so these are not named there (inferred); no test names them. After a failed commit the slot is discarded and no descriptor is kept (`tests/fence_out_request.rs`) |
| `OUT_FENCE_PTR` with `TEST_ONLY`: accepted, `-1` written | A2 | The backend never carries `OUT_FENCE_PTR` on a check (`a_check_never_requests_out_fence_ptr`, `a_test_only_request_never_requests_out_fence_ptr`), so this kernel path is not used by the backend (host) |
| `TEST_ONLY` with `PAGE_FLIP_EVENT`: `EINVAL` (line 1435) | no row | Not a fence error. It matters for a `check` that sets the event flag: it fails whatever the fences say |
| `PAGE_FLIP_ASYNC` without driver support: `EINVAL` | no row | Not a fence error. `IN_FENCE_FD` is allowed in an async flip (lines 1087-1089) |
| Commit failure after `OUT_FENCE_PTR`: pointer reset to `-1` (section 4) | A2 | The backend discards the slot after a failed commit and keeps no fd (`outfence.rs`, "Ownership"; host) |
| Fence errors or never-signalling fences | A13 | Not in this file |
| `-EDEADLK` retry | no row | Internal to the ioctl; the caller does not see it |

## What was not read

- `sync_file_get_fence` / `sync_file_create` (`drivers/dma-buf/sync_file.c`):
  *not read*.
- `drm_crtc_create_fence` (`drm_crtc.c`/`drm_vblank.c`), `drm_atomic_state_clear`,
  `drm_atomic_set_property` CRTC branch and the async rule for CRTC properties:
  *not read*.
- Waiting on the in-fence, non-blocking commit queueing and out-fence
  signalling: `drm_atomic_helper.c`, *not read* (the next split).
- Which drivers expose the properties, and the behaviour of any driver or
  board: *not read*. Nothing here is a statement about hardware.
