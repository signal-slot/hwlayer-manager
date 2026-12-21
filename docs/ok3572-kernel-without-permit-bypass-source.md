# OK3572-C: what a kernel without `CONFIG_DRM_IGNORE_IOTCL_PERMIT` would take (planning note)

Planning note only, written 2026-12-20. It proposes no board change, builds and boots no kernel, and
touches no board. Portability evidence only; it counts toward no milestone (not M1, M2 or M3).

Why: `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md` saw WP5-07
coexistence only through this option; its "What remains" lists a kernel without it as **not measured**.

Tags: **read from source** (a file at the pinned commit), **observed <date>** (an existing dated record,
named), **inferred**, **not measured**.

## 0. Source pin

- Tree: Rockchip vendor kernel `rockchip-linux/kernel`, branch `develop-6.12`, commit
  `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` (<https://github.com/rockchip-linux/kernel/tree/470f9dccbdc42e7b8a824d0a5c5640a10e9457d2>),
  the pin the other RK3572 source notes use (`rk3572-vop2-atomic-check-source.md` §1). Fetched sparse
  (blobless, depth 1, no-cone sparse checkout of `arch/arm64/configs`, `drivers/gpu/drm/{Kconfig,drm_ioctl.c,drm_lease.c}`) into the dependency cache.
  The tip's Makefile says 6.12.69; the board runs 6.12.58 (observed 2026-12-20, preflight), so the pin is newer.
- The Forlinx tree (`OK3572-linux-source`, `kernel-6.12`) is a packaged SDK tarball, not a public git tree
  as far as that earlier note found (`rk3572-vop2-atomic-check-source.md` §1); **not fetched**. Whether it
  equals the pin in the files below: **not measured**. The SoC has an `arch/arm64/configs/rk3572.config`
  fragment at the pin (read from source).

## (a) Where the option is set, and who relies on it

| # | Fact | Tag |
|---|---|---|
| 1 | `drivers/gpu/drm/Kconfig:47-49`: `config DRM_IGNORE_IOTCL_PERMIT`, `bool "Ignore drm ioctl permission"`, `depends on DRM && NO_GKI`. No `default`, no `help` text. (The option name has the typo "IOTCL".) | read from source |
| 2 | `arch/arm64/configs/rockchip_linux_defconfig:366` sets `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y`; so do `rockchip_electric_defconfig:336` and `rk3562_linux_dictpen_defconfig:191`. | read from source |
| 3 | `rk3572.config` (SoC fragment, begins with the Mali Valhall options), `rk3576.config` and the other `rk35xx*.config` fragments do **not** mention the option (grep over `arch/arm64/configs`). So it comes from the base defconfig `rockchip_linux_defconfig`, to which the fragments are merged (the merge step itself is inferred from the Rockchip SDK convention; **not measured** here). | read from source (grep), inferred (merge) |
| 4 | Which defconfig Forlinx builds the board kernel from: **not measured**. The board's `/proc/config.gz` has `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y`, `CONFIG_DRM=y`, `CONFIG_DRM_ROCKCHIP=y`. | observed 2026-12-20 (`3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md`, kernel table); the defconfig match is inferred |
| 5 | Effect, `drivers/gpu/drm/drm_ioctl.c:543-565` (`drm_ioctl_permit`): the whole body is inside `#ifndef CONFIG_DRM_IGNORE_IOTCL_PERMIT`. With the option **on**, the function returns 0 for every ioctl. With it **off** it applies the four upstream checks: `DRM_ROOT_ONLY` needs `CAP_SYS_ADMIN`; `DRM_AUTH` needs an authenticated or render client; `DRM_MASTER` needs the current master (or a control client); a render-node client may only call `DRM_RENDER_ALLOW` ioctls. | read from source |
| 6 | So the option removes root, auth, master and render-node checks for all DRM ioctls, not just lease creation. `drm_lease.c` at the pin contains no vendor-specific bypass of its own in the lines that matter for the master check (the check is the table flag in `drm_ioctl.c`; `DRM_IOCTL_MODE_CREATE_LEASE` carries `DRM_MASTER` upstream, inferred from upstream, table row not re-read here). | read from source (drm_lease.c), inferred (table flag) |
| 7 | Does any Rockchip userspace rely on it? Candidates are the vendor Weston (14.0.2 on the image, links libdrm, libmali, librga, observed 2026-12-20 preflight), the Mali Valhall userspace and RGA. The public tree shows what the kernel skips, not what userspace calls. The Mali kernel driver option is in `rk3572.config` and has its own node (not a DRM ioctl path, inferred). The vendor Weston opens `/dev/dri/card0` itself as master (observed 2026-12-20 preflight), so it would pass the master check; whether any of its ioctls would be refused on a stricter kernel, and whether `librga` or `libmali` use DRM ioctls that need AUTH/ROOT_ONLY from a non-root or non-master process: **not measured**. | observed 2026-12-20 (Weston is master, links); the reliance question is **not measured** |

## (b) What turning it off would break: the vendor's reason

- Kconfig help: **none** (row 1). The only vendor statement is the option title "Ignore drm ioctl permission". Read from source.
- Commit message: **not read**. The sparse clone is depth 1 and the pin's own commit is unrelated (a VOP2 CGC fix).
  A `--deepen=20000` attempt timed out, and the GitHub history page of `drm_ioctl.c` shows no commit mentioning
  the option (the file's listed history is older upstream/Android merges; a vendor-only change would arrive
  via a merge or a Kconfig-side commit). Hence the vendor's reason is **not measured**.
- What is likely, **inferred** from the code in row 5 and the `NO_GKI` dependency: the option exists so that
  vendor userspace (Android-style multi-process display stacks, root daemons, render clients calling
  modeset-class ioctls) keeps working without master/auth handshakes. It is not stated anywhere read.
- What would break on a stricter kernel (inferred, not tried): any non-master process that today does a
  modeset, `drmModeCreateLease` or other `DRM_MASTER` ioctl. Concretely, the 2026-12-20 non-master lease
  and non-master modeset cases (`3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md`, Cause rows, "inferred") would
  return `EACCES`/`EPERM`. That is the point of the later WP5-07 run: a real lease client (drm-lease-manager as
  master, the compositor on a lease fd) is meant to work **without** the bypass (inferred from upstream lease semantics).
  Anything on the image that relied on the bypass would show up the same way (not measured).

## (c) Rebuild and boot on this board

| # | Fact | Tag |
|---|---|---|
| 1 | Image: Buildroot 2025.02.7, SysV, Linux 6.12.58 `#1 SMP Wed Jun 3 17:53:48 CST 2026`, aarch64, no systemd. | observed 2026-12-20 (preflight) |
| 2 | Kernel image location: the eMMC partition named `boot` holds a kernel image with the same build string as the running kernel (read read-only with `grep -a -c`, nothing mounted or written). | observed (OK3572-C, 2026-12-14, `rk3572-vop2-afbc-cursor-2026-12-14.md`); "holds the running kernel" inferred there from the matching string |
| 3 | `/proc/cmdline` is stable across the session and names a console UART (line not stored). | observed (OK3572-C, 2026-12-14) |
| 4 | Boot chain on Rockchip (loader, U-Boot, `boot` partition with kernel and device tree, often a `resource.img`/FIT/`boot.img` container) is the general RK35xx layout. The exact container format, partition table, U-Boot version, U-Boot environment and whether Forlinx enables distro boot, are **not measured** on this board; the notes `3ec4792b:docs/liftoff-ok3572-c-weston-boot-notes.md` cover only the init/Weston start (SysV `S49weston`), not the boot loader. | inferred (general layout); not measured (board) |
| 5 | A rebuild would involve: the Forlinx SDK (tarball; kernel tree, toolchain, packaging scripts; **not fetched**) or the public tree at a pin as an approximation; the base defconfig plus `rk3572.config`; clearing `CONFIG_DRM_IGNORE_IOTCL_PERMIT` (it has no dependents in Kconfig at the pin as far as read; `depends on DRM && NO_GKI` only); building `Image` and the device tree for the board; matching modules and the Mali (`CONFIG_MALI_VALHALL`) driver to that kernel, since the factory userspace Mali blob is tied to the vendor driver version (inferred). The factory kernel config being available as `/proc/config.gz` (observed 2026-12-20) gives the exact starting config. | inferred |
| 6 | Try without writing flash: a U-Boot one-shot boot (load kernel, dtb and, if needed, ramdisk or a rootfs over the network or from a USB/SD device into RAM, then `booti`) leaves the eMMC unchanged. Standard U-Boot has `tftp`/`load`/`booti` and `bootargs`; RK35xx U-Boot is a U-Boot fork and normally keeps them (inferred, not read from Rockchip's U-Boot source and **not measured** on this board). Rockchip's maskrom/`rkdeveloptool` path can also load a loader into RAM over USB, but needs the board in maskrom mode and is not documented here. A one-shot boot needs the serial console to reach the U-Boot prompt (the farm lists a console for this board; whether it can interrupt autoboot is **not measured**). Rootfs: the stock kernel's cmdline root device would be reused, or a RAM/USB root passed in `bootargs`; the in-tree `boot` partition would not be touched. | inferred; not measured |
| 7 | Without U-Boot access, the fallback is to write the `boot` partition, which is a flash write and outside what this note proposes. A restore needs a saved copy of the original partition (not measured: none exists in the records). | inferred |

## (d) Risks and what is not measured

- Kernel tree: the Forlinx tree was not fetched; the pin is 6.12.69 against the board's 6.12.58, so a build from the
  pin is not the factory kernel (not measured whether the two differ in display, Mali or device-tree files).
- Vendor reason for the option: not read (no help text, commit message not obtained).
- Whether the vendor Weston, `libmali`, `librga` or other image components need the bypass: not measured.
  Likely first symptom on a stricter kernel is an `EACCES`/`EPERM` from a non-root or non-master ioctl (inferred).
- Boot loader: U-Boot version, console access, one-shot boot, environment and recovery path: not measured.
  A wrong kernel or device tree could leave the board unbootable until recovered by USB/maskrom (inferred).
- Mali userspace/kernel pairing and the device tree (DSI panel timing, HDMI) for a rebuilt kernel: not measured.
- Lease semantics on this kernel without the bypass: not measured; the roadmap step is the first measurement.
- Not done by this note: no kernel built, nothing booted, no board accessed, no file outside this page changed.

## Reproduce the source reads

```
git init <dir> && cd <dir> && git remote add o https://github.com/rockchip-linux/kernel
git fetch --depth 1 --filter=blob:none o 470f9dccbdc42e7b8a824d0a5c5640a10e9457d2
git sparse-checkout set --no-cone 'arch/arm64/configs/*' drivers/gpu/drm/Kconfig drivers/gpu/drm/drm_ioctl.c drivers/gpu/drm/drm_lease.c
git checkout FETCH_HEAD
grep -rn IGNORE_IOTCL_PERMIT .
```
