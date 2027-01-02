# RT1170 cm7 memory regions, placement, cache and clock in Zephyr v4.5.0 (read from source)

Host-only source read, 2026-12-24. No board access, no measurement.

**Source reading in support of portability and timing evidence only.** It
never counts toward M1 to M3, and the choice of the
M3-06 third target stays with the owner.

Support for the blend bench of plan #490 (`docs/precomposition-design.md` §9): it must put each case's buffers in SDRAM, OCRAM or DTCM and say which.

Tree: Zephyr `v4.5.0` (`VERSION` 4.5.0) at `/opt/zephyrproject/zephyr`. All paths below are relative to it. Target `mimxrt1170_evk/mimxrt1176/cm7`, revisions `A` and `B` (`boards/nxp/mimxrt1170_evk/board.yml:7-12`, default revision `B`).

Tags: **read from source** = stated by the cited line. **inferred** = my reading, not shown by any one line. Nothing here is observed on a board.
Abbreviations: `B/` = `boards/nxp/mimxrt1170_evk/`, `D/` = `dts/arm/nxp/imxrt/imxrt11xx/`, `S/` = `soc/nxp/imxrt/`.

## 1. Memory regions of the cm7 (revisions A and B)

The cm7 DTS `B/mimxrt1170_evk_mimxrt1176_cm7.dts` is shared by both revisions. Overlay `..._cm7_A.overlay` changes only the audio codec on `lpi2c5` (lines 1-14), so revision A has the base DTS plus `B/mimxrt1170_evk.dtsi`. Overlay `..._cm7_B.overlay` replaces the flash. **read from source.**

| Region | Base | Size | Rev A | Rev B | Source (**read from source**) |
|---|---|---|---|---|---|
| ITCM (`itcm`, memory-region `ITCM`) | 0x00000000 | 256 KiB | same | same | `D/nxp_rt11xx_cm7.dtsi:79-83` |
| DTCM (`dtcm`, memory-region `DTCM`) | 0x20000000 | 256 KiB | same | same | `D/nxp_rt11xx_cm7.dtsi:85-89` |
| OCRAM1 (`ocram1`, region `OCRAM1`) | 0x20240000 | 512 KiB | same | same | `D/nxp_rt1170.dtsi:18-22` |
| OCRAM2 (`ocram2`, region `OCRAM2`) | 0x202c0000 | 512 KiB | same | same | `D/nxp_rt1170.dtsi:24-28` |
| OCRAM (M4-shared alias, `ocram`, region `OCRAM`) | 0x20200000 | 256 KiB | same | same | `D/nxp_rt11xx.dtsi:991-995` |
| SDRAM (`sdram0`, SEMC CS0, W9825G6KH-5I) | 0x80000000 | 64 MiB | same | same | `B/mimxrt1170_evk_mimxrt1176_cm7.dts:37-41` |
| FlexSPI flash AHB window | 0x30000000 | 16 MiB | yes | 64 MiB | A: `B/mimxrt1170_evk.dtsi:280`; B: `B/..._cm7_B.overlay:26` |
| Flash part (`zephyr,flash`) | 0x30000000 | 16 MiB (`is25wp128`, jedec 9d 70 18) | A | 64 MiB (`w25q512nw`, jedec ef 60 20) | A: `B/mimxrt1170_evk.dtsi:284,288,292,294-296`; B: `B/..._cm7_B.overlay:29,32,33,37-39` |
| `slot0_partition` (`zephyr,code-partition`) | flash+0x20000 | 7 MiB | A | B | A: `B/mimxrt1170_evk.dtsi:319-322`; B: `B/..._cm7_B.overlay:62-65` |

Notes, all **read from source** unless marked:
- ITCM/DTCM here are DTS reg sizes of 256 KiB each (`D/nxp_rt11xx_cm7.dtsi:81,87`). The parent `flexram` node has 16 banks of 32 KiB (`:75-76`). **inferred:** the DTS sizes are what the linker and MPU use; whether the FlexRAM bank split actually gives 256+256 KiB on the board depends on the fuse/boot ROM default and was not checked here (no flexram driver file found at `drivers/memc/memc_nxp_flexram.c`).
- Base addresses of ITCM/DTCM are the M7 view (`D/nxp_rt11xx_cm7.dtsi:32-34`, "ITCM & DTCM are available only to the M7 core").
- The two OCRAM banks are contiguous in the DTS: 0x20240000+512K = 0x202c0000. **inferred** from the addresses.
- `chosen` of the shared cm7 DTS (`B/mimxrt1170_evk_mimxrt1176_cm7.dts:22-35`):

| chosen | Rev A | Rev B | Source |
|---|---|---|---|
| `zephyr,sram` | `sdram0` (64 MiB at 0x80000000) | `sdram0` | `.dts:23` |
| `zephyr,dtcm` | `dtcm` | `dtcm` | `.dts:24` |
| `zephyr,itcm` | `itcm` | `itcm` | `.dts:25` |
| `zephyr,flash` | `is25wp128` (16 MiB) | `w25q512nw` (64 MiB) | A: `.dts:30`; B: `..._cm7_B.overlay:10` |
| `zephyr,flash-controller` | `ext_flash_ctrl` | `ext_flash_ctrl` | `.dts:29`, `_B.overlay:9` |
| `zephyr,code-partition` | `slot0_partition` | `slot0_partition` | `.dts:31`, `_B.overlay:11` |
| `zephyr,console` / `zephyr,shell-uart` | `lpuart1`, 115200 | same | `.dts:26-27`, `:98-101` |
| `zephyr,cpu1-region` | `ocram` (0x20200000) | same | `.dts:33` |

- Consequence (**inferred** from `zephyr,sram = &sdram0` and `S/imxrt11xx/linker.ld:10-21`): the kernel's default RAM (`.data`, `.bss`, `.noinit`, stacks, heap) is in SDRAM at 0x80000000, not OCRAM. A static array in a bench app is in SDRAM unless it is given a section (section 2).
- `B/mimxrt1170_evk_mimxrt1176_cm7.yaml:14` says `ram: 256` and `flash: 16384` (A); the B yaml says `ram: 65536`, `flash: 65536` (`..._cm7_B.yaml:14-15`). **read from source**: these are twister metadata in KiB, not the DTS regions. **inferred:** the A `ram: 256` figure does not match `zephyr,sram` (64 MiB); do not size buffers from it.
- Dependency for SDRAM: `zephyr,sram` in SDRAM requires the XMCD in the boot header (section 5).

## 2. Placing a buffer in a given region

All **read from source** unless marked.

1. **Region nodes with `zephyr,memory-region`.** `itcm`, `dtcm`, `ocram`, `ocram1`, `ocram2` carry `compatible = "zephyr,memory-region"` (lines in section 1). `sdram0` does not: it is the chosen `zephyr,sram`.
2. **The linker emits one NOLOAD output section per such node, named after the `zephyr,memory-region` string**, with input `*(NAME)` and `*(NAME.*)`, kept (`include/zephyr/linker/devicetree_regions.h:215-224`; the cmake linker does the same through `zephyr_linker_dts_memory` / `zephyr_linker_dts_section`, `cmake/linker_script/arm/linker.cmake:92-95,306-309`, `cmake/modules/extensions.cmake:6002-6012,6076-6105`). The Cortex-M GNU linker script calls `LINKER_DT_REGIONS()` and `LINKER_DT_SECTIONS()` (`include/zephyr/arch/arm/cortex_m/scripts/linker.ld:102,415`).
3. So an app puts a buffer in the section named `OCRAM1`, `OCRAM2`, `OCRAM`, `ITCM` or `DTCM` with `Z_GENERIC_SECTION(OCRAM2)` or `__attribute__((section("OCRAM2")))`. **inferred** from 2 (no sample read). The section is NOLOAD: the buffer is not initialised and not zeroed by the loader; the app writes it before use. Stated by the `(NOLOAD)` at `devicetree_regions.h:216`.
4. **DTCM has dedicated section tags too:** `__dtcm_data_section`, `__dtcm_bss_section`, `__dtcm_noinit_section` (`include/zephyr/linker/section_tags.h:35-37`) map to `.dtcm_data`, `.dtcm_bss`, `.dtcm_noinit` (`include/zephyr/linker/sections.h:52-54`), gathered by the DTCM group when `zephyr,dtcm` is chosen and okay (`include/zephyr/arch/arm/cortex_m/scripts/linker.ld:351-363`). `.dtcm_bss` is zeroed and `.dtcm_noinit` is not (**inferred** from the `NOLOAD` on the noinit section, and from BSS naming). The `DTCM` memory-region section (item 2) is a second way into the same memory; both exist. **inferred:** prefer one tag per bench buffer so the two do not overlap in the map.
5. **ITCM code:** `__itcm_section` = `.itcm` (`section_tags.h:34`, `sections.h:50`), gathered at `linker.ld:150-166`. Not needed for a data bench; relevant only if the blend loop is run from ITCM to remove the flash/I-cache effect. By default code is XIP from flash: `FLASH_MCUX_FLEXSPI_XIP_MEM` defaults to `"ITCM"` on M7 (`S/Kconfig.defconfig:89-90`) (this names the XIP memory type for the flash driver; **inferred** that code itself runs from the FlexSPI window at 0x30000000 with I-cache on).
6. **ITCM-ish "quick access" sections** from the MCUX HAL (`CodeQuickAccess`, `DataQuickAccess`) are collected by `S/imxrt11xx/quick_access_code.ld` and `quick_access_data.ld` (`S/imxrt11xx/CMakeLists.txt:43-44`); `DataQuickAccess` goes to the initialised-data region (`quick_access_data.ld:10-15`), which is SDRAM here. Not a way to reach DTCM.
7. **MPU gate (important).** The OCRAM/SDRAM/TCM regions only work if the board MPU table maps them (section 3). OCRAM1, OCRAM2 and SDRAM are mapped; `ocram` (M4 alias) too. With the unmapped catch-all on (`B/Kconfig.defconfig:17-19`), any other address is no-access (`arch/arm/core/mpu/Kconfig:54-62`), so a bench buffer outside the regions above faults.
8. **Alignment of region sections:** none stated. **inferred:** for the D-cache-maintenance case, align buffers to the 32-byte cache line (`D/nxp_rt11xx_cm7.dtsi:23`, `d-cache-line-size = <32>`) and size them to a multiple of 32. Also see CMSIS by-address maintenance, which operates on lines.

## 3. Default I-cache, D-cache and MPU attributes

All **read from source** unless marked.

- Config: `CONFIG_DCACHE` and `CONFIG_ICACHE` default `y` where the CPU has them (`arch/Kconfig:1364-1376`); the RT11xx M7 selects `CPU_HAS_ICACHE`/`CPU_HAS_DCACHE` (`S/imxrt11xx/Kconfig:13-14`). `CACHE_MANAGEMENT` defaults `y` on the M7 (`S/Kconfig.defconfig:84-87`). The board cm7 defconfig sets none of these (`B/mimxrt1170_evk_mimxrt1176_cm7_defconfig:7-12`: CONSOLE, UART_CONSOLE, SERIAL, GPIO, ARM_MPU, HW_STACK_PROTECTION).
- Enabled at boot: `sys_cache_instr_enable(); sys_cache_data_enable();` in the SoC init for the cm7, **before** `clock_init()` (`S/imxrt11xx/soc.c:867-874`). Both map to `SCB_EnableICache/DCache` (`arch/arm/core/cortex_m/cache.c:20,80`). So both caches are on from reset into `main()`. **inferred** that nothing later turns them off in a plain app (no `sys_cache_*_disable` call in `soc.c`).
- Cache line: 32 bytes (`D/nxp_rt11xx_cm7.dtsi:23`). Cache sizes are not given in the Zephyr tree I read; **not known from source**. NXP's [i.MX RT1170 fact sheet](https://www.nxp.com/docs/en/fact-sheet/i.MX-RT1170-FS.pdf), cited by [`rt1170-blend-cache-clean-source.md`](rt1170-blend-cache-clean-source.md), lists a 32 KiB I-cache and a 32 KiB D-cache for the cm7, and 16 KiB for each of the two caches of the cm4 (read 2027-01-02). **inferred** for this board until `CCSIDR` is read on it.
- Board MPU table: `CONFIG_BOARD_NXP_SPECIFIC_MPU_SETTINGS` defaults `y` on M7 (`boards/nxp/common/mpu/Kconfig:7-9`) and is sourced by `B/CMakeLists.txt:7` through `boards/nxp/common/mpu/mpu.cmake:4-5`. Catch-all no-access/XN region is on (`B/Kconfig.defconfig:17-19`).
- Regions programmed (`boards/nxp/common/mpu/rt11xx_cm7_mpu_regions.c`), attribute macros from `include/zephyr/arch/arm/mpu/arm_mpu_v7m.h:132-155`:

| Region | Table line | Attribute | Meaning |
|---|---|---|---|
| ITCM | `:153-154` | `REGION_ITCM_ATTR` (`:42-43`) | Normal, non-cacheable, P_RW, executable (XN clear) |
| DTCM | `:158-159` | `REGION_RAM_NOCACHE_ATTR` (`arm_mpu_v7m.h:138-139`) | Normal, non-cacheable, XN |
| OCRAM (M4 alias) | `:163-164` | `ARM_MPU_SRAM_REGION_ATTR` | see below |
| OCRAM1 low/high 256K+256K | `:168-171` | `ARM_MPU_SRAM_REGION_ATTR` | see below |
| OCRAM2 low/high 256K+256K | `:175-178` | `ARM_MPU_SRAM_REGION_ATTR` | see below |
| SDRAM 64 MiB | `:182-183` | `ARM_MPU_SRAM_REGION_ATTR` | see below |
| QSPI flash window | `:198-199` | `REGION_FLASH_ATTR` (`arm_mpu_v7m.h:141-146`) | Normal, write-through, read-only (privileged and user) |
| Peripheral 0x40000000, 512 MiB | `:212-213` | `REGION_IO_ATTR` (`arm_mpu_v7m.h:155`) | Device, XN |

- `ARM_MPU_SRAM_REGION_ATTR` is `REGION_RAM_ATTR` unless `CONFIG_ARM_MPU_SRAM_WRITE_THROUGH` (`rt11xx_cm7_mpu_regions.c:28-32`). `REGION_RAM_ATTR` = Normal, outer+inner write-back, read/write-allocate, **non-shareable**, P_RW/U_NA, XN added when `CONFIG_XIP` (`arm_mpu_v7m.h:132-134`).
  - Therefore SDRAM and OCRAM1/2 are **cacheable write-back (D-cache on)** by default. DTCM and ITCM are non-cacheable. (**read from source** for the attributes; the statement "the D-cache is therefore in play for SDRAM and OCRAM" is **inferred**.)
  - `CONFIG_ARM_MPU_SRAM_WRITE_THROUGH` default is not shown in the files read; **not known from source**. **inferred:** off unless an app sets it.
  - **inferred:** `CONFIG_XIP` is on for this target (code runs from the FlexSPI window, `slot0_partition` is the code partition); I did not find a `select XIP` line, so confirm in the build's `.config`. If XIP were off, SDRAM would also be executable.
- The region table asserts power-of-two size and alignment at build time (`:52-57,119-144`). OCRAM1/OCRAM2 are mapped as two halves because each bank is 512 KiB but starts at a multiple of 256 KiB only (`:85-103`).
- Consequence for the bench (**inferred**): SDRAM and OCRAM reads/writes go through the 32-byte-line D-cache with write-back. A blend over a buffer larger than the D-cache streams through it; a writer other than the CPU (a display DMA) needs `sys_cache_data_flush_range` before it can see the data, and a reader of DMA-written data needs `sys_cache_data_invd_range` (`arch/arm/core/cortex_m/cache.c:59,66`). Timing "blend+sync" is meaningful only on SDRAM/OCRAM cases; DTCM has no cache to maintain.
- Not set by the table (**inferred** from absence): there is no non-cacheable alias of SDRAM or OCRAM. For an uncached comparison the app would need `CONFIG_ARM_MPU_SRAM_WRITE_THROUGH` (write-through, not uncached) or a dynamic MPU region; none is in the default config.

## 4. Core clock

All **read from source**.
- `clock_init()` is `__weak` in the SoC (`S/imxrt11xx/soc.c:132`), called after caches are enabled (`:874`). The board does not override it in the files read (`B/` has no `clock_init`; **inferred** from a directory listing of `B/`).
- Sequence: M7 root first switched to the 48 MHz/2 RC oscillator (`soc.c:206-215`), then ARM PLL initialised when `CONFIG_INIT_ARM_PLL` (default `y`, `S/Kconfig:194-198`; `soc.c:247-249`), then the M7 root is set to the ARM PLL output with divider 1 (`soc.c:336-341`).
- ARM PLL parameters for the RT1170: `loop-div = <166>`, `post-div = <2>` (`D/nxp_rt1170.dtsi:10-13`). Formula in the binding comment: `Fout = 24MHz * loop-div / (2 * post-div)` (`D/nxp_rt11xx.dtsi:215-216`; crystal 24 MHz at `:55`). 24 × 166 / (2 × 2) = **996 MHz**; with root divider 1 that is a 996 MHz cm7 core (arithmetic **inferred**).
- Matches `SYS_CLOCK_HW_CYCLES_PER_SEC` = `996000000` for `SOC_MIMXRT1176_CM7` (`S/imxrt11xx/Kconfig.defconfig:14-15`), the systick-based tick rate. **Caveat (inferred):** that constant is documented for SysTick; if `CONFIG_CORTEX_M_SYSTICK` is not the timer (the board enables GPT as an option, `B/mimxrt1170_evk_mimxrt1176_cm7.dts:146-156`) the constant is not defined by this block. The DWT cycle counter runs at the core clock either way (**inferred**; covered by the separate cm7-dwt-source item).
- Not known from source: whether the RT1176 on the board is the 1 GHz-capable grade or a lower speed grade (fuse), and the voltage mode chosen by `ADJUST_DCDC`/`DCDC_VALUE` (`S/Kconfig:187-192`, default value `0x13` at `S/imxrt11xx/Kconfig.defconfig:25-26`). The clock the part really runs at is a board observation, not a source fact.
- SEMC clock: the XMCD names a 198 MHz SDRAM clock (`B/xmcd/xmcd.c:24-27`, `0xC60001A1`). A comment in `soc.c:228` warns that when a DCD is used the SEMC clock source must not be changed by `clock_init` (comment only; **read from source**).

## 5. Does SDRAM init depend on a DCD/XMCD in the boot header?

- **Yes, XMCD (not DCD), by default, on the cm7 of both revisions** (**read from source**):
  - `EXTERNAL_MEM_CONFIG_DATA` defaults `y` on M7 (`B/Kconfig.defconfig:9-10`); `NXP_IMX_EXTERNAL_SDRAM` defaults `y` on M7 (`:12-13`).
  - `DEVICE_CONFIGURATION_DATA` (the DCD) is a separate option with no default (`S/Kconfig:103-109`); XMCD `depends on !DEVICE_CONFIGURATION_DATA` (`:111-113`). `B/CMakeLists.txt` compiles `xmcd/xmcd.c` with `XIP_BOOT_HEADER_XMCD_ENABLE=1` when XMCD is on (`:29-33`). The `dcd/` directory exists but no board CMake line compiles it (**inferred** from `B/CMakeLists.txt`).
  - XMCD content: tag 0xC, SEMC, "Simplified" option, SDRAM clock 198 MHz, CS0 size 64 MiB, port size 32-bit (`B/xmcd/xmcd.c:16-31`). Placed in section `.boot_hdr.xmcd_data` (`:13`) at `EXTERNAL_MEM_CONFIG_OFFSET` 0x1040 for FlexSPI NOR boot (`S/Kconfig:122-129`; for the 118x series it is 0x800, not our part).
  - The same board CMake warns when `zephyr,sram` is at 0x80000000 and XMCD is not included: "This configuration may not boot" (`B/CMakeLists.txt:34-46`).
- So SDRAM is initialised by the boot ROM from the XMCD in the image, before the first Zephyr instruction (**inferred**: the ROM executes the XMCD; the source only shows the image carries it). A bench image built for this board therefore keeps the SDRAM; an image with a different boot header (for example a RAM-only or `NXP_IMXRT_BOOT_HEADER` disabled) would not have SDRAM unless something else initialises SEMC.
- The XMCD and flash configuration block files exist per revision: `B/xip/evkmimxrt1170_flexspi_nor_config.c` (A) and `B/xip/evkbmimxrt1170_flexspi_nor_config.c` (B) are selected by `BOARD_REVISION` (`B/CMakeLists.txt:17-28`). The XMCD file has no per-revision split (`B/xmcd/xmcd.c`). **read from source.**
- The boot header is only present when `NXP_IMXRT_BOOT_HEADER` is on: default `y` unless MCUboot or the second core build (`S/Kconfig:24-27`); boot device defaults to FlexSPI NOR (`:36-39`).

## 6. Summary for the blend bench (all **inferred** unless marked)

| Case buffer placement | How | Cacheable by default? |
|---|---|---|
| DTCM (≤ 256 KiB total, shared with stacks if the heap is moved) | `Z_GENERIC_SECTION(.dtcm_noinit)` or `DTCM` | No (`REGION_RAM_NOCACHE_ATTR`) |
| OCRAM1 / OCRAM2 (512 KiB each) | `Z_GENERIC_SECTION(OCRAM1)` / `OCRAM2` | Yes, write-back (`REGION_RAM_ATTR`) |
| SDRAM (64 MiB) | default (plain static array) or a plain `.bss`/`.noinit` | Yes, write-back |

- A1-A6 sizes: a full-screen ARGB8888 plane at 1920x1080 is 8,294,400 B (≈ 7.9 MiB), larger than OCRAM1+OCRAM2 combined (1 MiB), so the full-output dst/src of the large cases go to SDRAM (64 MiB); the small overlays (64x64 = 16 KiB, 256x256 = 256 KiB) fit OCRAM or DTCM. Arithmetic from the sizes in section 1; the case sizes themselves come from the plan text, not from this source read.
- `SDRAM` is also where the kernel's `.bss` is, so benchmark buffers and kernel data share the SEMC bus (**inferred**).

## 7. Left open (needs the board or other items)

- Actual FlexRAM bank split, cache sizes, speed grade and the running core clock: board observation.
- Whether `CONFIG_XIP=y` and `CONFIG_ARM_MPU_SRAM_WRITE_THROUGH` are off in a built image: check the generated `.config` in the bench-app build.
- The DWT availability and clock: item `cm7-dwt-source`.
