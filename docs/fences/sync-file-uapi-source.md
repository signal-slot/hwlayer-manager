# sync_file uapi read from source

Scope: what a `sync_file` fd offers userspace — `poll()` readiness,
`SYNC_IOC_MERGE`, `SYNC_IOC_FILE_INFO` and its status field, the behaviour of
an fd whose fence carries an error, and fd ownership and close rules — for the
synchronization-fence design in [`../sync-fences.md`](../sync-fences.md).
`composition-drm` passes such fds to the kernel as `IN_FENCE_FD` and receives
one through `OUT_FENCE_PTR` (`crates/composition-drm/src/fence.rs`). Host
reading only. Nothing here ran on a board or in vkms and no measurement was
taken, so this note makes no M1 to M3 claim and no hardware claim; later
kernels and vendor trees were not read, so anything about the kernels the
boards record is inferred.

## Pinned tag and what was read

Pinned tag: mainline Linux **v6.6**. Four files, each fetched as a whole file
(one HTTPS GET per file, saved under a fresh directory and read from disk;
`wc -l` counts match), no tree clone:

| Short name | Kernel path (v6.6) | Lines |
| --- | --- | --- |
| `sync_file.c` | `drivers/dma-buf/sync_file.c` | 372 |
| `uapi/sync_file.h` | `include/uapi/linux/sync_file.h` | 91 |
| `linux/sync_file.h` | `include/linux/sync_file.h` | 62 |
| `sync_file.rst` | `Documentation/driver-api/sync_file.rst` | 86 |

Fetch form: `https://raw.githubusercontent.com/torvalds/linux/v6.6/<path>`.

Tag form of every claim: `read from source (v6.6, <kernel path>:<line>)` or
`inferred`. Line numbers are those of the fetched v6.6 files.

Not read (statements about them are tagged inferred): `dma-fence.c`,
`dma-fence-array.c`, `dma-fence-unwrap.c`, `include/linux/dma-fence.h` and
all DRM core files (`drm_atomic.c`, `drm_atomic_helper.c`, the DRM property
uapi docs). What the four files above do not say, they do not answer.

## 1. What a sync_file fd is

- A sync_file is an anonymous file named `"sync_file"` that carries one
  `struct dma_fence`, which may itself be a container of several fences. read
  from source (v6.6, drivers/dma-buf/sync_file.c:31-32,
  include/linux/sync_file.h:35-54).
- The doc calls the sync_file "the carrier of the fences (struct dma_fence)
  that are needed to synchronize between drivers or across process
  boundaries" and says it enables explicit fencing: a producer sends the
  fence of a buffer to userspace instead of attaching a fence to the buffer.
  read from source (v6.6, Documentation/driver-api/sync_file.rst:7-15).
- An out-fence is one the driver creates to notify completion through
  `dma_fence_signal()`; an in-fence is one the driver receives and must wait
  for before using the related buffer. read from source (v6.6,
  Documentation/driver-api/sync_file.rst:32-42).
- The file offers exactly four operations: `release`, `poll`,
  `unlocked_ioctl` and `compat_ioctl` (the pointer-compat wrapper). There is
  no `read` and no `write`. read from source (v6.6,
  drivers/dma-buf/sync_file.c:367-372).
- The only ioctls are `SYNC_IOC_MERGE` and `SYNC_IOC_FILE_INFO`; every other
  command returns `-ENOTTY`. read from source (v6.6,
  drivers/dma-buf/sync_file.c:355-364).
- The kernel recognises a sync_file fd by its file operations pointer
  (`file->f_op != &sync_file_fops` means it is not one). read from source
  (v6.6, drivers/dma-buf/sync_file.c:86).

## 2. poll() readiness

- `poll` waits on the sync_file's wait queue and returns `EPOLLIN` exactly
  when `dma_fence_is_signaled()` is true of the contained fence, and `0`
  otherwise. read from source (v6.6, drivers/dma-buf/sync_file.c:191-205,
  wait at :195, decision at :204).
- `EPOLLIN` is the only event bit the operation ever returns: no `EPOLLOUT`,
  no `EPOLLERR`, no `EPOLLHUP`. read from source (v6.6,
  drivers/dma-buf/sync_file.c:204).
- The first `poll` on an fd installs one fence callback on the fence
  (`dma_fence_add_callback`) and sets `POLL_ENABLED`; later polls on any fd
  of the same sync_file reuse it. When the fence signals, the callback does
  `wake_up_all()` on the queue, waking every waiter. read from source
  (v6.6, drivers/dma-buf/sync_file.c:197-201,
  drivers/dma-buf/sync_file.c:47-54, include/linux/sync_file.h:32-33, 56).
- If installing the callback fails (the fence is already done,
  `dma_fence_add_callback` returns a negative value), `poll` wakes the queue
  itself and then evaluates the signalled state in the same call, so a waiter
  never sleeps on an already-finished fence. read from source (v6.6,
  drivers/dma-buf/sync_file.c:197-204). That the failure return is `-EINVAL`
  for a signalled fence is inferred (`dma-fence.c` not read).
- A fence stays signalled once signalled, so every later `poll` returns
  `EPOLLIN` at once; the readiness is level-stable, not an edge that can be
  missed. inferred (the `is_signaled` test runs on every call,
  drivers/dma-buf/sync_file.c:204; the signalling state machine in
  `dma-fence.c` was not read).
- `poll` carries no kernel timeout: nothing in the poll path arms a timer. A
  timeout is the caller's (`poll(fd, POLLIN, ms)` returning 0 means "not
  signalled at that moment"). read from source (v6.6,
  drivers/dma-buf/sync_file.c:191-205 — no timer or deadline appears in the
  poll operation or in the file's fence-info path).

## 3. SYNC_IOC_MERGE

Definition `_IOWR('>', 3, struct sync_merge_data)`, magic `'>'`; opcodes 0, 1
and 2 were burned during an old API change. read from source (v6.6,
include/uapi/linux/sync_file.h:79-89).

Arguments `struct sync_merge_data { char name[32]; __s32 fd2; __s32 fence;
__u32 flags; __u32 pad; }` — the uapi comment: the new fence contains
"copies of the sync_pts in both the calling fd and sync_merge_data.fd2", and
the new fd is returned in the `fence` field. read from source (v6.6,
include/uapi/linux/sync_file.h:18-36).

- `flags` and `pad` must be zero, else `-EINVAL`. read from source (v6.6,
  drivers/dma-buf/sync_file.c:223-226).
- `fd2` that is not an open fd, or not a sync_file, gives `-ENOENT` (the
  kernel fetches it and checks the file-operations pointer). read from source
  (v6.6, drivers/dma-buf/sync_file.c:228-232, :86).
- A failed merge (including allocation failure) gives `-ENOMEM`. read from
  source (v6.6, drivers/dma-buf/sync_file.c:236-239).
- The result comes from `dma_fence_unwrap_merge()` of the two fences; the two
  input sync_files "remain valid, independent". read from source (v6.6,
  drivers/dma-buf/sync_file.c:169, :155-157). What unwrap does with
  duplicates, with already-signalled members, or with fences from different
  contexts was not read (`dma-fence-unwrap.c`); inferred that it keeps a
  usable "wait for all of these" fence.
- The new fd slot is taken with `get_unused_fd_flags(O_CLOEXEC)`, so the
  merged fd does not survive `exec`. It is installed only after the result
  was copied to the caller; on `-EFAULT` the new file is released and the fd
  slot returned. read from source (v6.6, drivers/dma-buf/sync_file.c:210,
  :241-247, :251-258).
- The `name` is forced NUL-terminated and stored as the user name of the new
  sync_file; a name is otherwise generated from the fence's driver name,
  timeline name, context and seqno. read from source (v6.6,
  drivers/dma-buf/sync_file.c:234, :175, :132-147).
- For the engine: merging is how several acquire fences of one buffer become
  one fd for one `IN_FENCE_FD` or one readiness token. The use is inferred;
  the kernel side only offers the ioctl.

## 4. SYNC_IOC_FILE_INFO and the status field

Definition `_IOWR('>', 4, struct sync_file_info)`. read from source (v6.6,
include/uapi/linux/sync_file.h:89).

`struct sync_file_info { char name[32]; __s32 status; __u32 flags; __u32
num_fences; __u32 pad; __u64 sync_fence_info; }`, where `sync_fence_info` is
a user pointer to an array of `struct sync_fence_info { char obj_name[32];
char driver_name[32]; __s32 status; __u32 flags; __u64 timestamp_ns; }`. read
from source (v6.6, include/uapi/linux/sync_file.h:46-52, :69-77).

Status meaning, in the uapi's own words: per fence "status of the fence
0:active 1:signaled <0:error" and for the file "status of fence. 1: signaled
0:active <0:error". read from source (v6.6, include/uapi/linux/sync_file.h:42,
:57). That the negative value is the producer's error code is inferred
(`dma_fence_set_error` in `dma-fence.c`, not read). The timestamp is "of
status change in nanoseconds". read from source (v6.6,
include/uapi/linux/sync_file.h:44).

Two-step use, as documented in the uapi and implemented: pass
`num_fences = 0` to get only the count and the file-level status; pass
`num_fences` at least the real count to also fill the per-fence array (too
small is `-EINVAL`). read from source (v6.6,
include/uapi/linux/sync_file.h:64-67, drivers/dma-buf/sync_file.c:300-314).

- `flags` and `pad` must be zero, else `-EINVAL`. read from source (v6.6,
  drivers/dma-buf/sync_file.c:293-294).
- The fence count is taken by iterating the fence with
  `dma_fence_unwrap_for_each()`, so a merged or array fence reports its
  members. read from source (v6.6, drivers/dma-buf/sync_file.c:296-298).
- With `num_fences = 0` the file-level `status` is
  `dma_fence_get_status()` of the container fence. read from source (v6.6,
  drivers/dma-buf/sync_file.c:306-308). How a container reduces its members
  to one status was not read (`dma-fence-array.c`, `include/linux/dma-fence.h`);
  the per-member reduction below is what the file itself shows.
- With the array requested, the file-level `status` starts at 1 and folds
  over the members with `info.status = info.status <= 0 ? info.status :
  status` (drivers/dma-buf/sync_file.c:310, :326). So: all members signalled
  with success leaves 1; the first member whose status is not 1 — an active
  member (0) or an error member (negative) — is kept and not overwritten by
  later members. When both an active and an errored member exist, whichever
  comes first in iteration order is what the file reports. read from source
  (v6.6, drivers/dma-buf/sync_file.c:310, :326).
- Per member, `status` is `dma_fence_get_status()` and `timestamp_ns` is the
  signal timestamp when signalled, else zero. read from source (v6.6,
  drivers/dma-buf/sync_file.c:262-277, :270-274).
- The call never waits for the fence: no lock held across a wait and no wait
  call appears in the path, and a status of 0 is a snapshot that can change
  right after the call returns. read from source (v6.6,
  drivers/dma-buf/sync_file.c:279-348 — the ioctl body contains no wait and
  the only sleeping call is `kzalloc(..., GFP_KERNEL)` at :317, which waits
  only for memory); inferred that "signalled at ioctl time" can flip to
  "signalled" right after, never the other way.

Reading status versus poll: `poll` says "done" (and on its own cannot say
whether done-with-success or done-with-error, section 5);
`SYNC_IOC_FILE_INFO` says which. Pairing them (poll for readiness, then a
`num_fences = 0` info for the error code) is inferred from the two sections;
the uapi has no single call that does both.

## 5. An fd whose fence carries an error

- The uapi allows it: a fence status is `0:active 1:signaled <0:error`, and
  the status is visible both per member and at file level. read from source
  (v6.6, include/uapi/linux/sync_file.h:42, :57).
- The sync_file layer adds nothing for an error: no ioctl fails because a
  fence has one, and `poll` still only ever returns `EPOLLIN`. An errored
  fence that has been signalled therefore reads ready. read from source
  (v6.6, drivers/dma-buf/sync_file.c:204, :270, :306-308); that a signalling
  error sets the signalled state is inferred (`dma-fence.c` not read).
- The error is visible only through the `status` of `SYNC_IOC_FILE_INFO`
  (negative, section 4): the two visible events of an fd are "not done" and
  "done", and "done with error" is a sub-case of "done". read from source
  (v6.6, drivers/dma-buf/sync_file.c:204, :306-308).
- Merging does not inspect status: nothing in the merge path refuses an
  errored fence, so an errored member survives into the merged fd and shows
  up in its file status by the fold rule. read from source (v6.6,
  drivers/dma-buf/sync_file.c:159-177 — no status test; fold at :326).
- A fence that never signals keeps `poll` from ever returning `EPOLLIN` and
  keeps file status at 0: an error is reported only if the producer signals
  one. Timeouts and watchdogs live nowhere in these four files. read from
  source (v6.6, drivers/dma-buf/sync_file.c:191-205, :306-308). Whether the
  producer's driver times out its own fence is inferred to be the producer's
  job and outside this uapi.
- What a DRM driver given such an fd as `IN_FENCE_FD` does (wait, fail the
  commit, drop it) is not in these files; the DRM property uapi docs were not
  read. inferred: a signalled error fence satisfies a wait without doing the
  work it guarded, so a consumer that cares must check the status itself.

## 6. fd ownership and close rules

- A sync_file fd is an ordinary descriptor owned by the process: the process
  must `close()` it, and the last close runs the file's `release`, which
  drops the fence reference (`dma_fence_put`) and frees the sync_file. The
  fence itself lives on while anyone else holds a reference. read from source
  (v6.6, drivers/dma-buf/sync_file.c:179-189, :185).
- `release` also removes the poll callback, and only when it was installed
  (`POLL_ENABLED`), so closing an fd that was never polled removes nothing,
  and closing one with a pending poll is the normal way to stop waking. read
  from source (v6.6, drivers/dma-buf/sync_file.c:183-184).
- Kernel consumers of an in-fence use `sync_file_get_fence(fd)`, which takes
  its own fence reference and drops the file reference immediately (the
  kernel "owns" the fence, never the caller's fd). read from source (v6.6,
  drivers/dma-buf/sync_file.c:103-116, :112-113,
  Documentation/driver-api/sync_file.rst:80-81: "The returned reference is
  owned by the caller and must be disposed of afterwards using
  dma_fence_put(). In case of error, a NULL is returned instead.").
  Consequence, inferred: after a consumer has taken the in-fence, the
  caller's `close(fd)` does not cancel the wait. And the kernel takes a
  temporary `fget`/`fput` reference pair on the file, never a step that
  removes the fd from the caller's table, so the caller closes, exactly once
  per fd it holds.
- A fd created by `SYNC_IOC_MERGE` is `O_CLOEXEC`; a fd a driver installs for
  an out-fence follows the same recipe in the doc (`get_unused_fd_flags(O_CLOEXEC)`
  then `fd_install`), and if driver-side creation fails, the driver must
  `fput()` the file — never leak it. read from source (v6.6,
  drivers/dma-buf/sync_file.c:210, :247,
  Documentation/driver-api/sync_file.rst:55-66). That the DRM
  `OUT_FENCE_PTR` path uses this exact recipe is inferred (DRM core not read).
- `dup()`/`FD_CLOEXEC`-style duplication gives a second descriptor for the
  same file and the same fence; closing one leaves the other valid, and each
  descriptor needs its own close. inferred (ordinary descriptor semantics;
  nothing in these files special-cases multiple fds — the poll state lives on
  the shared sync_file, drivers/dma-buf/sync_file.c:197-201, so one callback
  serves all fds of one sync_file).
- Handing a non-sync_file fd to the engine's ioctls cannot work: the ioctls
  answer `-ENOTTY` and the kernel side recognises sync_files by their file
  operations. read from source (v6.6, drivers/dma-buf/sync_file.c:362-363,
  :86). That a foreign fd with its own ioctls could answer something else is
  inferred (POSIX).

## 7. What the engine needs from this to produce a ReadinessState

Target: `ReadinessState` in `crates/composition-core/src/readiness.rs`
(`Pending(ReadyToken)`, `Failed(ReadyToken)`, `TimedOut(ReadyToken)`); the
core never interprets the token and times out on its own clock via
`Engine::set_readiness_timeout`. On the DRM side, `crates/composition-drm/src/fence.rs`
holds each token's `OwnedFd` (module "Readiness tokens"). The mapping is
inferred from the uapi facts read above; the facts used carry their tags.

| Observation on the fd | State | Facts used |
| --- | --- | --- |
| `poll(fd, POLLIN, 0)` returns 0 | `Pending` | `EPOLLIN` only when signalled (sync_file.c:204) |
| `poll` returns `EPOLLIN`, then `SYNC_IOC_FILE_INFO` with `num_fences = 0` gives status `1` | signalled: `Engine::readiness_signalled(token)` | status 1 = signaled (uapi/sync_file.h:57; sync_file.c:306-308) |
| `poll` returns `EPOLLIN`, file status negative | `Failed`: `Engine::readiness_failed(token)` | error reads ready and shows only in status (sync_file.c:204, uapi/sync_file.h:42) |
| `poll` returns `EPOLLIN`, file status `0` | keep `Pending`, re-probe | status is a snapshot (sync_file.c:306-308, inferred) |
| no `EPOLLIN` before the engine's readiness timeout | `TimedOut` | the fd never times out on its own (sync_file.c:191-205) |
| `ioctl` answers `-ENOTTY`, or the fd is not a sync_file | a backend error, not a state | only two ioctls exist (sync_file.c:355-364) |

Needs of the glue, in short:

1. One nonblocking probe: `poll` with timeout 0 distinguishes pending from
   done without blocking or allocating (sync_file.c:191-205).
2. One error probe: `SYNC_IOC_FILE_INFO` with `num_fences = 0` returns the
   file-level status in one nonblocking call, after `EPOLLIN` (sync_file.c:306-308).
   Negative status maps to `Failed`, never to a silent signal.
3. The timeout is the engine's clock. The kernel side has none, so
   `TimedOut` must come from `Engine::set_readiness_timeout`, as the backend
   module's `latch_timeout` caveat for `IN_FENCE_FD` already says
   (`crates/composition-drm/src/fence.rs`, "latch_timeout caveat (§3.2)").
4. Several fences for one buffer or one token become one fd with
   `SYNC_IOC_MERGE` before becoming a `ReadyToken`; the merge stays valid as
   long as it is held, and its status folds over all members (section 4).
5. Ownership: hold the `OwnedFd` until the token's state is settled
   (signalled, failed or timed out) or the commit that used it succeeded,
   close exactly once, and pass duplicates — not ownership — to anything
   that only needs to reference the fence. The kernel takes its own fence
   reference at `IN_FENCE_FD` time and never closes the caller's fd
   (section 6), which matches the backend's existing "duplicate for the
   check, close after the commit succeeded" rule
   (`crates/composition-drm/src/fence.rs`, "Ownership").
6. For event loops: the fd is pollable, so a client can wait for `EPOLLIN`
   itself and then report `readiness_signalled` / `readiness_failed` without
   a thread inside the engine (sync_file.c:195-201).

Open questions these four files do not answer: what a DRM atomic commit does
with an errored signalled `IN_FENCE_FD`; whether any kernel closes a user
fd; what `dma_fence_get_status()` of a container reduces to on each kernel;
how vendor trees of the recorded board kernels differ from v6.6. Each needs
files outside this read, and no board or vkms run was done for this note.
