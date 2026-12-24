# Cortex-M7 DWT cycle counter on the i.MX RT1170 in Zephyr, read from source

Date: 2026-12-24. Host-only source read, no board run. Input for the
RT1170 blend bench (plan #490, item bench-app). Nothing here is measured.

Sources: Zephyr **v4.5.0** (`$ZEPHYR_WORKSPACE` = `/opt/zephyrproject`,
`zephyr/` at tag v4.5.0), `modules/hal/cmsis_6` and `modules/hal/nxp` of the
same workspace. Paths below are relative to `zephyr/` unless they start with
`modules/`. Tags: **read from source** = the file:line states it;
**inferred** = my conclusion from those lines or from the ARMv7-M
architecture, not stated in the files read.

## 1. Enable sequence

| Fact | Tag | Where |
|---|---|---|
| Step 1: set `DCB->DEMCR \|= DCB_DEMCR_TRCENA_Msk` ("Enable tracing"). | read from source | `arch/arm/include/cortex_m/dwt.h:85` (in `z_arm_dwt_init()`, `:82`) |
| `DCB_DEMCR_TRCENA_Msk` is defined by CMSIS_6 (legacy alias `CoreDebug_DEMCR_TRCENA_Msk`). | read from source | `modules/hal/cmsis_6/CMSIS/Core/Include/core_cm7.h:1697`, `:1987` |
| Step 2 (Cortex-M7 only, `CONFIG_CPU_CORTEX_M7`): read `DWT->LSR`; if the Present bit is set and the Access bit says locked, write `DWT->LAR = 0xC5ACCE55`. If LSR.Present is 0 nothing is written. | read from source | `dwt.h:46-69` (`dwt_access(true)`; unlock at `:61`); called from `z_arm_dwt_init()` at `:88` |
| `DWT_LSR_Present_Msk` / `DWT_LSR_Access_Msk` are reused from the ITM LSR masks (same offset 0xFB4). | read from source | `dwt.h:38-44`; ITM masks `core_cm7.h:1101-1105`; `DWT->LAR`/`LSR` fields `core_cm7.h:1146-1147` |
| Step 3: `DWT->CYCCNT = 0; DWT->CTRL \|= DWT_CTRL_CYCCNTENA_Msk` (`z_arm_dwt_init_cycle_counter()`, and the same two lines in `z_arm_dwt_cycle_count_start()`). | read from source | `dwt.h:100-104`, `:132-135`; `DWT_CTRL_CYCCNTENA_Msk` `core_cm7.h:1203`; `CYCCNT` `core_cm7.h:1123` |
| `__ASSERT` that `DWT->CTRL.NOCYCCNT == 0` (only active with `CONFIG_ASSERT`). | read from source | `dwt.h:109-110`; `core_cm7.h:1160-1161` |
| Read: `DWT->CYCCNT` (`z_arm_dwt_get_cycles()`). | read from source | `dwt.h:122-125` |
| All of the above exist only when `CONFIG_CORTEX_M_DWT=y`. | read from source | `dwt.h:30` |
| `CORTEX_M_DWT` is user-selectable only if `TIMING_FUNCTIONS` is off, and defaults to `y` when `TIMING_FUNCTIONS=y`; it depends on `CPU_CORTEX_M_HAS_DWT`. | read from source | `arch/arm/core/cortex_m/Kconfig:386-392` |
| RT11xx selects `CPU_CORTEX_M_HAS_DWT` (also `CPU_CORTEX_M7`, `CPU_HAS_DCACHE` for the cm7 variants). | read from source | `soc/nxp/imxrt/imxrt11xx/Kconfig:6`, `:21-47` |
| Nothing in boot calls `z_arm_dwt_init()` on its own: the only callers are `arch_timing_init()` and the null-pointer-detection hook (`CONFIG_NULL_POINTER_EXCEPTION_DETECTION_DWT`). So without timing functions the app must run steps 1-3 itself. | read from source | callers: `arch/arm/core/cortex_m/timing.c:94`, `arch/arm/core/cortex_m/debug.c:70` (grep over `arch/ kernel/ subsys/ drivers/`) |
| After `arch_timing_init()` + `arch_timing_start()` the counter is running at 0 and no extra register access is needed. | inferred | from `timing.c:92-101` |

Raw-register fallback for the bench (equivalent to the helper), all
**read from source** as above: set TRCENA; on M7 write 0xC5ACCE55 to LAR if
LSR says locked; `CYCCNT = 0`; set CYCCNTENA.

## 2. Zephyr timing API on this SoC

| Fact | Tag | Where |
|---|---|---|
| `arch/arm/core/Kconfig` selects `ARCH_HAS_TIMING_FUNCTIONS` when the CPU has DWT, so `TIMING_FUNCTIONS` is available on RT1170 cm7. | read from source | `arch/arm/core/Kconfig:36` |
| `timing_init/start/stop` dispatch to `board_timing_*`, else `soc_timing_*`, else `arch_timing_*`. | read from source | `subsys/timing/timing.c:22-28`, `:39-45`, `:69-75` |
| No `BOARD_HAS_TIMING_FUNCTIONS` / `SOC_HAS_TIMING_FUNCTIONS` is set under `soc/nxp` or `boards/nxp/mimxrt1170_evk`, so on this SoC the **arch (DWT) implementation is used**. | read from source | grep of `soc/nxp`, `boards/nxp/mimxrt1170_evk`: no hit |
| The arch implementation is DWT: `arch_timing_init()` = `z_arm_dwt_init()` + `z_arm_dwt_init_cycle_counter()`; `arch_timing_start()` zeroes and enables CYCCNT; `arch_timing_stop()` clears CYCCNTENA; `arch_timing_counter_get()` returns `DWT->CYCCNT`; `arch_timing_cycles_get()` is `(uint32_t)end - (uint32_t)start`. | read from source | `arch/arm/core/cortex_m/timing.c:92-116` |
| `timing_t` values are 32-bit DWT counts, wraparound-safe through the unsigned 32-bit subtraction, valid for one interval below one wrap (section 3). | read from source / inferred | `timing.c:113-116` (read); the "one wrap" limit is inferred |
| `timing_init()` is called at boot only if `TIMING_FUNCTIONS_NEED_AT_BOOT` is selected (e.g. by `THREAD_RUNTIME_STATS_USE_TIMING_FUNCTIONS`); otherwise the app calls `timing_init(); timing_start();` itself. | read from source | `kernel/init.c:582-585`, `kernel/Kconfig:451-453` |
| Zephyr ships a test that runs `arch_timing_init/start/stop/freq_get` on DWT targets. | read from source | `tests/arch/arm/arm_dwt_timing/src/main.c:12-28` |
| **Option for the bench:** `CONFIG_TIMING_FUNCTIONS=y` and `timing_init(); timing_start(); timing_counter_get() ... timing_cycles_get() ... timing_freq_get()` is enough; it is DWT-backed here. Raw DWT is only needed if the bench wants to avoid the 64-bit `timing_cycles_get` return or the Zephyr dependency. | inferred | from the rows above |

## 3. Width and wrap time

| Fact | Tag | Where |
|---|---|---|
| `DWT->CYCCNT` is `uint32_t`; `arch_timing_cycles_get()` casts to `uint32_t`. | read from source | `core_cm7.h:1123`; `timing.c:115` |
| RT1176 cm7 target clock: ARM PLL `loop-div = 166`, `post-div = 2`; Fout = 24 MHz * loop-div / (2 * post-div) = 24 * 166 / 4 = **996 MHz**. | read from source | `dts/arm/nxp/imxrt/imxrt11xx/nxp_rt1170.dtsi:10-12`; formula comment `nxp_rt11xx.dtsi:212-216`; arithmetic is mine |
| The M7 root clock is switched to `ARM_PLL_CLK` with divider 1 after the PLL is initialised. | read from source | `soc/nxp/imxrt/imxrt11xx/soc.c:339-341` (PLL init `:239-249`) |
| The SoC Kconfig states 996 MHz for the 1176 cm7 (`SYS_CLOCK_HW_CYCLES_PER_SEC`, under `CORTEX_M_SYSTICK`). | read from source | `soc/nxp/imxrt/imxrt11xx/Kconfig.defconfig:12-15` |
| The 1175 cm7 dtsi has `clock-frequency = <DT_FREQ_M(996)>`; the 1170 cm7 dtsi does not set a CPU `clock-frequency`. | read from source | `nxp_rt1175_cm7.dtsi:25`; `nxp_rt1170_cm7.dtsi` (no property) |
| Wrap time = 2^32 / 996 000 000 Hz = **4.312 s** (4 294 967 296 / 996e6 = 4.3125). At 1 GHz it would be 4.295 s; at the 528 MHz hal_nxp default, 8.13 s. | inferred | arithmetic from the 996 MHz above |
| Consequence: one timed region must stay below 4.3 s; for longer loops time per-iteration or read the counter at least once per wrap. A full-frame blend at MCU speed is expected well below that, but that is not measured. | inferred | |
| 996 MHz holds only if the app image keeps the default board/SoC clock setup (`CONFIG_INIT_ARM_PLL`, not overridden); the real value on the board is not read here and must be checked at run time (section 5). | inferred | `soc.c:247` gates PLL init on `CONFIG_INIT_ARM_PLL` (default y, `soc/nxp/imxrt/Kconfig:194-195`) |

## 4. Sleep and debugger behaviour

| Fact | Tag | Where |
|---|---|---|
| The DWT is enabled by software only (TRCENA + CYCCNTENA); Zephyr's helper never reads `DCB->DHCSR` for it, and no debugger step is part of the sequence. The only `DHCSR` use is an assert in the debug-monitor path. | read from source | `dwt.h:82-91`, `:100-104`; `dwt.h:152` (`z_arm_dwt_enable_debug_monitor`, not needed for CYCCNT) |
| A debugger need not be attached for CYCCNT to count; TRCENA/CYCCNTENA written by firmware suffice. A debugger that writes `DEMCR` can clear TRCENA when it detaches, which would stop access to DWT. | inferred | ARMv7-M architecture knowledge, not in the files read; confirm on the board |
| Zephyr itself documents nothing about CYCCNT during WFI. The architecture says CYCCNT counts processor clock cycles while the core clock runs; with a clock-gated WFI sleep it can halt, so cycle counts that include `k_sleep`/idle are not wall time. | inferred | not in the sources read |
| For the bench this is harmless: the blend loop is busy code with no WFI inside the timed region. Do not time across `k_msleep`/`k_busy_wait` that ends in idle, and do not use CYCCNT as a wall clock. | inferred | |
| Zephyr's own frequency calibration (third branch of `z_arm_dwt_freq_get`) compares DWT against `k_busy_wait(10 ms)`, i.e. against a busy loop and not a sleep. | read from source | `timing.c:46-86`, `:66` |

## 5. Run-time clock sources: which is the core clock

| Source | What it is on RT1176 cm7 | Tag | Where |
|---|---|---|---|
| `timing_freq_get()` / `arch_timing_freq_get()` | The DWT frequency. Order of choice: (1) `SystemCoreClockUpdate(); return SystemCoreClock` if `CMSIS_CORE_HAS_SYSTEM_CORE_CLOCK`; (2) else `sys_clock_hw_cycles_per_sec()` if `CORTEX_M_SYSTICK`; (3) else a calibration against `k_cycle_get_32()` over a 10 ms busy wait. | read from source | `timing.c:29-90` |
| Branch taken on RT1170 | `CMSIS_CORE_HAS_SYSTEM_CORE_CLOCK` is a hidden bool selected only by Nordic and set in the imxrt6xx defconfig, **not** by imxrt11xx, so branch 1 is not taken. Branch 2 applies when SysTick is the system timer; branch 3 when the GPT is. | read from source | `modules/cmsis_6/Kconfig:23-26`, `soc/nordic/Kconfig:52`, `soc/nxp/imxrt/imxrt6xx/Kconfig.defconfig:8`; absence for imxrt11xx by grep over `soc/nxp/imxrt/imxrt11xx` |
| Which system timer | EVK cm7 dts enables both `&gpt_hw_timer` and `&systick`. `MCUX_GPT_TIMER` has `depends on PM` and, when selected, forces `CORTEX_M_SYSTICK` off and `SYS_CLOCK_HW_CYCLES_PER_SEC` to 32768. With PM off (the default for a hello/bench app), SysTick is the system timer. | read from source | `boards/nxp/mimxrt1170_evk/mimxrt1170_evk_mimxrt1176_cm7.dts:146-156`; `drivers/timer/Kconfig.mcux_gpt:4-8`; `soc/nxp/imxrt/Kconfig.defconfig:28-34` |
| `sys_clock_hw_cycles_per_sec()` | `CONFIG_SYS_CLOCK_HW_CYCLES_PER_SEC`, a **build-time constant**: 996000000 for `SOC_MIMXRT1176_CM7` when SysTick is used. It is the *system timer* frequency; it equals the core clock only because SysTick uses the processor clock (`CLKSOURCE` bit, unless `external-clock-source`). With the GPT timer it is 32768 and is not the core clock. | read from source | `soc/nxp/imxrt/imxrt11xx/Kconfig.defconfig:12-15`; `drivers/timer/cortex_m_systick.c:19-21`; `soc/nxp/imxrt/Kconfig.defconfig:28-31` |
| `SystemCoreClock` (hal_nxp) | RT1176 cm7 defines `uint32_t SystemCoreClock = DEFAULT_SYSTEM_CLOCK` with `DEFAULT_SYSTEM_CLOCK = 528000000`, and `SystemCoreClockUpdate()` is an empty body marked `/* TBD */`. Zephyr's imxrt11xx `soc.c` does not assign it (grep: no `SystemCoreClock` in `soc/nxp/imxrt/imxrt11xx/*.c`). So it stays at 528 MHz, which is **wrong** for the 996 MHz core; do not use it. | read from source | `modules/hal/nxp/mcux/mcux-sdk-ng/devices/RT/RT1170/MIMXRT1176/system_MIMXRT1176_cm7.h:80`, `system_MIMXRT1176_cm7.c:73`, `:155-159` |
| `clock_control` API | CCM rev2 driver `nxp,imx-ccm-rev2`; its `get_rate` returns `CLOCK_GetRootClockFreq(root)` of the root passed in the subsystem argument (a peripheral root, selected by the `IMX_CCM_*` clock specifier). The M7 root (`kCLOCK_Root_M7`) is configured in `soc.c`; whether the driver exposes it as a subsystem was **not** found in the rows read. | read from source | `drivers/clock_control/clock_control_mcux_ccm_rev2.c:7`, `:515`, `:655`; `soc.c:341` |
| hal_nxp direct | `CLOCK_GetRootClockFreq(kCLOCK_Root_M7)` is the HAL call matching the root `soc.c` programs. Its body was not read. | inferred | `soc.c:339-341` for the root; body not read |

**Recommendation for the bench** (inferred): print three numbers at start:
the build-time `sys_clock_hw_cycles_per_sec()` (996 MHz expected, system timer
= core clock via SysTick), `timing_freq_get()` (same value via branch 2), and,
as the run-time cross-check, `CLOCK_GetRootClockFreq(kCLOCK_Root_M7)` from
hal_nxp. Convert cycles to time with the cross-checked value, and report the
frequency in the PRECOMPOSE-BENCH header. Do not use `SystemCoreClock`.
If the run-time root value differs from 996 MHz, the log must say so.

## 6. Open points for the board session

- Whether `DWT->LSR` reports Present on this part (the lock sequence is
  conditional) and whether CYCCNT really counts after only the firmware
  sequence: confirm by reading `DWT->CTRL`/`CYCCNT` twice.
- Real core frequency versus 996 MHz (section 3, 5).
- D-cache maintenance time, if wanted, is timed with the same counter; not
  covered here.

## Handoff notes

- Bench-app can use `CONFIG_TIMING_FUNCTIONS=y` (DWT-backed here) with no raw
  register code, or the 3-step raw sequence of section 1.
- Wrap 4.31 s at 996 MHz; time each case separately.
- Core clock: trust `CLOCK_GetRootClockFreq(kCLOCK_Root_M7)` / SysTick-based
  `sys_clock_hw_cycles_per_sec()`; never `SystemCoreClock` (528 MHz stale).
