# vkms CI path: evidence of the 2026-12-08 run (virtual device, QEMU only)

**vkms is a virtual device. Nothing on this page is a hardware result**: it says nothing about any SoC's planes, scanout, timing or tearing, and the behaviour of every board is [not measured] here. No board or device was used. vkms was loaded only inside the QEMU VM; on the node itself no module was loaded and no DRM, udev or seat configuration was touched.

This page holds the evidence for the vkms CI job described in [`docs/ci-vkms.md`](../ci-vkms.md): (a) the exact CI path, (b) the wrapper's offline test and (c) actionlint on the workflow. It is a local rehearsal on a farm node, **not** a green run on a real pull request; the job still counts only after such a run (see `docs/ci-vkms.md`, section "Status").

## Run context — observed 2026-12-08

| Item | Value |
|---|---|
| Commit | `b227e9d6a2d0190358803b839e4e62a3f2f3c766` (tip of `main`, includes `wrapper-test-nozstd`, `actionlint-pinned`, `x01-row-doc` and `wrapper-sc2015`) |
| Kernel pin | from `scripts/ci-vkms-kernel.sh` (`builtin_pins()`, read from source): Ubuntu 24.04 noble, `linux` 6.8.0-149.149, kernel `6.8.0-149-generic`, amd64 |
| Accelerator | TCG: `/dev/kvm` exists on the node but is not writable by the user, so `vkms-vm-test.sh` ran without `-enable-kvm` (observed 2026-12-08) |
| QEMU | `QEMU emulator version 8.2.2 (Debian 1:8.2.2+ds-0ubuntu1.20)`, from the Ubuntu noble-updates .debs `qemu-system-x86`, `qemu-system-common`, `qemu-system-data` (plus `seabios`, `ipxe-qemu` and the shared libraries QEMU needs) extracted into `$TMPDIR`, run through a small `$TMPDIR/bin/qemu-system-x86_64` wrapper that sets `LD_LIBRARY_PATH`, `QEMU_MODULE_DIR` and `-L` firmware paths. Nothing was installed system-wide |
| Other tools | `zstd` 1.5.5 and `file` 5.45 likewise extracted from Ubuntu noble .debs into `$TMPDIR` and put first on `PATH`; `cpio` and `gzip` from the node; Rust target `x86_64-unknown-linux-musl` added with `rustup` |
| Wall time of step (a2) | 26 s for `scripts/vkms-vm-test.sh` with the crates already built (observed 2026-12-08); a CI runner builds from scratch and may use KVM, so this is no figure for CI |

Setup note (observed 2026-12-08): the first attempt of step (a2) exited 1 with `qemu-system-x86_64: fatal: could not load module for type 'tcg-accel-ops'`, because the extracted QEMU looked for its accelerator modules under `/usr/lib/x86_64-linux-gnu/qemu`. That was a fault of the local extraction, not of the CI path; setting `QEMU_MODULE_DIR` in the local wrapper fixed it. The node also lacks `file`, so that attempt printed `note: kernel/modules version check skipped (kernel 'unknown', modules '6.8.0-149-generic')`; `file` was extracted as above before the second attempt, which is the run quoted below and printed no such note, so the kernel/modules version check ran and passed. The runner installs `qemu-system-x86` with apt and does not need this.

Quoted output below is verbatim except that absolute paths of the node's work directory are replaced by `$TMPDIR` and the terminal control sequences plus the `Booting from ROM..` prefix the VM console prints in front of the first `--- command:` line are removed.

## (a) The exact CI path — observed 2026-12-08

### (a1) Wrapper

```
scripts/ci-vkms-kernel.sh "$TMPDIR/vkms-kernel" > "$TMPDIR/vkms-env"
```

Exit status 0. Standard error:

```
ci-vkms-kernel: kernel 6.8.0-149-generic, work directory $TMPDIR/vkms-kernel
ci-vkms-kernel: downloading http://archive.ubuntu.com/ubuntu/pool/main/l/linux/linux-image-unsigned-6.8.0-149-generic_6.8.0-149.149_amd64.deb
ci-vkms-kernel: downloading http://archive.ubuntu.com/ubuntu/pool/main/l/linux/linux-modules-6.8.0-149-generic_6.8.0-149.149_amd64.deb
ci-vkms-kernel: downloading http://archive.ubuntu.com/ubuntu/pool/main/l/linux/linux-modules-extra-6.8.0-149-generic_6.8.0-149.149_amd64.deb
linux-image-unsigned-6.8.0-149-generic_6.8.0-149.149_amd64.deb: OK
linux-modules-6.8.0-149-generic_6.8.0-149.149_amd64.deb: OK
linux-modules-extra-6.8.0-149-generic_6.8.0-149.149_amd64.deb: OK
ci-vkms-kernel: extracted linux-image-unsigned-6.8.0-149-generic_6.8.0-149.149_amd64.deb
ci-vkms-kernel: extracted linux-modules-6.8.0-149-generic_6.8.0-149.149_amd64.deb
ci-vkms-kernel: extracted linux-modules-extra-6.8.0-149-generic_6.8.0-149.149_amd64.deb
ci-vkms-kernel: decompressing 6475 .ko.zst file(s)
ci-vkms-kernel: vkms: kernel/drivers/gpu/drm/vkms/vkms.ko, depends=none, modules.dep line: empty
```

Standard output (`$TMPDIR/vkms-env`), exactly two lines:

```
VKMS_KERNEL=$TMPDIR/vkms-kernel/bzImage
VKMS_MODULES=$TMPDIR/vkms-kernel/modules/6.8.0-149-generic
```

### (a2) vkms-vm-test.sh

Both lines were exported (`set -a; . "$TMPDIR/vkms-env"; set +a`), then:

```
scripts/vkms-vm-test.sh
```

Exit status **0**. The key lines (observed 2026-12-08):

```
VERDICT twoplane: PASS 60 frames on two planes, 60 latched, 118 released, 0 late, driver vkms mode 1024x768@60.003Hz, swapz=off
VM_TEST_RESULT=0
```

`cargo test` summaries, per test binary (observed 2026-12-08):

| Binary | Summary line |
|---|---|
| `vkms` (observed 2026-12-08) | `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.48s` |
| `vkms_fence` (observed 2026-12-08) | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.66s` |
| `latch_two_events` (observed 2026-12-08) | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.85s` |

SKIP and PARTIAL lines, with their reason, verbatim (observed 2026-12-08). They are expected on vkms, which has no `sync_file` source for those cases; the tests still exit 0 and claim nothing for them:

```
VERDICT vkms_fence signalled: SKIP no sync_file source (syncobj: Not supported (os error 95)); nothing claimed
VERDICT vkms_fence engine token: PARTIAL no sync_file source (syncobj: Not supported (os error 95)); only the unknown-token refusal passed
```

Output of the test section, from the first `--- command:` line to the end of the `twoplane` run:

```
--- command: /opt/vkms --ignored --test-threads=1

running 12 tests
test a_descriptor_without_master_is_refused_but_not_lost ... ok
test a_late_latch_is_reported_and_still_counted ... ok
test buffers_are_released_only_after_the_next_page_flip ... ok
test latches_keep_the_vblank_sequence_and_timestamp ... ok
test leased_output_exposes_only_leased_planes_and_reports_revocation ... ok
test overlay_hanging_over_the_edge_is_clipped ... ok
test passive_revocation_is_found_by_the_probe ... ok
test premultiplied_pixel_alpha_blends_with_the_plane_below ... ok
test requiring_the_primary_plane_refuses_overlay_only_plans ... ok
test two_planes_compose_like_the_flattened_reference ... ok
test unsupported_frames_are_rejected_before_touching_the_display ... ok
test z_order_decides_which_overlay_is_on_top ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.48s

--- exit 0: /opt/vkms --ignored --test-threads=1
--- command: /opt/vkms_fence --ignored --test-threads=1 --nocapture

running 3 tests
test a_descriptor_that_is_not_a_sync_file_is_refused_as_a_platform_error ... vkms: IN_FENCE_FD on all 10 planes, OUT_FENCE_PTR on output OutputId(61): true
VERDICT vkms_fence not-a-sync-file: PASS (refused with EINVAL as Platform)
ok
test a_frame_with_a_signalled_in_fence_is_presented ... vkms: IN_FENCE_FD on all 10 planes, OUT_FENCE_PTR on output OutputId(61): true
VERDICT vkms_fence signalled: SKIP no sync_file source (syncobj: Not supported (os error 95)); nothing claimed
ok
test engine_presents_a_buffer_pending_on_an_imported_in_fence ... vkms: IN_FENCE_FD on all 10 planes, OUT_FENCE_PTR on output OutputId(61): true
VERDICT vkms_fence engine token: PARTIAL no sync_file source (syncobj: Not supported (os error 95)); only the unknown-token refusal passed
ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.66s

--- exit 0: /opt/vkms_fence --ignored --test-threads=1 --nocapture
--- command: /opt/latch_two_events --ignored --test-threads=1 --nocapture

running 3 tests
test a_commit_and_its_event_latch_that_commit ... ok
test a_second_commit_refused_with_ebusy_is_busy_and_the_first_latches ... (b) B right after A: Err(Busy)
ok
test two_accepted_commits_and_two_events_report_the_first_event_as_latched_for_b ... (c) B with A's event unread: Ok(())
(c) first event: [Latched { output: OutputId(61), submission: SubmissionId(102) }], [LatchInfo { output: OutputId(61), submission: SubmissionId(102), sequence: 958, timestamp: 19.622925s }]
(c) second event: [], []
VERDICT latch_two_events: (c) A's flip (vblank 958) reported as Latched for B; B's flip ignored; A never reported
ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.85s

--- exit 0: /opt/latch_two_events --ignored --test-threads=1 --nocapture
--- command: /opt/twoplane /dev/dri/card0 --frames 60 --unsupported
DATE 2026-12-08T13:37:43Z
KERNEL 6.8.0-149-generic
DEVICE /dev/dri/card0
DRIVER vkms version 1.0.0 date 20180514 desc Virtual Kernel Mode Setting
PROFILE Generic
MODE 1024x768@60.003Hz output 0 (crtc 61) of 1
PLANE index 0 id 31 Primary zpos fixed 0 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 1 id 34 Overlay zpos fixed 1 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 2 id 37 Overlay zpos fixed 2 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 3 id 40 Overlay zpos fixed 3 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 4 id 43 Overlay zpos fixed 4 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 5 id 46 Overlay zpos fixed 5 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 6 id 49 Overlay zpos fixed 6 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 7 id 52 Overlay zpos fixed 7 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 8 id 55 Overlay zpos fixed 8 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
PLANE index 9 id 58 Cursor zpos fixed 2147483647 plane-alpha false blend [premultiplied] scaling none transforms 0x0 formats AR24 XR24 XR48 AR48 RG16
BUFFERS 3 per layer: background XR24 1024x768, overlay AR24 204x384
GEOMETRY output 1024x768
GEOMETRY background layer 0 dst 0,0 1024x768 format XR24 rgb #202020
GEOMETRY block red 102,96 204x384 rgb #ff0000
GEOMETRY block green 409,96 204x384 rgb #00ff00
GEOMETRY block blue 716,96 204x384 rgb #0000ff
GEOMETRY bar strip 0,614 1024x115 bar 25x115 rgb #ffffff moving 8 px per frame
GEOMETRY overlay layer 1 dst 512,192 204x384 format AR24 blend premultiplied plane-alpha 0xffff
GEOMETRY overlay opaque 512,192 204x192 colour #ffff00 pixel-alpha 0xff
GEOMETRY overlay translucent 512,384 204x192 colour #ff00ff pixel-alpha 0x80
GEOMETRY overlay counter 8 squares of 8x8 from 616,194 step 10 px, most significant bit left, white #ffffff = 1, black #000000 = 0
PLAN from frame 0:
  layer 0 (background) -> plane 31 Primary zpos 0 src 0,0 1024x768 dst 0,0 1024x768
  layer 1 (overlay) -> plane 34 Overlay zpos 1 src 0,0 204x384 dst 512,192 204x384
EXPECT phase=normal "background" x=51 y=537 fx=0.0498 fy=0.6992 rgb=#202020
EXPECT phase=normal "red block" x=204 y=288 fx=0.1992 fy=0.3750 rgb=#ff0000
EXPECT phase=normal "blue block" x=818 y=288 fx=0.7988 fy=0.3750 rgb=#0000ff
EXPECT phase=normal "green block uncovered" x=460 y=288 fx=0.4492 fy=0.3750 rgb=#00ff00
EXPECT phase=normal "overlay opaque over green" x=562 y=288 fx=0.5488 fy=0.3750 rgb=#ffff00
EXPECT phase=normal "overlay opaque over background" x=664 y=288 fx=0.6484 fy=0.3750 rgb=#ffff00
EXPECT phase=normal "overlay translucent over green" x=562 y=432 fx=0.5488 fy=0.5625 rgb=#807f80
EXPECT phase=normal "overlay translucent over background" x=664 y=480 fx=0.6484 fy=0.6250 rgb=#901090
RESULT frames=60 committed=60 latched=60 released=118 dropped=0 late=0 period_ms=16.666 latch_interval_mean_ms=16.525 latch_interval_max_ms=18.267 elapsed_s=1.026
RELEASE after the run: released 120 of 120 buffer uses, 0 still on screen
UNSUPPORTED-BEGIN
UNSUPPORTED format: caps=refuses:no plane on the output lists XB24 linear planner=error:NoPlane{layer:1,reasons:FORMAT} test_only=not reached (ADDFB2 refused XB24: Invalid argument (os error 22))
UNSUPPORTED modifier: caps=refuses:no plane on the output lists AR24:I915_X_TILED planner=error:NoPlane{layer:1,reasons:FORMAT} test_only=not reached (dumb buffers are linear, so no buffer of this layout can be imported)
UNSUPPORTED layers: caps=refuses:11 layers for 10 planes on the output planner=error:NoPlane{layer:10,reasons:IN_USE} test_only=not reached (no plan places more layers than there are planes)
UNSUPPORTED scale-up: caps=refuses:no plane declares scaling planner=error:NoPlane{layer:1,reasons:SCALING} test_only=rejected (EINVAL/ERANGE/ENOSPC, 32 candidate(s) until the search limit) (hand-built plan: scaling by up to 16 claimed in the caps)
UNSUPPORTED scale-down: caps=refuses:no plane declares scaling planner=error:NoPlane{layer:1,reasons:SCALING} test_only=rejected (EINVAL/ERANGE/ENOSPC, 32 candidate(s) until the search limit) (hand-built plan: scaling by up to 16 claimed in the caps)
UNSUPPORTED rotation: caps=refuses:no plane on the output advertises Rotate180 planner=error:NoPlane{layer:1,reasons:TRANSFORM} test_only=not reached (composition-drm does not program the rotation property)
UNSUPPORTED plane-alpha: caps=refuses:no plane on the output has an alpha property planner=error:NoPlane{layer:1,reasons:ALPHA} test_only=not reached (no alpha property to program)
UNSUPPORTED blend-coverage: caps=refuses:no plane on the output offers blend coverage planner=error:NoPlane{layer:1,reasons:BLEND} test_only=not reached (no pixel blend mode value to program)
UNSUPPORTED offscreen: caps=accepts (the planner clips to the output) planner=plan test_only=ok
UNSUPPORTED odd: caps=accepts (the caps model has no alignment rule) planner=plan test_only=ok
UNSUPPORTED-END
VERDICT twoplane: PASS 60 frames on two planes, 60 latched, 118 released, 0 late, driver vkms mode 1024x768@60.003Hz, swapz=off
--- exit 0: /opt/twoplane /dev/dri/card0 --frames 60 --unsupported
```

The output of `probe --raw` and `props` (about 450 lines of property dumps) and the first part of `kms_sweep` are left out here. The end of the run:

```
COMBO k=3 set=1 planes=31,34,40 scale=1.0000x1.0000 src=1024.0000x768.0000 dst=1024x768 result=ok
COMBO k=3 set=2 planes=31,37,40 scale=1.0000x1.0000 src=1024.0000x768.0000 dst=1024x768 result=ok
COMBO k=3 set=3 planes=31,40,46 scale=1.0000x1.0000 src=1024.0000x768.0000 dst=1024x768 result=ok
COMBO k=3 set=4 planes=31,43,55 scale=1.0000x1.0000 src=1024.0000x768.0000 dst=1024x768 result=ok
COMBO_MAX accepted_k=3
VERDICT kms_sweep: DONE combos
--- exit 0: /opt/kms_sweep combos /dev/dri/card0 --max 3 --sets 4
VM_TEST_RESULT=0
(vkms is a virtual device: none of this is a hardware result)
VERDICT-EXAMPLE probe: PASS (exit 0)
VERDICT-EXAMPLE props: PASS (exit 0)
VERDICT-EXAMPLE kms_sweep: PASS (exit 0)
```

## (b) Wrapper offline test — observed 2026-12-08

```
sh scripts/ci-vkms-kernel.test.sh
```

Exit status 0. Full output (zstd was on `PATH`, so no `SKIP zst subcases` line appears and the `.ko.zst`/`data.tar.zst` cases ran):

```
ok   good run exits 0
ok   stdout is exactly the two VKMS_* lines
ok   GITHUB_ENV got the two lines
ok   only plain .ko files are left (3)
ok   modules.dep regenerated with .ko paths and the vkms dependency
ok   bzImage is a readable regular copy of the vmlinuz
ok   DIR/root removed; module directory named after the kernel version
ok   vkms-vm-test.sh's pattern finds vkms.ko
ok   second run over the same directory
ok   tampered .deb fails the sha256 check
ok   nothing extracted, nothing printed
ok   missing vkms.ko fails
ok   no work directory fails (exit 2)
ok   --print-pin prints kernel, three debs and sha256s
ok   without depmod: modules.dep rewritten to .ko names, .bin indexes removed
ci-vkms-kernel.test.sh: all passed
```

## (c) actionlint — observed 2026-12-08

```
sh scripts/run-actionlint.sh "$TMPDIR/al" .github/workflows/vkms.yml
```

actionlint exit status: **0**. Output: none (the script prints nothing when the workflow is clean; pinned actionlint v1.7.12, per `scripts/run-actionlint.sh`).

## What this does and does not show

- [observed 2026-12-08] On commit `b227e9d6`, the CI path (pinned Ubuntu `6.8.0-149-generic` kernel and modules fetched and sha256-checked by `scripts/ci-vkms-kernel.sh`, then `scripts/vkms-vm-test.sh` under QEMU TCG) exited 0 with `VERDICT twoplane: PASS` and `VM_TEST_RESULT=0`; the wrapper test printed `all passed`; actionlint exited 0 on `.github/workflows/vkms.yml`.
- [inferred] A GitHub-hosted runner should behave the same, since it runs the same scripts with the same pinned kernel; this page does not show that. The job counts only after a green run on a real pull request to main.
- vkms is a virtual device: this is never a hardware result.
