# vkms VM test for the in-fence change, 2026-12-12

This is a host/VM result on the virtual device vkms inside a QEMU VM. It is
not a hardware result and it claims no milestone (M1, M2 or M3).

- Date: 2026-12-12
- Commit tested: `97de67e4` (tip of `main` when the item started; it includes
  the in-fence mode of `tools/drm-harness`)
- Command: `sh scripts/vkms-vm-test.sh`, with `VKMS_KERNEL` and `VKMS_MODULES`
  set to the output of `scripts/ci-vkms-kernel.sh` (pinned Ubuntu noble
  kernel 6.8.0-149-generic) and `VKMS_VM_TIMEOUT=1500`
- Exit status: 0 (the VM reported `VM_TEST_RESULT=0`)
- Acceleration: none (QEMU/TCG, no KVM on the machine used). vkms was loaded
  only inside the VM; nothing was loaded or changed on the host.

## Relevant lines

```
VERDICT vkms_fence not-a-sync-file: PASS (refused with EINVAL as Platform)
VERDICT vkms_fence chained in-fence: PASS 2026-12-12 (frame 3 committed with IN_FENCE_FD = frame 2's OUT_FENCE_PTR sync_file and presented; vkms, not hardware)
VERDICT vkms_fence signalled: SKIP no sync_file source (syncobj: Not supported (os error 95)); nothing claimed
VERDICT vkms_fence engine token: PARTIAL no sync_file source (syncobj: Not supported (os error 95)); only the unknown-token refusal passed
VERDICT vkms_outfence: PASS (out-fence signalled after the flip)
VERDICT twoplane: PASS 60 frames on two planes, 60 latched, 118 released, 14 late, driver vkms mode 1024x768@60.003Hz, swapz=off
VERDICT-EXAMPLE probe: PASS (exit 0)
VERDICT-EXAMPLE props: PASS (exit 0)
VERDICT-EXAMPLE kms_sweep: PASS (exit 0)
```

The four `composition-drm` test groups that the script runs reported
`12 passed; 0 failed`, `4 passed; 0 failed`, `1 passed; 0 failed` and
`3 passed; 0 failed`. No FAIL line appeared.

## What this does and does not show

- The in-fence DRM change did not break the vkms integration tests: a
  descriptor that is not a `sync_file` is refused, and a chained in-fence (an
  earlier flip's out-fence as `IN_FENCE_FD`) is presented.
- The signalled-fence and engine-token cases stay SKIP and PARTIAL because
  vkms has no `sync_file` source here. The `fences` scenario group of
  `tools/drm-harness` is not run by this script. It was run separately on
  2026-12-12 with `sh scripts/vkms-harness-test.sh --fences`: F1 PASS with
  `sw_sync` opened inside the VM (VM evidence only, never hardware and never
  M1, M2 or M3; see `vkms-source.md` section 7a).
- Nothing here says anything about any SoC's planes, scanout or timing. The
  board results are on their own pages:
  [NanoPC-T6-2](in-fence-nanopc-t6-2-2026-12-12.md) and
  [Raspberry Pi 4](in-fence-rpi4-2026-12-12.md).

Earlier run, for comparison: commit b969bde3, 2026-12-12, exit 0, the same
PASS lines for not-a-sync-file and the chained in-fence case.
