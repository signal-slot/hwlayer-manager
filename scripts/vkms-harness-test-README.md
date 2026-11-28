# vkms-harness-test.sh

Runs the `tools/drm-harness` scenarios on vkms (the kernel's virtual DRM
driver) inside a throwaway QEMU VM. It uses the same VM as
`scripts/vkms-vm-test.sh`: the host's kernel image, an initramfs with
`tools/vm-init` as PID 1, the vkms modules and the statically linked
`drm-harness` at `/bin/drm-harness`. vm-init runs the lines of
`/commands.list`.

## What it runs

The default command list covers `two-planes`, `zorder-alpha`, `move`,
`combos`, `rotate`, `all`, `modeset`, `recovery --loss master`,
`recovery --loss disable`, the kernel-lease `revoke` and `all`, external
producers, and a lease from `drm-lease-manager` via `drm-harness lessor`.
Pass a COMMANDS-FILE as the first argument to run other lines instead.

The script exits 0 only if every command exited 0 (`VM_TEST_RESULT=0` on
the VM console). The full console is kept in `target/vkms-harness/console.log`.
There is no per-scenario time limit; `VKMS_TIMEOUT` (default 900 s) bounds
the whole VM run.

## What it needs

- A node kernel image (`VKMS_KERNEL`) and the matching module directory
  (`VKMS_MODULES`) that contains uncompressed `vkms.ko` and its
  dependencies. The two must belong to the same kernel build.
- `qemu-system-x86_64`, `cpio`, `gzip`, and cargo with the
  `x86_64-unknown-linux-musl` target.

It needs no root and loads nothing on the host: vkms is loaded only inside
the VM.

## Test

`sh scripts/vkms-harness-test.test.sh` checks the script with cargo, timeout
and qemu mocked on PATH. It needs no VM, no vkms and no root. It checks that
every scenario of the default list is passed to the VM, that a failing VM run
fails the script, that `VKMS_TIMEOUT` reaches `timeout`, and the exit-2 input
errors.

## Not a hardware claim

vkms has no zpos or alpha properties, no lease and no hotplug, so some
refusals are the profile's, not the harness's. Results from this script are
software-emulation evidence only. They are never hardware claims and never
count toward M1, M2 or M3.
