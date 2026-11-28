# DRM syncobj, linux-drm-syncobj-v1 and sync_file

Status: design input, host-only, written 2026-11-29. No code and no hardware
claim. It feeds the open question in [sync-fences.md](../sync-fences.md) §7,
"Token or per-layer fence: decide before the ABI is frozen". It does not edit
that file.

## 0. Source status (read this first)

Evidence tags used below: **read from source**, **inferred**.

In the session that wrote this note, the network tools that could fetch
`torvalds/linux` at `v6.12` and `wayland-protocols` at `1.38` were refused or
rate limited (HTTP 429 from raw.githubusercontent.com, an anti-bot page from
gitlab.freedesktop.org). So **nothing here is "read from source" yet**. The
facts in §1 to §3 are written from the author's knowledge of those files and
are tagged **inferred (unverified)**. §6 lists the exact items to check
against the named files, so a later reader can turn each into "read from
source". The recommendation in §5 does not depend on any single unverified
detail; where it leans on one, §6 says so.

Files to read, at these versions:

- `include/uapi/linux/sync_file.h` at Linux `v6.12`
- `include/uapi/drm/drm.h` at Linux `v6.12` (syncobj structs, flags, ioctls)
- `include/uapi/linux/dma-buf.h` at Linux `v6.12` (sync_file import and export on a dma-buf)
- `staging/linux-drm-syncobj/linux-drm-syncobj-v1.xml` at wayland-protocols `1.38`

## 1. sync_file (what `IN_FENCE_FD` takes)

Inferred (unverified):

- A `sync_file` is a file descriptor that wraps one `dma_fence` (or a merged
  array of them). It is **binary**: unsignalled, signalled, or signalled with
  an error. It is **one-shot**: it never goes back to unsignalled.
- uapi: `SYNC_IOC_MERGE` (merge two fds into a third) and `SYNC_IOC_FILE_INFO`
  (status per fence: active, signalled, or a negative error). `poll()` reports
  readable when it signals. No timeline value is carried.
- `IN_FENCE_FD` (plane property) takes such an fd. `OUT_FENCE_PTR` (CRTC
  property) is a user address; the kernel stores a new sync_file fd there. The
  fd is created by the commit, so it exists only after a successful
  (non-`TEST_ONLY`) commit.
- A fence can also move in and out of a dma-buf
  (`DMA_BUF_IOCTL_EXPORT_SYNC_FILE`, `DMA_BUF_IOCTL_IMPORT_SYNC_FILE`). That
  bridges implicit and explicit sync and is the topic of another note.
- Ownership: the caller owns the fd; the kernel takes its own reference at
  commit, so the fd may be closed afterwards (the assumption already made in
  sync-fences §3.2).

## 2. DRM syncobj (binary and timeline)

Inferred (unverified):

- A syncobj is a kernel object named by a **per-DRM-file handle** (`u32`),
  created with `DRM_IOCTL_SYNCOBJ_CREATE`. A handle means nothing outside the
  DRM file that made it. To share it, export an fd
  (`DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD`) and import it elsewhere
  (`DRM_IOCTL_SYNCOBJ_FD_TO_HANDLE`). That fd is an opaque syncobj fd, **not**
  a sync_file. It cannot be given to `IN_FENCE_FD`.
- **Binary syncobj:** a container that holds "the current fence". It can be
  replaced (signal, reset, import). It is a mutable slot, unlike a sync_file.
- **Timeline syncobj:** a monotonically increasing `u64` payload. Waiters wait
  for a **point**. Support is reported by `DRM_CAP_SYNCOBJ_TIMELINE`.
- Ioctls of interest: `WAIT`, `TIMELINE_WAIT` (flags `WAIT_ALL`,
  `WAIT_FOR_SUBMIT`, `WAIT_AVAILABLE`), `QUERY`, `SIGNAL`, `TIMELINE_SIGNAL`,
  `RESET`, `TRANSFER`, and `EVENTFD` (an eventfd that fires when a point is
  available or signalled).
- **Wait-before-submit:** a timeline waiter may ask for a point that no
  producer has queued yet. The point has no fence behind it until the producer
  submits. `WAIT_FOR_SUBMIT` waits until a fence exists for the point;
  `WAIT_AVAILABLE` waits for the point to have a fence but not for it to
  signal.
- **Conversion to sync_file:**
  - A binary syncobj exports as a sync_file with `HANDLE_TO_FD` plus
    `EXPORT_SYNC_FILE`. A sync_file imports into a binary syncobj with
    `FD_TO_HANDLE` plus `IMPORT_SYNC_FILE`.
  - A timeline point has two routes. (a) `DRM_IOCTL_SYNCOBJ_TRANSFER` copies
    `(src, src_point)` into `(dst, dst_point)`: transfer into a **binary**
    syncobj, then export that as a sync_file. (b) Some kernels accept a point
    together with `EXPORT_SYNC_FILE` in `HANDLE_TO_FD`; whether v6.12 does is
    on the §6 list.
  - Both routes need a fence behind the point. If the point is not submitted
    yet, the conversion fails, unless a `WAIT_FOR_SUBMIT` / `WAIT_AVAILABLE`
    wait or an `EVENTFD` came first. **A sync_file cannot represent "not
    submitted yet".** This is the core mismatch.
  - The reverse (a sync_file becomes timeline point N) is `IMPORT_SYNC_FILE`
    into a temporary binary syncobj, then `TRANSFER` into the timeline at N.

## 3. linux-drm-syncobj-v1 (Wayland)

Inferred (unverified). The protocol is in `staging/`; it was added around
wayland-protocols 1.34 (check on the §6 list).

- `wp_linux_drm_syncobj_manager_v1` has `get_surface` and `import_timeline`
  (takes a timeline syncobj fd). `wp_linux_drm_syncobj_timeline_v1` is the
  imported object. `wp_linux_drm_syncobj_surface_v1` has
  `set_acquire_point(timeline, point_hi, point_lo)` and
  `set_release_point(timeline, point_hi, point_lo)`.
- Both points are double-buffered surface state and apply to the next
  `wl_surface.commit` that carries a buffer. The 64-bit point is split into two
  32-bit words on the wire.
- **Acquire point:** the compositor must not read the buffer until the point
  is signalled. **Release point:** the compositor signals it when it no longer
  reads the buffer. Protocol errors cover a missing buffer, one point of the
  pair missing, a bad timeline, and a release point that is not strictly after
  the acquire point on the same timeline.
- Using it switches the surface to explicit sync: no implicit dma-buf
  synchronisation for that buffer.
- The release is per buffer attach (per commit) and is signalled by the
  compositor.

## 4. How a timeline-syncobj client reaches the engine

Inferred. The engine sits where a compositor sits, not where a client sits. A
client with a timeline reaches the engine only through glue that does what a
Wayland compositor does:

1. The client hands over a buffer, a timeline syncobj fd, an acquire point and
   a release point (Wayland protocol, or private IPC; the engine does not
   care which).
2. The glue asks "has the acquire point got a fence yet?" with
   `TIMELINE_WAIT(WAIT_AVAILABLE)` or an `EVENTFD`. **This wait is not done
   inside the engine.** Until it completes, the buffer is simply not ready: the
   producer-side state stays `Writable` and the existing `BufferNotReady` path
   applies.
3. When the point is available, the glue converts it to a sync_file (§2:
   `TRANSFER` into a binary syncobj, then `EXPORT_SYNC_FILE`).
4. The glue gives the engine one thing: an opaque token for "this buffer is
   ready when this sync_file signals" (sync-fences §3.1). The Linux DRM backend
   resolves the token to the sync_file and sets `IN_FENCE_FD` (§3.2).
5. On release (page-flip event, or the `OUT_FENCE_PTR` fence) the glue imports
   that fence with `IMPORT_SYNC_FILE` and `TRANSFER`s it to the client's
   release point.

Everything with a handle, a point or a syncobj ioctl lives in the glue. Steps
2, 3 and 5 are DRM-ioctl code; the engine core never sees them.

## 5. What this means for the token API, and the recommendation

All **inferred**, from §1 to §4 and from the constraints in sync-fences §3
(core `no_std`, no dependencies, no fd type, usable from C and from MCU
firmware).

Facts that shape the API:

- A sync_file is the only fence the DRM atomic API takes (`IN_FENCE_FD`).
  Whatever the producer holds, the DRM backend ends with a sync_file.
- A timeline point is `(syncobj, u64)`. A syncobj is a handle in some DRM file
  or an fd. The pair does not fit in a `u64` token and has no meaning on an MCU.
- A timeline point can be "not submitted yet"; a sync_file cannot. So the
  "wait for submit" state belongs **before** the engine, as "not ready", not
  inside it as a fence.
- The Wayland acquire and release points are per surface commit, i.e. per
  buffer attach. That matches a per-buffer token, not a per-layer fence: the
  same buffer in two layers or two frames shares one acquire point.
- An MCU has no fd and no syncobj. It can honour only an opaque id plus a
  ready-test that the backend owns (sync-fences §3.3).

**Recommendation (inferred):**

1. **Keep the token opaque and per buffer**, as sync-fences §3.1 prefers. Do
   not add a per-layer fence field. Do not put `point_hi`/`point_lo`, a syncobj
   handle or an fd in `composition-core` or in `ce_layer`.
2. **The token is a small integer id, not the fd.** A `u64` id keeps the core
   and the C ABI independent of the fence kind. The Linux backend owns a table
   `token -> sync_file` (an owned fd), filled by a backend-side call such as
   `set_acquire_fence(token, fd)`. The MCU backend owns a table
   `token -> ready flag or callback`. The core only stores and forwards.
3. **Use sync_file as the interchange form at the engine boundary.** Syncobj
   timelines are a producer-side detail that a Linux glue module converts
   (§4). Reasons: the DRM commit takes only a sync_file; a sync_file is what
   Weston-style, wlroots-style and Vulkan/EGL producers can give; syncobj
   conversion needs a DRM fd and ioctls that do not belong in a no_std core.
4. **Keep a door open for a native timeline form without an ABI change.**
   Because the token is an id into a backend-owned table, a later backend may
   bind a token to `(syncobj fd, point)` and do the "wait for available, then
   export" step itself. The core and the header need no change for that.
5. **Wait-before-submit stays outside the engine.** A point with no fence yet
   is "not ready". The glue calls the finish-with-token function only after the
   fence exists. Do not add a "pending future fence" state to the core.
6. **Release is the mirror image.** The engine reports release (an event, and
   an optional out-fence token). The glue turns it into a release point. Do not
   model a release point in the core.

Consequence for sync-fences §7: choose the per-buffer token. Neither source
(sync_file or timeline point) expresses a different fence for one buffer in two
layers, so a per-layer fence has no producer behind it. Revisit only if such a
producer appears.

Risks (inferred): a table lookup per commit; a token whose fd is closed or
already consumed must give a defined refusal (sync-fences §3.1, no silent
ignore); a sync_file that signals with an error must become an observable
refusal or drop (§3.2 failure behaviour). None of these changes the choice.

## 6. To verify against the named sources

Each line, once read, gets the tag "read from source" with file and version.

| Item | File and version |
| --- | --- |
| sync_file ioctl names; `struct sync_fence_info` status values (active, signalled, error) | `linux/sync_file.h`, v6.12 |
| syncobj ioctl list including `TRANSFER`, `TIMELINE_WAIT`, `EVENTFD`; `DRM_CAP_SYNCOBJ`, `DRM_CAP_SYNCOBJ_TIMELINE` | `drm/drm.h`, v6.12 |
| flag names `EXPORT_SYNC_FILE`, `IMPORT_SYNC_FILE`, `WAIT_FOR_SUBMIT`, `WAIT_AVAILABLE`; whether `HANDLE_TO_FD` takes a `point` and a timeline flag (route (b) in §2) | `drm/drm.h`, v6.12 |
| dma-buf sync_file import and export ioctls | `linux/dma-buf.h`, v6.12 |
| manager, timeline and surface requests; the split point words; error names; the "release strictly after acquire" rule; the wording on implicit sync | `linux-drm-syncobj-v1.xml`, wayland-protocols 1.38 |
| first wayland-protocols release with the protocol | wayland-protocols release notes |
| `IN_FENCE_FD` / `OUT_FENCE_PTR` semantics (the uapi header probably has no text for them; the text is in kernel-doc of `drm_atomic_uapi.c` / `drm_crtc.c`) | Linux `v6.12` kernel-doc |

Not covered: hardware behaviour of any board, vkms behaviour, and latency.
Those belong to the source notes and to the board checks of the M1 plan; this
note makes no claim about them.
