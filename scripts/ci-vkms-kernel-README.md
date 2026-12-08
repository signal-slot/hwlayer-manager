# ci-vkms-kernel

Prepares the kernel image and module tree that `scripts/vkms-vm-test.sh`
boots in QEMU, from a pinned Ubuntu 24.04 (noble) generic kernel. POSIX `sh`.
It needs no root. It loads no module and touches nothing outside its work
directory: not the host's `/boot`, `/lib/modules`, udev or DRM.

vkms is a virtual device. A vkms result obtained with this kernel is a
virtual-device result and never a hardware result: it says nothing about any
SoC's planes, scanout or timing.

```
scripts/ci-vkms-kernel.sh [DIR]       # prepare; prints VKMS_KERNEL= / VKMS_MODULES=
scripts/ci-vkms-kernel.sh --print-pin # show the pinned version, URLs and sha256s
sh scripts/ci-vkms-kernel.test.sh     # offline self-test
```

In CI the two output lines go into the job environment, and then
`sh scripts/vkms-vm-test.sh` runs:

```
scripts/ci-vkms-kernel.sh "$RUNNER_TEMP/vkms-kernel" >> "$GITHUB_ENV"
```

## Pinned kernel

Ubuntu noble, source package `linux` 6.8.0-149.149, kernel
`6.8.0-149-generic`, amd64. The pin is in `builtin_pins()` at the top of the
script. Three .debs are pinned:

| Package | Why |
|---|---|
| `linux-image-unsigned-6.8.0-149-generic` | `/boot/vmlinuz-6.8.0-149-generic` as a plain readable bzImage, so no sudo is needed |
| `linux-modules-6.8.0-149-generic` | base module set, `modules.builtin` |
| `linux-modules-extra-6.8.0-149-generic` | the rest of the modules; vkms.ko may be in this one or in `linux-modules` |

All three are in `pool/main/l/linux/`. Running
`scripts/ci-vkms-kernel.sh --print-pin` prints the exact URLs and sha256s.

## What it does

1. **Fetch** the three .debs into `DIR/debs`. The source is, in order:
   `CI_VKMS_DEB_DIR` (offline mode, never downloads); .debs already in
   `DIR/debs` that match the pin (a cache); `$CI_VKMS_MIRROR/<pool path>`;
   then `$CI_VKMS_FALLBACK/<file name>`.
2. **Verify** every .deb with `sha256sum -c` against the pinned sums. On any
   mismatch the script stops (exit 1) before anything is extracted. A
   mismatching download is deleted so a cached directory recovers on the next
   run. Files in `CI_VKMS_DEB_DIR` are never deleted.
3. **Extract** into `DIR/root` with `ar x`, then unpack `data.tar.zst`,
   `.xz` or `.gz` (whichever the .deb has) with `tar`. dpkg is not used, so
   no root and no dpkg are needed. If the package is usr-merged,
   `usr/lib/modules/<ver>` is moved to `lib/modules/<ver>`.
4. **Normalise** the modules. Every `*.ko.zst`, `*.ko.xz` and `*.ko.gz` is
   decompressed in place to `*.ko`, because `vkms-vm-test.sh` loads only plain
   `.ko` files. Then `depmod -b DIR/root <ver>` regenerates `modules.dep`, so
   its entries name `.ko` paths. Without `depmod`, the packaged
   `modules.dep` (if there is one) is rewritten with `sed` to the `.ko` names,
   and the stale `modules.*.bin` indexes are removed so nothing points at a
   compressed file. Ubuntu's module packages carry no `modules.dep` (their
   postinst runs depmod), so for the real pin `depmod` is required in practice.
   The script then checks that:
   - `vkms.ko` is present (it fails otherwise);
   - `modules.dep` lists no compressed module;
   - every module on vkms's `modules.dep` line exists;
   - every name in vkms's `modinfo depends=` is either on that line or listed
     in `modules.builtin`. In the Ubuntu generic kernel, drm and
     drm_kms_helper are expected to be built in, so vkms's line can be short
     or empty.
5. **Publish** `DIR/bzImage`, a plain readable copy of `boot/vmlinuz-<ver>`,
   and move the module tree to `DIR/modules/<ver>`. `DIR/root` is then
   removed. The module directory keeps the kernel version as its name, which
   `vkms-vm-test.sh` compares with the version in the image header.
   The script prints exactly two lines on stdout. All progress goes to stderr.

   ```
   VKMS_KERNEL=<DIR>/bzImage
   VKMS_MODULES=<DIR>/modules/<ver>
   ```

   When `GITHUB_ENV` is set, the same two lines are also appended to it.
   If the caller also redirects stdout into `$GITHUB_ENV`, the lines appear
   twice with identical values, which is harmless.

Exit status: 0 on success; 1 on a download, checksum or verification failure;
2 on a usage error or a missing tool.

## Work directory

The work directory is taken from, in order: the first argument,
`$CI_VKMS_DIR`, `$RUNNER_TEMP/ci-vkms`, and `$TMPDIR/ci-vkms`. If none of
these is available the script fails with exit 2. A directory below `/tmp` or
`/var/tmp` is refused. `DIR/root`, `DIR/bzImage` and `DIR/modules` are
removed at the start of every run, so a failed run never leaves an older
result behind. `DIR/debs` is kept, so `DIR` can be cached between CI runs.

## Environment

| Variable | Default | Meaning |
|---|---|---|
| `CI_VKMS_DIR` | (unset) | work directory when none is given as an argument |
| `CI_VKMS_DEB_DIR` | (unset) | offline mode: directory holding the pinned .debs by their file names; nothing is downloaded |
| `CI_VKMS_MIRROR` | `http://archive.ubuntu.com/ubuntu` | archive base; the pinned pool path is appended |
| `CI_VKMS_FALLBACK` | `https://launchpad.net/ubuntu/+archive/primary/+files` | tried after the mirror with the file name appended; set it empty to disable |
| `CI_VKMS_PIN_FILE` | (unset) | test only: a file in the pin format that replaces the built-in pin; a warning is printed |
| `GITHUB_ENV` | (set by Actions) | when set, the two output lines are appended to it |

Tools: `sha256sum`, `depmod` (see step 4), `find`, `ar`, `tar`, `curl` or
`wget` (not in offline mode), and `zstd`/`xz`/`gzip` when the packages
contain such files. `modinfo` is optional; without it the `depends=` check is
skipped with a warning.

## Offline mode

When `CI_VKMS_DEB_DIR` points at a directory with the three pinned .debs,
nothing is downloaded. The files are copied into `DIR/debs` and checked
against the same pinned sha256s as a download. The local rehearsal and the
self-test use this mode, for example:

```
CI_VKMS_DEB_DIR=$TMPDIR/debs scripts/ci-vkms-kernel.sh "$TMPDIR/ci-vkms"
```

## Bumping the pin

The sha256s come from the `SHA256:` fields of the archive's Packages index
for noble-updates, main, amd64:

```
curl -fsSL http://archive.ubuntu.com/ubuntu/dists/noble-updates/main/binary-amd64/Packages.xz |
  xz -dc | awk -v RS= '/^Package: linux-(image-unsigned|modules|modules-extra)-6\.8\.0-NNN-generic\n/' |
  grep -E '^(Package|Version|Filename|SHA256):'
```

`Filename:` gives the pool path. The same values appear on the
packages.ubuntu.com download pages, for example
`https://packages.ubuntu.com/noble-updates/amd64/linux-modules-6.8.0-NNN-generic/download`.
For the current pin they were taken from those pages. Edit the `kernel` line
and the three `deb` lines in `builtin_pins()`, run
`sh scripts/ci-vkms-kernel.test.sh`, then run the script once online.

Old kernel point releases are superseded and eventually removed from the
main archive mirror's pool. A pinned URL on archive.ubuntu.com therefore
stops working some time after a newer kernel is published. The script then
falls back to Launchpad's primary-archive file links
(`https://launchpad.net/ubuntu/+archive/primary/+files/<file>`), which keep
superseded versions. Whatever the source, the sha256 pin is what makes the
download trustworthy. Bump the pin when both sources fail or the kernel is
too old.

## Self-test

`sh scripts/ci-vkms-kernel.test.sh` runs offline. It builds three tiny fake
.debs with `ar` and `tar` (data.tar.zst, or data.tar.xz without zstd) in a `mktemp -d` directory under
`$TMPDIR`, and removes that directory on exit. The fake modules are small ELF
objects compiled with `cc`, so `depmod` and `modinfo` can read their symbols
and `.modinfo` sections. `vkms.ko` uses a symbol exported by a zstd-compressed
`fake_helper.ko` and declares `depends=fake_helper,drm`, with drm listed in
`modules.builtin`. The test checks that:

- a good run writes `DIR/bzImage` as a readable regular file and
  `DIR/modules/<ver>` with only plain `.ko` files and a `modules.dep` with
  `.ko` paths and the vkms dependency, removes `DIR/root`, prints the two
  `VKMS_*` lines and appends them to `GITHUB_ENV`;
- a second run over the same directory gives the same result;
- a tampered .deb fails the sha256 check (exit 1) and the `FAILED` line names
  the file; nothing is extracted, nothing is printed, and the earlier result
  in the same directory is gone;
- a module set without `vkms.ko` fails;
- having no work directory fails with exit 2;
- `--print-pin` prints the kernel, the three debs and their sha256s;
- with `depmod` left off `PATH`, a packaged `modules.dep` with compressed
  paths is rewritten to `.ko` names and the `modules.*.bin` index is removed.

When `cc`, `depmod`, `modinfo`, `ar`, `tar`, `xz`, `gzip` or `sha256sum` is
missing, the test prints `SKIP` and exits 0.

`zstd` is optional. Without it the test still runs every case that does not
need it: the fixture `data.tar` is built with `xz` (`data.tar.xz`), `vkms.ko`
and `fake_helper.ko` are compressed with `gzip` (`.ko.gz`) and `other.ko`
with `xz` as before. The sha256 tamper check, the `.ko.xz`/`.ko.gz`
decompression, the absence of any compressed `.ko` afterwards and the
`modules.dep` rewrite are therefore really checked. The test prints one line
`SKIP zst subcases: zstd not installed` for the `.ko.zst` and `data.tar.zst`
parts, and ends with `all passed` only if the remaining cases pass. With
`zstd` present the full behaviour is unchanged.
