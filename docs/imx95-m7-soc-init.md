# i.MX95 M7: what Zephyr v4.5.0 does at boot to resources Linux holds

Source study, 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), the safety question
in front of the remoteproc gate: when a minimal Zephyr image starts on the
Cortex-M7, what does the stock startup do before `main()` that touches a
clock, power domain or pin that Linux's display path uses? No board was
accessed and nothing was run. Two host builds of the apps were made on
2026-11-29 only to read their generated configuration; they are not a
hardware result.

Tags: **read from source** (the file named, at the pin in §1, was read, or
read from the generated `.config`, devicetree or link map of a host build of
that pinned source) and **inferred** (my deduction; no source states it).
Nothing in this note is an observation of a board. "Inferred for Verdin"
marks a point that rests on a System Manager (SM) file or a Linux node of a
different revision than the board runs.

This note does not decide whether the M7 can be started at all. That gate is
closed on the shipped SM (read from source, [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)
§9.5). The question here is what a started image would do.

## 1. Sources and pins

| Id | Source | Pin | Read |
|---|---|---|---|
| Z | upstream Zephyr, <https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0> | tag `v4.5.0`, the tag `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`); `VERSION` of the checkout reads 4.5.0 | `soc/nxp/imx/imx9/imx95/` (`Kconfig`, `Kconfig.defconfig.mimx95.m7`, `scmi_cpu_soc.h`, `m7/soc.c`, `m7/CMakeLists.txt`); `boards/nxp/imx95_evk/` (`imx95_evk_mimx9596_m7_defconfig`, `board.c`); `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`; `drivers/firmware/scmi/` (`core.c`, `mailbox.c`, `shmem.c`, `nxp/cpu.c`, `Kconfig`, `nxp/Kconfig`); `drivers/clock_control/clock_control_arm_scmi.c`; `drivers/power_domain/power_domain_arm_scmi.c`; `drivers/pinctrl/pinctrl_imx_scmi.c`; `drivers/serial/uart_mcux_lpuart.c`; `drivers/mbox/mbox_nxp_imx_mu.c`; `drivers/interrupt_controller/intc_nxp_irqsteer.c`; `drivers/mipi_dsi/Kconfig.mcux`; `arch/arm/core/cortex_m/` (`prep_c.c`, `cache.c`); `arch/arm/core/mpu/` (`arm_mpu.c`, `arm_mpu_regions.c`); `arch/arm/include/cortex_m/kernel_arch_func.h`; `kernel/init.c`; `modules/hal_nxp/mcux/CMakeLists.txt` |
| H | Zephyr's HAL module hal_nxp, <https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b> | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the revision of `hal_nxp` in Z's `west.yml` | `mcux/mcux-sdk-ng/drivers/mu/fsl_mu.c`; `mcux/mcux-sdk-ng/devices/i.MX/i.MX95/MIMX9596/system_MIMX9596_cm7.c`, `cm7/CMakeLists.txt`, `drivers/fsl_clock.h` (grep); `mcux/mcux-sdk-ng/drivers/mu/fsl_mu.h` |
| S | NXP imx-sm, <https://github.com/nxp-imx/imx-sm/tree/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec> | commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (tag `lf-6.6.52-2.2.2`, a stand-in for the Toradex SM, see §7) | `sm/rpc/scmi/rpc_scmi_cpu.c` (`CpuSleepModeSet` and the other CPU setters), `sm/rpc/scmi/rpc_scmi_pinctrl.c` (`PinctrlSettingsConfigure`), fetched 2026-11-29 through a page fetcher that gives no line numbers, so these two are cited by function |
| V | Toradex `imx-sm-toradex`, <https://git.toradex.com/cgit/imx-sm-toradex.git/tree/configs/verdin-imx95.cfg?id=9e5555333eb27c75dc670945443a13dfc2760f16> | commit `9e5555333eb27c75dc670945443a13dfc2760f16`, the recipe's `SRCREV` | the LM1 block. The rights come from [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9, which read the file at this commit. This note also read LM1's header and resource list on a local copy of `configs/verdin-imx95.cfg` (1025 lines; the line numbers 388 `M7P` and 396 `LPUART3` agree with that note). That the local copy is the pinned commit was **not re-verified** |
| D | this repository | docs named in the text, at the tip this item started from | [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) (IDs), [imx95-display-clocks.md](imx95-display-clocks.md) (clock permission model), [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) (Verdin SM rights), [imx95-m7-scmi.md](imx95-m7-scmi.md), [imx95-m7-panel-control.md](imx95-m7-panel-control.md), [imx95-m7-console.md](imx95-m7-console.md), [imx95-m7-mu.md](imx95-m7-mu.md) |

Builds used only to read generated files (host, 2026-11-29, Zephyr SDK 1.0.1):
`tests/board/imx95_m7` for `imx95_evk/mimx9596/m7` and for the out-of-tree
`verdin_imx95/mimx9596/m7` (`-DBOARD_ROOT=<repo>/tests/board`). Both linked.
From each I read `.config`, `zephyr.dts` and the init-section order of
`zephyr.map` (read from source: generated from the pinned source). Line
numbers below are Z, H and V line numbers at the pins.

## 2. What runs before `main()`: the complete list

Boot order (read from source, Z `arch/arm/core/cortex_m/prep_c.c:189-221`,
`kernel/init.c:554`, and the linked init-level order of both builds):
reset code → `z_arm_prep_c` (`relocate_vector_table`, FPU enable, NVIC init)
→ `z_cstart` → `soc_early_init_hook` → `PRE_KERNEL_1` devices →
`PRE_KERNEL_2` → `POST_KERNEL` → `APPLICATION` → `main()`.

The linked init entries, read from the map of each build (read from source):

| Level, priority | EVK build (`imx95_evk/mimx9596/m7`) | Verdin build (`verdin_imx95/mimx9596/m7`) |
|---|---|---|
| `PRE_KERNEL_1`, 0 | `mbox_nxp_imx_mu` ×2 (MU5 and MU7) | `mbox_nxp_imx_mu` ×1 (MU5) |
| `PRE_KERNEL_1`, 15 | SCMI shmem | SCMI shmem |
| `PRE_KERNEL_1`, 20 | SCMI mailbox transport | SCMI mailbox transport |
| `PRE_KERNEL_1`, 30 | SCMI clock control; `kheap` | SCMI clock control; `kheap` |
| `PRE_KERNEL_1`, 40 | `intc_nxp_irqsteer` | `intc_nxp_irqsteer` |
| `PRE_KERNEL_1`, 50 | `uart_mcux_lpuart` (LPUART3) | `uart_mcux_lpuart` (LPUART3) |
| `PRE_KERNEL_1`, 60 | UART console | UART console |
| `PRE_KERNEL_2`, 0 | `soc_init` (`soc.c`), SysTick | `soc_init`, SysTick |
| `PRE_KERNEL_2`, 10 | `board_init` (empty) | none (no `board.c`) |
| `POST_KERNEL` | `malloc`, `ipm_mbox` (the rpmsg overlay) | `malloc` |
| `APPLICATION` | boot banner | boot banner |

The EVK build is the app with its board overlay and `boards/imx95_evk_mimx9596_m7.conf`
(rpmsg). The Verdin build has neither, because the app ships them only for the
EVK target, so it has no `mu7`, no `ipm_mbox` and no rpmsg.

Not linked in either build, by Kconfig (read from source, generated `.config`):
`POWER_DOMAIN`, `PM`, `PM_DEVICE`, `MIPI_DSI` and `MIPI_DSI_NXP_DWC`,
`ETH_NXP_IMX_NETC`, `CAN`, `DISPLAY`, the SAI and PDM drivers. No SCMI
power-domain driver is in the image although the dtsi has `power-domain`
nodes and `ARM_SCMI_POWER_DOMAIN_HELPERS=y`.

## 3. Every action, with its SM check and its reach (EVK and Verdin builds as shipped in the app)

Column "Linux display path" says whether the action could change a clock,
power domain or pin in [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md): clocks
`DISPAPB` 75, `DISPAXI` 76, `DISPOCRAM` 78, `DISP1PIX` 80, `LDBPLL_VCO` 37,
`LDBPLL` 38, `VIDEOPLL1(_VCO)` 19/18, `MIPIPHY*` 66-69; power domains
`DISPLAY` 13 and `CAMERA` 3; and the pads of the panel backlight in
[imx95-m7-panel-control.md](imx95-m7-panel-control.md) (`GPIO_IO06`,
`XSPI1_DATA4`, `GPIO_IO32`). "Refused" means the SM answers `SM_ERR_DENIED`,
which Zephyr turns into `-EACCES`.

| # | Step (level) | Action | SM check, and the M7 right on the Verdin | Linux display path | Tag |
|---|---|---|---|---|---|
| 1 | reset / `z_arm_prep_c` (Z `prep_c.c:189-221`) | `SCB->VTOR` write, `CPACR` FPU enable, NVIC init. Core registers only | none; no SM or MMIO outside the core | none | read from source |
| 2 | `soc_early_init_hook` (Z `soc.c:167-173`, selected by `Kconfig:14`; `CONFIG_CACHE_MANAGEMENT=y` in both generated configs; line 61 of `Kconfig.defconfig.mimx95.m7` reads `configdefault CACHE_MANAGEMENT`, which looks like an upstream typo for `config`, and this note did not establish where the `y` comes from) | `sys_cache_data_enable()` and `sys_cache_instr_enable()` → `SCB_EnableDCache()` and `SCB_EnableICache()` (Z `cache.c:18-21,78-81`). M7 L1 caches only | none | none | read from source |
| 3 | MPU (`z_arm_mpu_init`, Z `kernel_arch_func.h:38-49`, `arm_mpu.c:458-545`) | programs the core MPU with the static regions of `arm_mpu_regions.c:18-45`: `FLASH_0` (chosen `zephyr,flash` = ITCM) and `SRAM_0` (chosen `zephyr,sram` = DTCM). `ARM_MPU_CM7_UNMAPPED_REGION`, `NOCACHE_MEMORY` and `MPU_STACK_GUARD` are not set, and the generated `zephyr.dts` of both builds has no `zephyr,memory-attr` region, so the rest of the address map keeps the Cortex-M default attributes | none; the core's own MPU (`mpu@e000ed90`). It is not TRDC and not the SM | none | read from source |
| 4 | `PRE_KERNEL_1`, MBOX (Z `mbox_nxp_imx_mu.c:170-178`; H `fsl_mu.c:77-90`) | `MU_Init(base)` then `IRQ_CONNECT`/`irq_enable` on the MU's NVIC line (205 for MU5; 207 for MU7 in the EVK build). `MU_Init`'s body is compiled out: `FSL_SDK_DISABLE_DRIVER_CLOCK_CONTROL=1` is defined when `CLOCK_CONTROL_ARM_SCMI` is set (Z `modules/hal_nxp/mcux/CMakeLists.txt:111-113`), and `MU_RSTS` is not defined for the i.MX95 (grep of H `devices/i.MX/i.MX95/MIMX9596`: only a commented `MU_CLOCKS` in `fsl_clock.h:1001`) | no register is written. NVIC enable only | none | read from source |
| 5 | `PRE_KERNEL_1` 15, SCMI shmem (Z `shmem.c:219-233`) | `device_map` of the window `scmi_shmem0`; no write | none | none | read from source |
| 6 | `PRE_KERNEL_1` 20, SCMI mailbox transport (Z `mailbox.c:90-123`, `core.c:264-300`) | `mbox_set_enabled_dt` on MU5 channel 0 (`MU_EnableInterrupts` on the M7's own MU side, H `fsl_mu.h:568-573`); then for each protocol compiled in (power 0x11, system 0x12, clock 0x14, pinctrl 0x19, NXP CPU 0x82): `PROTOCOL_VERSION` get, and if the platform's version is newer than the agent's, `NEGOTIATE_PROTOCOL_VERSION` (Z `core.c:222-262`) | version get: no permission (inferred: the clock protocol's table in [imx95-display-clocks.md](imx95-display-clocks.md) §4.2 lists no check for read messages; the other protocols' handlers were not read). Negotiate: sets the version for the calling agent (inferred; its handler was not read other than that the CPU protocol has one) | none. The M7 agent is its own SCMI agent with its own channel (LM1 `SCMI_AGENT0`, `MU5`, [imx95-m7-mu.md](imx95-m7-mu.md)); Linux's agent is separate | read from source (calls); inferred (SM side) |
| 7 | `PRE_KERNEL_1` 30, SCMI clock control (Z `clock_control_arm_scmi.c:152-171`) | `PROTOCOL_ATTRIBUTES` get (reads the clock count) | read: no permission (display-clocks §4.2: attributes answered at any level) | none | read from source |
| 8 | `PRE_KERNEL_1` 40, `irqsteer` at `0x44680000` (Z `intc_nxp_irqsteer.c:321-333,804-810`, dtsi `irqsteer` node) | `irqsteer_hw_init`: writes `0xFFFFFFFF` to the master-disable register and 0 to every channel mask; then `pm_device_runtime_enable`. The node has no `clocks` and no `power-domains` | MMIO into the block the SM config calls `IRQSTEER_M7` (LM1 `OWNER`, V l. 391 per [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4). That `0x44680000` is that block is inferred: the base differs from Linux's display irqsteer, `0x4b0b0000` (read from source, [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) §5), and the dtsi's own `disp_irqsteer` node at `0x4b0b0000` is `disabled`, which the Verdin build's `zephyr.dts` keeps | none (the display irqsteer is not touched) | read from source (writes, bases); inferred (identity) |
| 9 | `PRE_KERNEL_1` 50, LPUART3 init, part 1: clock (Z `uart_mcux_lpuart.c:1374-1440`, 1644-1667; `clock_control_arm_scmi.c:19-70`) | `clock_control_configure` (the SCMI driver has no `.configure`, so `-ENOSYS`, which the UART driver ignores); `clock_control_on(LPUART3)`: `CLOCK_ATTRIBUTES`, and if the clock reports restrictions `CLOCK_GET_PERMISSIONS`, then `CLOCK_CONFIG_SET` enable of clock 0x8e (`IMX95_CLK_LPUART3`, `nxp_imx95_m7.dtsi` `lpuart3` node); `clock_control_get_rate` = `CLOCK_RATE_GET`. If the clock has restrictions and state control is not allowed, Zephyr returns 0 without sending the enable (`:50-60`, a silent skip) | enable needs `SET`; the reads need nothing ([imx95-display-clocks.md](imx95-display-clocks.md) §4.2). LM1 has `LPUART3 OWNER` (V l. 396), which gives API rights on the peripheral's clock (the rule is quoted in [imx95-m7-panel-control.md](imx95-m7-panel-control.md); the configtool mapping was not read). So the enable is permitted (inferred for Verdin) | none. Clock 142 is a UART root; it is not in the display list. Enables are aggregated per LM, so this one cannot gate a clock Linux enabled (display-clocks §4.3). No rate or parent is set | read from source (calls); inferred (permission) |
| 10 | `PRE_KERNEL_1` 50, LPUART3 init, part 2: registers (H `fsl_lpuart.c`, `LPUART_Init`) | writes the LPUART3 register block `0x42570000` | M7-owned peripheral | none | read from source |
| 11 | `PRE_KERNEL_1` 50, LPUART3 init, part 3: pins (Z `uart_mcux_lpuart.c:1204-1221`, `pinctrl_imx_scmi.c:11-55`; the board's `lpuart3_default` in `tests/board/boards/toradex/verdin_imx95/verdin_imx95_mimx9596_m7-pinctrl.dtsi`) | `pinctrl_apply_state(default)` = SCMI `PINCTRL_SETTINGS_CONFIGURE` per pad, twice (mux, then config): pad `GPIO_IO14` (TX), pad `GPIO_IO15` (RX) with `pull-up`, `slightly_fast`, `x4`; for RX also the daisy id and daisy value. So 2 pads × 2 messages, plus the RX daisy entry in the first message | `PinctrlSettingsConfigure` denies unless `pinPerms[id]` (mux, config) and `daisyPerms[id]` (daisy) are at least `EXCLUSIVE` (S `rpc_scmi_pinctrl.c`, `PinctrlSettingsConfigure`: `perms[id] < SM_SCMI_PERM_EXCLUSIVE` → `SM_ERR_DENIED`). Verdin LM1 lists `PIN_GPIO_IO14` and `PIN_GPIO_IO15` as `ACCESS` (V l. 411-412), and LM1's `ACCESS` macro is `perm=sec_rw, api=all` (V l. 339); AP-NS (Linux) lists the same two pins as `ACCESS` (V l. 941-942, local copy). So the M7 may write them (inferred: that `api=all` yields `pinPerms` = `ALL` was not read in the configtool; the daisy right for LPUART3's RX input is likewise inferred from `LPUART3 OWNER`). **This is the one action that changes something Linux also holds**: the pad mux and pad control of `GPIO_IO14/15`, which Verdin uses as UART_2 CTS/RTS (Linux lpuart8, [imx95-m7-console.md](imx95-m7-console.md)) | **no** display pad. The panel's pads are `GPIO_IO06`, `XSPI1_DATA4`, `GPIO_IO32` ([imx95-m7-panel-control.md](imx95-m7-panel-control.md), pad identities there are partly inferred), and the LVDS data pins are dedicated, not IOMUXC pads (inferred). It would change UART_2's flow-control pads if Linux uses them | read from source (calls, SM check); inferred (rights, pad use, scope) |
| 12 | `PRE_KERNEL_1` 60, UART console | none beyond the UART driver | none | none | read from source |
| 13 | `PRE_KERNEL_2` 0, `soc_init` (Z `soc.c:175-379`), generic part | `DT_FOREACH_STATUS_OKAY` over `nxp_flexcan`, `nxp_mcux_i2s`, `nxp_micfil` expands to nothing, because every such node is disabled in both builds (the EVK overlay disables `flexcan1`, SAI and PDM; the Verdin board enables none) | none, no call is emitted | none | read from source |
| 14 | `PRE_KERNEL_2` 0, `soc_init`, NETC part (`soc.c:182-221`) | compiled only with `CONFIG_ETH_NXP_IMX_NETC` and an enabled child of `netc`. Not in either build (the app's overlay disables `enetc_psi0`, `emdio` and the PTP clock; that the EVK board file enables them is implied by that, not re-read, and without the overlay `soc_init` would power `IMX95_PD_NETC` (18) and set `ENETREF`) | n/a here | none (NETC is not display) | read from source |
| 15 | `PRE_KERNEL_2` 0, `soc_init`, DSI part (`soc.c:223-361`) | compiled only with `CONFIG_MIPI_DSI_NXP_DWC`, which is `default y` when an `nxp,mipi-dsi-dwc` node is enabled (Z `drivers/mipi_dsi/Kconfig.mcux:47-52`). Not in either build (`CONFIG_MIPI_DSI` unset). See §4: this block is the dangerous one | n/a here, see §4 | n/a here | read from source |
| 16 | `PRE_KERNEL_2` 0, `soc_init`, CPU part (`soc.c:369-377`, `CONFIG_NXP_SCMI_CPU_DOMAIN_HELPERS=y` by default, `nxp/Kconfig:12-17`, and set in both builds) | `scmi_nxp_cpu_sleep_mode_set({cpu_id = CPU_IDX_M7P (1), sleep_mode = RUN, flags = 0})` = vendor message `CPU_SLEEP_MODE_SET` (0x7), sent polled (Z `nxp/cpu.c:32-68`) | `CpuSleepModeSet` needs `cpuPerms[cpuId] >= EXCLUSIVE` else `SM_ERR_DENIED` (S `rpc_scmi_cpu.c`). LM1 has `M7P OWNER` (V l. 388), so the right is expected (inferred: the `.cfg`→`cpuPerms` mapping was not read; the existing note gives the same inference for CPU start/stop). If refused, `soc_init` returns the error and Zephyr goes on to boot, `main()` still runs | none for the display. It sets the M7's own sleep target. With `flags = 0` ("LP compute" bit clear) the SM may treat a running M7 as blocking system sleep; that concerns A55 suspend, not scanout, and the SM's system-sleep arbitration was not read | read from source (call, check); inferred (effect) |
| 17 | `PRE_KERNEL_2` 0, SysTick (`CORTEX_M_SYSTICK=y`; the Verdin board deletes `zephyr,system-timer`, the EVK build disables `lptmr1` and `tstmr2`) | core timer; `SYS_CLOCK_HW_CYCLES_PER_SEC` is the dtsi's fixed `cpu@0` 800 MHz, no SCMI read | none | none | read from source |
| 18 | `POST_KERNEL`, `ipm_mbox` (EVK build only) | registers the rpmsg mailbox callback and enables MU7 (`MU_EnableInterrupts` on the M7 side `MU7_B`) | no SM message; MU7's A side is Linux's | none | read from source; the MU split is read from source in [imx95-m7-mu.md](imx95-m7-mu.md) |
| 19 | the SCMI polling wait (Z `core.c:162-168,134`) | before the kernel runs, every SCMI message is polled, and the wait loop `while (!scmi_transport_channel_is_free(...))` has no timeout | n/a | A reply that never comes (for example no M7 agent in the SM config) would hang the image **before `main()`**; the Linux side sees nothing | read from source (loop); inferred (cause) |

hal_nxp's other pieces in the link (`fsl_common.c`, `fsl_common_arm.c`,
`fsl_cache.c`, `fsl_memcpy.S`, `fsl_memset.S`) are helper code with no init
entry. `SystemInit()` of `system_MIMX9596_cm7.c:75-82` (H) only sets the
CPACR FPU bits and is not called by Zephyr (a grep of `soc/nxp/imx`,
`arch/arm/core/cortex_m` and `modules/hal_nxp` finds no call site); the map of
the EVK build lists `.text.SystemInit` among the discarded input sections
(read from source). So hal_nxp's MCUX layer adds no boot-time register write
beyond the LPUART3 register init of row 10 and the (empty) `MU_Init` of row 4.
No hal_nxp clock code runs: `fsl_clock.c` is not linked (read from source:
absent from the map), because the SCMI clock driver replaces it.

No `power-domain` is requested from the SM by this image. The SCMI power-domain
driver (`power_domain_arm_scmi.c`) is absent because `POWER_DOMAIN=n` (set by
`tests/board/imx95_m7/prj.conf`; the SoC defaults it on only under
`PM_DEVICE`, `Kconfig.defconfig.mimx95.m7:74-79`). `ARM_SCMI_POWER_DOMAIN_HELPERS`
only compiles `scmi_power_state_set/get`; nothing calls them (read from
source).

## 4. The branches that would touch the display (not in the shipped configs)

All read from source; each is off in both builds. Listed because one Kconfig
or devicetree change away.

| Trigger | What it does | Why it matters |
|---|---|---|
| `&mipi_dsi` enabled (so `MIPI_DSI_NXP_DWC` defaults to y) | `soc_init` (`soc.c:223-361`): `POWER_STATE_SET` on `DISPLAY` (13), poll until on; the same for `CAMERA` (3); **direct writes** `DPU_IRQSTEER->CHN_MASK[13] = 0x10249` (the display irqsteer, Linux's `displaymix_irqsteer` block) and `DISPLAY__BLK_CTRL_DISPLAYMIX->PIXEL_LINK_CTRL` (PL0 enable and valid); then `CLOCK_RATE_SET` and enable on `VIDEOPLL1_VCO` (18) and `VIDEOPLL1` (19); parent and rate on `DISP1PIX` (80), `MIPIPHYPLLBYPASS` (67), `MIPITESTBYTE` (69) | If the SM granted the M7 `PD_DISPLAY` set rights, the MMIO writes would overwrite Linux's irqsteer mask word and pixel-link control, which can drop Linux's vblank/latch interrupts. Under the shipped Verdin SM (M7 has no display line in LM1, [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4) the first `POWER_STATE_SET` is refused with `-EACCES` and `soc_init` returns before the MMIO writes and the clock calls (inferred from §9.4 and the sequence in `soc.c`). Linux's LVDS path does not use `VIDEOPLL1` or `DISP1PIX` ([imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) §2.1 and §8 row 7), so the clock half is harmless to LVDS but not to a DSI user |
| `&enetc_psi0` (or another NETC child) enabled with `ETH_NXP_IMX_NETC` | `soc_init` (`soc.c:182-221`): power `NETC` (18) on, set `ENETREF` parent and 250 MHz | not display; Linux's Ethernet uses the NETC domain on this board (Linux DT not re-read here) (read from source) |
| `CONFIG_PM_DEVICE=y` | the SoC then defaults `POWER_DOMAIN=y` (`Kconfig.defconfig.mimx95.m7:76-77`), so `power_domain_arm_scmi.c` instantiates `disp_mix` (13) and `netc_mix` (0x12), which the dtsi leaves enabled. `pm_device_driver_init` (`subsys/pm/device.c:386-431`) runs `RESUME` at `PRE_KERNEL_1`, which is `POWER_STATE_SET` ON | Setting `DISPLAY` ON; a no-op while Linux holds it on, refused without a grant. Never set OFF (`SUSPEND` only runs on a PM action). The `prj.conf` says `POWER_DOMAIN=n` for this reason |
| `nxp,flexcan`, `nxp,mcux-i2s` or `nxp,micfil` node enabled | `soc_init` sets a CAN root parent to `SYSPLL1_PFD1_DIV2` and its rate; for SAI/PDM it sets `AUDIOPLL1_VCO` and `AUDIOPLL1` rates and enables | `SYSPLL1_PFD1_DIV2` is also the parent Linux's dtsi gives `DISPAPB` ([imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) §2.1). A parent or rate set on the CAN root changes only that root (display-clocks §4.3, root rate: divider of one root), so it does not retune `DISPAPB`, but it is a write to a clock family Linux shares |
| `imx95_m7_scanout`, `_latch`, `_scene` and the engine overlay app (`&dpu` enabled) | `display_socionext_dpu` `dpu_init` writes DPU registers (display irqsteer line 215) | these apps are scanout tests, not passive images, and are out of this note's scope; their DT enables the DPU on purpose |

## 5. Could starting such an image disturb the Linux display?

Inferred, from §3-§4, for the minimal `tests/board/imx95_m7` image as built
for either board target, with `POWER_DOMAIN=n`, no DSI, NETC, CAN, SAI or PDM
node and the Verdin SM configuration of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)
§9 (stand-in for the board's SM, §7):

1. **Clocks.** The image's only SCMI clock write is the enable of the
   LPUART3 root (ID 142), never a rate or parent set. It is not a display
   clock, and an enable is aggregated per LM, so it cannot gate anything
   Linux enabled. No display clock (75, 76, 78, 80, 37, 38, 18, 19, 66-69) is
   named by any boot code that is linked. **Cannot change a display clock.**
2. **Power domains.** No `POWER_STATE_SET` is emitted: the DSI and NETC
   blocks of `soc_init` and the SCMI power-domain driver are not linked
   (row 14, 15, §2). **Cannot change `DISPLAY` or `CAMERA`.**
3. **Pins.** The image writes the mux and pad control of `GPIO_IO14/15` (and
   the RX daisy), which Verdin uses as the CTS/RTS pads of Linux's UART_2
   (`lpuart8`) and which the Verdin SM config shares between M7 and AP-NS. The
   SM would allow it (inferred). No display pad (backlight PWM, backlight
   enable, LVDS) is among them. **Cannot change a display pin; can change
   UART_2 flow control if Linux has it enabled.**
4. **Display blocks and interrupts.** No MMIO write to the DPU, `dispmix_csr`,
   `lvds_csr` or the display irqsteer. The one irqsteer the image writes is
   the M7's own `0x44680000` (identity inferred, row 8).
5. **Other Linux-visible effects.** The CPU sleep-mode message for the M7's
   own core (row 16) may change how the SM counts the M7 for system sleep,
   not scanout; the SM's handling was not read. A silent SCMI reply would
   hang the M7 before `main()` (row 19), which hurts the test, not Linux.

**Conclusion (inferred):** starting the minimal image as shipped could **not
disturb the Linux display**. Its boot-time reach into shared resources is the
LPUART3 clock enable, the SCMI version/attribute reads, the CPU sleep-mode
call and the two UART pads. It does not reach a display clock, power domain
or display pad. What it can disturb is the UART_2 pad configuration. The
conclusion rests on the Verdin SM granting the M7 nothing display-related,
and it holds even if the SM granted more, because no display call is linked.
It does **not** cover the remoteproc start itself, which the SM refuses
(gate closed, [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.5),
nor the apps that enable `&dpu`.

## 6. Kconfig and devicetree changes that make the image provably passive

Each change is inferred to remove the action named. None was built, so none
is shown to link (the apps are not edited by this note).

| Change | Removes | Cost |
|---|---|---|
| Keep `&mipi_dsi`, `&enetc_psi0`, `&flexcan*`, `&sai*`, `&micfil` disabled, and check the generated `.config` after every build: fail if `CONFIG_MIPI_DSI_NXP_DWC`, `CONFIG_ETH_NXP_IMX_NETC` or `CONFIG_POWER_DOMAIN` is `y` | the only branches that could reach display power, clocks or MMIO (§4) | none; this is the shipped state, so the guard only keeps it |
| `CONFIG_NXP_SCMI_CPU_DOMAIN_HELPERS=n` (the `imx95_m7_scmi_probe` app already sets it, with `CONFIG_POWER_DOMAIN=n`, `CONFIG_PM=n`, `CONFIG_PM_DEVICE=n`) | row 16, the CPU sleep-mode message | none for the minimal image |
| Pad and clock free console: `CONFIG_SERIAL=n`, `CONFIG_UART_CONSOLE=n`, `CONFIG_CONSOLE=n`, `&lpuart3 { status = "disabled"; }` | rows 9, 10, 11, 12: the clock enable and the two pad writes | the log must go elsewhere (the rpmsg or shared-memory ring of [imx95-m7-console.md](imx95-m7-console.md)). The UART path has no pad-free form: `pinctrl_apply_state` on a node without `pinctrl-0` should return an error and fail the UART init (inferred, not read) |
| `CONFIG_ARM_SCMI=n` (overriding the board defconfig's `y`; the clock-control and pinctrl drivers follow) after the console is off | rows 6, 7: all SCMI traffic, including version reads | no SCMI client at all; only valid once no driver needs a clock or pin |

With all four, the image emits no SCMI message and writes only M7 core
registers, the NVIC, `0x44680000` and the MU enables on the M7's own MU sides
(inferred; not built). The minimal image as shipped needs the UART, so the
lowest-risk form that still prints is: the first and second rows, and the
UART pad shared with Linux accepted as the cost (§5, item 3). If UART_2
flow control matters to a test, give LPUART3 pads that Linux does not use,
which needs the Mallow pad map ([imx95-m7-console.md](imx95-m7-console.md)
lists it as not read).

## 7. Limits

- The SM that runs on the board is not the NXP `af1e3702` commit and may not
  be the Toradex `9e555333` commit (the BSP 7.8.0 `SRCREV` is not shown,
  [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2). SM-side checks
  quoted here are from `af1e3702`; Verdin rights are from the Toradex file.
- The mapping from `.cfg` lines (`OWNER`, `ACCESS`, `api=all`) to the
  agent's generated `clkPerms`, `pinPerms`, `daisyPerms` and `cpuPerms`
  arrays was not read. Every "permitted" in §3 is therefore inferred.
- `PROTOCOL_VERSION`, `PROTOCOL_ATTRIBUTES` and `NEGOTIATE_PROTOCOL_VERSION`
  handlers of the base, power, system and pinctrl protocols were not read. Only
  the clock and CPU handlers were.
- The Linux Verdin/Mallow device tree was not re-read: that Linux's UART_2
  uses `GPIO_IO14/15` for CTS/RTS comes from
  [imx95-m7-console.md](imx95-m7-console.md) (read from source there), and
  whether Linux enables flow control on it at runtime is not known.
- Nothing was run on hardware. Boot timing was not measured.

## 8. Not done

- No change to `tests/board/**`, `README.md` or any other doc.
- No variant of the image was built; §6 is a proposal.
- The MMIO behaviour of an M7 access to a block outside its TRDC domain (bus
  fault or not) was not read.
