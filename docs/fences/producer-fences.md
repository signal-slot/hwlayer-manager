# How producers export acquire fences (EGL and Vulkan sync-fd)

Status: **desk note.** `EGL_ANDROID_native_fence_sync` (Version 3, September
4, 2012, EGL Extension \#50) was read from `registry.khronos.org`.
`VK_KHR_external_semaphore_fd` (Revision 1, 2016-10-21) and
`VK_KHR_external_fence_fd` (Revision 1, 2017-05-08) were read as reference
pages on `docs.vulkan.org`. All three were fetched through a fetch agent that
reported the text, not opened by hand. Where the text says something the tag
is `[read from source]`; where it does not, or where a page was not opened,
the tag is `[inferred]`. Nothing here was run on any device.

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
read through the Vulkan reference pages on `docs.vulkan.org` (`latest`; no
spec patch version is shown there): `VK_KHR_external_semaphore_fd` Revision 1
(2016-10-21), `VK_KHR_external_fence_fd` Revision 1 (2017-05-08), with the
pages `vkGetSemaphoreFdKHR`, `vkGetFenceFdKHR`, `VkSemaphoreGetFdInfoKHR`,
`VkFenceGetFdInfoKHR`, `vkImportSemaphoreFdKHR` and the import-info pages.
`[read from source]` Only the `SYNC_FD` handle type is in scope. The spec
chapters on importing state and on external properties were not read.

- Semaphore export: `vkGetSemaphoreFdKHR` with
  `VkSemaphoreGetFdInfoKHR.handleType =
  VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_SYNC_FD_BIT`. The handle type must have
  been in `VkExportSemaphoreCreateInfo::handleTypes` when the payload was
  created (VUID -01132), and the semaphore must be binary (VUID -03253).
  `[read from source: VkSemaphoreGetFdInfoKHR]` That the implementation must
  also report it exportable through
  `vkGetPhysicalDeviceExternalSemaphoreProperties` is `[inferred]`; the
  properties pages were not read.
- Fence export: `vkGetFenceFdKHR` with
  `VkFenceGetFdInfoKHR.handleType = VK_EXTERNAL_FENCE_HANDLE_TYPE_SYNC_FD_BIT`;
  the handle type must have been in `VkExportFenceCreateInfo::handleTypes`
  (VUID -01453). `[read from source: VkFenceGetFdInfoKHR]` The property query
  is `[inferred]`.
- Copy transference: the import tables list `SYNC_FD` as "Copy | Temporary",
  and importing a copy-transference handle type must use the `TEMPORARY`
  import flag (VUID -07307 for semaphores, -07306 for fences).
  `[read from source: VkImport*FdInfoKHR]` The export pages say only that
  export "may have side effects depending on the transference" and defer to
  the spec's importing-state sections. That export copies the payload and
  resets the object to unsignalled is therefore `[inferred]`, not confirmed.
  The handle-type pages (`VkExternal{Semaphore,Fence}HandleTypeFlagBits`) say
  `SYNC_FD` is "a POSIX file descriptor handle to a Linux Sync File or
  Android Fence", that it "owns a reference to the underlying
  synchronization primitive", and that they carry no transference or reset
  wording `[read from source]`. The implementation may produce either a Linux
  sync file or an Android fence "at the implementation's discretion"
  `[read from source: semaphore page]`; that the engine must accept only
  sync files on Linux is `[inferred]`.
- Pending signal rule: a semaphore must be signalled or have a signal
  operation pending, and that signal operation, with those it depends on,
  must already be submitted (VUID -01135, -03254); no queue may be waiting
  on it (VUID -01134). A fence must be signalled or have a signal pending
  (VUID -01454). `[read from source]` The fd can be exported before the
  work completes. `[inferred]`
- "Already signalled": for a fence, "if ... the fence is signaled at the time
  `vkGetFenceFdKHR` is called, `pFd` **may** return the value `-1` instead of
  a valid file descriptor". `[read from source: vkGetFenceFdKHR]` So `-1` is
  optional, never required. The semaphore export page has no such sentence;
  the import page says exporting a signalled semaphore may return `-1`
  `[read from source]`. The return code is `VK_SUCCESS`, the only success
  code `[read from source]`. On import, `-1` is "treated like a valid sync
  file descriptor referring to an object that has already signaled"
  `[read from source]`.
- Ownership: "Each call to `vkGetSemaphoreFdKHR` must create a new file
  descriptor and transfer ownership of it to the application"; the
  application must release it (for example `close()`), and the implementation
  sets close-on-exec where the OS supports it. `[read from source]` Import
  "transfers ownership of the file descriptor from the application to the
  Vulkan implementation", and the application must not use it after a
  successful import `[read from source: vkImportSemaphoreFdKHR]`; the
  `vkImportFenceFdKHR` has the same wording `[read from source]`. Ownership
  on a failed import is not stated on either page; that it stays with the
  application is `[inferred]` from extension Issue 1.
- Errors: export returns `VK_SUCCESS` or `VK_ERROR_OUT_OF_HOST_MEMORY`,
  `VK_ERROR_TOO_MANY_OBJECTS`, `VK_ERROR_UNKNOWN`,
  `VK_ERROR_VALIDATION_FAILED`. `[read from source]`

## 4. Mapping table

Token column: what the engine's readiness token (§3.1) would hold on the
Linux backend; that column is `[inferred]` in every row. The EGL row's other
cells are read from the EGL text; the Vulkan rows are read from the
reference pages except where marked.

| API | call | fd ownership | "already signalled" representation | what the engine token would hold | tag |
|---|---|---|---|---|---|
| EGL | `eglCreateSyncKHR(EGL_SYNC_NATIVE_FENCE_ANDROID)`, flush, `eglDupNativeFenceFDANDROID` | caller owns the dup and closes it; sync keeps its own fd | no representation in the text; `-1` is the error return only | an owned fd; `-1` is an error, not "ready now" | read from source (EGL_ANDROID_native_fence_sync v3); token content inferred |
| Vulkan semaphore | `vkGetSemaphoreFdKHR`, `SYNC_FD`, after the signalling submit | application owns the new fd and closes it | optional `-1` with `VK_SUCCESS` ("may"); never required | an owned fd, or "ready now" for `-1` | read from source (VK_KHR_external_semaphore_fd r1); token content inferred |
| Vulkan fence | `vkGetFenceFdKHR`, `SYNC_FD` | application owns the new fd and closes it | optional `-1` ("may") if signalled at export | an owned fd, or "ready now" for `-1` | read from source (VK_KHR_external_fence_fd r1); token content inferred |

Reading of the table, `[inferred]`: all three hand the caller an owned fd, so
the engine can take it as an owned fd and hand it to the backend
(`docs/sync-fences.md` §3.4: "owned by the engine on success, by the caller
on failure"). The core token stays an opaque number with no fd; the fd lives
in backend or glue code. The two APIs differ on `-1`: an error in EGL, an
optional "already signalled" in Vulkan (both read from source).

## 5. Open points

For the items core-token, ffi-fence and drm-glue. Conclusions are `[inferred]`
from the readings above.

- **core-token:** the token must express "ready now" (no fd) as well as
  "wait on this". Only the Vulkan `-1` maps to the first; the EGL `-1` is an
  error and must never be mapped to it. A Vulkan export may also return a
  real fd for an already-signalled object, so "ready now" is an option, not
  a guarantee.
- **ffi-fence:** both APIs hand the caller an owned fd, so a C entry point
  that transfers ownership to the engine on success (as §3.4 proposes) fits;
  it must say what happens to the fd on failure, and whether the engine or
  the glue calls `dup` is undecided.
- **drm-glue:** the glue must flush (EGL) or have submitted the signal
  (Vulkan) before taking the fd; the backend cannot check this, and a
  producer that exports too early can hand over a fence that never signals
  or a wrongly "ready" frame.
- **all:** two points stay unconfirmed: whether SYNC_FD export resets the
  Vulkan object to unsignalled (absent from the handle-type and get-fd pages;
  it would be in the spec's synchronization chapter, not read) and the
  exportable-properties query (absent from the pages read).
