# vkms VM test for an errored in-fence, 2026-12-23

This is a host/VM result on the virtual device vkms inside a QEMU VM. It is
**VM evidence only, not hardware**: it says nothing about any SoC's fence
handling or timing, and claims no milestone (M1, M2 or M3). Evidence tags:
**observed 2026-12-23** (the VM run below, on vkms only), **read from
source** (kernel files at vanilla v6.8 and v6.12, fetched from
`git.kernel.org` stable into the project's dependency cache, and the test
`crates/composition-drm/tests/vkms_errored_fence.rs`) and **inferred**.

- Date: 2026-12-23
- Tree tested: `13d68744` (tip of `main` when the item started) plus the
  uncommitted `vkms_errored_fence.rs` test and its wiring in
  `scripts/vkms-vm-test.sh`, i.e. the tree of the commit that adds this page
- Kernel release (VM): `6.8.0-149-generic` (the console's `KERNEL` line),
  prepared by `scripts/ci-vkms-kernel.sh` (Ubuntu noble 6.8.0-149.149, the
  pinned `.debs`, sha256-checked) into the dependency cache
- Command: `sh scripts/vkms-vm-test.sh` with `VKMS_KERNEL` and
  `VKMS_MODULES` set to the two lines `ci-vkms-kernel.sh` printed. QEMU 8.2.2
  (Ubuntu `qemu-system-x86` 1:8.2.2+ds-0ubuntu1.20 and its missing libraries,
  `seabios`, `ipxe-qemu`) unpacked with `apt-get download` and `dpkg-deb -x`
  into the dependency cache, not installed, reached through a wrapper on
  `PATH` that sets `LD_LIBRARY_PATH`, `QEMU_MODULE_DIR` and `-L`
- Exit status: **0** (the VM reported `VM_TEST_RESULT=0`)
- Acceleration: none (QEMU/TCG, `/dev/kvm` not writable for the user). vkms
  was loaded only inside the VM; nothing was loaded or changed on the host.
- Two earlier attempts the same day exited 1 before the VM booted (the
  wrapper lacked `QEMU_MODULE_DIR`, then the `ipxe` ROM directory); not test
  results. A first full run (22:46 UTC) differed from the tree above only by
  `rustfmt` line breaks in the new test; it also exited 0 with the same
  lines, except that the blocking `present` returned after 34 ms. The lines
  below are from the second run (22:48 UTC), on the committed tree.

## Relevant lines

```
ERRORED-FENCE blocking source: sw_sync fence at point 1, status 0 (sw_sync:0) before the timeline was dropped, -2 (sw_sync:-2) after
ERRORED-FENCE blocking: committed (present returned after 64.752727ms)
ERRORED-FENCE blocking frame: presented (page-flip event); acquire fence closed by the backend; last failure None
VERDICT vkms_errored_fence blocking: PASS (committed and presented, as read from source: the error of a signalled in-fence is not looked at; vkms, not hardware)
ERRORED-FENCE nonblocking source: sw_sync fence at point 1, status 0 (sw_sync:0) before the timeline was dropped, -2 (sw_sync:-2) after
ERRORED-FENCE nonblocking: committed
ERRORED-FENCE nonblocking event: arrived (frame presented); acquire fence closed by the backend; last failure None
VERDICT vkms_errored_fence nonblocking: PASS (committed and the flip event arrived, as read from source: vkms's commit tail does not wait for in-fences; vkms, not hardware)
VERDICT vkms_implicit_sync hold: PASS (the flip of B waited for the write fence and completed after the signal; vkms, not hardware)
VERDICT vkms_implicit_sync override: PASS (explicit signalled IN_FENCE_FD flipped C while its implicit write fence was unsignalled; vkms, not hardware)
VERDICT twoplane: PASS 60 frames on two planes, 60 latched, 118 released, 0 late, driver vkms mode 1024x768@60.003Hz, swapz=off
VERDICT-EXAMPLE probe: PASS (exit 0)
VERDICT-EXAMPLE props: PASS (exit 0)
VERDICT-EXAMPLE kms_sweep: PASS (exit 0)
```

Per-command exit codes: `vkms` 0 (12 passed), `vkms_fence` 0 (4 passed;
`signalled` SKIP and `engine token` PARTIAL, no syncobj support, as on
2026-12-12), `vkms_outfence` 0 (2 passed), `vkms_implicit_sync` 0 (1
passed), `vkms_errored_fence` 0 (2 passed), `latch_two_events` 0 (3
passed), `twoplane` 0, `probe` 0, `props` 0, `kms_sweep` 0.

## How the errored fence is made

Read from source (`drivers/dma-buf/sw_sync.c`, byte-identical at v6.8 and
v6.12): `sw_sync_debugfs_release`, the `release` of the timeline file, walks
the timeline's pending points and calls `dma_fence_set_error(&pt->base,
-ENOENT)` then `dma_fence_signal_locked(&pt->base)`. So closing the last
descriptor of a timeline ends each still-pending fence, signalled with error
`-ENOENT`. The module doc of `composition_fd::sw_sync` says "Closing the
timeline descriptor signals nothing by itself"; the kernel source contradicts
that (that doc is not changed by this item).

Observed 2026-12-23: the test read each fence's `SYNC_IOC_FILE_INFO` status
through `composition_fd::sync_file::file_info` (safe API): `0` (active)
before the `Timeline` was dropped, `-2` (`-ENOENT`) right after, for the
sync_file and for its one `sw_sync` fence. Inferred: the release ran before
`close` returned to user space (the timeline file had one descriptor, and
`fput`'s deferred work runs on return to user space); the status read
confirms the fence was errored before any commit either way.

## What the backend does with it

Read from source (`crates/composition-drm/src/fence.rs`, `src/lib.rs`): the
backend never looks at a fence's status; it passes the descriptor as the
plane's `IN_FENCE_FD` on the `TEST_ONLY` check and on the commit. The first
commit of an output is a blocking modeset (`ALLOW_MODESET |
PAGE_FLIP_EVENT`, no `NONBLOCK`, `DrmBackend::commit`); later commits are
`NONBLOCK | PAGE_FLIP_EVENT` page flips. So both kernel paths are reached.

## What the kernel was expected to do, and did (vkms only)

Read from source (v6.8 and v6.12, `drm_atomic_helper_commit` identical at
both): on a blocking commit `drm_atomic_helper_commit` calls
`drm_atomic_helper_wait_for_fences(dev, state, true)` and fails only on a
non-zero return; that function returns `dma_fence_wait`'s result, which is
`ret < 0 ? ret : 0` of `dma_fence_wait_timeout`. `sw_sync`'s fence ops have
no `.wait`, so `dma_fence_default_wait` runs; it finds
`DMA_FENCE_FLAG_SIGNALED_BIT` set and returns the positive timeout. Nothing
on that path reads `fence->error`. Expected: the commit is accepted (ioctl
returns 0) and the frame is shown. On a nonblocking commit vkms's own
`vkms_atomic_commit_tail` (`vkms_drv.c`) never calls
`drm_atomic_helper_wait_for_fences`. Expected: accepted, and the flip event
arrives.

Observed 2026-12-23, kernel `6.8.0-149-generic` in the VM: the blocking
modeset with the errored in-fence was **committed** (no errno; the engine's
`present` returned `Ok` after 65 ms), the frame was presented (page-flip
event within 2 s), the backend closed its fence descriptor as after any
accepted commit, and no failure was logged. The nonblocking page flip with
an errored in-fence was **committed** too, and its flip event **arrived**.

Not shown: that the Ubuntu 6.8.0-149 tree matches vanilla v6.8 in these
files (inferred; not compared), whether on the nonblocking path the fence
was skipped or waited for (an already signalled fence returns at once either
way, so the run cannot tell them apart; the skip is read from source), any
kernel other than this one, and any behaviour on hardware.
