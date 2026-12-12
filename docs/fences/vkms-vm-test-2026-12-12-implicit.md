# vkms VM test for implicit dma-buf sync, 2026-12-12

This is a host/VM result on the virtual device vkms inside a QEMU VM. It is
**a VM result, not hardware**: it says nothing about any SoC's fence handling
or timing, and claims no milestone (M1, M2 or M3). Evidence tags: **observed
2026-12-12** (the VM run below, on vkms only) and **read from source** (what
the test does, from `crates/composition-drm/tests/vkms_implicit_sync.rs`).

- Date: 2026-12-12
- Tree tested: `a8c2074b` (tip of `main` when the item started) plus the
  uncommitted `vkms_implicit_sync.rs` test and its wiring in
  `scripts/vkms-vm-test.sh`, i.e. the tree of the commit that adds this page
- Command: `sh scripts/vkms-vm-test.sh`, with `VKMS_KERNEL` set to the
  `vmlinuz` of Ubuntu noble's `linux-image-unsigned-6.8.0-147-generic`
  (6.8.0-147.147) and `VKMS_MODULES` to a directory named
  `6.8.0-147-generic` holding only the decompressed `vkms.ko` of
  `linux-modules-extra-6.8.0-147-generic` and a one-line `modules.dep`
  (vkms has no module dependencies in that build). QEMU 8.2.2 (Ubuntu
  `qemu-system-x86` 1:8.2.2+ds-0ubuntu1.20) unpacked into the project's
  dependency cache, not installed. `VKMS_VM_TIMEOUT=1700`
- Exit status: **0** (the VM reported `VM_TEST_RESULT=0`)
- Acceleration: none (QEMU/TCG, `/dev/kvm` not writable for the user). vkms
  was loaded only inside the VM; nothing was loaded or changed on the host.
- A first attempt the same day exited 1 before the VM booted (QEMU could not
  find its `efi-e1000.rom`); not a test result.

## Relevant lines

```
VERDICT vkms_implicit_sync hold: PASS (the flip of B waited for the write fence and completed after the signal; vkms, not hardware)
VERDICT vkms_implicit_sync override: PASS (explicit signalled IN_FENCE_FD flipped C while its implicit write fence was unsignalled; vkms, not hardware)
vkms_implicit_sync: commit of B returned after 9.114484ms, commit did not block
VERDICT vkms_outfence: PASS (out-fence signalled after the flip)
VERDICT vkms_release_fence: PASS (release fence at the commit, signalled with the flip, fd count 6 -> 7)
VERDICT twoplane: PASS 60 frames on two planes, 60 latched, 118 released, 0 late, driver vkms mode 1024x768@60.003Hz, swapz=off
VERDICT-EXAMPLE probe: PASS (exit 0)
VERDICT-EXAMPLE props: PASS (exit 0)
VERDICT-EXAMPLE kms_sweep: PASS (exit 0)
```

Per-command exit codes: `vkms` 0 (12 passed), `vkms_fence` 0 (4 passed;
the same SKIP and PARTIAL as in the out-fence page, no syncobj),
`vkms_outfence` 0 (2 passed), `vkms_implicit_sync` 0 (1 passed),
`latch_two_events` 0 (3 passed), `twoplane` 0, `probe` 0, `props` 0,
`kms_sweep` 0.

## What the new test shows (vkms only)

`a_write_fence_on_the_dmabuf_is_the_implicit_fence_of_the_flip`: after a
first modeset showing buffer A, dumb buffer B was exported as a dma-buf, an
unsignalled `sw_sync` fence (point 1, timeline at 0) was attached to it as a
write fence with `DMA_BUF_IOCTL_IMPORT_SYNC_FILE`, and B was committed with
no `IN_FENCE_FD`. The commit call returned after 9.1 ms without blocking (observed (2026-12-12)).
For the next 500 ms (observed (2026-12-12)) B was not presented and A was
not released. After the
timeline was advanced B was presented within 3 s. Then buffer C got an
unsignalled write fence (point 2) and an explicit, already signalled
`IN_FENCE_FD`; C was presented within 2 s while the implicit fence was still
unsignalled, so the explicit fence overrode the implicit one.

So `sw_sync` was available in this kernel and the ioctl worked: nothing was
BLOCKED. The hold was observed on vkms, although
`docs/fences/vkms-source.md` reads that vkms's own commit tail never calls
`drm_atomic_helper_wait_for_fences`; the hold seen here is therefore from the
DRM core's implicit-fence handling of the plane state (not read from source
in this item, so the exact path is **not established**).

Not shown: any timing beyond the above windows, any behaviour on hardware,
what happens on a blocking commit (the test never makes one with a held
fence), or that the release of A was withheld for any reason other than the
flip not having happened.
