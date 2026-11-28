# BCM2712 HVS6 dlist size, per-CRTC plane cap and dlist-exhaustion errno (source read, partly open)

Narrow retry for `docs/hvs-backend-design.md` §7 Q5. It answers three questions for the gen-6 paths
(`VC4_GEN_6_C`, `VC4_GEN_6_D`, BCM2712): (a) dlist memory size and allocation, (b) any cap on planes
per CRTC or per frame, (c) the errno when dlist space runs out. Nothing here is observed on a board.
Every claim carries a tag: **read from source**, **inferred**, or **still open**.

## 1. What was read, and what was not

- Target: `raspberrypi/linux`, branch `rpi-6.18.y`, commit `16ae2649dcfadf9d81445b1177a3191efa3cb82e`,
  files `drivers/gpu/drm/vc4/vc4_hvs.c`, `vc4_plane.c`, `vc4_crtc.c`, `vc4_drv.h`.
- **The pinned tree could not be read in this session.** Cloning and downloading from the network
  were refused, and the dependency cache holds no copy of those four files at that commit (the
  cached `rpi-linux-6.18` directory has only `vc4_crtc.c` and `vc4_kms.c`; the cache has a different
  revision of the files, see below). So no `file:line` at `rpi-6.18.y` 16ae2649 is given here:
  every such line number is **still open**.
- What exists instead:
  1. `docs/vc4-hvs-dlist-source.md` read `rpi-6.18.y` 16ae2649 on 2026-11-28 with function names, no
     line numbers. This doc relies on it for the 6.18 content (read from source, rpi-6.18.y 16ae2649,
     as reported by that doc and not re-checked here).
  2. A cached copy of the same files at `rpi-6.12.y` commit `8f5f2e15840330091c7116b2ef9454108d4bc423`
     (a different kernel from the one pinned). Its line numbers are given below as `6.12:` only to
     show where to look; they do **not** hold at 16ae2649 (read from source, rpi-6.12.y 8f5f2e15).

## 2. (a) Dlist memory size and per-CRTC allocation

| Claim | Where | Tag |
|---|---|---|
| The allocator is one `struct drm_mm dlist_mm` for all channels, no per-channel split; `HVS_NUM_CHANNELS` is 3 | `vc4_hvs.c:__vc4_hvs_alloc`, `vc4_drv.h` (`6.12: vc4_hvs.c:1605,1617`, `vc4_drv.h:351`) | read from source (rpi-6.18.y 16ae2649, via `docs/vc4-hvs-dlist-source.md`); line numbers still open |
| On gen 6 the size is read from the register `SCALER6_CXM_SIZE` into `dlist_size` and `hvs->dlist_mem_size`; `dlist_mem_size` only bounds the debugfs dumps | `vc4_hvs.c:__vc4_hvs_alloc` (`6.12: vc4_hvs.c:1589,1607`) | read from source (rpi-6.18.y 16ae2649, via the earlier doc); line numbers still open |
| A second `drm_mm_init` after the generation switch uses `HVS_BOOTLOADER_DLIST_END` (32 words) and `(SCALER_DLIST_SIZE >> 2) - 32`, so the allocator on gen 6 spans 4064 words; two permanent filter kernels take 22, leaving 4042 | `vc4_hvs.c:__vc4_hvs_alloc` (`6.12: vc4_hvs.c:1617`), `vc4_hvs_bind` | read from source (rpi-6.18.y 16ae2649, via the earlier doc); that the second call wins and the 4042 figure are inferred |
| Real `SCALER6_CXM_SIZE` of a BCM2712 | register value, not in source | still open: a board session would read the hvs dlist debugfs dump or the register |
| One contiguous block per CRTC per commit: `vc4_hvs_atomic_check` sums `vc4_plane_dlist_size()` over the CRTC's planes, adds 1 for `SCALER_CTL0_END`, and calls `vc4_hvs_alloc_dlist_entry` | `vc4_hvs.c:vc4_hvs_atomic_check` (`6.12: vc4_hvs.c:1110-1146`) | read from source (rpi-6.18.y 16ae2649, via the earlier doc); line numbers still open |
| Old blocks go on `stale_dlist_entries` and are freed after the frame counter moves, so a CRTC holds old and new block during a flip | `vc4_hvs.c:vc4_hvs_mark_dlist_entry_stale`, `vc4_hvs_dlist_free_work` | read from source (rpi-6.18.y 16ae2649, via the earlier doc); the "about twice the frame" steady state is inferred |

Status of (a): **answered at function level, line numbers still open**; board value of the memory
size still open.

## 3. (b) Cap on planes per CRTC or per frame

- No constant caps the number of planes per CRTC or per frame in the paths read. The dlist block
  size is the plane count times the per-plane words, bounded only by the free space in `dlist_mm`
  (read from source, rpi-6.18.y 16ae2649, via `docs/vc4-hvs-dlist-source.md`; its conclusion 1 and
  table in its section 5 give 449 unscaled RGB planes as the dlist-only bound on gen 6, inferred).
- Two other limits bind first on gen 6, both read from source in the same earlier doc: UPM handles,
  one per colour plane and 32 in all, failing with the "Out of upm_handles" debug message in
  `vc4_plane.c:vc6_plane_allocate_upm` (`6.12: vc4_plane.c:1166`), and LBM handles for planes with
  vertical scaling (64). The cross-plane arithmetic is inferred. Line numbers at 16ae2649 still open.
- `vc4_crtc.c` was not re-read for a plane-count check in this session (the pinned file is
  unavailable). In the cached 6.12 copy a grep of `vc4_crtc.c` for plane-count constants found none
  (read from source, rpi-6.12.y 8f5f2e15); whether 6.18 matches is **still open**.
- Planes beyond the registered ones: the plane count is set by what `vc4_plane_init` registers,
  which `docs/bcm2712-plane-count-source.md` covers; not repeated here.

Status of (b): **answered "no dedicated cap, UPM and dlist space bind"** at function level, line
numbers and the `vc4_crtc.c` check at the pin still open.

## 4. (c) Errno when dlist space runs out

- `vc4_hvs_alloc_dlist_entry` returns `ERR_PTR(-ENOMEM)` if the `kzalloc` fails. If
  `drm_mm_insert_node` fails it logs "Failed to allocate DLIST entry", frees every stale entry,
  retries once, and returns `ERR_PTR(ret)` with the retry's `drm_mm_insert_node` error, which is
  not shown in the cached copy's visible lines as a fixed value: `drm_mm_insert_node` reports a full
  range as `-ENOSPC` (inferred from the `drm_mm` API, not read in this session).
- `vc4_hvs_atomic_check` returns `PTR_ERR(alloc)` on that error, so the check (and with it a
  TEST_ONLY commit) fails with the allocator's errno. That is `-ENOSPC` in the usual full-range case
  (inferred), `-ENOMEM` on allocation failure.
- Source: `6.12: vc4_hvs.c:597-646` (allocator) and `1110-1146` (check) in rpi-6.12.y 8f5f2e15
  (read from source, rpi-6.12.y 8f5f2e15). That the 6.18 pin has the same logic comes from the
  earlier doc's description of `vc4_hvs_alloc_dlist_entry` (stale entries freed, one retry); its
  errno handling at 16ae2649 was not read: **still open** for the exact errno and line at the pin.

Status of (c): **still open at the pin**; 6.12 shows `PTR_ERR(alloc)` from `vc4_hvs_atomic_check`.

## 5. What a board session would have to measure

Not claimed here; listed so a later session can close the open parts.

1. Read the dlist size of a BCM2712 (hvs dlist debugfs dump or `SCALER6_CXM_SIZE`).
2. Grow a TEST_ONLY frame (many unscaled planes on one CRTC, using the registered planes) and
   record the errno at the point it is refused; the registered plane count (see
   `docs/bcm2712-plane-count-source.md`) may stop it before the dlist does, so the UPM handle limit
   is the likelier first refusal.
3. Fetch the four files at 16ae2649 (needs network access) and add the `file:line` citations to
   this doc.

## 6. Summary

| Question | Answer | Tag |
|---|---|---|
| (a) size and allocation | 4064-word `drm_mm` range, 4042 after kernels, one block per CRTC commit; register size unread | read from source (earlier doc) at function level; lines and register value still open |
| (b) plane cap | none dedicated; UPM (32 handles) binds first | read from source (earlier doc); inferred arithmetic; lines still open |
| (c) errno | `PTR_ERR` of the allocator from `vc4_hvs_atomic_check`; `-ENOSPC` likely | still open at the pin; `-ENOSPC` inferred |
