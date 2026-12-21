# OK3572-C: booting a test kernel once without writing flash (source note)

Source note only, written 2026-12-20. Host only: no board was accessed, no kernel or U-Boot was built, nothing was
booted. Portability evidence only; it counts toward no milestone (not M1, M2 or M3).

Why: [`ok3572-kernel-without-permit-bypass-source.md`](ok3572-kernel-without-permit-bypass-source.md) (c, rows 4 and 6)
leaves open how a kernel without `CONFIG_DRM_IGNORE_IOTCL_PERMIT` could be tried without writing flash. That note is
not edited here.

Tags: **read from source** (file at the pinned commit), **observed <date>** (an existing repository page, named),
**inferred**, **not measured**.

## 0. Source pin

- Tree: Rockchip U-Boot, `rockchip-linux/u-boot`, branch `next-dev`, commit
  `1c535d65b8509f388d09e49fb6961f49fda35a1d` (<https://github.com/rockchip-linux/u-boot/tree/1c535d65b8509f388d09e49fb6961f49fda35a1d>).
- Files fetched singly (blobless fetch, depth 1, `git show <commit>:<path>`): 9 files,
  `include/configs/rockchip-common.h`, `include/configs/rk3576_common.h`, `include/configs/rk3576_common_def.h`
  (grep only), `include/config_distro_bootcmd.h`, `configs/rk3576_defconfig`, `cmd/rockusb.c`, `cmd/fastboot.c`,
  `cmd/booti.c`, `doc/README.rockusb`. File listing of the tree was used to check names.
- **There is no RK3572 file in this tree** (`git ls-tree` for `rk3572` finds nothing, read from source). The nearest
  public SoC is RK3576, used below as a stand-in. That the Forlinx board's U-Boot is built from this tree, from a
  Forlinx SDK copy, and how it differs: **not measured**. Every row below is therefore about the public RK3576 flow;
  its transfer to the OK3572-C is **inferred**.

## 1. Boot flow in the tree (RK3576 stand-in)

| # | Fact | Tag |
|---|---|---|
| 1 | `rockchip-common.h` `BOOT_TARGET_DEVICES` lists, in order: MMC (index 1, "SD first", then index 0, eMMC), MTD, RKNAND, USB, PXE, DHCP. Each exists only if its command is configured. | read from source (`include/configs/rockchip-common.h`, 1c535d65) |
| 2 | Distro boot reads **both** formats from a bootable partition with a recognised filesystem: for each prefix in `boot_prefixes=/ /boot/` it tries `<prefix>extlinux/extlinux.conf` (`sysboot`), then each of `boot_scripts=boot.scr.uimg boot.scr` (`load` + `source`). Partitions come from `part list ... -bootable`, falling back to partition 1. This applies to removable media (SD, USB) and to eMMC alike. | read from source (`include/config_distro_bootcmd.h`, 1c535d65) |
| 3 | `bootcmd_dhcp` loads `boot.scr.uimg` over DHCP/TFTP into `${scriptaddr}` and sources it; `bootcmd_pxe` is the PXE path. | read from source (`include/config_distro_bootcmd.h`) |
| 4 | The Rockchip bootcommand is **not** distro-first. `RKIMG_BOOTCOMMAND` (when no AVB/FIT-signature option is set) runs `boot_android ${devtype} ${devnum}; boot_fit; bootrkp; run distro_bootcmd;`. So distro boot (extlinux, `boot.scr`) is the last fallback, reached only if the Android-style, FIT and `bootrkp` (resource/kernel partition) paths all return. The bodies of `boot_android`, `boot_fit` and `bootrkp` were **not read**. | read from source (`rockchip-common.h`); bodies not measured |
| 5 | `RKIMG_DET_BOOTDEV` chooses the device: SD (`mmc 1`) if `rkimgtest mmc 1` accepts it ("Boot from SDcard"), else `mmc 0`, then MTD, NAND, SPI. A valid SD card therefore takes priority over eMMC for the Rockchip path. `rkimgtest` was not read, so what counts as "accepts" is **not measured**. | read from source (`rockchip-common.h`) |
| 6 | Default RK3576 environment addresses: `scriptaddr=0x40500000`, `kernel_addr_r=0x40400000`, `fdt_addr_r=0x48300000`, `ramdisk_addr_r=0x4a200000`. RK3572 values: **not measured**. | read from source (`rk3576_common_def.h`, grep); RK3572 inferred equal, not measured |
| 7 | `rk3576_defconfig` has `CONFIG_BOOTDELAY=0`. Autoboot is therefore not interruptible by a normal delay; how Rockchip U-Boot lets the console stop it (a key held at power-up, a Ctrl-C poll) is **not read**. | read from source (`configs/rk3576_defconfig`); interruption not measured |
| 8 | The partition table default `PARTS_RKIMG` names `uboot`, `trust`, `misc`, `resource`, `kernel`, `boot`, `recovery`, ... This is a default for the Android-style layout, not the board's table; the OK3572-C has an eMMC partition `boot` holding the kernel string (observed 2026-12-14, `rk3572-vop2-afbc-cursor-2026-12-14.md`). Whether the board uses a `resource.img`/FIT/`boot.img` container is **not measured**. | read from source; board layout not measured |

## 2. Console commands for a one-shot boot

| # | Route | Fact | Tag |
|---|---|---|---|
| 1 | `booti` | `cmd/booti.c` defines `booti` ("boot arm64 Linux Image image from memory"); it takes `[addr [initrd[:size]] [fdt]]` and parses a Linux arm64 `Image` header. `CONFIG_CMD_BOOTI` itself is not in `rk3576_defconfig` (default from Kconfig, **not read**). | read from source (`cmd/booti.c`); config not measured |
| 2 | network | `rk3576_defconfig` has `CONFIG_DM_ETH`, `CONFIG_CMD_TFTPPUT`, `CONFIG_CMD_TFTP_BOOTM`; so a `tftp` load of `Image` and a dtb into `${kernel_addr_r}` and `${fdt_addr_r}`, then `booti ${kernel_addr_r} - ${fdt_addr_r}`, is the standard sequence. Whether the OK3572-C board has a network device in U-Boot, a server reachable from it, and `CONFIG_CMD_NET`/`CMD_DHCP` enabled: **not measured**. | read from source (defconfig lines); sequence inferred from U-Boot convention |
| 3 | removable media | `load mmc 1:<part> ${kernel_addr_r} Image` (or `load usb 0:1 ...`) then `booti`, or place `extlinux/extlinux.conf` or `boot.scr` on the card and let `distro_bootcmd` find it (§1 rows 2, 4, 5). Whether the board has a card slot and whether the SD priority in row 5 applies: **not measured**. | inferred from §1 |
| 4 | `fastboot` | `cmd/fastboot.c`: `fastboot [usb,udp] <controller>` runs a fastboot device; `rk3576_defconfig` sets `CONFIG_FASTBOOT_BUF_ADDR=0x40c00800`, `CONFIG_FASTBOOT_FLASH=y` and an eMMC flash device. The fastboot `boot` command (download a kernel image into the buffer and run it, no flash write) is standard U-Boot; its Rockchip handler was **not read**. A host cable to the board's USB device port is needed. | read from source (`cmd/fastboot.c`, defconfig); `boot` verb inferred; USB wiring not measured |
| 5 | `rockusb` | `cmd/rockusb.c` and `doc/README.rockusb`: `rockusb <controller> <devtype> <dev[:part]>` puts U-Boot into the Rockusb protocol (USB vendor id `0x2207`), used with `rkdeveloptool` to read/write LBAs. It is a flash-write route (`wl`); it has no RAM-boot verb in the document, so it is **not** a one-shot route. | read from source (`doc/README.rockusb`) |
| 6 | maskrom | Loading a loader into RAM over USB in maskrom mode needs the board forced into that mode; no page here records how (no button or jumper access recorded). | not measured |

Rootfs: a test kernel can reuse the factory root device named in the stock command line (the `root=` part), so the
eMMC filesystem is only read, not rewritten by the kernel at boot beyond the usual mount/journal activity (inferred).
The factory `/proc/cmdline` is not stored in the repository because it names the console UART (observed 2026-12-14);
the one-shot `bootargs` would have to be read from the board first (not measured).

## 3. What the console resource allows

- The farm lists a console resource for this board (`ok3572-c-console`) and a power resource (`ok3572-c-kvm-power`); the
  runbooks use them "for recovery only" (`3ec4792b:docs/wp5-coexistence-runbook-ok3572.md` line 84, `wp5-lease-client-runbook-ok3572.md`
  line 64; read from source in the repository). That the console is a serial line reachable over the tailnet, as the
  plan description says: from the task text, **not verified** here. Whether it passes keystrokes (needed to stop
  autoboot or type `tftp`/`booti`), whether it also shows U-Boot output at power-up, baud rate and whether
  the farm allows key input on it: **not measured**. The repository's rule that console and power are for recovery only
  would need a decision before using them for a boot test.
- A power cycle through the power resource is the only reset path recorded; no page records a U-Boot prompt, a
  boot log or an autoboot interruption on this board (searched the OK3572-C pages: none; not measured).

## 4. Restoring the factory kernel by a plain reset

- A one-shot boot that only loads into RAM leaves the eMMC unchanged; the next power-on or reset runs the
  Rockchip bootcommand (§1 row 4) again and boots the stored kernel (inferred from §1 rows 1-5, since nothing was
  written; **not measured**).
- Pitfalls: environment variables set at the prompt are volatile unless `saveenv` is run, and `saveenv` must not be
  run (a flash write; inferred). A card left in the slot could win the boot order (§1 row 5). `fastboot` with
  `CONFIG_FASTBOOT_FLASH=y` can write the eMMC if a `flash` verb is sent: only the `boot` verb is intended.
- If the board hangs with a bad kernel or device tree, a power cycle returns to the stored kernel (inferred); a
  U-Boot that does not boot at all would need maskrom recovery (not measured, no path recorded).
- The Verdin AM62P is not involved; no Torizon rule applies to this note.

## 5. Proposed procedure (not measured; do not run without a plan that grants the console)

1. On the board, read-only: record `/proc/cmdline` (keep it out of the repository), `/proc/config.gz`, the partition
   table and whether a card slot is populated.
2. Build a test kernel `Image` and the device tree outside this note (separate item); keep the factory config except
   `CONFIG_DRM_IGNORE_IOTCL_PERMIT`.
3. Make the power cycle and read the console for the U-Boot banner; find out whether autoboot can be stopped. If it
   cannot, stop here: fall back to a card or network `boot.scr`/extlinux entry, which still writes nothing to the eMMC.
4. At the prompt: `tftp ${kernel_addr_r} Image; tftp ${fdt_addr_r} <dtb>; setenv bootargs <factory cmdline>; booti ${kernel_addr_r} - ${fdt_addr_r}`
   (or `fastboot usb 0` and a host `fastboot boot`). No `saveenv`, no `flash`, no `rockusb`.
5. Run the WP5-07 case, then power-cycle and check over ssh that the factory kernel (`uname -v` ending
   `Wed Jun 3 17:53:48 CST 2026`) and the factory Weston are up.

## 6. Not measured, summary

U-Boot version and origin on the board; autoboot interruption; U-Boot network, USB and card support; the board
console's input permission and wiring; the exact boot container; `boot_android`/`boot_fit`/`bootrkp` behaviour;
whether a one-shot kernel without the bypass works with the factory userspace (Mali, RGA, Weston).

## Reproduce the source reads

```
git init <dir> && cd <dir> && git remote add o https://github.com/rockchip-linux/u-boot
git fetch --depth 1 --filter=blob:none o 1c535d65b8509f388d09e49fb6961f49fda35a1d
git show FETCH_HEAD:include/config_distro_bootcmd.h
git show FETCH_HEAD:include/configs/rockchip-common.h
```
