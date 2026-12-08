# CI job `vkms`: the vkms tests in a QEMU VM

`.github/workflows/vkms.yml` (workflow `vkms`, job `vkms`) runs `scripts/vkms-vm-test.sh` on `ubuntu-24.04` for every pull request to `main`, every push to `main` and on manual dispatch. It is separate from `ci.yml` (see [`docs/ci.md`](ci.md)).

**vkms is a virtual device. A green run of this job is never a hardware result.** Evidence tags: the job steps and the pin are [read from source] (the workflow and scripts in this repository); the verdict counts in step 4 are [observed 2026-12-08] on a local rehearsal under TCG, not on a real pull request, and the behaviour of any SoC is [not measured]. It says nothing about any SoC's planes, scanout, timing or tearing. No board or device is involved, and the job never loads a module on the runner: vkms is loaded only inside the VM.

## What runs

1. Check out, install stable Rust with the target `x86_64-unknown-linux-musl`, install `qemu-system-x86`, `cpio` and `zstd` with apt. The runner needs no `musl-tools`: the crates have no build script and rustc links musl self-contained.
2. Enable `/dev/kvm` on the runner with GitHub's documented udev rule. It changes only the runner. Without KVM the script falls back to TCG (slower).
3. `scripts/ci-vkms-kernel.sh "$RUNNER_TEMP/vkms-kernel"` (output to a file, checked to be exactly two lines) fetches the pinned kernel and modules (below), checks their sha256 sums, extracts them below that directory (no sudo; the runner's `/boot` and `/lib/modules` are untouched) and prints `VKMS_KERNEL=` and `VKMS_MODULES=`, which are appended to `$GITHUB_ENV`, so the next step sees them exported. The work directory is cached with `actions/cache` under the key `vkms-kernel-` plus the hash of `scripts/ci-vkms-kernel.sh`, which holds the pin.
4. `scripts/vkms-vm-test.sh` boots that kernel in QEMU with an initramfs holding `tools/vm-init`, loads vkms with `enable_overlay=1` and runs the ignored `vkms`, `vkms_fence` and `latch_two_events` tests of `composition-drm`, the bounded `twoplane` example, and the read-only examples. It must exit 0, which requires `VERDICT twoplane: PASS` and `VM_TEST_RESULT=0` in the console log.
   The `vkms_fence` tests print `VERDICT vkms_fence ...` lines. `SKIP` and `PARTIAL` verdicts are expected on vkms (it has no `sync_file` source for some cases) and do not fail the job, because those tests still exit 0. At the time of writing (2026-12-08 rehearsal, pinned Ubuntu kernel under TCG) the run showed one PASS, one SKIP (the `signalled` case) and one PARTIAL; the counts may change as the tests change.
5. `target/vkms-vm/console.log` is uploaded as the artifact `vkms-console-log`, also on failure.

## The pinned kernel

Why Ubuntu .debs and not the runner's own kernel: `/boot/vmlinuz-*` on the runner is readable only by root, and `vkms.ko` lives in `linux-modules-extra`, which the runner image does not necessarily install. Pinned .debs need no sudo and give the same kernel every run.

Pin (read from `scripts/ci-vkms-kernel.sh`, `builtin_pins()`): Ubuntu 24.04 noble, source package `linux` 6.8.0-149.149, kernel `6.8.0-149-generic`, amd64. Print it with `scripts/ci-vkms-kernel.sh --print-pin`. The three .debs are `linux-image-unsigned`, `linux-modules` and `linux-modules-extra`; their sha256 sums are in the script and verified before anything is extracted. Bumping the pin is described in `scripts/ci-vkms-kernel-README.md`. A superseded version may leave the archive pool; the script then tries Launchpad's file links.

## Linting

The workflow is checked with actionlint v1.7.12 (release tarball sha256 `8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8`, verified against the release's checksums file); the run on `.github/workflows/vkms.yml` is clean. `scripts/check-vkms-workflow.sh` is the static guard, and the job's first step runs it.

## Status

The job counts as a check only after a green run on a real pull request. A local rehearsal of the same path is not that.

Evidence of the local rehearsal (CI path, wrapper test, actionlint; QEMU only, a virtual device, never a hardware result): [`docs/observed/vkms-ci-evidence-2026-12-08.md`](observed/vkms-ci-evidence-2026-12-08.md).

## X-01 status

Row X-01 of `docs/open-issues.md` still says that a vkms job stays open. The text below replaces it. It is applied to `docs/open-issues.md` by whoever owns that file; this page does not edit it.

The job counts towards closing X-01 only after a green run on a real pull request to main. Until then the row stays open. A local rehearsal is not such a run. A vkms result is a virtual device result, never a hardware result.

Replacement row (same columns as the current row: id, finding, evidence, status):

```markdown
| X-01 | CI was host-only. The vkms tests are `#[ignore]` and now run in CI by the job `vkms` (`.github/workflows/vkms.yml`): it runs `scripts/vkms-vm-test.sh` (composition-drm tests `vkms` and `vkms_fence`, plus the bounded `twoplane` example, which must print `VERDICT twoplane: PASS`) inside QEMU on every pull request to main, with the pinned Ubuntu kernel prepared by `scripts/ci-vkms-kernel.sh`. The minimum Rust version has a CI job `msrv` (Rust 1.83.0, the floor measured in `docs/msrv.md`), not yet run on a pull request | `docs/ci.md`, `docs/ci-vkms.md`, `docs/msrv.md` | The `vkms` job counts only after a green run on a real pull request to main; until then X-01 stays open. A vkms result is a virtual device, never a hardware result. The MSRV job also needs a green run on a PR to count. (The Arm compile and link job is `arm-backend`, see M3-05.) |
```
