# vkms-vm-test

Runs the DRM backend against vkms inside a throwaway QEMU VM. POSIX `sh`.
The VM boots the node's own kernel image and loads the node's own vkms
modules from a tiny initramfs, so nothing is loaded or changed on the node.

```
sh scripts/vkms-vm-test.sh
```

It takes no arguments. Two environment variables select the kernel and one
limits the VM run:

| Variable | Default | Meaning |
|---|---|---|
| `VKMS_KERNEL` | `/usr/src/linux/arch/x86/boot/bzImage` | kernel image to boot |
| `VKMS_MODULES` | `/lib/modules/$(uname -r)` | module directory |
| `VKMS_VM_TIMEOUT` | `900` | seconds the QEMU run may take (`timeout`) |

The kernel and the modules must belong to the same kernel build. The script
compares the version in the image header (`file`) with the name of the module
directory and exits 2 if they differ; if either cannot be read, it prints a
note and skips the check.

## What it does

1. Builds, for `x86_64-unknown-linux-musl` (static), the `vm-init` binary
   (release), seven test binaries of `composition-drm` (`--no-run`: `vkms`,
   `vkms_fence`, `vkms_outfence`, `vkms_implicit_sync`, `vkms_errored_fence`,
   `latch_two_events`, `vkms_compose`) and four of its examples (`twoplane`,
   `probe`, `props`, `kms_sweep`).
2. Builds an initramfs under `target/vkms-vm/`: the `vm-init` binary as
   `/init`, the test and example programs, a `commands.list`, and the vkms module
   with its dependencies from `modules.dep` (dependencies first). Only
   uncompressed `.ko` modules are supported. The vkms module gets
   `enable_overlay=1 enable_cursor=1`, set inside the VM only.
3. Starts `qemu-system-x86_64` (512 MB, no graphics, `VKMS_VM_TIMEOUT`,
   default 900 s;
   `-enable-kvm -cpu host` only if `/dev/kvm` is writable). The VM runs, in
   order:
   - `/opt/vkms --ignored --test-threads=1`: the ignored tests of
     `crates/composition-drm/tests/vkms.rs`;
   - `/opt/vkms_fence --ignored --test-threads=1 --nocapture`: acquire
     fences (`IN_FENCE_FD`, `tests/vkms_fence.rs`);
   - `/opt/vkms_outfence --ignored --test-threads=1 --nocapture`:
     `OUT_FENCE_PTR` and release fences (`tests/vkms_outfence.rs`);
   - `/opt/vkms_implicit_sync --ignored --test-threads=1 --nocapture`: an
     unsignalled `sw_sync` write fence on an exported dumb buffer
     (implicit sync), then an explicit `IN_FENCE_FD` override. Prints
     `BLOCKED` when `sw_sync` (debugfs) or the ioctl is missing, and
     `NOT HELD` when vkms does not hold the flip; neither fails the run;
   - `/opt/vkms_errored_fence --ignored --test-threads=1 --nocapture`: an
     `IN_FENCE_FD` whose `sw_sync` fence ended with an error (the timeline
     is dropped while the fence is pending, which signals it with
     `-ENOENT`), first on the output's blocking modeset commit, then on a
     nonblocking page flip. Prints `ERRORED-FENCE <path>: committed` or
     `refused errno=N`, what happened to the frame, and a `VERDICT` line
     against the outcome read from kernel source (committed and presented
     in both cases). Prints `SKIP` and passes when `sw_sync` is missing;
     fails if the observation differs from the source reading;
   - `/opt/latch_two_events --ignored --test-threads=1 --nocapture`: which
     submission `DrmBackend` reports `Latched` for when a second commit
     follows one whose page-flip event it has not read
     (`tests/latch_two_events.rs`);
   - `/opt/vkms_compose --ignored --test-threads=1 --nocapture`:
     pre-composition (`docs/precomposition-design.md` §8 step 3). Through a
     DRM lease of the connector, the CRTC and the primary plane only (one
     plane), an opaque XRGB8888 base and an overlay are presented with the
     overlay in the compose mask, so the planner blends it into the base's
     buffer with `DrmBlender`. The blender modes are `in-place`, `direct`,
     `shadow-s1` and `shadow-s3`; the overlay is an opaque XRGB8888 one for
     `direct` and a translucent premultiplied ARGB8888 one for the others.
     vkms's CRC of that frame must equal the CRC of the same picture rendered
     flat (with `composition-blend` on the host) into one buffer. Each mode
     runs twice: the buffers bound as dumb buffers (`map_dumb_buffer`) and as
     exported DMA-BUFs (`DmaBufMapping` with `DMA_BUF_IOCTL_SYNC`). Prints
     `COMPOSE <mode> <binding>: ...` lines with the CRCs (`<binding>` is
     `Dumb` or `DmaBuf`);
   - `/opt/twoplane /dev/dri/card0 --frames 60 --unsupported`: the
     `twoplane` example for 60 frames with its unsupported-combination list;
   - the read-only examples (`TEST_ONLY` commits at most):
     `/opt/probe --raw /dev/dri/card0`, `/opt/props /dev/dri/card0` and
     `/opt/kms_sweep combos /dev/dri/card0 --max 3 --sets 4`.
4. Prints the test section of the console log (`--- command:` to
   `VM_TEST_RESULT=`), a `VM did not finish` line if the console has no
   `VM_TEST_RESULT=`, and a line saying none of it is a hardware result, then one `VERDICT-EXAMPLE <name>: PASS|FAIL (exit N)` line per
   read-only example and `VERDICT-COMPOSE vkms_compose: PASS|FAIL (exit N)`
   for the pre-composition test. The full console is kept in
   `target/vkms-vm/console.log`.

## What it needs on the node

- `cargo` with the `x86_64-unknown-linux-musl` target;
- `qemu-system-x86_64`, `cpio`, `gzip`, `timeout`;
- `file`, for the version check (skipped with a note without it);
- a readable kernel image and a module directory with `modules.dep`
  containing an uncompressed `vkms.ko`;
- optionally write access to `/dev/kvm` (faster; no root is otherwise needed).

## Exit codes

- `0`: the console log contains `VERDICT twoplane: PASS` and
  `VM_TEST_RESULT=0`, and every `VERDICT-EXAMPLE` and the
  `VERDICT-COMPOSE` line say PASS.
- `1`: the VM ran but did not pass: no `VM_TEST_RESULT=` line (for example
  a VM timeout), a read-only example or `vkms_compose` not PASS, or one of the
  two lines above missing (a failed command, no PASS verdict).
- `2`: a precondition failed (kernel image or `modules.dep` unreadable,
  kernel and module versions differ, vkms module not found, compressed module,
  a test or example binary did not build).
- Any other non-zero (from `set -e`): another build or setup step failed, such
  as the `vm-init` build, with that command's status (which can also be 1).

## Limits

- It is not a review command. The review gate is the CI of `docs/ci.md`
  (`scripts/check-all.sh` runs those checks locally); this script is not part
  of CI.
- It does not run on every node: it needs an x86_64 node with the kernel
  image, matching vkms modules and QEMU. Without them it exits 2 or fails.
- A vkms result is never a hardware result. vkms is a virtual device and says
  nothing about any SoC's planes, scanout or timing.
- Never load vkms, or touch DRM, udev or seat configuration, on the node
  itself. The script exists so that the VM does it instead.
