# i.MX95 and M2 source pins: index

Date of this index: 2026-11-28.

This is a **source index** only. It was compiled from the text of the
documents named below as they stand on the integration tip. No source was
fetched or re-read for it, and it makes no claim about the hardware. Every pin
below is **read from source** of the citing document: this index repeats what
that document states and does not check it. Where a document says it did not
read a source, the row says so.

Scope: `docs/imx95-*.md`, `docs/m2-*.md`, `docs/imx95-zephyr/README.md` and
`tests/board/imx95_m7*/README.md`. Method: every `http(s)` URL in those files
was collected with its line number, then the lines of the bare repository URLs
were read for a pin. Citations written without a URL (a tag name in prose) were
sampled, not exhaustively listed. Line numbers are those of the tip on
2026-11-28. Other items are editing some of these documents, so a line number
can move; the `doc:line` form is a locator, not a stable id.

Short names of the cited documents drop the `docs/` prefix. `bsp` is
`imx95-m7-verdin-bsp.md`, `smcfg` is `imx95-verdin-sm-config.md`, `feas` is
`imx95-zephyr-feasibility.md`, `mm` is `imx95-m7-memory-map.md`.

## 1. Pinned sources

A pin is a tag, a full 40-character commit, or for a web page its "last
updated" date and the read date. Rows with several pins list all of them; the
section 3 list says where two documents disagree.

### 1.1 Git repositories

| Source | URL | Pin (as the citing docs state it) | Files read | Cited by |
|---|---|---|---|---|
| NXP imx-sm (System Manager), release 2025q3 | https://github.com/nxp-imx/imx-sm | tag `rel_imx_sm_2025q3` = tag `lf-6.6.52-2.2.2` (peeled) = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` | `configs/mx95evk.cfg`, `configs/mx95evk/config_{scmi,lmm,trdc}.h`, `configs/mx95alt.cfg`, `configs/other/mx95evkrpmsg.cfg`, `sm/doc/config.md`, `devices/MIMX95/configtool/displaymix.cfg`, `devices/MIMX95/sm/dev_sm_*` | feas (S1), imx95-display-clocks.md (C1), imx95-display-power.md (SM), imx95-display-handover.md (SM), imx95-sm-display-lm.md, imx95-sm-linux-interfaces.md, smcfg (P1), imx95-dpu-scmi-ids.md, imx95-m7-ldb-driver.md (SM) |
| NXP imx-sm, release 2026q3 | https://github.com/nxp-imx/imx-sm | tag `rel_imx_sm_2026q3` (also `lf-6.18.37-2.1.0`) = commit `eec232878ab7dd460f5a8f3767d39dc7e9412efa` | `configs/mx95evk.cfg`, `boards/mcimx95evk/board.c`, others via raw URL | imx95-verdin-bsp-src.md (section 1), imx95-m7-console.md (S4, S11), imx95-m7-verdin-bsp.md, mm (S), imx95-m7-dpu-irq.md, smcfg (clone attempt) |
| NXP linux-imx | https://github.com/nxp-imx/linux-imx | tag `lf-6.6.52-2.2.2` (tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943`) = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` = tip of branch `lf-6.6.y` when read | `drivers/remoteproc/imx_rproc.c`, `drivers/gpu/drm/imx/dpu95/*`, `drivers/gpu/drm/bridge/imx/imx95-ldb.c`, `arch/arm64/boot/dts/freescale/imx95*.dts*`, `include/dt-bindings/clock/fsl,imx95-clock.h`, `drivers/rpmsg/imx_rpmsg_tty.c` | feas (S6), imx95-display-clocks.md, imx95-display-power.md, imx95-display-handover.md, imx95-dpu-scmi-ids.md, imx95-m7-ldb-driver.md, imx95-m7-lvds-route.md, mm (L), imx95-m7-rproc-load.md (L1), imx95-m7-console.md (S17), imx95-m7-dpu-irq.md, imx95-sm-linux-interfaces.md, imx95-m7-overlay-design.md |
| NXP imx-mkimage | https://github.com/nxp-imx/imx-mkimage | tag `lf-6.6.52-2.2.2` = commit `81fca6434be0` (short SHA only) | `iMX95/soc.mak`, `README` | feas (S3), imx95-display-handover.md (MK) |
| NXP imx-atf (TF-A) | https://github.com/nxp-imx/imx-atf | tag `lf-6.6.52-2.2.2` = commit `8ec7e38031f8c022a9760a8da77bdc6e1938db8c` (from the tag-list page; feas gives the short form) | `plat/imx/imx95/imx95_m7.c`, `imx95_lmm.c`, `plat/imx/common/imx_sip_svc.c` | feas (S4), imx95-sm-linux-interfaces.md |
| NXP uboot-imx | https://github.com/nxp-imx/uboot-imx | tag `lf-6.6.52-2.2.2` = commit `ce32a3dfd3e4` (short SHA only) | `arch/arm/mach-imx/imx_bootaux.c` | feas (S5) |
| NXP meta-imx | https://github.com/nxp-imx/meta-imx | branch `scarthgap-6.6.52-2.2.2` = commit `474d2b45015f73e6b0d77729e2028b00e008f730` (feas gives `474d2b45015f`) | `imx-system-manager_2025q3.bb`, `imx-system-manager.inc`, `imx95-19x19-verdin.conf`, `imx-boot_1.0.bb*` | feas (S2), smcfg (P2), imx95-sm-display-lm.md |
| Upstream Zephyr, release | https://github.com/zephyrproject-rtos/zephyr | tag `v4.5.0` (tag object `d6e5dc6ae358a6bbe05d040e0428e4161f09d006`) = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` | `boards/nxp/imx95_evk/*`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `subsys/ipc/open-amp/*`, `drivers/serial/uart_rpmsg.c`, `drivers/console/*`, `samples/subsys/ipc/openamp_rsc_table`, `west.yml` | imx95-m7-scmi.md, imx95-m7-console.md, mm (Z), imx95-m7-rproc-load.md (Z1), imx95-m7-fb-memory.md, imx95-m7-latch-measure.md, imx95-verdin-zephyr-board.md, imx95-dpu-scmi-ids.md, imx95-m7-verdin-bsp.md, imx95-m7-lvds-route.md (named as canonical pin), `tests/board/imx95_m7_scmi_probe/README.md` |
| Upstream Zephyr, development commit | https://github.com/zephyrproject-rtos/zephyr | `main` = commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (VERSION 4.5.99; `git describe` `v4.5.0-5218-ge53873cbd0e`; 2026-11-27) | `drivers/display/display_socionext_dpu.c`, `Kconfig.socionext_dpu`, `drivers/mipi_dsi/dsi_nxp_dwc.c`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `boards/nxp/imx95_evk/`, `samples/subsys/ipc/openamp_rsc_table` | feas (S7, short SHA), imx95-m7-dpu-driver.md, imx95-m7-dpu-irq.md, imx95-m7-ldb-driver.md (ZY), imx95-m7-overlay-design.md, imx95-m7-backend-contract.md, imx95-m7-rpmsg-log.md, `tests/board/imx95_m7/README.md`, `tests/board/imx95_m7_engine/README.md`, `tests/board/imx95_m7_scanout/README.md` |
| Zephyr module `hal_nxp`, at the development commit | https://github.com/zephyrproject-rtos/hal_nxp | commit `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` (the `west.yml` revision of Zephyr `e53873cb`) | `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.{h,c}`, `devices/i.MX/i.MX95/periph/PERI_DISPLAY_SEERIS.h` | imx95-m7-dpu-driver.md, imx95-m7-dpu-irq.md, imx95-m7-ldb-driver.md (HAL), imx95-m7-overlay-design.md, `tests/board/imx95_m7/README.md` |
| Zephyr module `hal_nxp`, at `v4.5.0` | https://github.com/zephyrproject-rtos/hal_nxp | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (`west.yml:215-216` of `v4.5.0`) | pin only, module code not read | imx95-m7-scmi.md |
| Zephyr modules `open-amp`, `libmetal` | https://github.com/zephyrproject-rtos/zephyr (their `west.yml` entries) | `open-amp` `01032a8a7bdfdd541686f5dfa3671e602b9fcbff`, `libmetal` `77237e9748212796a8f93a33689ce935fb9c81c2` | pins only, module code not read | imx95-m7-rproc-load.md (Z2) |
| NXP MCUXpresso SDK examples | https://github.com/nxp-mcuxpresso/mcuxsdk-examples | commit `cc8974f843f496ac0ec959c55164766fd0d489bd` (main, 2026-11-23) | `_boards/imx95verdinevk/**`, `_boards` listing | imx95-mcux-display.md (EX), mm (M) |
| NXP MCUXpresso SDK core | https://github.com/nxp-mcuxpresso/mcuxsdk-core | commit `19b4cd9c4151edd6165306c82e750b06a9a4c54b` (main, 2026-11-23) | `drivers/ldb_1/fsl_ldb.{h,c}` and the display drivers. Its `drivers/dpu_1/fsl_dpu.{h,c}` are whole-file identical to the `hal_nxp` copy at `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (*read from source*, checked 2026-12-08 over HTTPS in imx95-dpu-signature.md, section 2) | imx95-mcux-display.md (CORE), imx95-m7-ldb-driver.md (MCUX), imx95-dpu-signature.md |
| NXP MCUXpresso SDK manifests | https://github.com/nxp-mcuxpresso/mcuxsdk-manifests | commit `56f645e06bbc360920da66e964a4c449d0d2c390` = tag `v26.12.00-pvw2_2` (2026-11-24); release page tag `v25.09.00` (2025-09-19) | manifest files | imx95-mcux-display.md (MAN, REL) |
| NXP mcux-devices-imx | https://github.com/nxp-mcuxpresso/mcux-devices-imx | commit `55088d0cc88e2dd0c71bb7208aaf8439915560f5` | device headers | imx95-mcux-display.md (DEV) |
| Mainline Linux (remoteproc and DT, early pin) | https://github.com/torvalds/linux | tag `v6.6` = commit `ffc253263a1375a65fa6c9f62a893e9767fbebfa` (one check at `v6.12` = `adc218676eef25575469234709c2d87185ca223a`); tag `v7.3` = commit `c03c1a14507dfaf8b856c2608f9ac216021fc222` (contrast only) | `drivers/remoteproc/remoteproc_{core,sysfs,elf_loader}.c`, `imx_rproc.c` | imx95-m7-rproc-load.md (L2, L3) |
| Mainline Linux (console study) | https://github.com/torvalds/linux | `master` at commit `822ba3a89c7896b26e4beb70e2ebffb881924dfe` (2026-11-27) | `imx95-verdin.dtsi`, `imx95-verdin-mallow.dtsi`, `remoteproc_core.c`, `remoteproc_debugfs.c`, `include/linux/rsc_table.h`, `drivers/tty/rpmsg_tty.c` | imx95-m7-console.md (S5, S6, S14) |
| U-Boot upstream | https://github.com/u-boot/u-boot | commit `ece349ade2973e220f524ce59e59711cc919263f` (master on 2026-11-28); the file was added by `60d8255d8dc031f2a961f1e062fc12c92573f186` | `doc/board/toradex/verdin-imx95.rst` | smcfg (P5) |
| Toradex linux-toradex, kernel of BSP 7.8.0 | https://git.toradex.com/linux-toradex.git | branch `toradex_6.6-2.2.x-imx`, commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (`SRCREV_machine`, 6.6.157; committer date 2026-09-25) | `imx95-verdin.dtsi`, `imx95-verdin-mallow.dtsi`, `imx95-verdin-wifi-mallow.dts`, `drivers/remoteproc/imx_rproc.c`, and others | mm (K), imx95-dpu-source-6.6.md, imx95-verdin-lvds-panel.md, imx95-m7-ldb-driver.md (TDX, not read there), imx95-m7-lvds-route.md (not read there) |
| Toradex linux-toradex, branch head | https://git.toradex.com/linux-toradex.git | branch `toradex_6.6-2.2.x-imx`, commit `8ad2b7ff6b5666b25b1b43819c83b9ae3930b8df` (head on 2026-11-28, 6.6.161; committer date 2026-11-03) | none read as such; `mm` (T) records that the Verdin/Mallow DT files and `imx_rproc.c` are identical to `64f85d65` | imx95-verdin-bsp-src.md (section 1), mm (T), feas (S9, short SHA, not read) |
| Toradex device-tree-overlays | https://git.toradex.com/device-tree-overlays.git | branch `toradex_6.6-2.2.x-imx`, commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` (head 2026-11-28) | `overlays/*` (10.1" LVDS panel overlay) | imx95-verdin-lvds-panel.md, imx95-m7-lvds-route.md, imx95-m7-ldb-driver.md, feas (S10, short SHA, not read there) |
| Toradex manifest (BSP release) | https://git.toradex.com/toradex-manifest.git | tag `7.8.0` = commit `d989ca3a34d834e0829b1ee2ef92822ec32b046e` | `tdxref/default.xml`, `bsp/pinned-tdx.xml` | mm (R) |
| Toradex meta-toradex-nxp, as pinned by BSP 7.8.0 | https://git.toradex.com/meta-toradex-nxp.git | commit `e0f9a9c3a84fe7f26538092f272db56c3e4770c1` (the revision manifest 7.8.0 pins) | `linux-toradex_6.6-2.2.x.bb`, `conf/machine/verdin-imx95.conf` | mm (N) |
| Toradex meta-toradex-nxp, GitHub mirror | https://github.com/lmp-mirrors/meta-toradex-nxp | branch `scarthgap-7.x.y` = commit `33dc3310b4ee14c592da5896470dd713cc191a88` (mirror head, 2026-11-28) | `recipes-bsp/imx-system-manager/imx-sm-toradex_1.0.0.bb`, `conf/machine/verdin-imx95.conf` | smcfg (P3) |
| Toradex meta-toradex-nxp, `scarthgap-7.x.y` head, two other recordings | https://git.toradex.com/meta-toradex-nxp.git | commit `962f3217b3e4` ("linux-toradex: update to stable v6.6.157", short SHA) and `b0b9f0fd9d3e` (short SHA, **not read**) | `linux-toradex_6.6-2.2.x.bb` | imx95-dpu-source-6.6.md (line 8), feas (S8) |
| Toradex imx-sm fork `imx-sm-toradex` | https://git.toradex.com/imx-sm-toradex.git | branch `main`; recipe `SRCREV` `9e5555333eb27c75dc670945443a13dfc2760f16`; `main` head on 2026-11-28 `3aa8a77a15d66701df5962e883b77ddd1db8c215` (ref advertisement only) | **nothing read**: `configs/verdin-imx95.cfg` not obtained | smcfg (P4, section 6) |

### 1.2 Web pages, lists and datasheets

| Source | URL | Pin (last updated, read date) | Cited by |
|---|---|---|---|
| Toradex, "How to load and run firmware on alternative cores (NXP)" | https://developer.toradex.com/software/hmp/hmp-nxp/how-to-load-firmwares-nxp/ | last updated 2026-11-11; read 2026-11-28 | imx95-m7-console.md (S10), bsp |
| Toradex, "How to use remoteproc" | https://developer.toradex.com/software/hmp/hmp-nxp/how-to-use-remoteproc/ | last updated 2026-11-11; read 2026-11-28 | bsp |
| Toradex, "UART (Linux)" | https://developer.toradex.com/linux-bsp/application-development/peripheral-access/uart-linux/ | last updated 2025-09-02 (BSP 7.x.y) | imx95-m7-console.md (S7) |
| Toradex, "Configuring Serial Port Debug Console (Linux/U-Boot)" | https://developer.toradex.com/software/development-resources/configuring-serial-port-debug-console-linuxu-boot/ | last updated 2026-04-27 | imx95-m7-console.md (S8) |
| Toradex, Mallow Carrier Board page | https://developer.toradex.com/hardware/verdin-som-family/carrier-boards/mallow-carrier-board/ | last updated 2026-11-26 | imx95-m7-console.md (S9) |
| Toradex, "Build U-Boot for NXP i.MX 95 based modules" | https://developer.toradex.com/linux-bsp/os-development/build-u-boot-and-linux-kernel-from-source-code/build-u-boot/build-u-boot-for-nxp-imx95-based-modules/ | last updated 2026-08-17 (BSP 7.x.y); read 2026-11-28 | smcfg (P6) |
| Toradex, Verdin iMX95 hardware datasheet (preliminary) | https://docs.toradex.com/200007-verdin_imx95_datasheet.pdf | Rev. 0.7 of 2026-07-20 (product V1.1) | imx95-m7-console.md (S18) |
| Toradex community threads (3 read, 1 excerpt) | `community.toradex.com/t/` ids 30375, 30309, 30075 (read 2026-11-28); 30464 (excerpt) | read date only (forum posts have no revision) | bsp |
| Linux kernel mailing-list posts (fixed text) | `lkml.iu.edu/2603.0/04066.html`, `04485.html`, `04509.html`, `2603.3/03999.html`, `2607.3/00122.html`; `lists.infradead.org/pipermail/linux-arm-kernel/2026-January/1093240.html`; `ratatoskr.run/u-boot/2026/04/10318271/t` | message ids in the URL; read 2026-11-28 per bsp | bsp |
| NXP MCUXpresso release notes, i.MX95 Verdin EVK 25.09.00 | https://mcuxpresso.nxp.com/mcuxsdk/25.09.00/html/boards/i.MX/imx95verdinevk/releaseNotes/rnindex.html | versioned path 25.09.00; **not read** | imx95-mcux-display.md |

## 2. Archive and raw-file URLs

These URLs carry a full commit or a tag in the path, so they are pinned. They
are listed so the pin is not mistaken for a branch.

| URL form | Pin in path | Cited by |
|---|---|---|
| `raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/<path>`, `codeload.github.com/nxp-imx/imx-sm/tar.gz/af1e37026c...`, `github.com/nxp-imx/imx-sm/tree/af1e37026c...` | commit | imx95-display-power.md:32, imx95-sm-display-lm.md:32, imx95-dpu-scmi-ids.md:30 |
| `raw.githubusercontent.com/nxp-imx/imx-sm/eec232878ab7dd460f5a8f3767d39dc7e9412efa/<path>` | commit | mm:33 |
| `raw.githubusercontent.com/nxp-imx/linux-imx/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/<path>` | commit | imx95-m7-ldb-driver.md:42, mm:32 |
| `github.com/nxp-imx/linux-imx/tree/lf-6.6.52-2.2.2`, `.../blob/lf-6.6.52-2.2.2/drivers/remoteproc/imx_rproc.c`, `raw.../linux-imx/lf-6.6.52-2.2.2/<path>` | tag only | imx95-dpu-scmi-ids.md:31, imx95-m7-rproc-load.md:38, imx95-display-power.md:33 |
| `github.com/zephyrproject-rtos/zephyr/{tree,blob}/v4.5.0/...`, `raw.../zephyr/v4.5.0/` | tag | imx95-m7-console.md:140-181, imx95-m7-latch-measure.md:26, mm:31, imx95-verdin-zephyr-board.md:222, imx95-dpu-scmi-ids.md:32, imx95-m7-rproc-load.md:41, bsp:273-275 |
| `github.com/zephyrproject-rtos/zephyr/{blob,tree}/e53873cbd0ef45d63ef9ded1a45d10717e7c71d7/...`, `hal_nxp/tree/1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` | commit | imx95-m7-backend-contract.md:17, imx95-m7-dpu-driver.md:14-15 |
| `github.com/nxp-imx/imx-sm/blob/rel_imx_sm_2026q3/...` | tag | imx95-m7-console.md:146, 161, bsp:271, imx95-verdin-bsp-src.md:24 (raw form) |
| `github.com/torvalds/linux/blob/822ba3a89c7896b26e4beb70e2ebffb881924dfe/...` | commit | imx95-m7-console.md:148-173 |
| `github.com/torvalds/linux/{tree,blob}/v6.6`, `blob/v7.3` | tag | imx95-m7-rproc-load.md:39-40 |
| `raw.githubusercontent.com/nxp-mcuxpresso/mcuxsdk-core/19b4cd9c4151edd6165306c82e750b06a9a4c54b/drivers/ldb_1/`, `github.com/nxp-mcuxpresso/*/tree/<commit>` | commit | imx95-m7-ldb-driver.md:43, imx95-mcux-display.md:26-36 |
| `github.com/nxp-imx/meta-imx/tree/scarthgap-6.6.52-2.2.2` | branch (its commit is in smcfg P2 and feas S2) | imx95-sm-display-lm.md:15 |
| `github.com/u-boot/u-boot/blob/ece349ade2973e220f524ce59e59711cc919263f/...` | commit | smcfg:33 |

## 3. Where two documents pin the same source differently

Each difference is a different moment or purpose, not necessarily an error. The
table records them; the verdicts in section 3.1 say which pin each document
should use.

| Source | Pin A | Pin B | Where |
|---|---|---|---|
| NXP imx-sm | `rel_imx_sm_2025q3` = `af1e37026c6b...` (the SRCREV of NXP's meta-imx recipe; used for the display notes) | `rel_imx_sm_2026q3` = `eec232878ab7...` (used for the console, memory-map, BSP and BSP-source notes) | A: feas S1, imx95-display-clocks.md, imx95-display-power.md, imx95-sm-display-lm.md, smcfg P1. B: imx95-verdin-bsp-src.md, imx95-m7-console.md, mm S, imx95-m7-dpu-irq.md (names it at `master`) |
| Zephyr | tag `v4.5.0` = `41d10b59...` | `main` = `e53873cb...` (5218 commits after the tag) | v4.5.0: imx95-m7-scmi.md, imx95-m7-console.md, mm, imx95-m7-rproc-load.md, imx95-verdin-zephyr-board.md, imx95-m7-fb-memory.md. main: feas S7, imx95-m7-dpu-driver.md, imx95-m7-overlay-design.md, imx95-m7-rpmsg-log.md, the `imx95_m7`, `imx95_m7_engine` and `imx95_m7_scanout` READMEs. imx95-m7-ldb-driver.md (ZY) and imx95-m7-lvds-route.md name both |
| hal_nxp | `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` (Zephyr `main` pin) | `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (`v4.5.0`) | imx95-m7-dpu-driver.md, imx95-m7-dpu-irq.md, imx95-m7-ldb-driver.md vs imx95-m7-scmi.md |
| Toradex linux-toradex | `64f85d65c112...` (BSP 7.8.0 `SRCREV_machine`, 6.6.157) | `8ad2b7ff6b56...` (branch head, 6.6.161) | mm K, imx95-dpu-source-6.6.md, imx95-verdin-lvds-panel.md vs imx95-verdin-bsp-src.md, feas S9. `mm` T records that the Verdin/Mallow DT files and `imx_rproc.c` do not differ between the two |
| Toradex meta-toradex-nxp | `e0f9a9c3a84f...` (manifest pin of 7.8.0), `962f3217b3e4`, `b0b9f0fd9d3e`, `33dc3310b4ee...` (mirror head) | four different commits for four different purposes | mm N; imx95-dpu-source-6.6.md:8; feas S8; smcfg P3 |
| NXP linux-imx | tag `lf-6.6.52-2.2.2` = `5a0a5e71d2bd...` | tag-only, commit "not re-resolved" or "not re-derived" | imx95-m7-lvds-route.md:9 vs the other docs. All give the same commit where they give one. Settled (2026-11-30): imx95-display-power.md:33 and imx95-display-handover.md:29 now give the full commit (applied from section 3.1) |
| imx-sm tag object | `5c94700d6a54` named as the annotated tag object of `lf-6.6.52-2.2.2` for imx-sm | `f9a8e33f5cde...` named as that tag's object for linux-imx | imx95-display-clocks.md:30 vs imx95-display-power.md:33 (linux-imx tag object), imx95-m7-ldb-driver.md:42, imx95-m7-rproc-load.md. Different repositories, so not a conflict; listed because both are called "the tag object" |
| Short versus full SHA | 12-character form | 40-character form | feas S1-S10, imx95-m7-lvds-route.md:9, imx95-dpu-source-6.6.md:8 give 12 characters. Settled (2026-11-30): imx95-display-clocks.md:30-31, imx95-display-handover.md:29-31 and imx95-display-power.md:32-33 now give the full form (applied from section 3.1), except that handover:31 keeps the short `eec23287` for the unused 2026q3 tag. imx95-m7-ldb-driver.md and mm give the full form of the same commits |

### 3.1 Verdicts (checked 2026-11-29, read from source)

Method: `git ls-remote` against each remote on 2026-11-29. A blob-less
`git fetch` was **not** possible in this run (it was not permitted), so **no
ancestry was computed and no file or line was checked for existence at any
commit**. Where a verdict needs that, the row says `undecided` and why.
Reference pins of the project: Zephyr `v4.5.0` (what `docs/zephyr-workspace.md`
and `scripts/prepare-zephyr.sh` fetch) and the Toradex BSP 7.8.0 / NXP
`lf-6.6.52-2.2.2` set.

| Source | What `ls-remote` shows (2026-11-29) | Recommended pin | Docs to change |
|---|---|---|---|
| NXP imx-sm | `rel_imx_sm_2025q3` peels to `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`, as does `lf-6.6.52-2.2.2^{}`. `rel_imx_sm_2026q3` = `eec232878ab7dd460f5a8f3767d39dc7e9412efa` = head of `master` today. Both pins resolve as stated. | Two releases, not an error. For statements about the SM of a 6.6.52 / BSP-era system use `rel_imx_sm_2025q3` (`af1e3702...`). Keep `2026q3` only where a doc says it reads the newest NXP SM. **undecided** whether a cited file or line differs between the two: no fetch. | imx95-verdin-bsp-src.md, imx95-m7-console.md, imx95-m7-memory-map.md (S), imx95-m7-dpu-irq.md: name `2025q3` as the primary pin, or state beside each citation that it is a `2026q3` reading. |
| Zephyr | `v4.5.0` tag object `d6e5dc6a...`, peeled `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`. `main` head today is `add26c03d61f469481fefca6256da82a3aff831a`, so `e53873cb` is no longer the head of `main`. | `v4.5.0` (`41d10b59...`) for every build, README and board doc. The driver-study docs that cite `display_socionext_dpu.c` and `dsi_nxp_dwc.c` may keep `e53873cb` only as a labelled "source-study commit". **undecided** whether those files exist at `v4.5.0`, and whether `e53873cb` is an ancestor of `main`: no fetch. | To the `v4.5.0` pin: feas (S7), the `imx95_m7`, `imx95_m7_engine` and `imx95_m7_scanout` READMEs, imx95-m7-rpmsg-log.md. Add a "not the build pin" label: imx95-m7-dpu-driver.md, imx95-m7-overlay-design.md. Name one pin only: imx95-m7-ldb-driver.md, imx95-m7-lvds-route.md. |
| hal_nxp | `master` = `eaffbf4ea1c272988a8a4cbe5c001ad45e0965fd`, no tags. Neither `1a8937f3...` nor `a8b437ef...` is the tip of an advertised branch. The `west.yml` revisions were not re-read. | Follow the Zephyr row: `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` with `v4.5.0`; `1a8937f3...` only with the source-study commit. **undecided**: the `west.yml` revisions, no fetch. | imx95-m7-dpu-driver.md, imx95-m7-dpu-irq.md, imx95-m7-ldb-driver.md (label `1a8937f3` as belonging to `e53873cb` only). |
| Toradex linux-toradex | `toradex_6.6-2.2.x-imx` head today = `8ad2b7ff6b5666b25b1b43819c83b9ae3930b8df`, as in section 1.1. `64f85d65...` is not the head. Ancestry and the 7.8.0 `SRCREV_machine` were not re-checked. | `64f85d65c112c45ceb6c7e0566885afc62b1a551` (7.8.0 `SRCREV_machine`, the kernel the docs say the board runs). `8ad2b7ff` only as "later head, same DT per mm T". **undecided**: ancestry and the mm T identity claim, no fetch. | imx95-verdin-bsp-src.md and feas (S9): use `64f85d65` as the pin, mention `8ad2b7ff` as a later head. |
| Toradex meta-toradex-nxp | On git.toradex.com `scarthgap-7.x.y` = `b0b9f0fd9d3e4854e3d764bcd2b383b337318f3a` (the commit feas S8 gave as "not read"). The GitHub mirror head is `33dc3310b4ee14c592da5896470dd713cc191a88`, **different** from it. `e0f9a9c3...` and `962f3217b3e4` are not advertised refs. | `e0f9a9c3a84f...` (the commit manifest 7.8.0 pins) for anything about BSP 7.8.0; heads are context only. **undecided**: whether `962f3217` and `e0f9a9c3` are ancestors of the head, no fetch. | imx95-dpu-source-6.6.md:8 and feas S8: use `e0f9a9c3` or label the others "branch head on <date>"; smcfg P3: label `33dc3310` as the mirror head, not the BSP pin. |
| NXP linux-imx | `lf-6.6.52-2.2.2` tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943`, peeled `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` = head of `lf-6.6.y` today. Consistent. | Tag `lf-6.6.52-2.2.2` plus the full commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`. | imx95-m7-lvds-route.md:9: add the commit. Applied (2026-11-30) in imx95-display-power.md:33 and imx95-display-handover.md:29. |
| imx-sm tag object | imx-sm tag object `5c94700d6a548ee508a5aa4a821c69ecd5ecc52c`; linux-imx tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943`. Both as stated. | No conflict (different repositories). | none |
| Short versus full SHA | Peeled tags today: imx-mkimage `81fca6434be0610f3f9216a762aadc4dc3e8d8db`, uboot-imx `ce32a3dfd3e47ac0cf339ab35a0baee5857cfbc5`, imx-atf `8ec7e38031f8c022a9760a8da77bdc6e1938db8c`; meta-imx branch `474d2b45015f73e6b0d77729e2028b00e008f730`. Each 12-character form in the index is a prefix of these. | The 40-character form everywhere. | feas S1-S10, imx95-m7-lvds-route.md:9, imx95-dpu-source-6.6.md:8: expand to full SHAs. Applied (2026-11-30) in imx95-display-clocks.md:30-31, imx95-display-handover.md:29-30 and imx95-display-power.md:32-33. |

Remotes reached on 2026-11-29: github.com (nxp-imx, zephyrproject-rtos,
lmp-mirrors) and git.toradex.com (linux-toradex, toradex-manifest,
meta-toradex-nxp, imx-sm-toradex); none was unreachable. Manifest tag `7.8.0`
still resolves to `d989ca3a34d834e0829b1ee2ef92822ec32b046e` and
`imx-sm-toradex` `main` to `3aa8a77a15d66701df5962e883b77ddd1db8c215`. Section 4
is unchanged; its overlaps are the missing commits on the Zephyr `main` and
`hal_nxp` rows, which the Zephyr and hal_nxp verdicts above settle.

## 4. Citations that are not fully pinned

Format `doc:line`. Items are grouped by what is missing.

### 4.1 Branch only, or no ref at all

| doc:line | Citation | What is missing |
|---|---|---|
| imx95-m7-lvds-route.md:10 | Zephyr `main`, URL `raw.githubusercontent.com/zephyrproject-rtos/zephyr/main/<path>`; newest commit seen `2c9beecdd026`, head SHA "not obtained" | a commit (the row itself names `v4.5.0` as the canonical pin) |
| imx95-twoplane-port.md:11 | Zephyr `main`, `VERSION` 4.5.99, no commit on the row | commit; line 16 only says "the commit above" and gives `v4.5.0-5218-ge53873cbd0e` |
| imx95-twoplane-port.md:12 | `hal_nxp` "as pinned by Z's `west.yml`" | commit |
| imx95-verdin-sm-config.md:71 | `git clone -b main https://git.toradex.com/cgit/imx-sm-toradex.git/` (quoted from the U-Boot document) | commit (the fork's `SRCREV` is on line 32) |
| imx95-verdin-sm-config.md:199 | `git clone -b main` of the imx-sm-toradex fork (host named in the doc) | commit (the wanted commit is on line 180) |
| imx95-verdin-sm-config.md:179 | `git clone --depth 1 --branch rel_imx_sm_2026q3 .../imx-sm.git` | tag is given; commit is given in the same cell. Listed only because the command names a ref, not a commit |
| tests/board/imx95_m7/README.md:138 | `west init -m https://github.com/zephyrproject-rtos/zephyr --mr main` | the command follows `main`; the pin is on line 126. Another item (zpin-fix) is editing this README |
| imx95-m7-dpu-irq.md:17-18 | linux-imx "branch `lf-6.6.y`", imx-sm "branch `master`" | both give a commit in the same row; the branch names are context, not the pin |
| imx95-sm-display-lm.md:15 | meta-imx branch `scarthgap-6.6.52-2.2.2` | commit is in feas S2 and smcfg P2, not on this row |
| imx95-verdin-sm-config.md:31 | meta-toradex-nxp branch `scarthgap-7.x.y`, commit is the head of a mirror on the read date | a stable ref (head moves) |
| imx95-verdin-sm-config.md:32 | imx-sm-toradex `main` | the `SRCREV` is given, but the document itself notes `main` moved past it |

### 4.2 Tag only, commit not resolved

| doc:line | Citation |
|---|---|
| imx95-display-power.md:33 | linux-imx tag and commit `5a0a5e71d2bd...`; settled 2026-11-29 (applied from section 3.1), no longer tag-only |
| imx95-display-handover.md:29 | linux-imx tag and full commit `5a0a5e71d2bd...`, settled (applied from section 3.1), no longer tag-only |
| imx95-m7-lvds-route.md:9 | linux-imx tag; API answered 403, SHA not re-resolved |
| imx95-m7-rproc-load.md:38 | `blob/lf-6.6.52-2.2.2` (the row also gives the commit) |
| imx95-dpu-scmi-ids.md:31 | `tree/lf-6.6.52-2.2.2` |
| imx95-sm-linux-interfaces.md:18 | imx-atf commit "from the tag list page; not re-derived with `git ls-remote`" |

### 4.3 Web pages and lists without a "last updated" date

| doc:line | Citation | Note |
|---|---|---|
| imx95-m7-verdin-bsp.md:258 | Toradex blog "imx95-zephyr-asymmetric-multiprocessing" | HTTP 403; **not read** |
| imx95-m7-verdin-bsp.md:293 | NXP community LPUART3 thread | excerpt only, 403 |
| imx95-m7-verdin-bsp.md:299 | Toradex community 30464 | excerpt only |
| imx95-m7-verdin-bsp.md:301 | Toradex "Cortex-M shared memory guide" | no "last updated" recorded |
| imx95-m7-verdin-bsp.md:305 | Variscite DART-MX95 UART page | excerpt; no date |
| imx95-m7-verdin-bsp.md:307 | Toradex Verdin iMX95 EVK datasheet (116068) | excerpt; no revision recorded |
| imx95-m7-verdin-bsp.md:295-297 | three Toradex community threads | read date only (2026-11-28) |
| imx95-display-handover.md:32 | Toradex community 29036, seen through a search-result summary, "not the page itself" | no pin and not read |
| imx95-mcux-display.md:46 | NXP release notes 25.09.00 | **not read** |
| imx95-m7-verdin-bsp.md:280 | lkml.org thread 2026/3/3/1959 | excerpt only |

## 5. What this index does not do

- It does not edit the cited documents; the lists in section 4 are for whoever
  fixes the pins.
- It fetched nothing and re-resolved no SHA. If a document's own pin is wrong,
  this index repeats the error.
- It is not a complete list of prose-only mentions of a tag. A mention of a tag
  without a URL was looked for by sampling only (the second `grep` pass over the
  `m2-*.md` files found no external source cited there; they cite repository
  documents).
- It does not link `README.md`.
