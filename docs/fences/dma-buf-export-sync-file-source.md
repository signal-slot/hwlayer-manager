# DMA_BUF_IOCTL_EXPORT_SYNC_FILE / IMPORT_SYNC_FILE: what the source says

Supports [docs/sync-fences.md](../sync-fences.md) §3.2 (Linux DRM backend:
`IN_FENCE_FD` for a buffer whose producer gives no explicit fence). Scope is
these two ioctls only. The comparison of implicit and explicit sync belongs
to `docs/fences/implicit-sync.md` and is not repeated here. Nothing here was
run: no kernel module, DRM, udev or seat setting was touched, and no board
was used. Nothing is a hardware claim.

## Pin

- Tag: `v6.6` of the stable kernel tree (`linux.git`), the baseline used by
  the other notes in this directory.
- Commit: `ffc253263a1375a65fa6c9f62a893e9767fbebfa` (the commit the tag
  `v6.6` dereferences to; the tag object is
  `5260836abb7056beed3f3f0d0e4262c11f36f0d0`), as listed by `git ls-remote
  --tags` on 2026-11-29.
- Files read, and only these:
  `drivers/dma-buf/dma-buf.c` and `include/uapi/linux/dma-buf.h`. No caller
  was read. Both were fetched with `curl` from
  `git.kernel.org/.../stable/linux.git/plain/<path>?id=<commit above>` into
  `$TMPDIR` on 2026-11-29 (single-file fetches, not a clone and not a
  `git fetch`), and read there. Line numbers below are of those files:
  `dma-buf.h` 78-84 (`DMA_BUF_SYNC_*`), 88-138 (export struct and comment),
  140-168 (import struct), 179-180 (ioctl numbers);
  `dma-buf.c` 335-390 (`dma_buf_export_sync_file`), 392-437
  (`dma_buf_import_sync_file`), 483-488 (dispatch inside `#if
  IS_ENABLED(CONFIG_SYNC_FILE)`).
  The first read of these files, by a fetch tool on a GitHub mirror of tag
  `v6.6`, gave identical text for every statement below.

Tags: **read from source (v6.6)** is a statement about the named function or
struct at that tag. **inferred** is a conclusion from it, from an unread file
or from memory, and was not seen to happen.

## 1. What the ioctls are

| Statement | Tag |
| --- | --- |
| `DMA_BUF_IOCTL_EXPORT_SYNC_FILE` is `_IOWR('b', 2, struct dma_buf_export_sync_file)` and `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` is `_IOW('b', 3, struct dma_buf_import_sync_file)`. Each struct is `{ __u32 flags; __s32 fd; }`, with no padding field. | read from source (v6.6) (`dma-buf.h`) |
| Export takes a snapshot of the fences on the dma-buf at call time as a new `sync_file` fd. The header says it "takes a snapshot of the current fences on the dma-buf for waiting later instead of waiting immediately". | read from source (v6.6) (`dma-buf.h`, comment on `struct dma_buf_export_sync_file`) |
| Import inserts the fences of a `sync_file` into the dma-buf's reservation object for later implicitly synchronized users. | read from source (v6.6) (`dma_buf_import_sync_file`) |
| The case labels and both functions sit inside `#if IS_ENABLED(CONFIG_SYNC_FILE)`; without that option `dma_buf_ioctl` falls to `default` and returns `-ENOTTY`. | read from source (v6.6) (`dma_buf_ioctl`) |

## 2. What the exported sync_file waits on

| Flags passed to export | The returned sync_file waits on | Tag |
| --- | --- | --- |
| `DMA_BUF_SYNC_READ` only | the writers of the dma-buf. The header says this is "equivalent to `poll()` with `POLLIN`". | read from source (v6.6) (`dma-buf.h`) |
| `DMA_BUF_SYNC_WRITE` | all users, read and write. "Equivalent to `poll()` with `POLLOUT`". | read from source (v6.6) (`dma-buf.h`) |
| `READ \| WRITE` | the same as `WRITE` alone. | read from source (v6.6) (`dma-buf.h`) |

Details of `dma_buf_export_sync_file`:

- Any bit other than `READ`/`WRITE` returns `-EINVAL`, and so does zero
  flags. (read from source (v6.6))
- It picks `usage = dma_resv_usage_rw(arg.flags & DMA_BUF_SYNC_WRITE)` and
  calls `dma_resv_get_singleton(dmabuf->resv, usage, &fence)`. (read from
  source (v6.6))
- `dma_resv_usage_rw(write)` is `return write ? DMA_RESV_USAGE_READ :
  DMA_RESV_USAGE_WRITE;` (`include/linux/dma-resv.h:135`, identical text at
  `v6.6` and `v6.12`; the comment at 128-133 says a new write waits for
  existing reads and writes, a new read only for existing writes). So export
  with `WRITE` collects at `READ` usage and gets writers and readers; export
  with `READ` only collects at `WRITE` usage and gets writers (and kernel
  fences). The table above is therefore unchanged. (read from source (v6.6
  and v6.12, `dma-resv.h:126-135`); that a collect at usage U sees fences
  stored with usage `<= U` is in `dma-resv.c`, not read at v6.6, see
  [implicit-sync-prepare-fb-source.md](implicit-sync-prepare-fb-source.md)
  for v6.12, `dma-resv.c:402, 507`)
- Correction, 2026-12-12: this page first said `dma_resv_usage_rw` "returns
  the write usage for true and the read usage for false" and marked it
  inferred, because `dma-resv.h` was not read. That was wrong: it is the
  reverse (write=true gives the READ usage, a writer waits for readers too).
  The header was read at `v6.6` and `v6.12` on 2026-12-12 (fetched into
  `$TMPDIR`; `v6.12` is tag object `06090c9b622a`, commit
  `adc218676eef`). The conclusions drawn from it hold, by the ordering
  `KERNEL < WRITE < READ < BOOKKEEP`: `READ` flag selects writers, `WRITE`
  flag selects writers and readers. (read from source (v6.12,
  `dma-resv.h:135`))
- `DMA_RESV_USAGE_KERNEL` and `DMA_RESV_USAGE_BOOKKEEP` are not named in
  either function. (read from source (v6.6))
- If the reservation object has no matching fence, the function wraps
  `dma_fence_get_stub()` in the `sync_file`; a wait on it returns at once.
  (read from source (v6.6))
- The fd is created with `O_CLOEXEC` and installed only after
  `copy_to_user` succeeded. The input value of `fd` is ignored. (read from
  source (v6.6))
- Several fences are returned as one fence by `dma_resv_get_singleton`; the
  fence type of that merge is in `dma-resv.c`, which was not read.
  (inferred)
- Whether an error on a merged fence is visible on the `sync_file` is not
  shown by these two files. (inferred, unverified)

Import: same flag checks. The `fd` must be a `sync_file`
(`sync_file_get_fence` returning NULL gives `-EINVAL`). `WRITE` adds the
fences with write usage, otherwise read usage. A `sync_file` with no fences
makes the ioctl a successful no-op. (read from source (v6.6),
`dma_buf_import_sync_file`)

What import adds, given the above: the `WRITE` flag stores the fence with
`DMA_RESV_USAGE_WRITE`, so a later export with either flag, and an implicit
wait by a reader, sees it. The `READ` flag stores it with `DMA_RESV_USAGE_READ`;
an export with `READ` only (collect at `WRITE` usage) does not see it, only an
export with `WRITE` does. Import's usage choice is the inverse of
`dma_resv_usage_rw`. (read from source (v6.6 `dma-buf.c`; v6.12 in
implicit-sync-prepare-fb-source.md, `dma-buf.c:431-432`); the iterator rule is
read from source (v6.12, `dma-resv.c:507`), not at v6.6)

## 3. Which kernel introduced them

The two files at `v6.6` contain both ioctls, so they exist in v6.6.
(read from source (v6.6))

The release that first had them cannot be read from a single tagged file. I
believe they arrived in v6.0 (Faith Ekstrand's series for Vulkan/dma-buf
interop in 2022). (inferred, from memory, not checked against a tag; the
sibling note `fence-kernel-versions` owns the version table and should
settle it with `git log -S`.)

## 4. An implicit dma-buf fence as `IN_FENCE_FD` for composition-drm

Situation: a producer (GL, a video decoder, a driver that attaches fences to
the dma-buf's reservation object) gives the engine a dma-buf fd and no
explicit fence.

Procedure (inferred from §2 and from the `IN_FENCE_FD` text of
[sync-fences.md §3.2](../sync-fences.md)):

1. After the producer has submitted its work, call
   `DMA_BUF_IOCTL_EXPORT_SYNC_FILE` on the dma-buf fd with
   `DMA_BUF_SYNC_READ`. The display only reads the buffer, so it needs the
   writers' fences and not other readers'. (inferred)
2. Store the returned fd as the buffer's acquire fence in the backend, as
   §3.2 describes for an explicit fence. At commit, set `IN_FENCE_FD` on the
   plane to that fd. The kernel takes its own reference, so the fd can be
   closed after the commit ioctl (per §3.2; the DRM side is not read here).
   (inferred)
3. If the reservation object had no writer fence, the fd is already
   signalled (stub fence), and `IN_FENCE_FD` is harmless. (inferred from the
   stub in §2)

Limits that the source shows:

- It is a snapshot. Fences a producer adds after the export call are not
  covered. The header says userspace must exclude other submitters itself if
  it wants ordering. The caller must therefore export after the last
  submission for that frame and not before. (read from source (v6.6),
  comment in `dma-buf.h`; the consequence for the engine is inferred)
- `READ` is not enough if the engine wants to know that no other reader still
  uses the buffer before it hands the buffer back to a producer to overwrite;
  that needs `WRITE`, which waits on readers too. (inferred)
- The ioctl needs `CONFIG_SYNC_FILE`. A kernel without it returns `-ENOTTY`;
  the backend should then fall back to no fence and rely on the producer's
  own promise (the existing `finish_write` / not-ready path). (read from
  source (v6.6) for the `-ENOTTY`; the fallback is a design suggestion,
  inferred)
- Whether the display driver also waits on the implicit fences of the
  framebuffer on its own, so that the export is redundant, depends on the
  DRM helper used by the driver. Not read here; see
  `docs/fences/implicit-sync.md`. (inferred, not verified)
- The reverse direction (`IMPORT_SYNC_FILE`, e.g. to publish an out-fence
  from `OUT_FENCE_PTR` to an implicit-sync consumer) is available by the
  same reading (`WRITE` makes all later implicit users wait). (inferred)

## 5. Not verified

Wrapped in code: `crates/composition-fd/src/dma_buf.rs` now wraps
`DMA_BUF_IOCTL_IMPORT_SYNC_FILE` and `DMA_BUF_IOCTL_EXPORT_SYNC_FILE`
(`import_sync_file`, `export_sync_file`). Host-tested only (request numbers
checked against the uapi header, struct layouts, error paths including an
unchanged `ENOTTY`); not run on a board and not against a real dma-buf.

- Run since (update, observed 2026-12-12; the line before this one in the original read "No run"): `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` was called on the OK3572-C ([`implicit-sync-ok3572-c-2026-12-12.md`](implicit-sync-ok3572-c-2026-12-12.md), portability evidence only, n=1) and in the vkms VM ([`vkms-vm-test-2026-12-12-implicit.md`](vkms-vm-test-2026-12-12-implicit.md), a VM result, not hardware). Both used a `sw_sync` fence, not a producer. The export direction was not run.
- Original text: no ioctl was called, on vkms or elsewhere.
- Errors: how a fence error on a merged export is reported was not read.
- Introduction release: §3, unverified.
