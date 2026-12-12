# Implicit dma-buf sync versus explicit IN_FENCE_FD, read from source

Scope: what the kernel does with a framebuffer's `dma_resv` when a plane has
no `IN_FENCE_FD`, and what changes when one is given, for the design in
`docs/sync-fences.md` §3.2 and the readiness token of §3.1. Host reading
only. Nothing here was run, observed or measured, so it makes no hardware and <!-- claims-ok -->
no M1 to M3 claim.

## Pinned ref

Read from source (2026-11-29), mainline Linux tag v6.6, six whole files, each
fetched on its own from the kernel git web `plain` URL and read from a local
copy. No kernel tree was cloned or searched.

| File | Lines |
| --- | --- |
| `drivers/gpu/drm/drm_gem_atomic_helper.c` | 466 |
| `drivers/gpu/drm/drm_atomic_uapi.c` | 1495 |
| `drivers/gpu/drm/drm_atomic_helper.c` | 3761 |
| `drivers/dma-buf/dma-buf.c` | 1734 |
| `drivers/dma-buf/dma-resv.c` | 806 |
| `include/uapi/linux/dma-buf.h` | 182 |

URL form: `https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git/plain/<file>?h=v6.6`.

Tag form below: "read from source (v6.6, file:line)" gives the file and line
in that tag. File names are given without their directory. "inferred" marks a
statement that follows from the reads but is not itself in the text read.

Caveat on the kernel: the kernels on the recorded boards are not v6.6, see
`docs/fences/vc4-source.md` and `docs/fences/imx95-dpu-source.md` for the
trees those notes pin. Everything below holds for v6.6 only; later trees are
inferred to behave the same and were not read.

## 1. What happens with no IN_FENCE_FD (implicit sync)

Read from source (v6.6, drm_atomic_helper.c:2597-2610):
`drm_atomic_helper_prepare_planes` calls, for each plane in the new state,
the driver's `prepare_fb` if set. If it is not set and the device has
`DRIVER_GEM`, it calls `drm_gem_plane_helper_prepare_fb` itself. A non-GEM
driver without `prepare_fb` is skipped (`continue`, within lines 2597-2610).

Read from source (v6.6, drm_gem_atomic_helper.c:138, 159, 170-186, 190-191):
with `state->fence` empty, `drm_gem_plane_helper_prepare_fb` uses usage
`DMA_RESV_USAGE_WRITE`. For each framebuffer plane it calls
`dma_resv_get_singleton(obj->resv, usage, &new)` and chains the results. It
then stores the result in `state->fence`. So the implicit fence is the writers
on the buffer, plus any kernel fences, merged into one fence, and it ends up in
the same `plane_state->fence` slot that `IN_FENCE_FD` fills.

Read from source (v6.6, drm_gem_atomic_helper.c:120-122): the function's
comment says it "extracts the exclusive fence". The code at line 159 uses the
`DMA_RESV_USAGE_WRITE` class instead, which also covers a shared set. The
comment keeps the old exclusive/shared wording. Treat "exclusive" as "write
usage" in v6.6.

Read from source (v6.6, drm_gem_atomic_helper.c:21-27): the helper's own doc
says all drivers should call it from `prepare_fb`, and that it sets the plane's
fence from the framebuffer.

Read from source (v6.6, drm_atomic_helper.c:1594-1625):
`drm_atomic_helper_wait_for_fences` walks the new plane states, calls
`dma_fence_wait(new_plane_state->fence, pre_swap)` on each non-NULL fence, and
then drops the fence and sets it to NULL. A failing wait returns its error
(line 1616).

Read from source (v6.6, drm_atomic_helper.c:2024-2032, 1816):
for a blocking commit it is called with `pre_swap = true` after
`prepare_planes`, so an interruptible wait before state is swapped. In
`commit_tail` it is called with `pre_swap = false` on the old state. For a
non-blocking commit that is the only place it is called.

Read from source (v6.6, drm_atomic_helper.c:1565-1569): before waiting,
`set_fence_deadline` calls `dma_fence_set_deadline` on each plane fence with
the next vblank time, when the commit touches CRTCs that do not need a
modeset. This is a hint to the fence's driver and not a wait.

Read from source (v6.6, drm_atomic_helper.c:1908-1912): the async-update check
returns `-EINVAL` after logging "missing fence for async update" if
`new_plane_state->fence` is set. So a plane update with a fence is refused on
that path (the function around it was not read in detail, see Not read).

Net: with no `IN_FENCE_FD`, a GEM-based atomic driver that uses the helper
waits for writers of the dma-buf before the new framebuffer is shown, without
userspace passing anything. Inferred: whether a given driver uses the helper
(its own `prepare_fb` or the default) is a per-driver fact. See the per-driver
reads `docs/fences/vc4-source.md`, `docs/fences/imx95-dpu-source.md` and
`docs/fences/vkms-source.md`. This note does not repeat them.

Inferred: a buffer that has no `dma_resv` writers, for example a dumb buffer
that only the CPU wrote, yields no fence from the singleton call (line 170,
`new` stays NULL and the `else if (new)` branch is not taken, lines 174-186),
so nothing is waited on.

## 2. What changes when IN_FENCE_FD is given

Read from source (v6.6, drm_atomic_uapi.c:528-537): setting the property
returns `-EINVAL` if `state->fence` is already set. The value `-1` returns 0
and leaves the fence empty. Otherwise it calls `sync_file_get_fence(val)` and
returns `-EINVAL` if that gives NULL. So a bad fd, or two writes of the
property for one plane in one request, fail the request.

Read from source (v6.6, drm_atomic_uapi.c:1093-1098): the property doc says
the fence "can be either a normal fence or a merged one", handled through
`fence_array`, and "-1 means no fences to wait on". It also says a
`DRM_MODE_ATOMIC_TEST_ONLY` commit "will only check if the Sync File is a
valid one" (lines 1100-1101).

### Replaces or adds?

Read from source (v6.6, drm_gem_atomic_helper.c:138, 159, 147-157): when
`state->fence` is already set from `IN_FENCE_FD`, the helper switches the
usage to `DMA_RESV_USAGE_KERNEL`. The comment at lines 147-157 states the
intent: "explicit fencing can be used to overrule implicit fencing".

Read from source (v6.6, drm_gem_atomic_helper.c:174-183): the kernel-usage
fence from each buffer plane, if there is one, is chained with the explicit
fence by `dma_fence_chain_init(chain, fence, new, 1)`.

So, for a driver that uses this helper:

- the explicit fence **replaces** the implicit write fences. Writers attached
  to the dma-buf by other drivers are not waited on any more;
- it **adds to** the kernel fences on the buffer (usage `KERNEL`, which is
  mandatory kernel work such as memory moves, per the property doc at
  drm_atomic_uapi.c:1088-1089). Those are chained to the explicit fence and
  waited on with it.

Read from source (v6.6, drm_atomic_uapi.c:1103-1107): the property doc tells
drivers that also support implicit fencing to call
`drm_gem_plane_helper_prepare_fb`, "to make sure there's consistent behaviour
between drivers in precedence of implicit vs. explicit fencing".

Inferred: a driver with its own `prepare_fb` that does not call the helper
takes whatever precedence it codes itself. A driver that never reads
`plane_state->fence` ignores `IN_FENCE_FD`, though the core still waits on it
(section 1, `drm_atomic_helper_wait_for_fences`) as long as the driver's
commit path goes through `commit_tail` (line 1816). Whether a driver's custom
`atomic_commit_tail` can skip that wait is answered below.

### Correction for the vc4 note

Read from source (v6.6, drm_atomic_helper.c:1816, 1829-1832): the call to
`drm_atomic_helper_wait_for_fences` is in the static `commit_tail`, before
`funcs->atomic_commit_tail(old_state)` or the default
`drm_atomic_helper_commit_tail` runs. The default tail bodies at lines
1741-1758 and 1771-1790 do not call it themselves.

`docs/fences/vc4-source.md` infers that the wait is called from the default
tail and that a custom tail therefore never waits. At v6.6 that inference does
not hold: a custom tail still gets the wait. That note is not edited here.
Whether the tag the vc4 note pinned (v6.18) differs was not read.

## 3. DMA_BUF_IOCTL_EXPORT_SYNC_FILE and IMPORT_SYNC_FILE

Read from source (v6.6, dma-buf.h:179-180, dma-buf.c:483-487): both ioctls are
defined as `_IOWR(b, 2, ...)` and `_IOW(b, 3, ...)` and dispatched only when
`CONFIG_SYNC_FILE` is enabled.

### Export

Read from source (v6.6, dma-buf.c:348-358, 364-381): `flags` must be only
`DMA_BUF_SYNC_READ`, `DMA_BUF_SYNC_WRITE` or both, else `-EINVAL`. The
usage is `dma_resv_usage_rw(flags & DMA_BUF_SYNC_WRITE)`. The code gets one
fence with `dma_resv_get_singleton`, replaces a NULL result by the stub
(already signalled) fence at line 364, wraps it in a `sync_file` and returns
its fd (`O_CLOEXEC`).

Read from source (v6.6, dma-buf.h:95, 112-115, 124-132): the header doc says
read-only export waits on any writers and is equivalent to `poll()` with
`POLLIN` (line 127); with `WRITE` it waits on any users of the dma-buf, like
`POLLOUT` (line 131). It is a snapshot (line 95), and the three-step sequence
is not atomic: userspace has to use locks to keep others from adding fences
(lines 112-115).

Read from source (v6.6, dma-buf.c:200-201): the dma-buf poll doc points at
this export as the alternative to `poll()`.

### Import

Read from source (v6.6, dma-buf.c:405-415): the same flag check applies. The
fd is turned to a fence by `sync_file_get_fence` (`-EINVAL` if NULL). The usage
is `DMA_RESV_USAGE_WRITE` when `DMA_BUF_SYNC_WRITE` is set, otherwise
`DMA_RESV_USAGE_READ`.

Read from source (v6.6, dma-buf.c:422-428): each unwrapped fence is added to
the buffer's `dma_resv` under its lock with that usage. When the unwrapped
fence count is zero, nothing is added.

Read from source (v6.6, dma-buf.h:157-163): a read import makes later
implicitly synchronised writes wait but not reads. A write import makes all
later implicitly synchronised access wait.

### Use for the engine

Inferred: these two ioctls are the bridge between the two models.
Export turns the implicit writers of a dma-buf into a `sync_file` fd that can
be given as `IN_FENCE_FD` (section 2). Import puts an explicit producer's
completion fence into the buffer's `dma_resv`, so that a plane without
`IN_FENCE_FD` still waits on it (section 1).

## 4. What this means for the readiness token

All of the following is inferred from the reads above and from
`docs/sync-fences.md` §3.1; none of it was run.

- A readiness token backed by a fence is the right shape for `IN_FENCE_FD`:
  one `sync_file`, merged if need be, per plane (drm_atomic_uapi.c:1093-1098).
- Giving a fence **drops** implicit write fences for that plane (section 2).
  If the producer is implicit-only (it writes the dma-buf and attaches its
  fence to `dma_resv`) and the engine supplies a fence for some other work,
  the producer's write is no longer waited on. The token must then be built
  from the producer's fence. It must not be an unrelated fence.
- If the engine has no explicit fence for a buffer, passing none keeps the
  kernel's implicit wait for GEM drivers that use the helper. In that case the
  token can be `Ready` from the engine's point of view only if the engine
  accepts that the kernel waits inside the commit. A token that claims "the
  buffer is complete" must not rely on this: the wait is inside the commit
  and not visible to the engine before submit.
- For an implicit-only producer where the engine wants to wait itself or pass
  an explicit fence, export (`READ`) gives a fence that completes with the
  writers. It is a snapshot, so a writer submitted after the export is not
  covered.
- An empty export (no writers) yields an already-signalled stub fence
  (dma-buf.c:364). A token made from it is immediately `Ready`.
- A bad fd or a repeated property fails the commit with `-EINVAL`
  (drm_atomic_uapi.c:528-537), a case to map to the existing backend errors.
- A fence on an async update is refused with `-EINVAL`
  (drm_atomic_helper.c:1908-1912), see Not read.
- Whether a particular display driver honours the explicit fence at all, or
  the implicit one, depends on that driver (inferred); only the per-driver
  notes can say.

## Not read

- `dma_resv_usage_rw`, `enum dma_resv_usage` and `dma_resv_get_singleton`
  internals (`dma-resv.c` was read only for the singleton's comment at lines
  603-619; the usage ordering READ/WRITE/KERNEL/BOOKKEEP and which fences a
  `KERNEL` or `WRITE` request includes sit in `dma-resv.h`, not fetched).
- The function around `drm_atomic_helper.c:1908` (async update check), and the full
  `drm_atomic_helper_commit` paths for modeset versus non-modeset.
- `sync_file_get_fence`, `sync_file_create` and `dma_fence_chain` behaviour
  (their files are not in the list).
- `dma_fence_wait` timeout and error behaviour, relevant to the timeout and
  error policy.
- Whether `drm_gem_fb_prepare_fb`, the older name, exists at v6.6 (not in the
  file read; only `drm_gem_plane_helper_prepare_fb` appears).
- Whether v6.18 differs from v6.6 in any point above, in particular the vc4
  inference corrected in section 2.
- Which drivers on the target boards use the helper (the per-driver notes cover
  some; none was re-read here).
- `DMA_BUF_IOCTL_SYNC` begin/end access and `dma_buf_poll` (`dma-buf.c`
  was read for the sync-file ioctls only).

## Scenarios in drm-harness

Status: host-tested; board run pending. The scenarios below are in
`tools/drm-harness/src/implicit_sync.rs`. Their host tests are
`tools/drm-harness/tests/implicit_sync.rs` and the unit tests of that module
and of `main.rs`. The host tests cover the help text, the scenario selection,
the group order, BLOCKED without a fence source, and the verdict logic on
synthetic observations. No DRM device and no dma-buf took part, so nothing
here is a hardware result and nothing was measured.

Both scenarios show frame A (red over green, the `two-planes` geometry of
the in-fence scenarios). Frame B (blue over yellow) is drawn into dumb
buffers. Each of B's buffers is exported as a dma-buf
(`DrmBackend::export_dmabuf`). One unsignalled `sw_sync` fence is then
attached to each of them as a write fence with
`DMA_BUF_IOCTL_IMPORT_SYNC_FILE` (`composition_fd::dma_buf::import_sync_file`,
`SyncAccess::Write`; see `docs/fences/dma-buf-export-sync-file-source.md`).
They take the in-fence options: `--fence-source`, `--hold-ms`, and the same
`FENCE-SOURCE ...` line first. Every fence created is signalled before the
engine session closes, on every path, as in the `fences` mode.

- `implicit-hold` commits B with no `IN_FENCE_FD` and holds for `--hold-ms`.
  It checks three things during the hold: B does not latch, frame A stays,
  and A's buffers get no `Released`. It then signals the fence
  (`FENCE-SIGNAL` line) and checks that B latches within the harness's latch
  wait (1 s). The record `implicit_hold` gives `signal_to_latch_ms`, from
  just before the signal to B's page flip. This is section 1 above: the
  helper's `prepare_fb` takes the write fences into `plane_state->fence` and
  `commit_tail` waits on them.
- `implicit-override` first creates an explicit fence and signals it at
  once. It then attaches a later, unsignalled point of the same timeline to
  B's dma-bufs as the implicit write fence, and commits B with the signalled
  fence as `IN_FENCE_FD`. Section 2 above says the explicit fence replaces
  the write fences (`DMA_RESV_USAGE_KERNEL` only). So B must latch within
  `--hold-ms` of the commit without the implicit fence being signalled. The
  record `implicit_override` gives `commit_to_latch_ms`. If B does not latch
  in that time, the scenario signals the implicit fence and reports what
  happened in the FAIL reason (`signal_to_latch_ms`). It never turns a
  wait into a pass. Without `IN_FENCE_FD` on a plane of frame A or B it is
  BLOCKED `IN_FENCE_FD missing on plane <id>`.

The group `implicit` runs `implicit-hold`, then `implicit-override`, and ends
with `SUMMARY passed=.. failed=.. blocked=..`. `all` and `fences` do not run
them.

Verdict lines (pinned):

    VERDICT implicit-hold <PASS|FAIL|BLOCKED> <reason>
    VERDICT implicit-override <PASS|FAIL|BLOCKED> <reason>

BLOCKED reasons:

- `no fence source`: no `sw_sync` (`--fence-source none`, debugfs not
  mounted, or the node missing). This is decided before any device is opened.
- `no DMA_BUF_IOCTL_IMPORT_SYNC_FILE`: the import returned `ENOTTY`. That is a
  kernel before 6.0 or without `CONFIG_SYNC_FILE`. Any other errno is a
  FAIL with the error.
- `dma-buf export failed: <error>`: B's buffer could not be exported, for
  example because the driver has no PRIME export of dumb buffers.

What a PASS covers: how this kernel and this driver treat a dma-buf's write
fences and their precedence against `IN_FENCE_FD`. It says nothing about a
GPU or another producer, because a software timeline is not one. Per-driver
use of the helper is not covered by this note. The board run is done: OK3572-C, `implicit-hold` PASS and `implicit-override` PASS, observed 2026-12-12, one sample each, portability evidence only ([`implicit-sync-ok3572-c-2026-12-12.md`](implicit-sync-ok3572-c-2026-12-12.md)); the vkms VM run, hold PASS and override PASS, a VM result, is on [`vkms-vm-test-2026-12-12-implicit.md`](vkms-vm-test-2026-12-12-implicit.md). The source reading for the OK3572-C path is [`implicit-sync-prepare-fb-source.md`](implicit-sync-prepare-fb-source.md).
