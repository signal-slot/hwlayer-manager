# vkms and fences: what the kernel source says

Answers question 2 of [docs/sync-fences.md](../sync-fences.md) §7 ("does
vkms implement `IN_FENCE_FD`?") and fixes which `sync_file` sources a vkms
test can use. Nothing here was run. No vkms module was loaded and no DRM,
udev or seat setting was touched on the node that wrote this note.

Evidence tags: **read from source** is a statement about a function in the
tree at the pinned tag, written as `file:function`. **inferred** is a
conclusion drawn from that source and not seen to happen. Line numbers are
at the tag given in the column header and move between tags.

Pinned trees (sparse checkouts of the stable kernel tree, `drivers/gpu/drm`,
`drivers/dma-buf`), read 2026-11-28:

| Label | Tag | Why |
| --- | --- | --- |
| v6.6 | `v6.6` | the baseline named in the plan |
| v7.3 | `v7.3.6` | newest stable tag that existed on 2026-11-28 |

Everything below holds for both tags unless a row says otherwise. The LTS
tags between the pins (`v6.12`, `v6.12.123`, `v6.18`, `v6.18.71`, read
2026-12-23) are in [section 9](#9-kernels-between-the-pins), which also
corrects three claims of sections 1, 3, 4.1 and 7 at every tag.

## 1. Short answers

| Question | Answer | Tag |
| --- | --- | --- |
| Do vkms planes carry `IN_FENCE_FD`? | Yes. The DRM core attaches it to every plane of an atomic driver; vkms adds nothing and removes nothing. | read from source |
| Does the CRTC carry `OUT_FENCE_PTR`? | Yes, same mechanism, on the vkms CRTC. | read from source |
| Does vkms wait for an in-fence on a blocking commit? | Yes, in the core before the state swap. | read from source |
| Does vkms wait for an in-fence on a `DRM_MODE_ATOMIC_NONBLOCK` commit? | No. Its own `atomic_commit_tail` never calls `drm_atomic_helper_wait_for_fences`. A pending in-fence is held in the plane state and not waited on. **Corrected in section 9.3: the core waits before it calls the vkms hook.** | read from source (absence of the call), consequence inferred |
| Is the `OUT_FENCE_PTR` fence signalled? | Yes, when the flip event is delivered at the next simulated vblank. | read from source |
| Fence sources for a test | CRTC out-fence of an earlier commit (always); writeback out-fence (default module parameters); `sw_sync` (only if the kernel has `CONFIG_SW_SYNC`). | read from source |

The nonblocking row decides how a test is written (section 5): an in-fence
test against vkms has to use a blocking commit to prove that the driver
waits.

## 2. Where `IN_FENCE_FD` and `OUT_FENCE_PTR` come from

| Fact | Source | Tag |
| --- | --- | --- |
| The two properties are created once per device as standard properties (`prop_in_fence_fd` is a signed-range `IN_FENCE_FD`, `prop_out_fence_ptr` a range `OUT_FENCE_PTR`). | `drivers/gpu/drm/drm_mode_config.c:drm_mode_create_standard_properties` (v6.6 line 295 and 301) | read from source |
| Every plane of a driver with `DRIVER_ATOMIC` gets `IN_FENCE_FD` with default -1. | `drivers/gpu/drm/drm_plane.c:__drm_universal_plane_init` (v6.6 line 340, v7.3 line 467) | read from source |
| Every CRTC of a driver with `DRIVER_ATOMIC` gets `OUT_FENCE_PTR` with default 0. | `drivers/gpu/drm/drm_crtc.c:__drm_crtc_init_with_planes` (v6.6 line 316, v7.3 line 319) | read from source |
| vkms sets `DRIVER_MODESET \| DRIVER_ATOMIC \| DRIVER_GEM`, so both conditions hold. | `drivers/gpu/drm/vkms/vkms_drv.c:vkms_driver` (`driver_features`) | read from source |
| `DRM_VKMS` selects `DRM_KMS_HELPER`, and `DRM` selects `SYNC_FILE`, so the sync_file code the properties need is always built when vkms is. | `drivers/gpu/drm/Kconfig:DRM` (`select SYNC_FILE`, v6.6 line 18, v7.3 line 15) | read from source |
| vkms uses no private plane or CRTC properties for fences and has no fence code of its own; the only `dma_fence` calls in `drivers/gpu/drm/vkms/` are `dma_fence_begin_signalling` and `dma_fence_end_signalling` (lockdep annotations around the vblank timer). | `grep fence drivers/gpu/drm/vkms/*.c` at both tags | read from source |
| Since every plane gets the property, the overlay and cursor planes (`enable_overlay=1`, `enable_cursor=1`, as `scripts/vkms-vm-test.sh` sets them) carry it as well as the primary plane. | `drivers/gpu/drm/vkms/vkms_plane.c:vkms_plane_init` calls `drm_universal_plane_init`; the attach is in the core | inferred |

A client that checks "does the driver list the property" (the rule of
sync-fences §3.2) therefore finds both on vkms.

## 3. What the core does with them (vkms uses the atomic helpers)

| Step | Source | Tag |
| --- | --- | --- |
| `IN_FENCE_FD` set: a second set on the same plane state is `-EINVAL`; `-1` means no fence; otherwise `sync_file_get_fence(fd)` and a bad fd is `-EINVAL`. The fence is stored in `plane_state->fence`. The fd is not consumed (the caller still owns it). | `drivers/gpu/drm/drm_atomic_uapi.c:drm_atomic_plane_set_property` (v6.6 line 528, v7.3 line 551) | read from source |
| `IN_FENCE_FD` read back always returns -1. | `drm_atomic_uapi.c:drm_atomic_plane_get_property` (v6.6 line 617, v7.3 line 665) | read from source |
| `OUT_FENCE_PTR` set: a NULL pointer is ignored, otherwise the kernel writes -1 to the user pointer at once (so a faulting pointer fails the commit) and remembers the pointer for the CRTC. | `drm_atomic_uapi.c:drm_atomic_crtc_set_property` (v6.6 line 450 to 459) | read from source |
| At commit, for each CRTC with an out-fence pointer a pending vblank event is created even without `DRM_MODE_PAGE_FLIP_EVENT`, a fence is made by `drm_crtc_create_fence` and attached to that event (`event->base.fence`), and a sync_file fd is written to the pointer. With `DRM_MODE_ATOMIC_TEST_ONLY` the function returns first, so no fence is made. | `drm_atomic_uapi.c:prepare_signaling`, `setup_out_fence` (v6.6 line 1155 and 1134); `drivers/gpu/drm/drm_crtc.c:drm_crtc_create_fence` | read from source |
| A failed commit writes -1 to the out-fence pointer again. | `drm_atomic_uapi.c` doc comment of OUT_FENCE_PTR and the unwind in `drm_mode_atomic_ioctl` | read from source (comment); unwind traced in section 9.3 |
| Implicit sync is skipped when an explicit fence is set: `drm_gem_plane_helper_prepare_fb` only adds kernel fences when `state->fence` is already set, and otherwise adds the write fence of the buffer. vkms calls it from its `prepare_fb`. | `drivers/gpu/drm/drm_gem_atomic_helper.c:drm_gem_plane_helper_prepare_fb` (v6.6 line 135); `drivers/gpu/drm/vkms/vkms_plane.c:vkms_prepare_fb` (v6.6 line 160 and 172, v7.3 line 181 and 193) | read from source |

## 4. How the flip event follows the fence

### 4.1 In-fence

| Fact | Source | Tag |
| --- | --- | --- |
| A blocking commit (no `DRM_MODE_ATOMIC_NONBLOCK`) calls `drm_atomic_helper_wait_for_fences(dev, state, true)` before `drm_atomic_helper_swap_state`. That is an interruptible `dma_fence_wait` on every plane with a fence, then the fence is released. The ioctl therefore blocks until the fence signals; a signal interrupts it. | `drivers/gpu/drm/drm_atomic_helper.c:drm_atomic_helper_commit` (v6.6 line 2031, v7.3 line 2279) and `drm_atomic_helper_wait_for_fences` (v6.6 line 1594) | read from source |
| The wait with `pre_swap = false` is made in the default `commit_tail`, and only there. | `drm_atomic_helper.c:commit_tail` (v6.6 line 1816, v7.3 line 2064) | read from source |
| vkms installs its own `atomic_commit_tail`, so the default `commit_tail` helper is not used. That function runs `commit_modeset_disables`, `commit_planes`, `commit_modeset_enables`, `fake_vblank`, `commit_hw_done`, `wait_for_flip_done`, flushes the composer work and cleans up the planes. It has no fence wait. **Corrected in section 9.3: the hook replaces `drm_atomic_helper_commit_tail`, not the static `commit_tail` that calls it after its own fence wait.** | `drivers/gpu/drm/vkms/vkms_drv.c:vkms_atomic_commit_tail` and `vkms_mode_config_helpers` (v6.6 line 64 and 147, v7.3 line 65 and 130) | read from source |
| Consequence: a nonblocking commit with a pending in-fence is not held back by vkms. The new framebuffer becomes the plane state, the composer reads it at the next simulated vblank and the flip event is delivered, whether or not the in-fence has signalled. vkms therefore does not enforce "no scanout of an unready buffer" for nonblocking commits. **Corrected in section 9.3.** | the two rows above | inferred |
| An in-fence that is already signalled behaves like no fence in both modes. | `dma_fence_wait` on a signalled fence returns at once | inferred |

### 4.2 Out-fence and the vblank timer

| Fact | Source | Tag |
| --- | --- | --- |
| `vkms_crtc_atomic_flush` takes the pending event of the CRTC state. If `drm_crtc_vblank_get` fails, it sends the event at once (`drm_crtc_send_vblank_event`); otherwise it arms it for the next vblank (`drm_crtc_arm_vblank_event`). | `drivers/gpu/drm/vkms/vkms_crtc.c:vkms_crtc_atomic_flush` (v6.6 line 247, v7.3 line 170 to 183) | read from source |
| `drm_crtc_vblank_on` is called from the CRTC enable, so vblank is on while the CRTC is active and the armed path is the normal one. | `vkms_crtc.c:vkms_crtc_atomic_enable` (v6.6); v7.3 uses `drm_crtc_vblank_atomic_enable` | read from source |
| v6.6: vblank is produced by an `hrtimer` that `vkms_enable_vblank` starts with the period `vblank->framedur_ns` (the mode's frame duration). On each expiry `vkms_vblank_simulate` forwards the timer, calls `drm_crtc_handle_vblank` under `output->lock`, then queues the composer work. | `vkms_crtc.c:vkms_enable_vblank` (line 62), `vkms_vblank_simulate` (line 12) | read from source |
| v7.3: the hrtimer moved into the DRM core. `drm_crtc_vblank_start_timer` starts it, `drm_vblank_timer_function` forwards it and calls the CRTC hook `handle_vblank_timeout`, which vkms sets to `vkms_crtc_handle_vblank_timeout` (calls `drm_crtc_handle_vblank`, queues the composer work). Behaviour is the same. | `drivers/gpu/drm/drm_vblank.c:drm_vblank_timer_function` (line 2175); `vkms_crtc.c:vkms_crtc_handle_vblank_timeout` (line 16) | read from source |
| `drm_crtc_handle_vblank` delivers the armed event through `send_vblank_event`, which calls `drm_send_event_timestamp_locked`. `drm_send_event_helper` signals `e->fence` with the vblank timestamp (`dma_fence_signal_timestamp`) and drops the reference, then queues the user event. The sync_file from `OUT_FENCE_PTR` thus signals at the same moment the `DRM_EVENT_FLIP_COMPLETE` becomes readable. | `drivers/gpu/drm/drm_vblank.c:send_vblank_event` (v6.6 line 1024); `drivers/gpu/drm/drm_file.c:drm_send_event_helper` (v6.6 line 776 to 792, v7.3 line 757) | read from source |
| Timing: the delay from commit to out-fence signal is between 0 and one frame period. The composer work runs on a workqueue after the timer, and `vkms_atomic_commit_tail` flushes it (`flush_work`) before it returns, so the composed frame exists when a blocking commit returns. | `vkms_drv.c:vkms_atomic_commit_tail`; `vkms_crtc.c` | inferred |
| The out-fence is a "retire" fence of the commit: it means the commit's new state is on screen (here: latched at vblank). It is not a fence of the previous buffer's release. A release signal for the old buffer has to be derived from it (sync-fences §3.2). | `DRM_MODE_ATOMIC` doc of `OUT_FENCE_PTR` in `drm_atomic_uapi.c` | read from source (doc comment) |

## 5. `sync_file` sources inside a vkms VM

| Source | Works in vkms? | What it needs | Notes | Tag |
| --- | --- | --- | --- | --- |
| CRTC `OUT_FENCE_PTR` of an earlier commit, used as the next commit's `IN_FENCE_FD` | Yes | nothing beyond vkms (`SYNC_FILE` is selected by `DRM`) | Always available. The fence signals at the next simulated vblank, so it is short-lived: it tests the fd plumbing and the "fence from the same device" path, not a long wait. | read from source |
| Writeback out-fence (`WRITEBACK_OUT_FENCE_PTR` on the writeback connector), used as an in-fence | Yes, on default parameters | `enable_writeback` (default true at both tags: `vkms_drv.c:enable_writeback`), `DRM_WRITEBACK` support in the kernel build | The writeback connector commit queues a job (`vkms_writeback.c:vkms_wb_atomic_commit` calls `drm_writeback_queue_job`) and sets `wb_pending`. `vkms_composer_worker` composes into the writeback buffer and calls `drm_writeback_signal_completion(&out->wb_connector, 0)`, which signals the fence made by `drm_writeback_get_out_fence`. So it signals one composer run after the next vblank. Per the property doc, user space has to wait for it before another commit touching the same CRTC, planes or connector. | read from source |
| `sw_sync` timeline (`/sys/kernel/debug/sync/sw_sync`) | Only if the kernel has `CONFIG_SW_SYNC` | `SW_SYNC` (bool, default n, `depends on SYNC_FILE` and `DEBUG_FS`) and `debugfs` mounted | Open the file, `SW_SYNC_IOC_CREATE_FENCE` (`_IOWR('W', 0, struct sw_sync_create_fence_data)`) returns a sync_file fd for a chosen value on the timeline, and `SW_SYNC_IOC_INC` (`_IOW('W', 1, __u32)`) advances the timeline and signals fences up to it. This is the only source that stays pending until the test decides, so it is the one that can prove "the commit waits" and "a never-signalled fence is a timeout". Needs root. | read from source: `drivers/dma-buf/Kconfig:SW_SYNC`; `drivers/dma-buf/sync_debug.c` (creates `sync/sw_sync`, v6.6 line 176 to 185, v7.3 line 117 to 119); `drivers/dma-buf/sw_sync.c` (ioctl numbers, v6.6 line 55 to 60) |
| A fence exported from a dma-buf (`DMA_BUF_IOCTL_EXPORT_SYNC_FILE`) | Not examined | | Not looked at: vkms buffers are shmem GEM objects with no producer to hold a fence. | inferred |

The existing `examples/writeback.rs` already uses a writeback out-fence, so a
writeback fence needs no kernel change. For a test that must hold a fence
pending, `sw_sync` is the only choice.

## 6. Kernel config the fence test needs

What the VM must have, read from the Kconfig of the tags above. Only the
repository's VM script and init were read; no kernel config file of any
machine was read or run.

| Option | Need | Why | Tag |
| --- | --- | --- | --- |
| `CONFIG_DRM_VKMS` (=m, because the script loads a module) | already required by `scripts/vkms-vm-test.sh` | the device | read from source |
| `CONFIG_DRM` -> `SYNC_FILE` (selected) | implied | the property code and sync_file fds | read from source |
| writeback connector support | nothing extra: `drivers/gpu/drm/vkms/Makefile` lists `vkms_writeback.o` without a condition (v6.6 line 9); the core writeback code is not traced to a Kconfig symbol | writeback out-fence source | read from source (Makefile); core symbol not traced |
| `CONFIG_DEBUG_FS=y` | only for `sw_sync` | `SW_SYNC` depends on it | read from source |
| `CONFIG_SW_SYNC=y` | only for `sw_sync`; it is a `bool`, so it cannot be a module and the script's module copying cannot supply it | pending fences under test control | read from source |
| `CONFIG_SYNC_FILE=y` | implied by `DRM` | | read from source |

How the VM provides the rest, from this repository:

- `tools/vm-init/src/main.rs` mounts `devtmpfs` on `/dev` and `debugfs` on
  `/sys/kernel/debug`, so the `sw_sync` file would be at
  `/sys/kernel/debug/sync/sw_sync` once the kernel has `SW_SYNC` (read from
  source). It runs as PID 1, so it is root.
- `scripts/vkms-vm-test.sh` boots the host's kernel image
  (`VKMS_KERNEL`, default `/usr/src/linux/arch/x86/boot/bzImage`) and copies
  `vkms.ko` and its dependencies from the matching module directory with
  parameters `enable_overlay=1 enable_cursor=1`. It does not pass
  `enable_writeback`, so the default (true) applies (read from source). It
  rejects compressed modules.
- So `SW_SYNC` is a property of the kernel that `VKMS_KERNEL` names. Whether
  the node's kernel has it has to be read from that kernel's config; this
  note did not read it. The 2026-12-12 `--fences` run below (VM evidence
  only) opened `sw_sync` inside the VM, so that kernel has it. If it is missing, a fence test can still use the
  CRTC out-fence and writeback sources and has to skip the "stays pending"
  cases, or run against a kernel built with `CONFIG_SW_SYNC=y`.
- In v7.3 `vkms_drv.c` also has `create_default_dev` and
  `enable_plane_pipeline` parameters. The script's `enable_overlay` and
  `enable_cursor` parameters still exist at v7.3.6 (read from source).

## 7. What this means for the fence test and the design

1. `IN_FENCE_FD` discovery on vkms will succeed, so a driver-side check that
   "the plane lists the property" is exercised by vkms (read from source).
2. To show that a commit really waits for an in-fence, use a blocking
   commit with a `sw_sync` fence, signal it from a second thread after a
   delay and assert the commit took at least that long. A nonblocking commit
   with a pending in-fence would pass on vkms without the driver waiting
   (section 4.1, inferred; corrected in section 9.3). A nonblocking test can still check that the
   event arrives and the out-fence fd is valid.
3. The out-fence test: pass `OUT_FENCE_PTR`, check the fd is set (not -1),
   poll it and expect it to become readable within about one frame period
   after the flip event (section 4.2).
4. A rejected or test-only commit leaves the out-fence pointer at -1;
   `TEST_ONLY` never produces a fence (section 3). The backend must not close
   -1.
5. A vkms result is a virtual device result. It says nothing about the
   i.MX95 DPU, which is a different driver; see the warning in
   sync-fences §7 and never cite vkms timing for hardware.

## 7a. Observed F1 result, 2026-12-12 (VM evidence only)

| Item | Result | Basis |
| --- | --- | --- |
| F1 (fence-hold, an unsignalled in-fence holds the previous frame) on vkms | PASS | `sh scripts/vkms-harness-test.sh --fences` in the QEMU VM, 2026-12-12 (`vkms-fences-trace` run), vkms in QEMU, `sw_sync` available in the VM kernel and opened inside the VM |

This is VM evidence only: a virtual device in QEMU, never hardware and never
M1, M2 or M3. It says nothing about any SoC's planes, scanout or timing. Any
earlier note that F1 fails on vkms is out of date: the result for F1 is the
dated PASS above.

## 8. Not covered

- Whether the host kernel behind `VKMS_KERNEL` has `CONFIG_SW_SYNC` (not read
  from its config; see section 7a for the 2026-12-12 VM run, where `sw_sync`
  opened).
- vkms behaviour when the in-fence signals with an error: see
  [vkms-errored-fence-source.md](vkms-errored-fence-source.md) for the trace
  from the ioctl to errno. Section 9.3 records what `dma_fence_wait` returns
  for such a fence at every tag read.
- Kernels between v6.6 and v7.3.6: see section 9 (v6.12, v6.12.123, v6.18,
  v6.18.71, read from source 2026-12-23).

## 9. Kernels between the pins

Every claim of sections 1 to 6 that names a function was checked again at
the LTS tags between the two pins. Method: each function body was extracted
from the sparse checkout and compared with the same function at the previous
tag (v6.6 -> v6.12 -> v6.12.123 -> v6.18 -> v6.18.71 -> v7.3.6). A change
that only renames a type or variable, reflows a line or changes an allocator
macro is listed as "unchanged". Nothing was run, no vkms module was loaded
and no DRM, udev or seat setting was touched.

### 9.1 Tags read

`kernel.org/releases.json` on 2026-12-23 lists the longterm lines 6.18, 6.12,
6.6, 6.1 and the stable line 7.3. So 6.12 and 6.18 are the only LTS lines
between the pins (read from that file). Every tag below is a sparse checkout
(`drivers/gpu/drm`, `drivers/dma-buf`, `include/linux`, `include/drm`,
`include/uapi/drm`) of the stable tree from `git.kernel.org`. The GitHub
mirror was not needed.

| Tag | Commit | Why | Read |
| --- | --- | --- | --- |
| `v6.6` | `ffc253263a13` | pin, re-read for comparison | 2026-12-23 |
| `v6.12` | `adc218676eef` | LTS .0 | 2026-12-23 |
| `v6.12.123` | `013075f5de70` | newest point release on linux-6.12.y on 2026-12-23 | 2026-12-23 |
| `v6.18` | `7d0a66e4bb90` | LTS .0 | 2026-12-23 |
| `v6.18.71` | `68322516d397` | newest point release on linux-6.18.y on 2026-12-23 | 2026-12-23 |
| `v7.3.6` | `1a0388846138` | pin, re-read for comparison | 2026-12-23 |

The upstream point tags that match the board kernel numbers (`v6.12.47`,
`v6.18.50`, `v6.18.55`, `v6.18.65`) were only spot-checked, on 2026-12-23.
Four files were fetched as single files from the cgit `plain` view and
searched for the markers named in 9.3 and 9.4. These four tags were not read
in full.

### 9.2 Claim by claim

Cells give `file:function` line numbers at that tag. "unchanged" means the
same behaviour as at v6.6 and v7.3.6. Every row is **read from source**
unless its last column says otherwise.

| Claim (section) | v6.12 | v6.12.123 | v6.18 | v6.18.71 | Tag |
| --- | --- | --- | --- | --- | --- |
| `IN_FENCE_FD` and `OUT_FENCE_PTR` created as standard properties, `drm_mode_config.c:drm_mode_create_standard_properties` (§2) | unchanged (290, 296) | unchanged (290, 296) | unchanged (300, 306) | unchanged (300, 306) | read from source |
| `IN_FENCE_FD` attached to every plane of a `DRIVER_ATOMIC` driver, default -1, `drm_plane.c:__drm_universal_plane_init` (§2) | unchanged (456) | unchanged (456) | unchanged (467) | unchanged (467) | read from source |
| `OUT_FENCE_PTR` attached to every CRTC, default 0, `drm_crtc.c:__drm_crtc_init_with_planes` (§2) | unchanged (303) | unchanged (303) | unchanged (303) | unchanged (303) | read from source |
| vkms `driver_features = DRIVER_MODESET \| DRIVER_ATOMIC \| DRIVER_GEM`, `vkms_drv.c:vkms_driver` (§2) | unchanged (111) | unchanged (111) | unchanged (83) | unchanged (83) | read from source |
| `DRM` selects `SYNC_FILE` (`drivers/gpu/drm/Kconfig`); `DRM_VKMS` selects `DRM_KMS_HELPER` (§2) | unchanged (line 18) | unchanged (18) | unchanged (15); `DRM_VKMS` also selects `DRM_CLIENT_SELECTION` | unchanged (15), as v6.18 | read from source |
| The only `dma_fence` calls in `drivers/gpu/drm/vkms/*.c` are `dma_fence_begin_signalling` / `dma_fence_end_signalling` in the vblank handler (§2) | unchanged (`vkms_vblank_simulate`) | unchanged | unchanged | unchanged, now in `vkms_crtc_handle_vblank_timeout` (see the vblank row) | read from source |
| `IN_FENCE_FD` set: second set -EINVAL, -1 is no fence, `sync_file_get_fence`, bad fd -EINVAL, fd not consumed, `drm_atomic_uapi.c:drm_atomic_plane_set_property` (§3) | unchanged (486) | unchanged (486) | unchanged (488) | unchanged (488) | read from source |
| `IN_FENCE_FD` reads back -1, `drm_atomic_plane_get_property` (§3) | unchanged (591) | unchanged (591) | unchanged (593) | unchanged (593) | read from source |
| `OUT_FENCE_PTR` set: NULL ignored, -1 written at once (`-EFAULT` on a bad pointer), pointer remembered, `drm_atomic_crtc_set_property` (§3) | unchanged (408) | unchanged (408) | unchanged (410) | unchanged (410) | read from source |
| `drm_mode_atomic_ioctl` and the async flag (§3, new here) | `DRM_MODE_PAGE_FLIP_ASYNC` is accepted when `mode_config.async_page_flip` is set; with it only `FB_ID`, `IN_FENCE_FD` and `FB_DAMAGE_CLIPS` may change, on the primary plane (`drm_atomic_set_property`, 1076). vkms sets no `async_page_flip` (no match in `drivers/gpu/drm/vkms/`), so an async commit is still -EINVAL on vkms | as v6.12 (1080) | as v6.12 (1088) | as v6.12 (1088) | read from source; "-EINVAL on vkms" inferred from the check and the absent field |
| Out-fence made at commit, event created without `PAGE_FLIP_EVENT`, none for `TEST_ONLY`, `prepare_signaling`, `setup_out_fence`, `drm_crtc.c:drm_crtc_create_fence` (§3) | unchanged (1174, 1157, 184) | fence path unchanged (1178, 1161, 184). New: an error after the event was made now frees it (`goto err_free_event`) instead of returning with it allocated | unchanged from v6.12 (1197, 1180, 184): no `err_free_event` | as v6.12.123 (1197, 1180, 184): `err_free_event` present | read from source (commit not looked up) |
| Failed commit writes -1 to the out-fence pointer again, `complete_signaling` (§3) | yes (1299) | yes (1310); also drops `crtc_state->commit` when `abort_completion` is set | yes (1322), no `abort_completion` put | yes (1329), as v6.12.123 | read from source (see 9.3) |
| Explicit fence skips implicit sync, `drm_gem_atomic_helper.c:drm_gem_plane_helper_prepare_fb`; vkms calls it from `vkms_plane.c:vkms_prepare_fb` (§3) | unchanged (135; 160) | unchanged (135; 160) | unchanged (136; 179) | unchanged (136; 179) | read from source |
| Blocking commit: interruptible wait before `drm_atomic_helper_swap_state`, `drm_atomic_helper.c:drm_atomic_helper_commit` calling `drm_atomic_helper_wait_for_fences(dev, state, true)` (§4.1) | unchanged (call at 2034); error path calls `drm_atomic_helper_unprepare_planes` instead of `drm_atomic_helper_cleanup_planes` | unchanged (2062) | unchanged (2194) | unchanged (2270) | read from source |
| `drm_atomic_helper_wait_for_fences`: `set_fence_deadline`, then `dma_fence_wait(fence, pre_swap)` per plane fence, return its result if non-zero, else put the fence (§4.1) | unchanged (1597) | unchanged (1625) | unchanged (1757) | unchanged (1833) | read from source |
| `pre_swap = false` wait in the static `commit_tail`, before the driver's `atomic_commit_tail` hook (§4.1, corrected in 9.3) | unchanged (1795) | unchanged (1823) | unchanged (1955); variable renamed `old_state` -> `state` | unchanged (2031) | read from source |
| vkms installs `atomic_commit_tail = vkms_atomic_commit_tail`; the function has no fence call (§4.1) | unchanged (64, 148) | unchanged (64, 148) | unchanged (54, 119) | unchanged (54, 119) | read from source |
| `dma_fence_wait` -> `dma_fence_wait_timeout(fence, intr, MAX_SCHEDULE_TIMEOUT)`, returns `ret < 0 ? ret : 0`, `include/linux/dma-fence.h` (§4.1, 9.3) | unchanged (628) | unchanged (632) | unchanged (632) | unchanged (640) | read from source |
| `dma_fence_wait_timeout` calls `ops->wait` if set, else `dma_fence_default_wait`; neither reads `fence->error`, `drivers/dma-buf/dma-fence.c` (§4.1, 9.3) | unchanged (501, 761) | unchanged (510, 770) | unchanged (501, 778); trace points wrapped in `rcu_read_lock` | `dma_fence_default_wait` (787) tests the signalled bit with `test_bit_acquire`; otherwise as v6.18 | read from source |
| No fence type on this path sets `.wait`: `drm_crtc_fence_ops`, `drm_writeback_fence_ops`, `sw_sync.c:timeline_fence_ops`, `dma-fence-array.c`, `dma-fence-chain.c` (9.3) | none | none | none | none | read from source |
| `vkms_crtc_atomic_flush`: pending event sent at once if `drm_crtc_vblank_get` fails, else armed (§4.2) | unchanged (244) | unchanged (244) | unchanged (240) | unchanged (170) | read from source |
| CRTC enable turns vblank on (§4.2) | `vkms_crtc_atomic_enable` -> `drm_crtc_vblank_on` (221) | as v6.12 | as v6.12 (216) | `.atomic_enable = drm_crtc_vblank_atomic_enable` (198), which calls `drm_crtc_vblank_on` (`drm_vblank_helper.c`, 84) | read from source |
| vblank timer (§4.2) | v6.6 form: `vkms_crtc.c:vkms_enable_vblank` (62) starts an hrtimer with `framedur_ns`; `vkms_vblank_simulate` (12) forwards it, `drm_crtc_handle_vblank` under `output->lock`, queues composer work | as v6.12 | as v6.12, `hrtimer_setup` instead of `hrtimer_init` (63, 13); `drm_calc_timestamping_constants` is no longer called in `vkms_enable_vblank` | **changed to the v7.3 form**: core timer `drm_vblank.c:drm_vblank_timer_function` (2181) and `drm_crtc_vblank_start_timer` (2224), wired by `DRM_CRTC_VBLANK_TIMER_FUNCS`; vkms hook `vkms_crtc_handle_vblank_timeout` (14), body as in `vkms_vblank_simulate` without the forward | read from source |
| Event delivery signals the out-fence: `drm_vblank.c:send_vblank_event`, `drm_file.c:drm_send_event_helper` (§4.2) | unchanged (1024, 729) | unchanged (1024, 729) | unchanged (1025, 746) | unchanged (1037, 746) | read from source |
| `vkms_atomic_commit_tail` flushes the composer work before it returns (§4.2) | unchanged | unchanged | unchanged | unchanged | read from source; timing consequence still inferred |
| Writeback out-fence: `vkms_writeback.c:vkms_wb_atomic_commit` queues the job; `vkms_composer.c:vkms_composer_worker` calls `drm_writeback_signal_completion(&out->wb_connector, 0)`; fence from `drm_writeback.c:drm_writeback_get_out_fence` (§5) | unchanged (123; 357; 416, 450) | unchanged (123; 357; 416, 450) | fence path unchanged (124; 546; 542, 576); the output now comes from `drm_crtc_to_vkms_output` | unchanged (124; 546; 542, 576) | read from source |
| `enable_writeback` default true, `enable_overlay` and `enable_cursor` exist, `vkms_drv.c` (§5, §6) | unchanged (46, 50, 42) | unchanged | unchanged (44, 48, 40) | unchanged (44, 48, 40) | read from source |
| `vkms_writeback.o` built without a condition, `vkms/Makefile` (§6) | unchanged | unchanged | unchanged | unchanged | read from source |
| `sw_sync`: ioctls `SW_SYNC_IOC_CREATE_FENCE` (`'W'`, 0) and `SW_SYNC_IOC_INC` (`'W'`, 1), `sw_sync_ioctl_create_fence`, `sw_sync_ioctl_inc`, `sync_debug.c:sync_debugfs_init` creates `sync/sw_sync` (§5) | unchanged (365, 411, 174). New since v6.6: `SW_SYNC_GET_DEADLINE` (`'W'`, 2) | unchanged (365, 411, 174) | unchanged (343, 389, 108) | unchanged (343, 389, 108) | read from source |
| `sw_sync.c:sw_sync_debugfs_release` ends every pending point with `dma_fence_set_error(-ENOENT)` and `dma_fence_signal_locked` (§5, for the errored-fence work) | unchanged (347) | unchanged (347) | unchanged (325) | unchanged (325) | read from source; same body at v6.6 (309) and v7.3.6 (326) |

At v7.3.6 the atomic state type is renamed `struct drm_atomic_state` ->
`struct drm_atomic_commit` in every function above. Only the name changes.
`sw_sync_ioctl_create_fence` also adds `add_taint(TAINT_SOFTLOCKUP, ...)`
there. The fence logic is the same (read from source).

### 9.3 Corrections that hold at every tag read

These come from the same reading and apply to v6.6 and v7.3.6 as well. They
are not changes between kernels.

1. **The nonblocking path waits for the in-fence (read from source).**
   `drm_atomic_helper_commit` with `nonblock` queues `commit_work`, which
   calls the static `drm_atomic_helper.c:commit_tail`. That function calls
   `drm_atomic_helper_wait_for_fences(dev, state, false)` and only then
   `funcs->atomic_commit_tail(state)`, the vkms hook. The vkms hook replaces
   `drm_atomic_helper_commit_tail`, not `commit_tail`. So a nonblocking vkms
   commit with a pending in-fence waits in the worker. The wait is not
   interruptible (`intr = pre_swap = false`). The new plane state is
   programmed and the flip event is sent only after the fence signals. The
   return value of that wait is ignored. Rows 4 of section 1, 3 and 4 of
   section 4.1 and item 2 of section 7 say the opposite and are wrong at
   every tag read. That vkms "does not enforce no scanout of an unready
   buffer" for nonblocking commits is wrong as well (inferred from the call
   order). The 2026-12-12 F1 PASS of section 7a fits this reading (inferred;
   the run's commit mode was not checked here).
2. **`dma_fence_wait` on a fence that signalled with an error returns 0
   (read from source).** This differs from the old parenthesis of section 8.
   `dma_fence_default_wait` returns the remaining timeout once
   `DMA_FENCE_FLAG_SIGNALED_BIT` is set. It never reads `fence->error`.
   `dma_fence_wait` maps every non-negative result to 0. No fence type that
   reaches `IN_FENCE_FD` here (CRTC, writeback, sw_sync, array, chain) has
   its own `.wait`. So `drm_atomic_helper_wait_for_fences` returns 0 for an
   errored fence and puts it. The blocking commit goes on to
   `drm_atomic_helper_swap_state`. The only error that wait passes on is
   `-ERESTARTSYS` from a signal during an interruptible wait. What the ioctl
   then returns and which errno user space sees is traced in
   [vkms-errored-fence-source.md](vkms-errored-fence-source.md). That the
   commit as a whole succeeds is inferred here.
3. **The out-fence unwind on a failed commit (read from source).**
   `drm_mode_atomic_ioctl` ends with `complete_signaling(dev, state,
   fence_state, num_fences, !ret)`. On failure it puts the sync_file, frees
   the reserved fd and writes -1 to each `out_fence_ptr` again. At v6.12.123,
   v6.18.71 and v7.3.6 it also drops the CRTC commit reference of an aborted
   commit. This answers "unwind not traced" in section 3.

### 9.4 Stable backports and the board kernels

| Fact | Tag |
| --- | --- |
| The vkms vblank timer conversion reached linux-6.18.y as stable commit `a0582cc92398` "drm/vkms: Convert to DRM's vblank timer" (upstream `02e2681ffe1a`). It is first present at `v6.18.34`: absent at `v6.18.33`, present at `v6.18.34` and `v6.18.35`, found by bisecting `vkms_crtc.c` from cgit. | read from source (cgit log and the file at each tag) |
| linux-6.12.y keeps the v6.6 vkms hrtimer at v6.12.123. | read from source |
| `err_free_event` in `prepare_signaling` and the `abort_completion` put in `complete_signaling`: absent at `v6.12.47`, `v6.18`, `v6.18.50`; present at `v6.12.123`, `v6.18.55`, `v6.18.65`, `v6.18.71`, `v7.3.6`. The commits were not looked up. | read from source (grep of the single files) |
| At `v6.12.47`, `v6.18.50`, `v6.18.55` and `v6.18.65` the static `commit_tail` calls `drm_atomic_helper_wait_for_fences(..., false)`, and `dma_fence_default_wait` does not mention `error`. | read from source (grep of the single files, not a full read) |
| Board kernels `6.12.47+rpt-rpi-v8` (bcm2711), `6.18.50+rpt-rpi-2712` (bcm2712) and `6.18.55-current-rockchip64` (rk3588), from [kernel-versions.md](kernel-versions.md), are vendor trees. None was read. If they carry the upstream stable code of their number, they behave as the matching upstream row above. The 6.18 boards then have the core vblank timer, which does not matter to them because they do not run vkms. The fence wait in the core, the `dma_fence_wait` result for an errored fence and the property handling are then the same as at every tag read. | inferred (vendor sources not read) |
| The i.MX95 (`6.6.157`) and i.MX8M Plus (`6.12.105`) vendor kernels are not covered by this section either. | inferred |
