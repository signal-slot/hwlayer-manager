# How producers export acquire fences (EGL and Vulkan sync-fd)

Status: **desk note, specification texts not read.** The three Khronos texts
(`EGL_ANDROID_native_fence_sync`, `VK_KHR_external_semaphore_fd`,
`VK_KHR_external_fence_fd`) could not be fetched from this node: every
fetch of `registry.khronos.org` was refused for lack of permission. Per the
task rule, each of sections 2 and 3 is therefore tagged **not read**. Every
statement below is tagged **inferred** (written from general knowledge of the
APIs, not checked against the text). No statement here is read from source,
and nothing here was run on any device. Before anyone relies on a row, someone
should read the three texts and upgrade or correct the tags.

Tag key: `[inferred]` = from memory of the API, unchecked. `[not read]` = the
named specification text was not opened.

## 1. Purpose and scope

This note explains how a rendering producer gets a `sync_file` fd that the
engine can hold as the acquire fence behind a readiness token
(`docs/sync-fences.md` §3.1) and pass to the DRM backend as `IN_FENCE_FD`
(§3.2). `[inferred]` It covers only the userspace export calls of EGL and
Vulkan. The kernel side is covered by the related notes `panthor-source.md`,
`etnaviv-source.md`, `v3d-source.md`, `powervr-source.md` and
`dma-buf-export-sync-file-source.md` under `docs/fences/` (named in plain
text; they may not exist yet). `[inferred]`

## 2. EGL: EGL_ANDROID_native_fence_sync

Specification: `EGL_ANDROID_native_fence_sync`, **not read** (revision unknown).

- Extension purpose: it lets an EGL sync object carry a native fence fd,
  which on Linux is a `sync_file`. `[inferred]`
- Creation: `eglCreateSyncKHR(dpy, EGL_SYNC_NATIVE_FENCE_ANDROID, attribs)`
  with an empty attribute list creates a new fence sync that signals when the
  commands queued before it complete. It builds on the `EGL_KHR_fence_sync`
  entry points. `[inferred]`
- Export: `eglDupNativeFenceFDANDROID(dpy, sync)` returns a new fd that
  refers to the sync's native fence. `[inferred]`
- When the fd becomes valid: the native fence fd is only created once the
  fence command has been flushed to the GPU. Calling
  `eglDupNativeFenceFDANDROID` right after `eglCreateSyncKHR` without a flush
  (for example `glFlush()` on the same context) can return
  `EGL_NO_NATIVE_FENCE_FD_ANDROID` (`-1`) even though the work is not done,
  and `-1` is then not "signalled". The producer glue must flush between
  create and dup. `[inferred]` This is the point most worth confirming
  against the text, because a wrong reading makes the engine treat an
  unflushed fence as "already complete". `[inferred]`
- Ownership: the fd returned by `eglDupNativeFenceFDANDROID` belongs to the
  caller, who must `close()` it. The sync object keeps its own fd and
  releases it in `eglDestroySyncKHR`, so destroying the sync does not
  invalidate the dup. `[inferred]`
- Import direction (not needed by the engine): creating the sync with
  `EGL_SYNC_NATIVE_FENCE_FD_ANDROID` set to an fd makes EGL take ownership
  of that fd on success. `[inferred]`
- "Already signalled": when the sync has no pending work, the dup call can
  return `-1`, which the extension names `EGL_NO_NATIVE_FENCE_FD_ANDROID`.
  The same value is also what an error looks like, so the caller must check
  `eglGetError()` to tell the two apart. `[inferred]`

## 3. Vulkan: sync-fd export

Specifications: `VK_KHR_external_semaphore_fd` and `VK_KHR_external_fence_fd`,
both **not read** (revision unknown). Only the `SYNC_FD` handle type is in
scope.

- Semaphore export: `vkGetSemaphoreFdKHR` with
  `VkSemaphoreGetFdInfoKHR.handleType =
  VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_SYNC_FD_BIT`. The semaphore must have
  been created with `VkExportSemaphoreCreateInfo` listing that handle type,
  and the implementation must report it exportable through
  `vkGetPhysicalDeviceExternalSemaphoreProperties`. `[inferred]`
- Fence export: `vkGetFenceFdKHR` with
  `VkFenceGetFdInfoKHR.handleType = VK_EXTERNAL_FENCE_HANDLE_TYPE_SYNC_FD_BIT`,
  with the analogous `VkExportFenceCreateInfo` and property query. `[inferred]`
- Copy transference: `SYNC_FD` has *copy* transference. Export does not
  share the semaphore or fence with the fd; it copies the current payload
  into the fd and then resets the object to the unsignalled state, as if a
  wait had consumed it. The Vulkan object can be reused for the next frame,
  and the fd is independent of it. `[inferred]`
- Pending signal rule: the export must happen after the signal operation has
  been submitted (for a semaphore, after the `vkQueueSubmit` that signals it,
  with no wait yet queued on it) or after the fence's submission; exporting
  an object with no pending signal is invalid. The fd can be exported before
  the work has completed. `[inferred]`
- "Already signalled": when the payload is already signalled at export, the
  call may return `-1` with `VK_SUCCESS`, meaning no fd is needed. A `-1` is
  success here, unlike in EGL where it can also be an error. `[inferred]`
- Ownership: the application owns the returned fd and must close it. On
  import (`vkImportSemaphoreFdKHR`, not needed by the engine) the fd is owned
  by the implementation after success. `[inferred]`
- Errors: `VK_ERROR_TOO_MANY_OBJECTS` and `VK_ERROR_OUT_OF_HOST_MEMORY` are
  the usual failure codes of both export calls. `[inferred]`

## 4. Mapping table

Token column: what the engine's readiness token (§3.1) would hold on the
Linux backend. All cells are `[inferred]`; none was read from the texts.

| API | call | fd ownership | "already signalled" representation | what the engine token would hold | tag |
|---|---|---|---|---|---|
| EGL | `eglCreateSyncKHR(EGL_SYNC_NATIVE_FENCE_ANDROID)`, flush, `eglDupNativeFenceFDANDROID` | caller owns the dup and closes it; sync keeps its own fd | `-1` (`EGL_NO_NATIVE_FENCE_FD_ANDROID`), ambiguous with error: check `eglGetError()` | an owned `sync_file` fd, or "ready now" if `-1` with no error | inferred, EGL text not read |
| Vulkan semaphore | `vkGetSemaphoreFdKHR`, `SYNC_FD` | caller owns and closes it | `-1` with `VK_SUCCESS` | an owned `sync_file` fd, or "ready now" for `-1` | inferred, Vulkan texts not read |
| Vulkan fence | `vkGetFenceFdKHR`, `SYNC_FD` | caller owns and closes it | `-1` with `VK_SUCCESS` | an owned `sync_file` fd, or "ready now" for `-1` | inferred, Vulkan texts not read |

Reading of the table, `[inferred]`: all three produce a `sync_file` that the
caller owns, so the engine can take it as an owned fd and hand it to the
backend (`docs/sync-fences.md` §3.4: "owned by the engine on success, by the
caller on failure"). The core token stays an opaque number with no fd; the fd
lives in backend or glue code. The glue should map `-1` to "no fence needed"
only after the producer-side checks above (EGL: no error, flush done).

## 5. Open points

For the items core-token, ffi-fence and drm-glue. All `[inferred]`.

- **core-token:** the token must express "ready now" (no fd) as well as
  "wait on this"; the `-1` cases map to the first. The EGL `-1`-on-error case
  must never be mapped to it by glue.
- **ffi-fence:** both APIs hand the caller an owned fd, so a C entry point
  that transfers ownership to the engine on success (as §3.4 proposes) fits;
  it must say what happens to the fd on failure, and whether the engine or
  the glue calls `dup` is undecided.
- **drm-glue:** the glue must flush (EGL) or have submitted the signal
  (Vulkan) before taking the fd; the backend cannot check this, and a
  producer that exports too early can hand over a fence that never signals
  or a wrongly "ready" frame.
- **all:** read the three Khronos texts and replace every `[inferred]` above
  with `read from source` plus revision, or correct it.
