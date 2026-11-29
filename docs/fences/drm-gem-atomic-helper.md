# drm_gem_atomic_helper.c: implicit and explicit plane fences

This note supports [`../sync-fences.md`](../sync-fences.md) §3.2 (DRM backend) and §7 (open questions). It reads one kernel file. It is not a hardware measurement, and it claims none of M1 to M3. Nothing here was run on vkms or on a board.

## Source and tags

- File read: `drivers/gpu/drm/drm_gem_atomic_helper.c`, and only that file.
- Release: **Linux 6.12.119**. This is the `VERSION`/`PATCHLEVEL`/`SUBLEVEL` of the Makefile of a local Raspberry Pi kernel tree (branch `rpi-6.12.y`, tag `oldstable_20261127`, commit 8f5f2e15840330091c7116b2ef9454108d4bc423). It is a vendor tree on the 6.12 stable series, **not** an upstream `v6.12` tag. No upstream tag could be fetched: the node's network fetch was refused, so the sparse clone the task describes was not made.
- Whether the vendor tree differs from upstream in this file is not known (`not read`: no upstream copy was compared). The function below is the stock one as far as its comments and code show.
- The function text and comments were read in full from a loose local copy of this file (a copy identical to the file of an NXP `lf-6.6.52-2.2.2` tree). The 6.12.119 file was only checked by a keyword search (`grep`): the same lines, 118 to 198, carry the same function signature, `usage` selection, `dma_resv_get_singleton`, chain code and kernel-doc as quoted here. The two files are not identical as a whole; the difference was not examined (not read). So the text of lines 118 to 198 is read from source for a 6.6 vendor tree and matched by keywords at 6.12.119.
- Tags used below: **read from source (Linux 6.12.119)**, **inferred**, **not read**. Line numbers are those of the 6.12.119 file.

Related notes: `docs/fences/implicit-sync.md`, `docs/fences/drm-core-atomic-uapi.md` and `docs/fences/drm-core-atomic-helper.md` do not exist on this tip, so they are not linked. The vkms, vc4 and i.MX95 notes already in this directory give the driver side.

## 1. How `drm_gem_plane_helper_prepare_fb` collects implicit fences

- The function is at lines 135 to 198. It is exported with `EXPORT_SYMBOL_GPL`. Its kernel-doc says it can be used as `&drm_plane_helper_funcs.prepare_fb` and is the default `prepare_fb` for GEM drivers that provide none (lines 118 to 134). Tag: read from source (Linux 6.12.119).
- The `DOC: overview` says all drivers should call it from their `prepare_fb`, and that it "sets the plane's fence from the framebuffer so that the DRM core can synchronize access automatically" (lines 24 to 30). Tag: read from source (Linux 6.12.119).
- It starts with `fence = dma_fence_get(state->fence)` (line 138), so it begins from whatever fence is already in the plane state. It returns 0 at once if `state->fb` is NULL (line 143). Tag: read from source (Linux 6.12.119).
- It loops over `state->fb->format->num_planes` (line 161). For each it takes the GEM object with `drm_gem_fb_get_obj` and returns `-EINVAL` if there is none (lines 162 to 168). For each object it calls `dma_resv_get_singleton(obj->resv, usage, &new)` (line 170). This returns one fence that stands for the reservation fences of that usage level. An error jumps to `error`, which drops the fence it held and returns the error (lines 194 to 197). Tag: read from source (Linux 6.12.119).
- `usage` is `DMA_RESV_USAGE_WRITE` when no fence was set beforehand, and `DMA_RESV_USAGE_KERNEL` when one was (line 159). Tag: read from source (Linux 6.12.119).
- The results are combined. With no fence yet, `fence = new` (lines 185 to 187). With a fence and a new one, it allocates a `dma_fence_chain` and links them with `dma_fence_chain_init(chain, fence, new, 1)` (lines 174 to 183). `-ENOMEM` is returned if the chain cannot be allocated. At the end the old `state->fence` reference is dropped and `state->fence` is set to the result (lines 190 to 192). Tag: read from source (Linux 6.12.119).
- The kernel-doc still says "exclusive fence" (line 122), but the code uses `dma_resv` usage levels, not the old exclusive-fence slot. Tag: read from source (Linux 6.12.119), as a remark on the comment.
- That the `WRITE` level covers kernel-usage and write-usage fences, and not read-usage ones, is a property of `dma_resv`, which this task did not read. Tag: inferred (from the names, and from the comment that the kernel level is the narrower one). A reader that needs the exact rule must read `drivers/dma-buf/dma-resv.c` and `include/linux/dma-resv.h`: not read.
- What the DRM core does with `state->fence` afterwards (the wait before the hardware update) is in `drm_atomic_helper.c`, not read here. Tag: not read.

## 2. An explicit `IN_FENCE_FD` set by user space

- If `state->fence` is already set when the helper runs, the helper does not replace it and does not wait on both writer fences. It keeps the explicit fence, drops the usage level to `DMA_RESV_USAGE_KERNEL`, and chains any kernel-usage fences of the buffers to it. The comment on lines 146 to 157 says: "Only add the kernel fences here if there is already a fence set via explicit fencing interfaces on the atomic ioctl. This way explicit fencing can be used to overrule implicit fencing". Tag: read from source (Linux 6.12.119).
- So the result is a **merge of the explicit fence with the buffers' kernel-usage fences, not a merge with their writer fences**. The implicit writer fences (for example a GPU job that another process attached to a shared dma-buf) are not waited on. In wording: explicit overrules implicit for writers; kernel fences are still added. Tag: read from source (Linux 6.12.119) for the code and comment. That "kernel-usage fences" means things like buffer moves and clears, and not writers, is inferred.
- The comment gives the reason: one buffer on two screens with different refresh rates. Implicit sync would clamp rendering to the slower screen. The comment also says that a driver that obeys both fences "will break all the benefits of explicit fencing" (lines 150 to 157). Tag: read from source (Linux 6.12.119).
- The source of the explicit fence, that is whether `IN_FENCE_FD` is what fills `state->fence` before `prepare_fb`, is in `drm_atomic_uapi.c`. The helper's comment says "set via explicit fencing interfaces on the atomic ioctl", which does not name the property. Tag: inferred that this is `IN_FENCE_FD`. The uapi side is: not read.
- Since which version: the file has no comment that dates the behaviour, and its history was not read. Tag: inferred that it is not older than the `dma_resv` usage levels (`DMA_RESV_USAGE_*`) that the code uses, which are in 6.12 by the evidence of this file. No version is claimed beyond "present in 6.12.119". Earlier behaviour: not read.

## 3. A driver that does not use this helper

- The helper only acts if a driver calls it, or if the DRM core falls back to it as the default `prepare_fb` for GEM drivers with no callback (kernel-doc, lines 132 to 133). The fallback itself lives in the core and was not read. Tag: read from source (Linux 6.12.119) for what the doc comment says; the core side is not read.
- A driver with its own `prepare_fb` that never sets `plane_state->fence` from the framebuffer does not collect implicit writer fences through this path. It could still wait on `dma_resv` in some other way. Tag: inferred. This file cannot show what any given driver does. For the drivers read so far, see the per-driver notes (vkms, vc4, i.MX95) in this directory; they are separate reads, each with its own tags.
- Consequence for a caller that relies only on the engine's acquire fence: the acquire fence becomes `IN_FENCE_FD`, which is the explicit fence. Then (a) with this helper, it is the only writer wait; implicit writer fences are skipped by design (section 2); (b) without the helper, it is also the only writer wait unless the driver adds its own. In both cases the guarantee comes from the explicit fence alone. Tag: inferred, from sections 1 and 2.
- A caller that sets **no** `IN_FENCE_FD` and depends on implicit sync gets a wait only on a driver that runs this helper (or an equivalent). Tag: inferred. This is the current state of the DRM backend (sync-fences §1.2: no fence properties are set).

## 4. What this means for SoW §7 in our DRM backend

All points here are inferred. They follow from sections 1 to 3 and from `docs/sync-fences.md`; none was run.

- With `IN_FENCE_FD` set, the buffer's own writer fences are ignored by this helper. "No scanout of a partially rendered buffer" then holds only if the engine's acquire fence covers all the writes to the buffer. A producer that writes to a buffer and does not export its work as an acquire fence is not protected by the kernel in that case. Tag: inferred.
- Without `IN_FENCE_FD`, a driver using this helper waits on the implicit writer fences, so a producer that attaches its work to the dma-buf is covered, but a producer whose buffers carry no `dma_resv` fences (for example a CPU writer, or a buffer from a driver that does not attach fences) is covered only by the caller's promise (`Engine::finish_write`). Tag: inferred.
- So the readiness token of §3.1 must be backed by an acquire fence for every producer that is not known to publish implicit fences. A token that stays "signalled by promise" is the same guarantee as today. Tag: inferred.
- Mixing both is safe for ordering, because the kernel fences are chained in anyway (section 2). It is not a way to get both writer waits. A design that wants the implicit writer wait on top of the explicit one would have to wait on the dma-buf itself in user space before it sets `IN_FENCE_FD`. That is a design option, not something this file shows. Tag: inferred.
- Whether a particular target driver calls this helper, and whether it waits some other way, decides how far this reasoning holds on that board. This file says nothing about a board. Tag: not read. Any statement about hardware is outside this note and needs the M1 plan's board check (plan #453).

## Not read

- `dma-resv.c`, `drm_atomic_helper.c`, `drm_atomic_uapi.c` and any driver: not read for this note.
- The upstream `v6.12` tag and the history of this file: not read.
