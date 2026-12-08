# i.MX95: does the U-Boot of the Verdin iMX95 drive the DPU/LVDS, and does it touch the M7?

Date: 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), the question "what state is the
display in when Linux starts, and what may an M7 driver assume?". Source study.
**No board was accessed. Nothing here is observed.** Every finding is tagged
**read from source** (text fetched and seen at a pin in §1) or **inferred**
(my reasoning from it). Questions the sources do not answer are marked **open**
with the reason.

How the text was fetched: HTTPS reads of `raw.githubusercontent.com` and the
GitHub contents API, through a fetch helper that returns extracted text, not
the raw bytes. Quotes are the helper's verbatim excerpts; **line numbers are
estimates** (the helper did not return them) and must be re-checked with `sed -n`
before they are cited. Files marked "truncated" were only partly returned.

Not repeated here, see them for the Linux side and the SM side:
[imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md),
[imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md),
[imx95-display-handover.md](imx95-display-handover.md),
[imx95-m7-rproc-load.md](imx95-m7-rproc-load.md),
[imx95-source-pins.md](imx95-source-pins.md).

## 1. Sources and pins

| Id | Source | Pin | Files read |
|---|---|---|---|
| UP | upstream U-Boot, <https://github.com/u-boot/u-boot> | commit `ece349ade2973e220f524ce59e59711cc919263f` = tag `v2026.07` (annotated tag object `5b7003b7dd0ffb2d98f46edae3d818d9d1adc2bf`; `git ls-remote` of `https://git.toradex.com/u-boot-toradex.git` on 2026-11-29 shows its `master` and tag `v2026.07^{}` at the same commit) | `configs/verdin-imx95_defconfig`, `board/toradex/verdin-imx95/*`, `arch/arm/dts/imx95-verdin*.dts*`, `arch/arm/dts/imx95-u-boot.dtsi`, `drivers/video/{Kconfig,Makefile}`, `drivers/video/imx/{Kconfig,Makefile}`, `arch/arm/mach-imx/{Makefile,imx_bootaux.c}`, `arch/arm/mach-imx/imx9/{Makefile,imx_bootaux.c}`, `doc/board/toradex/verdin-imx95.rst` |
| NX | NXP uboot-imx, <https://github.com/nxp-imx/uboot-imx> | tag `lf-6.6.52-2.2.2`: tag object `02a94526d37da6a44ac2ed2d8017dabca0620eef`, target commit `ce32a3dfd3e47ac0cf339ab35a0baee5857cfbc5` (GitHub API, 2026-11-29). Branch heads on the same day: `lf_v2024.04` = `e3219a5a73445219df605d1492687918d488055c`, `lf_v2025.04` = `99518e6b6f20cb6a2bf19115e355db9f58100af8` | `configs/imx95_19x19_evk_defconfig`, `imx95_15x15_evk_defconfig`, `imx95_19x19_evk_lvds_defconfig`, `imx95_19x19_verdin_defconfig`, `drivers/video/nxp/imx/*` (`imx95_dpu.c`, `imx95-ldb.c`, `imx95-pixel-link.c`, `imx95-pixel-interleaver.c`, `dw_dsi_imx95.c`, `Kconfig`, `Makefile`), `drivers/video/video-uclass.c`, `drivers/core/device-remove.c`, `boot/bootm.c`, `arch/arm/lib/bootm.c`, `board/freescale/imx95_evk/imx95_evk.c`, `include/configs/imx95_evk.h`, `common/splash.c`, `arch/arm/mach-imx/imx9/{Makefile,imx_bootaux.c,scmi/soc.c}` |
| TD | Toradex U-Boot fork, <https://git.toradex.com/u-boot-toradex.git> | **refs only**, `git ls-remote`, 2026-11-29: `toradex_imx_lf_v2024.04` = `b7c747d8c084504a4096f9eeea9191e9acd6c5e2`, `toradex_imx_lf_v2025.04` = `f0bcc0ffe2284a0f241a757215d22e1e0359c832`, `toradex_imx_lf_v2026.04` = `f51b30894e05070e2b948acf42dedd8a165a5da5`, `master` = `ece349ade2973e220f524ce59e59711cc919263f`. No file of this fork was read | none |
| TL | Toradex layer, <https://git.toradex.com/meta-toradex-nxp.git> | refs only, `git ls-remote`, 2026-11-29: branch `scarthgap-7.x.y` = `b0b9f0fd9d3e4854e3d764bcd2b383b337318f3a`. It is a branch head of that day, not the commit of BSP 7.8.0. No file was read | none |

The U-Boot recipe of the layer branch `scarthgap-7.x.y` was read on 2026-11-29 (**read from source**, via `https://git.toradex.com/cgit/meta-toradex-nxp.git/plain/recipes-bsp/u-boot/u-boot-toradex_2024.04.bb?h=scarthgap-7.x.y`; branch head, not proven to be the BSP 7.8.0 commit): `SRC_URI = "git://git.toradex.com/u-boot-toradex.git;protocol=https;branch=${SRCBRANCH}"`, `SRCBRANCH = "toradex_imx_lf_v2024.04"`, `SRCREV = "b7c747d8c084504a4096f9eeea9191e9acd6c5e2"`, `COMPATIBLE_MACHINE = "(colibri-imx8x|apalis-imx8|mx9-generic-bsp)"`. That `SRCREV` equals the fork branch head from `ls-remote` the same day. So the U-Boot is an NXP-`lf_v2024.04`-based Toradex fork, **not** upstream `v2026.07` (§3 then applies only as a lower bound). That the 7.8.0 release used this same `SRCREV` is **inferred**. The fork's defconfig and device trees at that commit were **not read**: on 2026-11-29 a `curl` of `https://git.toradex.com/cgit/u-boot-toradex.git/plain/configs/verdin-imx95_defconfig?id=b7c747d8…` returned the Anubis proof-of-work challenge page for that repository (the layer repository had been served), and the challenge was not bypassed. Whether the defconfig has that name is also unconfirmed. Q1 stays open.

## 2. What could not be read, and why

- **The U-Boot recipe of BSP 7.8.0 (`meta-toradex-nxp`) and the Toradex fork's
  files.** The cgit pages of `git.toradex.com` answered with an "Anubis" bot
  challenge (HTTP 200, body "Access Denied") on 2026-11-29; the GitHub copies
  `toradex/meta-toradex-nxp` and `toradex/u-boot-toradex` answer "Repository not
  found". `git ls-remote` works (refs only); `git clone` and `git fetch` of that
  host were not permitted in this session. So the recipe, its `SRCREV`, its
  defconfig and its device trees stay unread (**open**).
- **Partial read, 2026-11-29 (later):** a plain `curl` of the cgit tree page
  `https://git.toradex.com/cgit/meta-toradex-nxp.git/tree/recipes-bsp/u-boot?h=scarthgap-7.x.y` (branch head; `scarthgap-7.x.y` = `b0b9f0fd9d3e4854e3d764bcd2b383b337318f3a` on git.toradex.com per `docs/imx95-source-pins.md` section 3, read 2026-11-28; the commit that BSP 7.8.0 pins is `e0f9a9c3a84fe7f26538092f272db56c3e4770c1`)
  was served (cgit page, not the challenge). It lists one U-Boot recipe,
  `u-boot-toradex_2024.04.bb`, and a `files` directory (**read from source**,
  branch head only, not the 7.8.0 commit). The version `2024.04` in the name is
  **inferred** to be the U-Boot base, so a Toradex fork branch such as
  `toradex_imx_lf_v2024.04` is the likelier source than upstream `v2026.07`
  (names only). The recipe body (`SRCREV`) was still not read: fetching the
  `plain/` URL was not permitted, so Q1 stays **open**.
- **Which U-Boot the board ran.** Not read from the board (no access), so the
  U-Boot version of the running image is **open** too.
- **The distro boot script** (`boot.scr` of `meta-toradex-bsp-common`), which
  could contain a `bootaux` or overlay line, was not read (**open**).
- `video_link_shut_down()`, `cleanup_before_linux()` and the callers of
  `splash_display()` in the NXP tree were not read (**open**, §4).

## 3. Upstream U-Boot v2026.07, the Verdin iMX95 target (UP)

This is the board Toradex maintains in U-Boot proper (**read from source**:
`board/toradex/verdin-imx95/` and `doc/board/toradex/verdin-imx95.rst` exist at
the pin). That the BSP 7.8.0 image is built from this tree or a descendant of it
is **inferred** from the name only; see Q1.

| Finding | Evidence | Tag |
|---|---|---|
| The defconfig has no `VIDEO`, `DM_VIDEO`, `SPLASH_SCREEN`, `BMP`, `LCD`, `DPU`, `LDB`, `DSI` or `VIDEO_IMX95_*` symbol. The only matches of those words are `CONFIG_DISPLAY_BOARDINFO_LATE=y` and `# CONFIG_DISPLAY_BOARDINFO is not set` (board-info text, unrelated to video) | `configs/verdin-imx95_defconfig`, whole file (4676 characters) | read from source |
| `CONFIG_DEFAULT_DEVICE_TREE="imx95-verdin-wifi-dev"`, `CONFIG_TARGET_VERDIN_IMX95=y`, `CONFIG_ARCH_IMX9=y` | same | read from source |
| Boot: `CONFIG_BOOTCOMMAND="bootflow scan -b"`, `CONFIG_BOOTDELAY=1`, `CONFIG_BOOTSTD_FULL=y`; `CONFIG_PREBOOT` only sets `fdtfile` to `imx95-verdin-${variant}-${fdt_board}.dtb` when it is unset; `CONFIG_OF_LIBFDT_OVERLAY=y` | same | read from source |
| SM and container wiring: `CONFIG_IMX_SM_CPU=y`, `CONFIG_IMX_SM_LMM=y`, `CONFIG_SPL_LOAD_IMX_CONTAINER=y`, `CONFIG_IMX_CONTAINER_CFG="arch/arm/mach-imx/imx9/scmi/container.cfg"`, `CONFIG_CMD_SCMI=y` | same | read from source |
| `CONFIG_CMD_REMOTEPROC=y` and `CONFIG_REMOTEPROC_IMX=y` are set. There is no `CONFIG_IMX_BOOTAUX` or `CONFIG_CMD_BOOTAUX` line | same | read from source |
| `drivers/video/imx/` of the pin holds `ipu*`, `mxc_ipuv3_fb.c`, `lcdif.c`, `ldb.c`; its `Kconfig` has `VIDEO_IPUV3` (`depends on VIDEO && (MX5 || MX6)`), `IMX_LDB` (help text: "i.MX8MP DPI-to-LVDS on-SoC encoder") and `IMX_LCDIF`. There is no `dpu` file and no i.MX95 symbol. `drivers/video/Kconfig` was returned truncated (39880 of 48732 characters); the rest was only summarised as having no IMX95, DPU or LDB entry | `drivers/video/imx/{Kconfig,Makefile}`, `drivers/video/Kconfig`, `drivers/video/Makefile` | read from source (Kconfig tail unverified) |
| So upstream has **no DPU driver** and no i.MX95 LDB or MIPI-DSI host driver, and the Verdin defconfig would not enable one | the four rows above | inferred (absence in the files read; `drivers/video/bridge/` and `lcdif.c` compatible strings were not read) |
| The Verdin DT files carry no display pipeline. `imx95-verdin.dtsi` and `imx95-verdin-dev.dtsi` have no `dpu`, `ldb`, `lvds`, `mipi`, `panel` or `backlight` node; the only DSI words are the comments `/* Verdin I2C_2_DSI */` on `&lpi2c3` and `/* Verdin PWM_3_DSI */` on `&tpm6` (pin and clock setup only; `imx95-verdin-dev.dtsi` sets both to `okay`). `imx95-u-boot.dtsi`'s `bootph` entries cover aips, firmware/scmi, gpio, `mu2`, `osc_24m`, `sram0` and `scmi_buf`, none display. `dts/upstream/src/arm64/freescale/imx95.dtsi` was returned truncated (39858 of 64908 characters, no display node in the part seen) | `arch/arm/dts/imx95-verdin*.dts*`, `imx95-u-boot.dtsi`, `imx95.dtsi` | read from source (`imx95.dtsi` tail unverified) |
| Only `imx95-verdin-wifi-dev` appears in the defconfig and its includes; the non-WiFi and other carrier variants were not read, and `arch/arm/dts/Makefile` at the pin lists no `imx95` line (it was not established how the board DTB is built) | `arch/arm/dts/Makefile` | read from source; build path **open** |

Answer for this tree: **U-Boot proper does not initialise the DPU, the LDB or
the DSI host.** The Verdin defconfig has no video stack and the tree has no
driver for the i.MX95 display blocks (**inferred**). The upstream board doc
describes the boot flow as `SPL ---> ATF (TF-A) ---> U-Boot proper` and has no
word on display, splash, M7 or `bootaux` (**read from source**,
`doc/board/toradex/verdin-imx95.rst`).

What state is the DPU in then? U-Boot does not touch it, so it is in whatever
state System Manager and the boot ROM left it, until the Linux driver probes it.
Whether that is "power domain off, in reset" is **inferred** from SM's job (it
owns domain power, per the SM notes read in the sibling docs); this tree's
`board_init` and SM firmware were not read for a display-domain write, so the
exact reset-state of the DPU registers is **open** (needs the SM boot log or a
register read on the board, neither done here).

## 4. NXP uboot-imx lf-6.6.52-2.2.2, the contrast case (NX)

NXP's tree does drive the display on NXP boards. It matters only as a bound on
what a Toradex U-Boot **could** do if it were based on it (Toradex has
`toradex_imx_lf_v2024.04`, `…2025.04` and `…2026.04` branches, **read from
source** as ref names only; "based on NXP's lf branch" is **inferred** from the
names). Nothing below says the Toradex module image enables it.

| Finding | Evidence | Tag |
|---|---|---|
| Drivers exist: `drivers/video/nxp/imx/` has `imx95_dpu.c` (`nxp,imx95-dpu`), `imx95-ldb.c` (`fsl,imx95-ldb`), `imx95-pixel-link.c`, `imx95-pixel-interleaver.c`, `dw_dsi_imx95.c`, wired in its `Makefile` under `CONFIG_VIDEO_IMX95_DPU`, `_LVDS`, `_PIXEL_LINK`, `_PIXEL_INTERLEAVER`, `_DW_DSI` | `drivers/video/nxp/imx/{Makefile,Kconfig}` | read from source |
| `imx95_19x19_evk_defconfig` enables `VIDEO_IMX95_DPU`, `_DW_DSI`, `_PIXEL_LINK`, `_PIXEL_INTERLEAVER`, `VIDEO`, `VIDEO_LOGO`, `BMP_16/24/32BPP`, `SPLASH_SCREEN`, `SPLASH_SCREEN_ALIGN`, `CMD_BMP`, `DISPLAY`, plus a Raydium DSI panel and an ADV7535 bridge. `CONFIG_DM_VIDEO` is not a line in it. The `…_lvds_defconfig` adds `VIDEO_IMX95_LVDS`, `PHY_IMX8MP_LVDS_PHY`, `BACKLIGHT_GPIO`. Its output is DSI (and LVDS in the `_lvds` variant), on NXP's EVK panels, not the Toradex 10.1-inch LVDS panel | `configs/imx95_19x19_evk_defconfig` (line numbers about 235-251, estimated), `imx95_19x19_evk_lvds_defconfig` | read from source |
| `configs/imx95_19x19_verdin_defconfig` exists with `CONFIG_TARGET_VERDIN_IMX95_19X19=y`, `CONFIG_VIDEO_LT8912B=y` and the same video block. It is an NXP-named target (DT `imx95-19x19-verdin-lt8912b-rm692c9-adv7535`); that it describes the Toradex Verdin iMX95 module on the Mallow carrier is **not shown** | `configs/imx95_19x19_verdin_defconfig` | read from source; applicability to the Toradex module **open** |
| The DPU driver, once probed, leaves the display **running**: probe ends with `imx95_dpu_path_config()` and `imx95_dpu_video_init()`; the latter writes the framebuffer address (`dpu95_fl_set_baseaddress(priv, plat->base)`), enables the clocks, triggers the pixel-engine sync, then `dpu95_fg_enable(priv, true)` (frame generator `FGENABLE`, bit `FGEN`) and waits for primary sync-up | `drivers/video/nxp/imx/imx95_dpu.c` | read from source |
| The driver block is `.flags = DM_FLAG_PRE_RELOC` with a `.remove = imx95_dpu_remove`. `imx95_dpu_remove` disables the frame generator, its clocks and the fetch-layer source buffer. The LDB, pixel-link and DSI drivers have `.remove` handlers that power the block off; none of the five has `DM_FLAG_OS_PREPARE`, `DM_FLAG_ACTIVE_DMA` or any other flag matching `DM_REMOVE_ACTIVE_ALL` | the five driver files | read from source |
| At handover, `announce_and_cleanup()` calls `video_link_shut_down()` (under `CONFIG_VIDEO_LINK`) and `board_quiesce_devices()`, and calls `dm_remove_devices_flags(DM_REMOVE_ACTIVE_ALL …)` only `#ifndef CONFIG_POWER_DOMAIN`. The 19x19 EVK defconfig has `CONFIG_POWER_DOMAIN=y`, so those removals are compiled out. Even if they ran, a driver with no matching flag is skipped by `flags_remove()` in `device-remove.c`. The video uclass has no `pre_remove` hook. The board's `board_quiesce_devices` turns off the HSIO and NETC domains and destroys SPI flash devices, not the display domain | `arch/arm/lib/bootm.c`, `drivers/core/device-remove.c`, `drivers/video/video-uclass.c`, `board/freescale/imx95_evk/imx95_evk.c` | read from source |
| So with that defconfig the DPU is **not stopped** by U-Boot before it starts the kernel, and the framebuffer keeps being scanned out into Linux's early boot, where `imx-drm` takes it over. The "not stopped" part follows from the row above; the continued scan-out is **inferred**: `video_link_shut_down()` and `cleanup_before_linux()` were not read, and nothing was run | rows above | inferred; the two unread functions **open** |
| `board_init()` of the EVK board calls `imx9_scmi_power_domain_enable(IMX95_PD_DISPLAY, false)` (display domain off) and then `power_on_m7("mx95alt")`; the display domain must then be re-enabled before the DPU probe (the probe code read shows no explicit call; DM power-domain handling at probe is the likely mechanism, **inferred**, not read) | `board/freescale/imx95_evk/imx95_evk.c` | read from source; mechanism inferred |
| Splash: `include/configs/imx95_evk.h` sets `splashimage=0xA0000000`; the board file has no `splash` or `video` call. `splash_display()` shows the image only if `splashimage` is set; with `SPLASH_SCREEN=y` the uclass's own logo is suppressed. Who calls `splash_display()` at boot was not read | `include/configs/imx95_evk.h`, `common/splash.c`, `drivers/video/video-uclass.c` | read from source; the automatic call **open** |
| `lf_v2025.04` moved to a new layout: `imx95_evk.h` shrank to memory and watchdog defines (env now from `CONFIG_ENV_SOURCE_FILE="imx95_evk"`, not read), `imx_dcif.c` was added, and the `CONFIG_REMOTEPROC_SCMI_LMM` and `CONFIG_CMD_REMOTEPROC` lines are gone from the EVK defconfig. The video symbols are unchanged | `lf_v2025.04` (`99518e6b…`): `configs/imx95_19x19_evk_defconfig`, `include/configs/imx95_evk.h`, directory listing | read from source |

## 5. Does U-Boot do anything to the M7 in the default flow?

| Finding | Evidence | Tag |
|---|---|---|
| Upstream: the `bootaux` and `stopaux` commands **are compiled** into U-Boot proper for every i.MX9 target. `arch/arm/mach-imx/imx9/Makefile` has `ifneq ($(CONFIG_SPL_BUILD),y) obj-y += imx_bootaux.o endif` with no Kconfig guard, and `arch/arm/mach-imx/Makefile` builds the generic file only for `imx8m`, `mx6/mx7` and `imx8` | `arch/arm/mach-imx/{Makefile,imx9/Makefile}` | read from source |
| The i.MX9 command starts a core through SMC: `arm_smccc_smc(IMX_SIP_SRC, IMX_SIP_SRC_MCU_START, addr, core_id, …)`, with `IMX_SIP_SRC_MCU_STARTED` and `IMX_SIP_SRC_MCU_STOP` for the other calls; `CORE_CM7 = 1`. It does no ELF parsing. This is the TF-A SIP path, not SCMI LMM | `arch/arm/mach-imx/imx9/imx_bootaux.c` (UP and NX agree) | read from source |
| The command is **not run by default**. Verdin: `CONFIG_BOOTCOMMAND="bootflow scan -b"`; the board env `verdin-imx95.env` has no `bootaux`, `m7`, `cm7`, `video`, `splash` or `fdt_overlays` word (it sets `boot_scripts=boot.scr`, `boot_targets=mmc1 mmc0 dhcp`, `console=ttyLP2`, `fdt_board`, `fdt_addr`); `verdin-imx95.c` and `spl.c` have no `bootaux` or M7 string. `CMD_REMOTEPROC` and `REMOTEPROC_IMX` are enabled, so a `remoteproc` command exists, also unused by the strings read | `configs/verdin-imx95_defconfig`, `board/toradex/verdin-imx95/*` | read from source |
| So the upstream Verdin U-Boot leaves the M7 **unstarted**, and nothing in the files read powers it | rows above | inferred (absence in the files read; the `boot.scr` it loads was not read) |
| Upstream device tree: `imx95-u-boot.dtsi` has an `imx95-cm7 { compatible = "fsl,imx95-cm7"; }` node; `imx95-verdin.dtsi` has `cm7: remoteproc-cm7` (compatible `fsl,imx95-cm7`, `mboxes = <&mu7 0 1 …>`, `memory-region` of `vdevbuffer` and `vdev0vring0/1`), the reserved block `m7_reserved: memory@80000000` (`reg = <0 0x80000000 0 0x1000000>`, `no-map`), the vring and `rsc-table` reserved nodes, and `&mu7 { status = "okay"; }` (`imx95.dtsi` has `mu7` disabled by default). These are the nodes U-Boot hands to Linux in the DT; they are not a start | `arch/arm/dts/imx95-verdin.dtsi`, `imx95-u-boot.dtsi`, `imx95.dtsi` | read from source |
| NXP tree: `ft_system_setup` deletes the `/imx95-cm7` node when `is_m7_off()` (M7 power domain state), which means a DT that tells Linux the M7 is present only if it was already powered. `power_on_m7()` is defined and the EVK `board_init` calls it with `"mx95alt"`; `prepare_mcore` sets `mcore_args=pd_ignore_unused`. No `bootaux` string is in the EVK header | `arch/arm/mach-imx/imx9/scmi/soc.c`, `board/freescale/imx95_evk/imx95_evk.c`, `include/configs/imx95_evk.h` | read from source |
| Whether the **Toradex** BSP 7.8.0 U-Boot or its boot script ever runs `bootaux`/`remoteproc` | needs the recipe, the fork and `boot.scr` | **open** (§2) |

## 6. The questions, answered

**Q1. Does the Toradex U-Boot of BSP 7.8.0 enable a video driver or splash for the DPU, LDB or DSI?**
**Open for the exact image**: the recipe's `SRCREV` is known (`b7c747d8…`, an NXP `lf_v2024.04`-based fork, §1) but the fork's defconfig was not read (§2). Bounds from
what was read:

- If it is upstream `v2026.07` or a descendant keeping that defconfig
  (**inferred** from the board name; the fork's `master` is that commit, **read
  from source** in `ls-remote`): **no.** There is no video symbol and no i.MX95
  display driver in the tree (§3).
- If it is built from an NXP `lf` branch with Toradex patches: the drivers
  exist, but enabling them for the Toradex module needs a Toradex defconfig, a
  DT with `dpu`/`ldb`/panel nodes and the LVDS panel, none of which was seen. NXP's own
  `imx95_19x19_verdin_defconfig` is an NXP board, not shown to be the Toradex
  module (§4). Nothing here shows Toradex turns it on.

**Q2. In what state is the DPU left at the kernel handover?**

- Case no video driver (upstream, the more likely reading of the evidence,
  **inferred**): U-Boot does not touch the DPU, so it is as SM and the boot ROM
  left it; **the DPU, LDB and display CSR stay unconfigured until Linux's
  `imx-drm`, LDB and CSR drivers probe**. Whether their power domain is off is
  **inferred** from SM's role; the register reset state is **open** (§3).
- Case NXP driver enabled (hypothetical for this board): the DPU frame generator
  is running when the kernel starts, because nothing stops it (§4, **read from
  source** for the 19x19 EVK defconfig, continued scan-out **inferred**).

**Q3. Does U-Boot do anything to the M7 by default?**
Upstream: **no start.** `bootaux` is compiled in but only an operator or script
runs it; `BOOTCOMMAND` and the env do not (**read from source**; absence in the
unread `boot.scr` **open**). The M7 DT nodes are present for Linux's
`imx_rproc`. So on the upstream flow the M7 is started from Linux, which agrees
with [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md) (**inferred**, cross-doc,
not re-checked here).

## 7. What this means for M7 display ownership

All of this is **inferred** from §3-§5; none is observed.

- **No early M7 display before Linux on the upstream flow.** U-Boot neither
  brings up the pipeline nor starts the M7 by default, so an M7 picture before
  Linux would need a Toradex U-Boot change (a `bootaux` in the boot script and a
  display bring-up), which is a boot-chain edit the board rules forbid for
  this plan ([imx95-board.md](imx95-board.md), per
  [imx95-display-handover.md](imx95-display-handover.md)). It is not an option
  for M2 as scoped.
- **What an M7 driver may assume.** If the image has no U-Boot video driver,
  the DPU, LDB and display CSR are **not** left configured by U-Boot, so an M7
  driver must do the whole enable sequence itself (power, clocks, display CSR,
  LDB, DPU), with no framebuffer already scanned out. That is the clean state,
  but "clean" is a reset-state claim that is still **open** at register level, so the
  driver should read the DPU identification and status registers first rather
  than assume them. If an NXP-based U-Boot did run the DPU, an M7 driver would
  start from a running pipeline with a framebuffer of U-Boot's choosing, and
  would have to stop it or take it over.
- **Linux still owns the pipeline under SM.** This note says nothing about who
  owns the DPU in the Verdin SM configuration; that is in the SM notes.
  U-Boot's silence on display only fixes the starting state, not the owner.

## 8. Follow-ups that would close the open points

(For the planner; none was done here.)

1. Read the BSP 7.8.0 U-Boot recipe and its `SRCREV` in `meta-toradex-nxp`
   (from a network that is not challenged, or with `git clone` allowed), then
   the defconfig and DT of that revision. Resolves Q1.
2. Read `meta-toradex-bsp-common`'s `boot.scr` for a `bootaux` or overlay line.
3. Read `video_link_shut_down()` and `cleanup_before_linux()` in the NXP tree
   if the Toradex fork turns out to be `lf`-based.
4. On a board, with the existing read-only observation scripts: the U-Boot
   banner and version line, and one read of the DPU status registers before
   Linux's driver probes, would turn the §3 inference into an observation.
