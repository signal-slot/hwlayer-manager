# How producers export acquire fences (EGL and Vulkan sync-fd)

Status: **desk note.** The EGL text was read; the two Vulkan texts were not.
`EGL_ANDROID_native_fence_sync` (Version 3, September 4, 2012, EGL Extension
\#50) was fetched from `registry.khronos.org` through a fetch agent that
reported its content; section 2 is tagged `[read from source]` where the
text says so. `VK_KHR_external_semaphore_fd` and `VK_KHR_external_fence_fd`
could not be read (the registry man-page URLs answer with a redirect to
`docs.vulkan.org`, whose fetch was not permitted), so section 3 is tagged
**not read** and every statement in it is `[inferred]` from general knowledge
of the APIs. Nothing here was run on any device. Whoever has access should
read the two Vulkan texts and upgrade or correct section 3.

Tag key: `[read from source]` = stated by the named specification text.
`[inferred]` = not stated there, or from memory of the API, unchecked.
`[not read]` = the named specification text was not opened.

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

Specification: `EGL_ANDROID_native_fence_sync`, Version 3, September 4, 2012,
status Complete; requires EGL 1.1 and `EGL_KHR_fence_sync`.
`[read from source]`

- Extension purpose: an EGL sync object can carry a native fence fd; the
  text calls it a "native fence" and does not itself say `sync_file`. That
  the fd is a `sync_file` on Linux is `[inferred]`.
- Creation: `eglCreateSyncKHR(dpy, EGL_SYNC_NATIVE_FENCE_ANDROID, attribs)`
  with no fd attribute (or `EGL_SYNC_NATIVE_FENCE_FD_ANDROID` set to
  `EGL_NO_NATIVE_FENCE_FD_ANDROID`) inserts a fence command into the command
  stream of the current context; the condition stays
  `EGL_SYNC_PRIOR_COMMANDS_COMPLETE_KHR`. No current context, or a `dpy`
  that is not the current display, gives `EGL_BAD_MATCH`.
  `[read from source: section 3.8.1 changes]`
- Export: `eglDupNativeFenceFDANDROID(dpy, sync)` duplicates the fd stored in
  the sync's `EGL_SYNC_NATIVE_FENCE_FD_ANDROID` attribute and returns the
  new fd. `[read from source]`
- When the fd becomes valid: "the next Flush() operation performed by the
  current client API causes a new native fence object to be created" and
  its fd stored in the sync. Before that flush the attribute is
  `EGL_NO_NATIVE_FENCE_FD_ANDROID`. `[read from source]` So a dup before
  the flush finds no fd and, by the dup error rule, returns `-1` with
  `EGL_BAD_PARAMETER`. The text does not say this in one sentence; the
  combination is `[inferred]`. The producer glue must flush between create
  and dup. `[inferred]`
- Ownership: "Whenever a file descriptor is passed into or returned from an
  EGL call in this extension, ownership of that file descriptor is
  transfered. The recipient ... must close it." The caller therefore owns
  and closes the fd from `eglDupNativeFenceFDANDROID`. `[read from source:
  Issue 2]` `eglDestroySyncKHR` closes the fd the sync itself still holds,
  so the dup stays valid after the sync is destroyed. `[read from source
  for the close; inferred for the consequence]`
- Import direction (not needed by the engine): when a real fd is passed in
  the attribute list, "the EGL implementation assumes ownership of the file
  descriptor, so the caller must not use it after calling
  eglCreateSyncKHR". The text does not say what happens to the fd if the
  create fails. `[read from source; failure case not specified]`
- "Already signalled": the text has **no** special return for it.
  `-1` (`EGL_NO_NATIVE_FENCE_FD_ANDROID`) is documented only as the error
  return, with `EGL_BAD_PARAMETER`. `[read from source]` An implementation
  might hand back a fd that is already signalled, which is then an ordinary
  fd; that is `[inferred]`. Glue must therefore treat `-1` as an error and
  never as "ready now". `[inferred]`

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
  success here, unlike in EGL where it is the error return. `[inferred]`
- Ownership: the application owns the returned fd and must close it. On
  import (`vkImportSemaphoreFdKHR`, not needed by the engine) the fd is owned
  by the implementation after success. `[inferred]`
- Errors: `VK_ERROR_TOO_MANY_OBJECTS` and `VK_ERROR_OUT_OF_HOST_MEMORY` are
  the usual failure codes of both export calls. `[inferred]`

## 4. Mapping table

Token column: what the engine's readiness token (§3.1) would hold on the
Linux backend; that column is `[inferred]` in every row. The EGL row's other
cells are read from the EGL text; the Vulkan rows are `[inferred]`, texts
not read.

| API | call | fd ownership | "already signalled" representation | what the engine token would hold | tag |
|---|---|---|---|---|---|
| EGL | `eglCreateSyncKHR(EGL_SYNC_NATIVE_FENCE_ANDROID)`, flush, `eglDupNativeFenceFDANDROID` | caller owns the dup and closes it; sync keeps its own fd | no representation in the text; `-1` is the error return only | an owned fd; `-1` is an error, not "ready now" | read from source (EGL_ANDROID_native_fence_sync v3); token content inferred |
| Vulkan semaphore | `vkGetSemaphoreFdKHR`, `SYNC_FD` | caller owns and closes it | `-1` with `VK_SUCCESS` | an owned `sync_file` fd, or "ready now" for `-1` | inferred, Vulkan texts not read |
| Vulkan fence | `vkGetFenceFdKHR`, `SYNC_FD` | caller owns and closes it | `-1` with `VK_SUCCESS` | an owned `sync_file` fd, or "ready now" for `-1` | inferred, Vulkan texts not read |

Reading of the table, `[inferred]`: all three hand the caller an owned fd, so
the engine can take it as an owned fd and hand it to the backend
(`docs/sync-fences.md` §3.4: "owned by the engine on success, by the caller
on failure"). The core token stays an opaque number with no fd; the fd lives
in backend or glue code. The two APIs differ on `-1`: an error in EGL (read
from source), "already signalled" in Vulkan (inferred, not read).

## 5. Open points

For the items core-token, ffi-fence and drm-glue. All `[inferred]`.

- **core-token:** the token must express "ready now" (no fd) as well as
  "wait on this". Only the Vulkan `-1` (if confirmed) maps to the first; the
  EGL `-1` is an error (read from source) and must never be mapped to it.
- **ffi-fence:** both APIs hand the caller an owned fd, so a C entry point
  that transfers ownership to the engine on success (as §3.4 proposes) fits;
  it must say what happens to the fd on failure, and whether the engine or
  the glue calls `dup` is undecided.
- **drm-glue:** the glue must flush (EGL) or have submitted the signal
  (Vulkan) before taking the fd; the backend cannot check this, and a
  producer that exports too early can hand over a fence that never signals
  or a wrongly "ready" frame.
- **all:** read `VK_KHR_external_semaphore_fd` and `VK_KHR_external_fence_fd`
  (via `docs.vulkan.org`) and replace the `[inferred]` tags in section 3
  with `read from source` plus revision, or correct them.
