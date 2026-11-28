# Producing test fences inside the vkms VM

Status: docs only. Nothing here was run. vkms is a virtual device: nothing in
this note is a hardware result and nothing in it claims M1, M2 or M3.

## Pin and honesty note

- Pinned source: mainline tag `v6.12`, tag object
  `06090c9b622a7e1f797e775db4c035e0d779b76e`, commit
  `adc218676eef25575469234709c2d87185ca223a` (from `git ls-remote`, the only
  network step that was allowed).
- The planned files are `drivers/dma-buf/sw_sync.c` and
  `drivers/dma-buf/sync_debug.h`. The fetch of these two files was refused
  by the worker's permission layer (curl and `git fetch` need approval and
  nobody could grant it). The files were therefore not read.
- Consequence: every kernel statement below is tagged `inferred`
  (recalled from general knowledge of the uapi, unchecked against `v6.12`).
  No statement carries `read from source (v6.12)`. A follow-up with fetch
  permission should read the two files and promote or correct each line.
- Repository facts come from `scripts/vkms-vm-test.sh`, which was read.

## 1. sw_sync

- The driver exposes a debugfs file `sync/sw_sync`, normally
  `/sys/kernel/debug/sync/sw_sync`. Opening it creates a new timeline;
  closing the last fd releases it. (inferred)
- It needs `CONFIG_SW_SYNC=y` (or `=m`), which in turn needs
  `CONFIG_SYNC_FILE` and `CONFIG_DEBUG_FS`, and debugfs mounted. (inferred)
- Ioctls on the timeline fd, magic `'W'` (inferred):
  - `SW_SYNC_IOC_CREATE_FENCE = _IOWR('W', 0, struct sw_sync_create_fence_data)`
    ```c
    struct sw_sync_create_fence_data {
        __u32 value;     /* in: timeline value at which the fence signals */
        char  name[32];  /* in: debug name */
        __s32 fence;     /* out: new sync_file fd */
    };
    ```
  - `SW_SYNC_IOC_INC = _IOW('W', 1, __u32)`: advance the timeline by the
    given count; every fence whose `value` is now reached becomes signalled.
- Signalling is entirely under the test's control: create a fence with
  `value = N` while the timeline is below `N` (pending), hand the fd to the
  commit as `IN_FENCE_FD`, then `SW_SYNC_IOC_INC` to signal it later. A
  pending fence followed by an on-demand signal needs no hardware or GPU.
  (inferred)
- Closing the timeline fd with fences still pending is expected to signal
  them with an error status, which gives an error-fence case for free.
  (inferred)
- The returned fd is a `sync_file`, so `poll` for `POLLIN` reports
  signalled. (inferred)

## 2. Out-fence of a previous vkms commit

- A commit with `OUT_FENCE_PTR` on the CRTC returns a `sync_file` fd that
  signals when that frame's flip completes; passing it as the next frame's
  `IN_FENCE_FD` chains frames without sw_sync. (inferred)
- vkms behaviour for out-fences is documented in
  `docs/fences/vkms-source.md` (cited, not re-read here).
- Limit: the out-fence signals only when the vblank-driven completion
  happens, so the chain is timer-paced rather than test-paced, unlike
  sw_sync. (inferred)

## 3. Proposal: what `scripts/vkms-vm-test.sh` would need

Stated as a proposal; the script is not edited.

- Today the script boots the host kernel (`VKMS_KERNEL`) with modules from
  `VKMS_MODULES`, loads only vkms and its dependencies, and its init runs
  the commands in `commands.list`. It sets no debugfs mount and loads no
  sw_sync module. (read from `scripts/vkms-vm-test.sh`; inferred for the
  "init mounts nothing" part, since `vm-init` was not read)
- Proposal A: require a kernel built with `CONFIG_SW_SYNC=y`. If it is `=m`,
  add `sw_sync.ko` to the module list the same way vkms dependencies are
  added. (inferred)
- Proposal B: mount debugfs in vm-init before the commands run:
  `mount -t debugfs none /sys/kernel/debug`. The test then opens
  `/sys/kernel/debug/sync/sw_sync`. (inferred)
- Proposal C: have the test skip, with a clear message, when the debugfs
  file is absent, so kernels without `CONFIG_SW_SYNC` do not fail the run.
  (inferred)

## 4. Non-blocking commits and in-fences

Do not assume a non-blocking commit waits on its in-fence before returning
or before the flip event: where the wait happens (in the commit call, in the
commit worker, or not at all for a given driver) is described in
`docs/fences/vkms-source.md`. A test should observe the outcome (the flip
event and the fence state) instead of assuming a wait point. (inferred, from
that doc)
