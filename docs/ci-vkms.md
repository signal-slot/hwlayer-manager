# CI job `vkms`: the vkms tests in a QEMU VM

`.github/workflows/vkms.yml` (workflow `vkms`, job `vkms`) runs `scripts/vkms-vm-test.sh` on `ubuntu-latest` for every pull request to `main`, every push to `main` and on manual dispatch. It is separate from `ci.yml` (see [`docs/ci.md`](ci.md)).

**vkms is a virtual device. A green run of this job is never a hardware result.** It says nothing about any SoC's planes, scanout, timing or tearing. No board or device is involved, and the job never loads a module on the runner: vkms is loaded only inside the VM.

## What runs

1. Check out, install stable Rust with the target `x86_64-unknown-linux-musl`, install `qemu-system-x86`, `cpio` and `zstd` with apt. The runner needs no `musl-tools`: the crates have no build script and rustc links musl self-contained.
2. Enable `/dev/kvm` on the runner with GitHub's documented udev rule. It changes only the runner. Without KVM the script falls back to TCG (slower).
3. `scripts/ci-vkms-kernel.sh "$RUNNER_TEMP/vkms-kernel"` fetches the pinned kernel and modules (below), checks their sha256 sums, extracts them below that directory (no sudo; the runner's `/boot` and `/lib/modules` are untouched) and prints `VKMS_KERNEL=` and `VKMS_MODULES=`, which go into the job environment. The work directory is cached with `actions/cache`, keyed on a hash of the script, which holds the pin.
4. `scripts/vkms-vm-test.sh` boots that kernel in QEMU with an initramfs holding `tools/vm-init`, loads vkms with `enable_overlay=1` and runs the ignored `vkms` and `vkms_fence` tests of `composition-drm`, the bounded `twoplane` example, and the read-only examples. It must exit 0, which requires `VERDICT twoplane: PASS` and `VM_TEST_RESULT=0` in the console log.
5. `target/vkms-vm/console.log` is uploaded as the artifact `vkms-console-log`, also on failure.

## The pinned kernel

Why Ubuntu .debs and not the runner's own kernel: `/boot/vmlinuz-*` on the runner is readable only by root, and `vkms.ko` lives in `linux-modules-extra`, which the runner image does not necessarily install. Pinned .debs need no sudo and give the same kernel every run.

Pin (read from `scripts/ci-vkms-kernel.sh`, `builtin_pins()`): Ubuntu 24.04 noble, source package `linux` 6.8.0-149.149, kernel `6.8.0-149-generic`, amd64. Print it with `scripts/ci-vkms-kernel.sh --print-pin`. The three .debs are `linux-image-unsigned`, `linux-modules` and `linux-modules-extra`; their sha256 sums are in the script and verified before anything is extracted. Bumping the pin is described in `scripts/ci-vkms-kernel-README.md`. A superseded version may leave the archive pool; the script then tries Launchpad's file links.

## Status

The job counts as a check only after a green run on a real pull request. A local rehearsal of the same path is not that.
