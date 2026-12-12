# vkms VM test for the release-fence handoff, 2026-12-12

This is a host/VM result on the virtual device vkms inside a QEMU VM. It is
not a hardware result, says nothing about any SoC's fence handling or
timing, and claims no milestone (M1, M2 or M3). Evidence tags: **observed
2026-12-12** (the VM run below, on vkms only) and **read from source** (what
the test does, from `crates/composition-drm/tests/vkms_outfence.rs`).

- Date: 2026-12-12
- Tree tested: `203b9a86` (tip of `main` when the item started) plus the
  uncommitted changes of the release-fence item (`releasefence.rs`, the new
  ignored case in `crates/composition-drm/tests/vkms_outfence.rs`), i.e. the
  tree of the commit that adds this page
- Command: `sh scripts/vkms-vm-test.sh`, with `VKMS_KERNEL` set to the
  `vmlinuz` of Ubuntu noble's `linux-image-unsigned-6.8.0-147-generic`
  (6.8.0-147.147) and `VKMS_MODULES` to a directory holding only the
  decompressed `vkms.ko` of `linux-modules-extra-6.8.0-147-generic` and a
  one-line `modules.dep` (the script refuses compressed modules; vkms has no
  module dependencies in that build, `depmod` output). QEMU 8.2.2 (Ubuntu
  `qemu-system-x86` 1:8.2.2+ds-0ubuntu1.20) unpacked into the project's
  dependency cache, not installed. `VKMS_VM_TIMEOUT=1800`
- Exit status: 0 (the VM reported `VM_TEST_RESULT=0`)
- Acceleration: none (QEMU/TCG, `/dev/kvm` not writable for the user). vkms
  was loaded only inside the VM; nothing was loaded or changed on the host.
- A first attempt the same day exited 1 because the wrapper did not point
  QEMU at its accelerator modules (`could not load module for type
  'tcg-accel-ops'`); the VM never booted. Not a test result.

## Relevant lines

```
VERDICT vkms_fence not-a-sync-file: PASS (refused with EINVAL as Platform)
VERDICT vkms_fence chained in-fence: PASS 2026-12-12 (frame 3 committed with IN_FENCE_FD = frame 2's OUT_FENCE_PTR sync_file and presented; vkms, not hardware)
VERDICT vkms_fence signalled: SKIP no sync_file source (syncobj: Not supported (os error 95)); nothing claimed
VERDICT vkms_fence engine token: PARTIAL no sync_file source (syncobj: Not supported (os error 95)); only the unknown-token refusal passed
VERDICT vkms_outfence: PASS (out-fence signalled after the flip)
VERDICT vkms_release_fence: PASS (release fence at the commit, signalled with the flip, fd count 6 -> 7)
VERDICT twoplane: PASS 60 frames on two planes, 60 latched, 118 released, 0 late, driver vkms mode 1024x768@60.003Hz, swapz=off
VERDICT-EXAMPLE probe: PASS (exit 0)
VERDICT-EXAMPLE props: PASS (exit 0)
VERDICT-EXAMPLE kms_sweep: PASS (exit 0)
```

Test groups: `vkms` 12 passed, `vkms_fence` 4 passed (one SKIP and one
PARTIAL inside, as above), `vkms_outfence` 2 passed, `latch_two_events` 3
passed.

## What the new case shows (vkms only)

`a_replaced_buffer_gets_a_release_fence_that_signals_with_the_flip`:
after frame A latched, frame B was committed; `take_release_fence(A)`
returned a descriptor right after that commit (before `Released`), a second
take returned none, and the descriptor became readable within 2 s after B's
flip was presented. Then 100 rotations of A and B, taking every other
release fence and leaving the rest untaken: the process's open descriptors
went from 6 to 7 (the test allows at most 2 more: the kept out-fence and one
untaken release fence), so nothing grew per commit.

Not shown: any timing (no time was measured), any behaviour on hardware,
the order of the out-fence signal and the page-flip event.
