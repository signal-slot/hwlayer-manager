# STM32MP257 OpenSTLinux: display-related kernel config, read from source

Date of reading: 2026-11-29. **No board was touched and nothing here is a board measurement.** Every row is tagged **read from source** (stated by a config file or recipe named below) or **inferred** (a conclusion drawn from it, or from generic kernel knowledge not read here). Whether the board's running image has these options is **not measured**: nobody read `/proc/config.gz` or `lsmod` on it for this note.

## Pinned sources and the files read

| Item | Value | Tag |
| --- | --- | --- |
| Kernel tree | `STMicroelectronics/linux`, branch `v6.6-stm32mp`, tag `v6.6-stm32mp-r3.1`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (`git ls-remote` on 2026-11-29 shows the tag and the branch tip at that commit). Same commit as the other STM32MP257 LTDC source notes. | read from source |
| Recipe layer | `STMicroelectronics/meta-st-stm32mp`, tag `openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10` (<https://github.com/STMicroelectronics/meta-st-stm32mp/tree/openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10/recipes-kernel/linux>) | read from source |
| Recipe facts | `linux-stm32mp_6.6.bb`: `LINUX_VERSION = "6.6"`, `LINUX_SUBVERSION = ".129"`, `LINUX_RELEASE = "r3.1"`, `ARCHIVER_ST_REVISION = "v6.6-stm32mp-r3.1"`, default source is the kernel.org 6.6.129 tarball plus the patch `0001-v6.6-stm32mp-r3.1.patch`; the `devupstream` variant pins `SRCREV` `548f960c…`. `KERNEL_DEFCONFIG = "defconfig"` and, for aarch64, the in-tree `fragment-01` and `fragment-02` are merged onto it. 6.6.129 is the kernel version recorded for the board, so this release is the matching one. | read from source |
| File 1 | `arch/arm64/configs/defconfig` at `548f960c…` (<https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/arch/arm64/configs/defconfig>) | read from source |
| File 2 | `arch/arm64/configs/fragment-01-defconfig-cleanup.config` at `548f960c…` (same directory) | read from source |
| File 3 | `arch/arm64/configs/fragment-02-defconfig-addons.config` at `548f960c…` (same directory) | read from source |
| File 4 | `recipes-kernel/linux/linux-stm32mp/6.6/fragment-04-modules.config` in the recipe-layer tag above | read from source |
| File 5 | `recipes-kernel/linux/linux-stm32mp.inc` (the `blacklist.conf` for `etnaviv` and `galcore`) and `linux-stm32mp_6.6.bb` in the same tag | read from source |
| Directory listing | `arch/arm64/configs` at `548f960c…` holds `defconfig`, `fragment-01-defconfig-cleanup.config`, `fragment-02-defconfig-addons.config`, `virt.config`. No `stm32*` defconfig exists. | read from source |
| **Not read** | `fragment-03-systemd.config`, the optional signature, nosmp and EFI fragments, `virt.config`, `linux-stm32mp-archiver.inc`, the r3.1 patch file, every Kconfig and Makefile (so no `depends on` / `select` line), and the OpenSTLinux **addons** layer that builds the out-of-tree GPU driver. | not measured |

How the files were read: through a web-fetch helper (the shell could not download), which returns text without line numbers. So there are **no line numbers** below; each row quotes the config line and names its file. The merged order is defconfig, then fragment-01, then fragment-02, then (recipe level) fragment-04. The merge step itself (`merge_config.sh`) was not read; "later file wins" is **inferred**.

## The options

| Option | Where and value | Tag | Meaning for this project |
| --- | --- | --- | --- |
| `CONFIG_DRM` | `defconfig`: `CONFIG_DRM=m`. `fragment-02`: `CONFIG_DRM=y`. | read from source | Merged result is `y` (built in) **inferred** from later-wins. Either way the `/dev/dri/card*` nodes and the atomic API the DRM backend uses are available. |
| `CONFIG_DRM_STM` | `fragment-02`: `CONFIG_DRM_STM=m`. Absent from `defconfig`. | read from source | The LTDC driver (`ltdc.c`) is a **module**. It must be loaded before `/dev/dri/card*` has the planes. Whether it is loaded on the board's image is not measured (the earlier sessions saw it running; that is an observation recorded elsewhere, not shown by these files). |
| `CONFIG_DRM_STM_DSI` | `fragment-02`: `CONFIG_DRM_STM_DSI=m`. | read from source | The DSI host driver is a module. The DK's ADV7535 HDMI bridge sits behind DSI, so the HDMI output needs it. Together with `DRM_DW_MIPI_DSI=m` below. |
| `CONFIG_DRM_DW_MIPI_DSI` | `fragment-02`: `CONFIG_DRM_DW_MIPI_DSI=m`. | read from source | The Synopsys DSI helper the ST DSI driver builds on (that dependency is **inferred**; Kconfig not read). |
| LVDS driver | `fragment-02`: `CONFIG_DRM_STM_LVDS=m`. | read from source | The MP25 LVDS bridge driver is a module. LVDS is not the DK's HDMI route; it matters only for the WP5-07 two-output question. `DRM_PANEL_LVDS=m` and `DRM_PANEL_SIMPLE=m` are in `defconfig`, so an LVDS panel can be bound. |
| `CONFIG_DRM_I2C_ADV7511` | `defconfig`: `CONFIG_DRM_I2C_ADV7511=m` and `CONFIG_DRM_I2C_ADV7511_AUDIO=y`. Not in any fragment, none turns it off. | read from source | The ADV7535 driver is a module in the stock config. The HDMI connector appears only after it binds, so a harness `conn_names` lookup for `HDMI-A-1` depends on this module being loaded (**inferred**). |
| `CONFIG_DEBUG_FS` | `defconfig`: `CONFIG_DEBUG_FS=y`. No fragment unsets it. (`fragment-02` has `DYNAMIC_DEBUG=y` and `GENERIC_IRQ_DEBUGFS=y`.) | read from source | debugfs is compiled in, so `/sys/kernel/debug/dri/*` can exist once debugfs is mounted at runtime (the mount is a userspace matter, not read). This is the precondition for CRC readback. |
| CRC debugfs support | **No separate Kconfig symbol was found in these files.** `CONFIG_CRYPTO_DEV_STM32_CRC=m` (`fragment-02`) and `CRYPTO_CRCT10DIF_ARM64_CE=m` (`defconfig`) are unrelated hardware or crypto CRC drivers. | read from source | The per-CRTC `crc/control` and `crc/data` files come from the DRM core, which (from general kernel knowledge, `drm_debugfs_crc.c` not re-read here) is built when `DEBUG_FS` is on: **inferred**. Whether the LTDC driver supplies a CRC source is a driver question, covered in [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md). The config alone gives no more than "debugfs is present". |
| GPU driver (in-tree) | `defconfig`: `CONFIG_DRM_ETNAVIV=m`. Not in a fragment. | read from source | The in-tree etnaviv module is built. `linux-stm32mp.inc` writes `blacklist etnaviv` when `MACHINE_FEATURES` has `gpu`, and `blacklist etnaviv` plus `blacklist galcore` when it has `nogpu`. So on a `gpu` image etnaviv is built but kept from loading. |
| GPU driver (ST) | `defconfig` and both fragments contain **no** `GCNANO`, `VIVANTE` or `galcore` option. The blacklist file names `galcore`. | read from source | The vendor GPU driver is not built from this tree's configs. A `galcore` module exists only through another layer (**inferred**: the addons layer, not read). For dma-buf export from the GPU see the modifier and GPU notes of the plan; this file does not decide them. |
| `CONFIG_DRM_FBDEV_EMULATION` | `fragment-01`: `# CONFIG_DRM_FBDEV_EMULATION is not set`. `fragment-04` carries it only as comments (`#CONFIG_DRM_FBDEV_EMULATION=y`, `#CONFIG_DRM_FBDEV_OVERALLOC=200`) "for QT usage when there is no GPU". `FRAMEBUFFER_CONSOLE` is also unset. | read from source | No fbdev emulation, so no fbcon holds the CRTC; a DRM master (Weston, the harness) is the only user. Nothing for the harness to evict besides Weston. |
| `CONFIG_DRM_SIMPLEDRM` | `fragment-02`: `CONFIG_DRM_SIMPLEDRM=y`. | read from source | A firmware-framebuffer DRM driver is built in. If the bootloader hands one over, a second `card*` could exist until `drm_stm` takes over (**inferred**). The harness should pick the card by driver name, not index. |
| CMA | `defconfig`: `CONFIG_CMA_SIZE_MBYTES=32`. No plain `CONFIG_CMA=` line seen. | read from source | Default CMA is 32 MiB in this config (device tree may override, not read). Large dumb buffers for many layers must fit. Relevant to the harness buffer sizes (**inferred**). |
| `CONFIG_DRM_DISPLAY_*` | Not present in any file read. | read from source | These helper symbols are normally selected by drivers, so their absence from the configs is expected (**inferred**); it does not show they are off. |

## What it implies, in short

| Need | Implication | Tag |
| --- | --- | --- |
| CRC readback | `DEBUG_FS=y` is the only config prerequisite visible here. The CRC files also need the LTDC driver to implement a CRC source and the debugfs mount; neither comes from the config files. Treat CRC as "possible, to be probed" until the board shows the files. | inferred |
| `modetest` | `modetest` (libdrm) needs only DRM and a loaded `drm_stm`; nothing in the config blocks it. Its connector list needs `drm_stm_dsi` and `adv7511` loaded for HDMI. | inferred |
| Harness | Plane and connector discovery already assumes a bound driver. Because `DRM_STM`, `DRM_STM_DSI`, `DRM_STM_LVDS`, `ADV7511` and `ETNAVIV` are all modules, a module that failed to load shows up as a missing plane or connector, not a missing option. A harness pre-check of `lsmod` (read-only) is a cheap addition. `SIMPLEDRM=y` argues for selecting the card by driver. | inferred |
| Board match | Whether the running image used this recipe tag, these fragments, or a different release is **not measured**. A later read-only probe could compare `/proc/config.gz` (if `IKCONFIG_PROC` is on, not read here) and `lsmod` against the table. | not measured |
