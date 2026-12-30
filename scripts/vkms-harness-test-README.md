# vkms-harness-test.sh

Runs `tools/drm-harness` (the `drm-harness` binary) against the kernel's `vkms` virtual DRM device inside a throwaway QEMU VM, and prints the harness output.

This is a virtual device. **A vkms result is never a hardware result**: it says nothing about any SoC's planes, scanout, latch or timing, and it is not evidence for any milestone on a board. vkms has no zpos or alpha properties and offers one primary, eight overlay and one cursor plane, so some refusals are expected; they belong to the vkms profile, not to the harness.

## The VM-only rule

vkms runs only inside a QEMU VM, on nodes that can boot their own kernel image. Never load vkms (or any module) on a node, and never touch a node's DRM devices, udev rules or seat configuration to run it. The script follows this: `modprobe`/`insmod` happen only in the VM's PID 1 (`tools/vm-init`), no root is needed, and the host is not modified. A node that cannot boot its own kernel image (no readable kernel image and matching modules, or no `qemu-system-x86_64`) does not run vkms at all; it reports that, and does not fall back to loading the module locally.

## Prerequisites

- `qemu-system-x86_64`, `cpio`, `gzip`, `timeout`, and `cargo` with the `x86_64-unknown-linux-musl` target (the script builds `vm-init` and `drm-harness` statically for it, in release mode).
- A kernel image and the module directory of the **same kernel build**, with `vkms` built as an uncompressed `.ko` (compressed modules are refused). Both are only read.
- `/dev/kvm` is optional: if writable, the VM uses `-enable-kvm -cpu host`; otherwise it runs under emulation and is slower (see `VKMS_TIMEOUT`).

## Usage

```sh
scripts/vkms-harness-test.sh                 # the built-in command list
scripts/vkms-harness-test.sh COMMANDS-FILE   # your own command list
scripts/vkms-harness-test.sh --fences        # only the in-fence scenarios F1-F4
```

The script takes the optional flag `--fences` (first) and one optional positional argument:

| Argument | Meaning |
| --- | --- |
| `--fences` | Run `drm-harness --fence-source auto --trace /dev/console fences` as the only command (a `COMMANDS-FILE`, if also given, replaces that line). See below. |
| `COMMANDS-FILE` | Lines for vm-init's `/commands.list`, copied into the VM as is. Must be readable, else exit 2. Default: the list the script writes itself. |

Environment variables:

| Variable | Default | Meaning |
| --- | --- | --- |
| `VKMS_KERNEL` | `/usr/src/linux/arch/x86/boot/bzImage` | Kernel image to boot. |
| `VKMS_MODULES` | `/lib/modules/$(uname -r)` | Module directory; must contain `modules.dep` and the same build as the kernel. |
| `VKMS_TIMEOUT` | `900` | Seconds allowed for the whole VM run (`timeout`). |

### Command list format

The format is that of `tools/vm-init`, one command line per line, words separated by white space, no quoting:

- `cmd args...`: run and wait; passes if it exits with 0.
- `& cmd args...`: start in the background; killed after the last line.
- `wait <path>`: wait up to 10 s for the path to exist.
- `#` starts a comment.

The harness is at `/bin/drm-harness` in the VM, the device is `/dev/dri/card0`, and `/tmp` is a tmpfs.

### Built-in command list

All with `--seconds 1`: `two-planes`, `zorder-alpha`, `move`, `combos`, `rotate`, `all`; then `modeset` and `recovery --loss master` / `--loss disable` (neither is part of `all`); then the kernel-lease scenarios (`--source kernel-lease revoke` and `all`); external DMA-BUF producers (`--producers external all`, and with `kernel-lease revoke`); finally a lease over drm-lease-manager's protocol (`drm-harness lessor` in the background, then `--source dlm --lease vkms --dlm-dir /tmp all`). The three WP0 "Later" scenarios follow, each named because none is part of `all`: `video-ui`, `priority-hold` and `--producers external producer-crash`. The comments in the script say why each is there.

`video-ui` ends with `VERDICT video-ui BLOCKED` (exit 3: the engine refused the frame whole and the UI is shown without the video) when no vkms plane lists NV12. vm-init counts only exit 0 as a pass, so the script accepts a run whose only non-zero exit is `video-ui` with exit 3 and a `VERDICT video-ui BLOCKED` line; any other non-zero exit, `--- timeout` or `vm-init:` line still fails it. This is a vkms profile result, not a hardware one.

### `--fences`

Runs the in-fence group (F1-F4 of `docs/fences/imx95-board-check-design.md`) in the VM, with the engine trace written to the console. The verdicts are the result: the script prints a header tagging the run as a vkms VM with the kernel image and date, then runs `scripts/check-fence-order.sh` on the group's output (trace lines included); the `FENCE-SOURCE` and `VERDICT` lines are also kept in `target/vkms-harness/verdicts.txt`. Exit 0 if the VM finished (a `VM_TEST_RESULT=` line, with 0 or 1), the group printed VERDICT lines and the checker found no violation, whatever the verdicts say; exit 1 on no `VM_TEST_RESULT=` line (the VM stalled, panicked or hit `VKMS_TIMEOUT`; stderr names the timeout and `console.log`), no VERDICT line, `--- timeout`, a `vm-init:` line or an order violation. On vkms, F1 passed in the QEMU VM (observed 2026-12-12, [vkms-source.md section 7a](../docs/fences/vkms-source.md#7a-observed-f1-result-2026-12-12-vm-evidence-only)). Why, inferred from source: a nonblocking vkms commit is held until the in-fence signals ([vkms-errored-fence-source.md sections 3 and 4](../docs/fences/vkms-errored-fence-source.md#3-nonblocking-commit-drm_mode_atomic_nonblock)). F3a is expected to be BLOCKED (read from source): the harness's `sw_sync` source has no way to end a fence with an error (it does not override the default `fail()` of `FenceSource`: `tools/drm-harness/src/fence_source.rs`, `impl FenceSource for SwSync` in `tools/drm-harness/src/fences.rs`). The kernel's `sw_sync` can, by closing the timeline fd ([vkms-errored-fence-source.md section 5](../docs/fences/vkms-errored-fence-source.md#5-sw_sync-does-closing-a-timeline-fd-end-its-pending-fences-with-an-error)), which the harness does not use for F3a. `sw_sync` exists only if the VM kernel has `CONFIG_SW_SYNC` and vm-init mounted debugfs; otherwise the scenarios are BLOCKED `no fence source`. Record the result with kernel and date, tagged vkms; it never stands for hardware.

## Output

- Commands' output (from the first `--- command:` line to `VM_TEST_RESULT=`) is printed to stdout.
- The full console is kept in `target/vkms-harness/console.log`; the build tree is `target/vkms-harness/` (recreated on each run).

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | `VM_TEST_RESULT=0` was on the console: every command exited with 0, or the only exception was `video-ui` ending BLOCKED (exit 3). |
| 1 | The console has no `VM_TEST_RESULT=0` (and the `video-ui` exception does not apply): a command failed, the VM timed out, or it never got far enough (check `console.log`). |
| 2 | Setup failed before the VM: kernel image not readable, no `modules.dep`, `COMMANDS-FILE` not readable, vkms module not found, or a compressed module. |
| other | `cargo build` failed (set -e), with cargo's status. |

With `--fences`, 0 and 1 follow the rule of the `--fences` section instead: a `VM_TEST_RESULT=` line must be there, but its value may be 0 or 1.

## Test

`sh scripts/vkms-harness-test.test.sh` checks the script with cargo, timeout and qemu mocked on PATH. It needs no VM, no vkms and no root. It checks that every scenario of the built-in list is passed to the VM, that a failing VM run fails the script, that `VKMS_TIMEOUT` reaches `timeout`, the exit-2 input errors, and `--fences` (list, tag, checker call, exit status).

## Relation to `scripts/vkms-vm-test.sh`

Both scripts build the same VM: the host's kernel image, an initramfs with `tools/vm-init` as PID 1, and the vkms modules loaded in dependency order (`enable_overlay=1 enable_cursor=1` on vkms only). They share the `VKMS_KERNEL` and `VKMS_MODULES` variables and the exit-2 setup errors; only `vkms-vm-test.sh` also checks that the kernel and module versions match (exit 2). They differ in what they run:

| | `vkms-vm-test.sh` | `vkms-harness-test.sh` |
| --- | --- | --- |
| Runs | the ignored tests of `composition-drm`'s `vkms`, `vkms_fence`, `vkms_outfence`, `vkms_implicit_sync`, `vkms_errored_fence`, `latch_two_events` and `vkms_compose` tests, and the `twoplane`, `probe`, `props` and `kms_sweep` examples | `drm-harness` scenarios (`tools/drm-harness`) |
| Command list | fixed | built in, or `COMMANDS-FILE` |
| VM | 512 MB, `VKMS_VM_TIMEOUT` (default 900 s) | 1024 MB, 2 CPUs, `VKMS_TIMEOUT` (default 900 s) |
| Pass condition | `VERDICT twoplane: PASS`, `VM_TEST_RESULT=0`, every `VERDICT-EXAMPLE` and `VERDICT-COMPOSE` PASS | `VM_TEST_RESULT=0` or only `video-ui` BLOCKED; `--fences` has its own rule |
| Work directory | `target/vkms-vm/` | `target/vkms-harness/` |

## Not for

Boards, DRM-lease or compositor behaviour of a real device, timing, or any milestone claim. Those need the board and a dated measurement (see `CONTRIBUTING.md`).
