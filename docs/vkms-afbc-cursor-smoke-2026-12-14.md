# vkms smoke run of `plane_commit --allow-cursor` and `afbc_probe` (2026-12-14)

**Host evidence only. vkms is a virtual device: nothing here says anything about
any SoC's planes, AFBC scanout, cursor window or timing. No hardware, no M1, M2
or M3 claim.** Tags used below: *observed (vkms VM, 2026-12-14)*, *read from
source*, *inferred*, *not measured*.

Source pin: repository commit `1aa2d452ff630a0019eeaa695911edde7d09d9c6` (the
integration tip this item started from).

## What was run, and how (deviation from the script)

`scripts/vkms-vm-test.sh` runs only a fixed command list (the `commands.list`
heredoc) and takes no example or argument; its environment has only
`VKMS_KERNEL`, `VKMS_MODULES` and `VKMS_VM_TIMEOUT` (read from source). The
script was not edited. The closest equivalent was a **private copy** of it
kept outside the repository, with exactly four differences: `root` fixed to the
checkout, the work directory moved to `$TMPDIR`, the test-binary builds and the
`twoplane`/`kms_sweep` steps dropped, and the command list replaced by the
commands below (examples `plane_commit` and `afbc_probe` built for
`x86_64-unknown-linux-musl` and copied into the initramfs). Module loading
(`vkms enable_overlay=1 enable_cursor=1`), the initramfs, `vm-init` and the QEMU
line are unchanged. So the VM and the vkms configuration are those of the real
script, but the commands are not part of it: adding them to the real script is
a follow-up (see the end).

Environment, *observed (vkms VM, 2026-12-14)*:

- The task machine's own kernel image (`/boot/vmlinuz-*`, mode 0600 root) is
  not readable, it has no `vkms.ko` in its module tree, no `qemu-system-x86_64`
  and no writable `/dev/kvm` (user not in group `kvm`). So the machine's own
  kernel could not be used.
- The repository's documented route was used instead: `scripts/ci-vkms-kernel.sh`
  fetched the pinned Ubuntu 24.04 kernel `6.8.0-149-generic` (bzImage and
  modules incl. `vkms.ko`) into the dependency cache. QEMU 8.2.2 was fetched
  as Ubuntu .deb files and unpacked without root into the dependency cache
  (a wrapper only adds `-L`/module-dir paths). No package was installed on the
  machine, no module was loaded on the host, no DRM, udev or seat setting was
  touched.
- No KVM: the VM ran under TCG (software emulation); a full run took about
  one minute.
- Guest: `DRIVER vkms version 1.0.0`, kernel `6.8.0-149-generic`, one CRTC
  (id 61, 1024x768@60), connector 62 `Virtual-1`, planes: Primary 31, Overlay
  34 37 40 43 46 49 52 55, Cursor 58 (found with a first run of `props`, exit 0).
  Every plane lists formats `AR24 XR24 XR48 AR48 RG16` with the single
  modifier `0x0000000000000000` (linear). No zpos, no AFBC modifier, no Cluster.

Each line below is a command run in the guest by `vm-init`; the exit code is
the `--- exit N:` line `vm-init` records. `D` stands for `--device /dev/dri/card0`.
Only the verdict-relevant lines are quoted; the full console was kept on the
machine only (not committed).

## (a) `plane_commit` cursor flag, *observed (vkms VM, 2026-12-14)*

| # | arguments (all `--hold-ms 200`) | exit | key output |
|---|---|---|---|
| 1 | `D --layer plane=58,format=AR24,src=64x64,dst=100,100,64x64` (no flag) | 2 | `VERDICT plane_commit: FAIL plane 58 is a cursor plane (use --allow-cursor to drive it)`; nothing sent |
| 2 | `D --allow-cursor` cursor at `0,0` 64x64 | 0 | `LAYER ... kind=cursor`, `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=58 fb=73`, `RECOVER ok`, `RESTORE ok`, `VERDICT plane_commit: DONE` |
| 3 | same at `100,100` | 0 | same lines, `TEST_ONLY ok`, `COMMIT ok` |
| 4 | same at `900,600` | 0 | same, `TEST_ONLY ok`, `COMMIT ok` |
| 5 | same at `-20,-20` (partly off screen) | 0 | `TEST_ONLY ok`, `COMMIT ok` |
| 6 | scaling attempt: `src=64x64,dst=100,100,128x128` | 0 | `TEST_ONLY ERANGE`, `COMMIT ERANGE`, `STATE plane=58 fb=0`, `RECOVER ok`, `VERDICT plane_commit: DONE` |
| 7 | `format=NV12` on the cursor plane | 2 | `VERDICT plane_commit: FAIL cursor plane 58 does not list format NV12`; nothing sent |
| 8 | primary 31 `XR24 1024x768` plus cursor 58 at `100,100` | 0 | both `LAYER` lines, `TEST_ONLY ok`, `COMMIT ok`, `STATE plane=31 fb=73`, `STATE plane=58 fb=74`, `CRTC active=1` |

Reading, all *observed (vkms VM, 2026-12-14)*:

- Without `--allow-cursor` the cursor plane is refused before anything is sent
  (exit 2); with it, vkms accepts cursor commits at four positions, one of
  them partly off screen, and together with a primary layer. The opt-in flag,
  the `kind=cursor` marker and the format check behave as `plane_commit`'s doc
  comment says (read from source).
- Scaling is refused by the kernel as expected: `ERANGE` at both TEST_ONLY and
  COMMIT, the plane ends with `fb=0` (off), and the tool still restores and
  exits 0 (`VERDICT ... DONE` is "the measurement was taken", not "the commit
  worked"; the answer is the `TEST_ONLY ERANGE` line).
- `EXPECT phase=commit skipped reason=bars-pattern`: the EXPECT lines are
  skipped for the default pattern; no EXPECT geometry was exercised here
  (*not measured*, needs `pattern=quadrants`).
- Not looked at: any picture. vkms has no display; nothing was captured
  (*not measured*).

## (b) `afbc_probe`, *observed (vkms VM, 2026-12-14)*

| # | arguments | exit | key output |
|---|---|---|---|
| 9 | `layout 64 64 afbc-16x16-sparse` | 2 | usage text only (see tool note below) |
| 10 | `D --test-only-only --preset one-cluster` | 2 | `VERDICT afbc_probe: FAIL preset one-cluster: no Cluster plane (none lists an Arm AFBC modifier) on the CRTC` |
| 11 | `D --hold-ms 200 --preset two-clusters` | 2 | `VERDICT afbc_probe: FAIL preset two-clusters: 0 Cluster plane(s) on the CRTC, two-clusters needs 2` |
| 12 | `D --test-only-only --preset five-planes` | 0 | `PRESET five-planes planes=31,34,37,40,43`, five linear `ADDFB2 ... ok`, `TEST_ONLY ok`, `DMESG source=kmsg`, `DMESG-NEW phase=test-only count=0 matched=0`, `QUIRK-WARN no phase=test-only`, `VERDICT afbc_probe: DONE` |
| 13 | `D --test-only-only --layer plane=34,format=XR24,modifier=afbc-16x16-sparse,src=64x64,dst=0,0,64x64` | 2 | `VERDICT afbc_probe: FAIL usage: plane 34 does not list XR24 with modifier 0x0800000000000041 (afbc-16x16-sparse) in IN_FORMATS` |
| 14 | same, commit mode (`--hold-ms 200`, no `--test-only-only`) | 2 | same message; nothing committed |
| 15 | `... modifier=linear` on plane 34 | 0 | `TEST_ONLY ok`, `QUIRK-WARN no`, `DONE` |
| 16 | `... plane=58 ... modifier=linear` (cursor) | 2 | `FAIL usage: plane 58 is a cursor plane` |

Reading, all *observed (vkms VM, 2026-12-14)*:

- As expected, with no AFBC modifier on any plane the tool exits cleanly with a
  clear message and no panic or hang: "no Cluster plane (none lists an Arm AFBC
  modifier)" for the Cluster presets and "plane 34 does not list XR24 with
  modifier 0x0800000000000041 ... in IN_FORMATS" for an explicit AFBC layer,
  both at exit 2 in TEST_ONLY and in commit mode, before any ADDFB2.
- The `five-planes` preset fell back to five **linear** layers (primary plus
  four overlays) and vkms accepted the TEST_ONLY; that is a linear 5-plane
  request on a virtual device, not an AFBC request, and not a 5-plane
  observation for any SoC.
- The dmesg read worked in the VM (`DMESG source=kmsg`, running as root in the
  guest): count 0, `QUIRK-WARN no`. Since vkms has no Cluster AFBC code path,
  this only shows the reader runs, not that the quirk warning is detected
  (*not measured*).
- Real AFBC encoding, the ADDFB2 with `DRM_MODE_FB_MODIFIERS`, an AFBC commit,
  and the quirk warning were **not exercised**: vkms lists no AFBC modifier
  (*not measured*, board session).

## Tool findings (not fixed: `crates/composition-drm` was not edited)

1. `afbc_probe layout WIDTH HEIGHT MODIFIER` accepts only a numeric modifier
   (`parse_u64`, read from source, `afbc_probe.rs` `layout_command`), while the
   usage text and the `--layer` doc say "MODIFIER" and the `--layer` form takes
   names such as `afbc-16x16-sparse`. Given a name it prints the usage text
   with exit 2 and no hint that the name was the problem (row 9,
   *observed (vkms VM, 2026-12-14)*). A hex value (`0x0800000000000041`) was not tried in
   this run. Suggestion: accept names there too, or print the reason.
2. `plane_commit` prints `VERDICT plane_commit: DONE` and exits 0 when
   TEST_ONLY and COMMIT both fail with `ERANGE` (row 6). That matches its
   stated design (the refusal is the measurement) but a session script must
   read `TEST_ONLY`/`COMMIT` lines, not the exit code.

## Not measured

AFBC on any plane; Cluster AFBC quirk warning; two Clusters; AFBC 5-plane;
cursor scaling or position on any real VOP2; EXPECT geometry for a cursor
layer; any picture; the machine's own kernel (not readable); KVM speed.

## For the follow-up (outside this item)

`scripts/vkms-vm-test.sh` could carry rows 1, 3, 6 and 10 as fixed commands
(plane ids are deterministic on this kernel: cursor 58, primary 31, but they
should be read from `props` rather than hard-coded). This needs the examples
`plane_commit` and `afbc_probe` built and copied like `probe`, `props` and
`kms_sweep` are.
