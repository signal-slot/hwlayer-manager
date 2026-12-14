# vkms smoke run of the plane_commit cursor flag, 2026-12-14

**Verdict: not run.** The vkms VM could not be booted on this machine, so no `LAYER` or `EXPECT` line from vkms exists. Every vkms figure here is **not measured**. vkms is a virtual device and this page is no hardware evidence.

> **Non-milestone page.** These results sit outside the milestones: the page says nothing about M1, M2 or M3, about any SoC or about any board.

## Why the VM could not run

Checked on 2026-12-14 on the task machine (read-only commands; nothing was loaded and no DRM, udev or seat setting was touched). Evidence tags: observed (task machine, 2026-12-14).

| Precondition of `scripts/vkms-vm-test.sh` | Result |
|---|---|
| `qemu-system-x86_64` | observed (task machine, 2026-12-14): not installed (`which` finds neither it nor `qemu-system-aarch64`) |
| kernel image at the default `VKMS_KERNEL` (`/usr/src/linux/arch/x86/boot/bzImage`) | observed (task machine, 2026-12-14): `/usr/src/linux` does not exist; only `/boot/vmlinuz` (6.8.0-147-generic) is present |
| `vkms.ko` under `/lib/modules/$(uname -r)` | observed (task machine, 2026-12-14): `find` finds no `vkms*` file; `/boot/config-6.8.0-147-generic` has `CONFIG_DRM_VKMS=m` but the module is not installed (`linux-modules-extra` is missing) |
| Rust target `x86_64-unknown-linux-musl` | observed (task machine, 2026-12-14): not installed (installed: x86_64-unknown-linux-gnu, armv7r-none-eabihf, thumbv7em-none-eabihf) |
| `cpio` | observed (task machine, 2026-12-14): present |
| `/dev/kvm` | observed (task machine, 2026-12-14): present, group kvm, not opened by this task |

Four of the five hard preconditions fail. Loading vkms on the machine itself is forbidden, so there is no fallback.

A second finding, read from source (`scripts/vkms-vm-test.sh`, `commands.list` heredoc): the script's fixed command list is `vkms`, `vkms_fence`, `vkms_outfence`, `vkms_implicit_sync`, `latch_two_events`, `twoplane`, `probe`, `props` and `kms_sweep`. It does not build or run `plane_commit`, and it takes no arguments. Even on a node that meets every precondition, the script as it stands cannot run the two cursor cases below. They need `plane_commit` added to the initramfs and the command list (or a variant of the script). That is a code change, outside this item (see Handoff in the report).

## The two cases that remain to run (not measured)

Plane ids on vkms are not known until `props` runs inside the VM; `<PRIMARY>` and `<CURSOR>` stand for them. Nothing below has been run.

1. Without the flag, expected refusal (read from source, `plane_commit.rs` header and `check_cursor`): a usage error before anything is sent, text "plane N is a cursor plane (use --allow-cursor to drive it)".
   `plane_commit --layer plane=<CURSOR>,format=AR24,src=64x64,dst=100,100,64x64`
2. With `--allow-cursor`, cursor at two positions and, if vkms allows it, scaled (`src` unlike `dst`):
   `plane_commit --allow-cursor --layer plane=<PRIMARY>,format=XR24,src=...,dst=0,0,... --layer plane=<CURSOR>,format=AR24,src=64x64,dst=100,100,64x64`
   then the same with `dst=300,200,64x64`, then `dst=100,100,128x128`.
   Expected: the `LAYER` line of the cursor carries `kind=cursor` (read from source). The commit outcome on vkms is not measured.

| Case | LAYER/EXPECT lines | Outcome |
|---|---|---|
| refused without the flag | not measured | not measured |
| cursor at position 1 | not measured | not measured |
| cursor at position 2 | not measured | not measured |
| cursor scaled | not measured | not measured |

## Host tests that did run

Command: `cargo test -p composition-drm --example plane_commit`

Result, observed (host, 2026-12-14): `test result: ok. 26 passed; 0 failed; 0 ignored`. Among them the cursor tests: `parses_allow_cursor`, `cursor_needs_the_flag_and_the_format`, `cursor_layer_line_and_kind` and `restore_list_includes_the_cursor_plane`. These show the argument parsing, the refusal rule, the `kind=cursor` line suffix and the restore list; they do not touch a kernel.

## What would let this run

A node with `qemu-system-x86_64`, the musl target, and a kernel image plus matching `linux-modules-extra` (`VKMS_KERNEL`, `VKMS_MODULES`; the CI job of `docs/ci-vkms.md` fetches a pinned set with `scripts/ci-vkms-kernel.sh`), and `plane_commit` added to the VM's command list.
