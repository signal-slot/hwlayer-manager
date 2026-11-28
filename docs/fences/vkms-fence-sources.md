# Producing test fences inside the vkms VM

Status: docs only. Nothing here was run. vkms is a virtual device: nothing in
this note is a hardware result and nothing in it claims M1, M2 or M3.

## Pin

- Source: mainline tag `v6.12`, tag object
  `06090c9b622a7e1f797e775db4c035e0d779b76e`, commit
  `adc218676eef25575469234709c2d87185ca223a` (from `git ls-remote`).
- Exactly two files were fetched from that tag (raw file download, no clone)
  and read: `drivers/dma-buf/sw_sync.c` and `drivers/dma-buf/sync_debug.h`.
- Tags: `read from source (v6.12)` means those two files; `inferred` means
  not in them (Kconfig, vkms, `vm-init` and the uapi headers were not read).
- Repository facts come from `scripts/vkms-vm-test.sh`, which was read.

## 1. sw_sync

- The driver exposes the debugfs file `<debugfs>/sync/sw_sync`; opening it
  creates a timeline (`sw_sync_debugfs_open`), and the file operations are
  `sw_sync_debugfs_fops`. read from source (v6.12)
- Releasing the timeline signals every still-pending fence with
  `dma_fence_set_error(-ENOENT)`, so closing the fd gives an error fence.
  read from source (v6.12)
- It needs `CONFIG_SW_SYNC=y` (or `=m`), which needs `CONFIG_SYNC_FILE` and
  `CONFIG_DEBUG_FS`, and debugfs mounted. inferred (Kconfig not read; that
  debugfs must be mounted follows from the file living under `<debugfs>`)
- Ioctls on the timeline fd, magic `'W'`. read from source (v6.12)
  - `SW_SYNC_IOC_CREATE_FENCE = _IOWR('W', 0, struct sw_sync_create_fence_data)`
    ```c
    struct sw_sync_create_fence_data {
        __u32 value;     /* in: seqno of the new fence */
        char  name[32];  /* in: name of the new sync point */
        __s32 fence;     /* out: fd of the new sync_file */
    };
    ```
    The fd is created with `O_CLOEXEC`. read from source (v6.12)
  - `SW_SYNC_IOC_INC = _IOW('W', 1, __u32)`: advance the timeline by the
    increment; signals every fence whose seqno is smaller or equal to the
    new value. read from source (v6.12)
  - `SW_SYNC_GET_DEADLINE = _IOWR('W', 2, struct sw_sync_get_deadline)`
    (`__u64 deadline_ns; __u32 pad; __s32 fence_fd`; `-ENOENT` if no
    deadline was set); not needed here. read from source (v6.12)
- Signalling is under the test's control: create a fence with a seqno above
  the timeline (pending), pass it as `IN_FENCE_FD`, then call
  `SW_SYNC_IOC_INC` to signal it when the test chooses. A pending fence and
  a later signal can be produced on demand, with no GPU. read from source
  (v6.12) for the ioctl semantics; inferred for the use as `IN_FENCE_FD`.
- The fd is a `sync_file`, so `poll` for `POLLIN` should report signalled.
  inferred

## 2. Out-fence of a previous vkms commit

- A commit with `OUT_FENCE_PTR` on the CRTC returns a `sync_file` fd that
  signals when that frame's flip completes; passing it as the next frame's
  `IN_FENCE_FD` chains frames without sw_sync. inferred
- vkms behaviour for out-fences is documented in
  `docs/fences/vkms-source.md` (cited, not re-read here).
- Limit: the out-fence signals only when the vblank-driven completion
  happens, so the chain is timer-paced rather than test-paced, unlike
  sw_sync. inferred

## 3. Proposal: what `scripts/vkms-vm-test.sh` would need

Stated as a proposal; the script is not edited.

- Today the script boots the host kernel (`VKMS_KERNEL`) with modules from
  `VKMS_MODULES`, loads only vkms and its dependencies, and its init runs
  the commands in `commands.list`. It has no sw_sync module step. read from
  `scripts/vkms-vm-test.sh` (a debugfs mount by `vm-init` is inferred absent,
  since `vm-init` was not read)
- Proposal A: require a kernel built with `CONFIG_SW_SYNC=y`. If it is `=m`,
  add `sw_sync.ko` to the module list the same way vkms dependencies are
  added. inferred
- Proposal B: mount debugfs in vm-init before the commands run:
  `mount -t debugfs none /sys/kernel/debug`. The test then opens
  `/sys/kernel/debug/sync/sw_sync`. inferred
- Proposal C: have the test skip, with a clear message, when the debugfs
  file is absent, so kernels without `CONFIG_SW_SYNC` do not fail the run.
  inferred

## 4. Non-blocking commits and in-fences

Do not assume a non-blocking commit waits on its in-fence before returning
or before the flip event: where the wait happens is described in
`docs/fences/vkms-source.md`. A test should observe the outcome (the flip
event and the fence state) instead of assuming a wait point. inferred, from
that doc
