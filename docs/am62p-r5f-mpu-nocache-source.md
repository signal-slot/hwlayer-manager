# A non-cacheable R5F MPU region over `.m3_shared` (source study for M3-03 option A, open question 4)

Source study, 2026-12-13. It answers open question 4 of [`m3-03-a53-producer-design.md`](m3-03-a53-producer-design.md)
(section 9): can the MCU R5F image on the Verdin AM62P get a non-cacheable MPU region over the shared section, with which
mechanism. **Nothing here is observed.** No board was used, nothing was built or run, nothing was measured, and no code,
design document or board definition is changed. It is also **not a display result and not an M3 pass.**

Related: [`m3-03-cache-coherency-source.md`](m3-03-cache-coherency-source.md) (the MPU table, `CONFIG_NOCACHE_MEMORY` not set
today), [`am62p-r5f-mmio-barriers-source.md`](am62p-r5f-mmio-barriers-source.md) section 1 (the same springboard, read for
another purpose), [`am62p-r5f-link-probe-run-report-2026-12-12.md`](am62p-r5f-link-probe-run-report-2026-12-12.md).

## Tags and pins

- **read from source**: read on 2026-12-13 in the file and lines named.
- **inferred**: concluded from what was read, or Arm architecture knowledge that was **not re-read here**. The Arm
  Architecture Reference Manual and the Cortex-R5 TRM were not read, so every statement about what the core does with an
  attribute, and the number of MPU regions of the core, is inferred.
- **not measured**: needs the board. All of it is open.

| Source | Pin |
|---|---|
| Zephyr | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (`/opt/zephyrproject/zephyr`, `git describe` = `v4.5.0`; the version `scripts/prepare-zephyr.sh` pins at line 18). Paths are relative to `zephyr/`. CMSIS: `modules/hal/cmsis` of the same workspace |
| yakogl `main` | `837305c42bae127c97cb7b1022990b3bc00a96d4`, shallow clone in the dependency cache. Its `driver/soc/ti/k3/am62px/` holds only the series Kconfig and the A53 files; **the R5F MPU setup is not in yakogl**, it is in this repository (below) |
| This repository | `10e1c2f4`: `tests/board/soc/ti/k3/am62px/`, `tests/board/boards/toradex/verdin_am62p/`, `tests/board/am62p_r5f_m3_03_link/` |

Zephyr pin caveat: `tests/board/boards/README.md` also names Zephyr commit `e53873cb` (`v4.5.0-5218`), which is in the same
checkout and is 5218 commits after the tag. Between the two, the files cited here for the MPU
(`arch/arm/core/mpu/*`, `include/zephyr/arch/arm/mpu/*`, `include/zephyr/arch/arm/cortex_a_r/mpu.h`,
`arch/common/nocache.ld`, `include/zephyr/dt-bindings/memory-attr/*`) have no diff (**read from source**: `git diff --name-only`
over those paths). `arch/Kconfig`, `arch/arm/core/Kconfig`, `arch/arm/core/cortex_a_r/cache.c`,
`include/zephyr/arch/cache.h` and the linker headers **do** differ; their line numbers below are the tag's, and the
differences were not read.

## 0. The finding that decides everything: this board has no Zephyr MPU

| Fact | Where | Tag |
|---|---|---|
| The board defconfig sets `CONFIG_ARM_MPU=n` and `CONFIG_CACHE_MANAGEMENT=y`. Its comment: the MPU is programmed once by the ATCM springboard; "any re-programming from DDR disables the MPU first, which makes DDR execute-never and kills the core". | `tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0_defconfig:4-10` | read from source |
| The springboard `boot_r5.S` programs seven regions with CP15 writes, enables `BR` (background region) and `M`, then jumps to `__start`. | `tests/board/soc/ti/k3/am62px/boot_r5.S:41-50`, `:54-68` | read from source |
| The seven regions: 0 Device `0x0` 2 GiB (strongly ordered, XN); 1 `0x9ba00000` 2 MiB, 2 `0x9bc00000` 4 MiB, 3 `0x9c000000` 8 MiB, all write-back write-allocate (`DRACR 0x030b`); 4 RAM console `0x9b910000` 64 KiB non-cacheable XN (`0x1308`); **5 `LINK_SHM` `0x9c600000` 2 MiB non-cacheable (`0x0308`)**; 6 ATCM `0x0` 32 KiB write-back. | `boot_r5.S:13-20`, `:33-36`, `:54-60` | read from source |
| `LINK_SHM` is the board's "link shared memory (same address on the A53)", a `memory@9c600000` node of 2 MiB with compatible `mmio-sram` only. It is chosen as `zephyr,ipc_shm`. It lies after `ddr1` (`zephyr,sram`, `0x9ba00000` + 12 MiB = `0x9c600000`), so it is **outside the linker's RAM region**, and it is the last 2 MiB of the 15 MiB firmware carve-out (`0x9b900000` + `0xf00000` = `0x9c800000`). | `verdin_am62p_am62p54_mcu_r5f0_0.dts:16-21`, `:43`, `:75-85` | read from source; the carve-out end is inferred arithmetic from the DTS header comment and the carve-out size in [`am62p-dt-source.md`](am62p-dt-source.md) |
| `arm_mpu_regions_r5.c` repeats the same table "documentation copy of what boot_r5.S programs" and is **not compiled**: `CMakeLists.txt` lists `soc_r5.c`, `boot_r5.S`, `rsc_table.c`, `soc_r5_fixups.c` only. | `tests/board/soc/ti/k3/am62px/arm_mpu_regions_r5.c:1-13`, `CMakeLists.txt:9-12` | read from source |
| The comments of `boot_r5.S` and the `.c` copy say `CONFIG_ARM_MPU_SKIP_ARCH_INIT` keeps the map. That option sits inside `if ARM_MPU` in Zephyr's Kconfig, and the board has `ARM_MPU=n`, so it is neither set nor needed: the comment is stale. | `arch/arm/core/mpu/Kconfig:111-118` (inside the `ARM_MPU` block that ends at `:121`); defconfig `:10` | read from source |
| With `CONFIG_ARM_MPU` unset, `z_arm_mpu_init()` is not called by the Cortex-A/R startup, so Zephyr programs nothing. | `arch/arm/core/cortex_a_r/prep_c.c:121-123` (`#ifdef CONFIG_ARM_MPU` around the two calls) | read from source |
| The DT `zephyr,memory-attr` nodes of the board (`RSC_TABLE` = `ATTR_MPU_RAM`, `RAM_CONSOLE` = `ATTR_MPU_RAM_NOCACHE`) are therefore **not consumed by anything**: `CONFIG_MEM_ATTR` defaults to `y` only `if ARM_MPU`. The RAM console is non-cacheable because of the springboard's region 4, not because of its DT attribute. | `...r5f0_0.dts:51-63`; `subsys/mem_mgmt/Kconfig:6-8`; `arm_mpu_regions_r5.c:39-41` ("static here, independent of DT memory-attr") | read from source; the consequence is inferred |
| Caches are enabled by `soc_early_init_hook`: `sys_cache_data_enable()` and `sys_cache_instr_enable()`, which do something only because of `CACHE_MANAGEMENT=y`. | `tests/board/soc/ti/k3/am62px/soc_r5.c:58-60`; defconfig `:4-6` | read from source |
| The link probe's `prj.conf` sets none of `ARM_MPU`, `NOCACHE_MEMORY`, `MEM_ATTR`, so it takes the board's `ARM_MPU=n`. | `tests/board/am62p_r5f_m3_03_link/prj.conf` (whole file) | read from source |
| Priority of overlapping regions: "higher region number takes priority". This is what makes region 5 (non-cacheable) win over region 3 (write-back, 8 MiB, covers `0x9c000000`-`0x9c7fffff`). | `arch/arm/core/mpu/arm_mpu_v7_internal.h:182-190` (comment in `mpu_buffer_validate`, Zephyr's own loop); the Arm rule itself: inferred | read from source (Zephyr's statement); the architecture rule is inferred |

**Consequence (inferred):** the memory at `0x9c600000`-`0x9c7fffff` is **already** Normal non-cacheable on the R5F, from the
first instruction after the springboard, with no Zephyr code involved. The design asks for "an MPU region that is
non-cacheable over `.m3_shared`" ([design section 4](m3-03-a53-producer-design.md), R5F row). The cheapest way to have one is to
**put `.m3_shared` inside `LINK_SHM`**. The Zephyr mechanisms below (1b, 1c) are only needed if it must live elsewhere.

## 1. Can the image get a non-cacheable region over a 64 KiB-aligned section in the carve-out, and how

### 1a. Recipe A (recommended): section inside the existing `LINK_SHM` region. No new MPU region, no Kconfig change

| Step | Source | Tag |
|---|---|---|
| A 64 KiB-aligned section at `0x9c600000` (2 MiB aligned) lies entirely in region 5. Region 5 is a power-of-two, naturally aligned region (2 MiB at a 2 MiB boundary), as `boot_r5.S` requires of every entry. | `boot_r5.S:59`; `arm_mpu_regions_r5.c:27-29` (comment: "ARMv7-R regions must be naturally aligned") | read from source; the Arm rule is inferred |
| To make the linker place a section there, turn the `link_shm` node into a Zephyr memory region. A node with compatible `zephyr,memory-region` gets a linker `MEMORY` entry `NAME : ORIGIN = reg addr, LENGTH = reg size` (flags default `rw`) and an output section `NAME (NOLOAD) : { KEEP(*(NAME)) KEEP(*(NAME.*)) } > NAME`, with the symbols `__NAME_start`, `__NAME_end`, `__NAME_size`. The property `zephyr,memory-region` (the name) is required by that compatible. | `include/zephyr/linker/devicetree_regions.h:178-185` (`_REGION_DECLARE`), `:215-226` (`_SECTION_DECLARE`), `:147-152` (compatible and symbol prefix `__NAME_`); `dts/bindings/base/zephyr,memory-region.yaml:8-12`; `include/zephyr/arch/arm/cortex_a_r/scripts/linker.ld:104` (`LINKER_DT_REGIONS()`) and `:390` (`LINKER_DT_SECTIONS()`) | read from source |
| The board already uses exactly this for `RSC_TABLE`, `RAM_CONSOLE` and `DRAM` (`ddr1`), and the console buffer is placed by `__attribute__((section(LINKER_DT_NODE_REGION_NAME(...))))`. | `...r5f0_0.dts:46-63`; `drivers/console/ram_console.c:27` | read from source |
| The new region does not overlap `DRAM`: `ddr1` ends at `0x9c600000`, the new one starts there. The linker's own RAM region stays `DT_CHOSEN_SRAM` (`ddr1`). | dts `:64-68`, `:82-85`; `arm_mpu_regions_r5.c:32` (`BUILD_ASSERT(DT_CHOSEN_SRAM_ADDR == 0x9ba00000)`) | read from source |

**Output section name.** The linker output section is `M3_SHARED` (the DT region name), not `.m3_shared`, because the region
generator names the output section after the region (`devicetree_regions.h:215-216`). The probe item and the ELF-reading tool must
use the **section name `M3_SHARED`** and the symbol `__M3_SHARED_start` (inferred from the macros; not built), or a linker
snippet must map `.m3_shared` input into that region (not read how; **inferred**: `zephyr_linker_sources(SECTIONS ...)` with
`.m3_shared (NOLOAD) : { KEEP(*(.m3_shared*)) } > M3_SHARED`).

**Minimal recipe A** (not built; for the probe-rings item to copy):

```dts
/* tests/board/am62p_r5f_m3_03_link/app.overlay (new file, probe only; the board file is not edited) */
&link_shm {
	compatible = "zephyr,memory-region", "mmio-sram";
	zephyr,memory-region = "M3_SHARED";
};
```

```conf
# prj.conf: nothing to add. The board's defconfig keeps CONFIG_ARM_MPU=n and CONFIG_CACHE_MANAGEMENT=y,
# and region 5 of the springboard (boot_r5.S:59) is the non-cacheable region.
# Do NOT set CONFIG_ARM_MPU=y, CONFIG_NOCACHE_MEMORY=y or CONFIG_MEM_ATTR=y (section 1b).
```

```c
#include <zephyr/devicetree.h>
#include <zephyr/linker/devicetree_regions.h>
#include <zephyr/toolchain.h>

#define M3_SHARED_SECTION \
	__attribute__((__section__(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(link_shm)))))

/* 64 KiB aligned, first object of the 2 MiB region: its address is 0x9c600000 */
static struct m3_shared shared M3_SHARED_SECTION __aligned(65536);
```

Variant without any linker work (**inferred** from the same facts, simplest, no new DT or section):
`#define M3_SHARED_BASE DT_REG_ADDR(DT_NODELABEL(link_shm))` and use `(volatile struct m3_shared *)M3_SHARED_BASE`. The
region is non-cacheable either way. It gives up what the section gives: an ELF symbol and a `p_memsz` the host tool can
read. If the section is `NOLOAD`, the ELF probably has no file contents for it and the R5F must write its own header at boot
and never rely on a zero value (**inferred**: `NOLOAD` in `devicetree_regions.h:215`; whether remoteproc's loader zero-fills a
`NOBITS` segment of a section outside the image's own `PT_LOAD` was not read, see
[`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md) 3b).

**Size caution (read from source arithmetic, for the planner).** Region 5 is 2 MiB. The design puts the header, both rings
**and both application buffers** in the one section (design section 3). Two RGB565 buffers at 1280 x 800 are 2 x 2,048,000 bytes,
about 3.9 MiB: they do **not** fit in `LINK_SHM`. The R5F never reads or writes the pixels in the design's variant
(design section 4, "R5F, application pixels: None"), so only the header and the rings need the non-cacheable region; the
buffers may sit in cacheable DDR (`DDR_C`) without a stale-line risk for the R5F (inferred). For the probe's "pixels reach the R5F intact" test, the R5F **does** read
pixels, so the probe's test area has to be inside `LINK_SHM` (a frame of up to about 1.9 MiB minus the rings: 1280 x 800 does not fit, 640 x 400 x 2 = 512,000 bytes does)
or the R5F has to invalidate before reading (section 4).

### 1b. Zephyr's own mechanism: `CONFIG_NOCACHE_MEMORY` and `__nocache`. Not available on this board as it is

| Step | Source | Tag |
|---|---|---|
| `CONFIG_NOCACHE_MEMORY` "depends on ARCH_HAS_NOCACHE_MEMORY_SUPPORT". For the Cortex-R family that symbol is selected only `if ARM_MPU && CPU_HAS_ARM_MPU && CPU_HAS_DCACHE`. The board has `ARM_MPU=n`, so **`NOCACHE_MEMORY` cannot be selected** (Kconfig reports the dependency unmet). | `arch/Kconfig:552-554`, `:895-896`; `arch/arm/core/Kconfig:58` (inside `CPU_AARCH32_CORTEX_R`, from `:46`); defconfig `:10` | read from source |
| `CPU_CORTEX_R5` selects `CPU_AARCH32_CORTEX_R`, `CPU_HAS_ICACHE`, `CPU_HAS_DCACHE`; the series selects `CPU_HAS_ARM_MPU`. So with `ARM_MPU=y` the symbol would be available. | `arch/arm/core/cortex_a_r/Kconfig:166-172`; `yakogl driver/soc/ti/k3/am62px/Kconfig:11-14` | read from source |
| With it on, `__nocache` expands to `__in_section_unique(nocache)`. The generic linker file `arch/common/nocache.ld` puts `*(.nocache)` and `*(.nocache.*)` into a `NOLOAD` output section in the **RAMABLE_REGION**, aligned by `MPU_ALIGN(_nocache_ram_size)` at the start and padded at the end (section `nocache_pad`), exporting `_nocache_ram_start/_end/_size`. It is included from `arch/common/CMakeLists.txt` when `CONFIG_NOCACHE_MEMORY`. | `include/zephyr/linker/section_tags.h:56-58`; `include/zephyr/linker/sections.h:68-71`; `arch/common/nocache.ld:12-27`, `:41-51`; `arch/common/CMakeLists.txt:88-91` | read from source |
| `MPU_ALIGN` on Cortex-A/R is `ALIGN(_region_min_align)` (`CONFIG_ARM_MPU_REGION_MIN_ALIGN_AND_SIZE`, default 32 with `ARM_MPU`), and rounds up to a power of two only if `MPU_REQUIRES_POWER_OF_TWO_ALIGNMENT`. Alignment to 64 KiB is therefore **not** automatic; a 64 KiB-aligned section needs `__aligned(65536)` on the object, which pads the `nocache` output section start up. | `include/zephyr/arch/arm/cortex_a_r/scripts/linker.ld:68-90`; `arch/arm/core/mpu/Kconfig:9-15` | read from source; whether `MPU_REQUIRES_POWER_OF_TWO_ALIGNMENT` is set for R5 was not looked up: inferred that the region size has to be a power of two anyway, because the ARMv7-R region size is `2^(SIZE+1)` (`arm_mpu_internal.h:72-75`) |
| The MPU entry for it comes from `static_regions[]`: `{ .start = &_nocache_ram_start, .size = &_nocache_ram_size, .attr = K_MEM_PARTITION_P_RW_U_NA_NOCACHE }`, programmed by `z_arm_configure_static_mpu_regions()`. The v7 attribute `NORMAL_OUTER_INNER_NON_CACHEABLE_NON_SHAREABLE` is `(1 << TEX_Pos)`: TEX=001, C=0, B=0. | `arch/arm/core/mpu/arm_core_mpu.c:78-85`, `:152-166`; `include/zephyr/arch/arm/mpu/arm_mpu_v7m.h:60`, `:138-139`; `include/zephyr/arch/arm/cortex_a_r/mpu.h:23-33` | read from source |
| Both calls are made at startup only `#ifdef CONFIG_ARM_MPU`: `z_arm_mpu_init()` then `z_arm_configure_static_mpu_regions()`. `z_arm_mpu_init()` **disables the MPU** (`arm_core_mpu_disable()`) and, with `NOCACHE_MEMORY`, cleans and invalidates the whole D-cache first, then reprograms every region from `mpu_config`. The springboard exists because this is fatal here. | `arch/arm/core/cortex_a_r/prep_c.c:121-123`; `arch/arm/core/mpu/arm_mpu.c:458-545` (the disable at `:488`, the cache clean at `:490-514`, the enable at `:545`); `boot_r5.S:5-11` | read from source |
| The escape hatch: `CONFIG_ARM_MPU_SKIP_ARCH_INIT` makes `z_arm_mpu_init()` return early when `SCTLR.M` is already set, with `static_regions_num = mpu_config.num_regions`; the static regions of `z_arm_configure_static_mpu_regions()` (including the nocache one) are then programmed by `arm_core_mpu_configure_static_mpu_regions()`. In that path `arm_core_mpu_disable()` is called only under `CONFIG_AARCH32_ARMV8_R` (`arm_core_mpu.c:152-166`), and the v7-R `region_init` zeroes the DRSR of the one region it rewrites. **Where those regions land (the next free numbers after `static_regions_num`) was not traced** through `mpu_configure_static_mpu_regions` (`arm_mpu.c:341-351` is only the wrapper): inferred. This is what the stale comment in `boot_r5.S` meant. It needs `ARM_MPU=y` and a compiled `mpu_config`/`mpu_regions` table (`arm_mpu_regions_r5.c` is written for that, but not built), and it brings the rest of Zephyr's static regions (kernel RAM, rodata, ...) along. | `arch/arm/core/mpu/arm_mpu.c:476-485`; `arm_core_mpu.c:152-166`; `arm_mpu_v7_internal.h:30-45` (`region_init` clears DRSR of the one region while it is rewritten); `arm_mpu_regions_r5.c:50-53` | read from source for the code; whether it is safe on this core with the DDR image (an in-place rewrite of a region the running code is in) was not tested: inferred, and it is the reason the board author chose the static springboard |
| The `__nocache` section lands in `ddr1` (`RAMABLE_REGION` = `zephyr,sram`), **not** in `LINK_SHM`, and the unnamed 2 MiB region 5 stays too. So even with 1b the section would be a **second**, separate non-cacheable region in the image's own RAM, not the one the A53 knows by a fixed address; the A53 would learn its address from the header / ELF. | `arm_mpu_regions_r5.c:32`; dts `:64-68` | read from source (placement); inferred (what the A53 needs) |

**Verdict 1b (inferred):** possible only after a board change that is outside this item (`ARM_MPU=y`,
`ARM_MPU_SKIP_ARCH_INIT=y`, compile an `mpu_config` table, accept Zephyr's other static regions and re-check the region
count), and with no gain over 1a. Not recommended.

### 1c. Devicetree `zephyr,memory-attr` with `ATTR_MPU_RAM_NOCACHE`. Also needs `ARM_MPU=y`

| Step | Source | Tag |
|---|---|---|
| The values are `ATTR_MPU_RAM_NOCACHE = BIT(1)`, wrapped by `DT_MEM_ARM(x) = x << DT_MEM_ARCH_ATTR_SHIFT`. Both the legacy header and its note ("legacy and should NOT be extended") are Zephyr's. The board's DTS already includes it. | `include/zephyr/dt-bindings/memory-attr/memory-attr-arm.h:41` (`DT_MEM_ARM`), `:44` (`ATTR_MPU_RAM_NOCACHE`), `:66` (`DT_MEM_ARM_MPU_RAM_NOCACHE`); dts `:30` | read from source |
| `zephyr,memory-attr` is a property of any node using `zephyr,memory-common.yaml` (compatible `zephyr,memory-region`). It is read by `mem_attr_get_regions()` from the DT nodes at build time. | `dts/bindings/base/zephyr,memory-common.yaml:22-27`; `subsys/mem_mgmt/mem_attr.c:17`, `:24` | read from source |
| `z_arm_mpu_init()` programs those nodes after the static table, one MPU region each, **only if `CONFIG_MEM_ATTR`**: `DT_MEM_ARM_MPU_RAM_NOCACHE` selects `REGION_RAM_NOCACHE_ATTR(size)` (non-cacheable, XN, privileged RW), guarded by `#ifdef REGION_RAM_NOCACHE_ATTR`, which `arm_mpu_v7m.h:138` defines. With `SKIP_ARCH_INIT` this part of `z_arm_mpu_init()` is skipped (it returns at `:485`), so on a board that keeps the springboard the DT attributes are **never** applied. | `arch/arm/core/mpu/arm_mpu.c:107-133` (`mpu_configure_regions_from_dt`, the `RAM_NOCACHE` case at `:128-133`), `:476-485`, `:534-538`; `arm_mpu_v7m.h:138-139` | read from source |
| Therefore the board's existing `RAM_CONSOLE` DT attribute is decoration (section 0). A new `link_shm` attribute would be too. | section 0 | inferred from the rows above |
| Note the XN bit: the DT-based NOCACHE attribute is execute-never (`arm_mpu_v7m.h:139`); `LINK_SHM` in the springboard is `0x0308`, without XN (`boot_r5.S:36`). Data only, so either is fine. | as cited | read from source |

### 1d. Recipe C, if `.m3_shared` must be elsewhere in the carve-out: one more springboard region

`boot_r5.S` can take a region 7 by adding `mpu_region 7, <base>, DRSR(SIZE_64K), ACR_NOCACHE` (the macro, size and attribute
constants already exist: `SIZE_64K 0x0f` at `:30`, `ACR_NOCACHE 0x0308` at `:36`). The base must be 64 KiB aligned and lie in
the linker's own RAM; the region must be added **before** the `SCTLR` write (`boot_r5.S:62-66`) and has a higher number than
1-3, so it wins over them (priority row in section 0). It needs the section to be at a known fixed address: the linker script
must align it to 64 KiB and the assembler must use the same literal, or the springboard reads the linker's `__m3_shared_start`
symbol (`ldr r1, =__m3_shared_start`; **inferred**, the springboard already uses `ldr r1, =\base`). This edits the SoC
springboard, i.e. a board change, so it is **not** part of this item and not recommended while 1a works.

## 2. Does the region count leave room for one more?

| Fact | Source | Tag |
|---|---|---|
| The image uses seven regions, numbers 0-6. | `boot_r5.S:54-60` | read from source |
| The number of data MPU regions of the core is read from MPUIR: `mrc p15, 0, %0, c0, c0, 4`, field `DREGION` = bits 15:8 (`MPU_TYPE_DREGION_Pos 8`, mask `0xFF << 8`). Zephyr reads it exactly so. | `arch/arm/core/mpu/cortex_a_r/arm_mpu_internal.h:11-20`; `include/zephyr/arch/arm/cortex_a_r/mpu.h:14-15` | read from source |
| What the count is for **this** R5F: not stated anywhere read. The existing bring-up dump walks regions 0 to 7 only (`r < 8`) and prints a region only if it is enabled; it does not print MPUIR. The Cortex-R5 TRM was not read; the core is, as far as the author knows, configured with 12 or 16 regions, but that is a recollection. | `tests/board/soc/ti/k3/am62px/soc_r5_fixups.c:41-52`; TRM: not read | read from source (the dump); the count: **not read**, inferred at best |
| Zephyr's `Z_ARM_MPU_MAX_REGIONS` (8) and the save/restore code are for Cortex-M only (`#if defined(CONFIG_CPU_CORTEX_M)`), they do not limit this core. | `include/zephyr/arch/arm/mpu/arm_mpu.h:19-24`; `arch/arm/core/mpu/arm_mpu.c:384` (`#if defined(CONFIG_CPU_CORTEX_M)`) | read from source |
| Zephyr's own check is `mpu_config.num_regions + MPU_UNMAPPED_REGIONS_NUM > get_num_regions()` (an assert and `return -1`), only in the path that this board does not run. | `arch/arm/core/mpu/arm_mpu.c:462-472` | read from source |

**Answer (inferred, pending one readback):** recipe A needs **no** extra region (zero new). Recipes 1b/1c/C need one to
several more (1b: one for `nocache` plus Zephyr's other static regions; C: one). Whether region 7 and up exist is a
hardware fact the probe should print: read MPUIR and print `DREGION` (section 3). If `DREGION` is 8 or more, region 7 is
free.

## 3. Reading the attribute back and printing it

All three registers are selected through RGNR; the existing dump uses the same instructions, so the encoding is known to
assemble (it ran on the board only in a build with `CONFIG_LOG_DEFAULT_LEVEL >= 4`; whether that was observed was not looked
up here).

| Register | Access | Source | Tag |
|---|---|---|---|
| RGNR (region number) | `mcr/mrc p15, 0, r, c6, c2, 0` | `arm_mpu_internal.h:56-59`; `soc_r5_fixups.c:35`, `:44` | read from source |
| DRBAR (base; bits 31:5 address, `MPU_RBAR_ADDR_Msk = ~0x1f`) | `mrc p15, 0, r, c6, c1, 0` | `arm_mpu_internal.h:30-36`; `mpu.h:8` | read from source |
| DRSR (size and enable: bit 0 enable, bits 5:1 `SIZE`, region size = `2^(SIZE+1)`; sub-region bits 15:8) | `mrc p15, 0, r, c6, c1, 2` | `arm_mpu_internal.h:38-44`, `:72-75`; `mpu.h:10-12`; `arm_mpu_v7_internal.h:127-136` (`r_size_lshift = SIZE + 1`) | read from source |
| DRACR (attributes: XN bit 12, AP bits 10:8, TEX bits 5:3, S bit 2, C bit 1, B bit 0) | `mrc p15, 0, r, c6, c1, 4` | `arm_mpu_internal.h:22-28`; `mpu.h:17-35`; `boot_r5.S:32` | read from source |
| MPUIR (region count, `DREGION` bits 15:8) | `mrc p15, 0, r, c0, c0, 4` | `arm_mpu_internal.h:11-20` | read from source |
| SCTLR (`M` bit 0, `C` bit 2, `I` bit 12, `BR` bit 17) | `mrc p15, 0, r, c1, c0, 0` | `soc_r5_fixups.c:34`, `:39-40`; `boot_r5.S:62-64` | read from source |

Zephyr's helpers for these (`get_region_attributes()`, `get_region_base_address()`, `get_region_size()`, `get_num_regions()`,
`is_in_region()`) are `static inline` in `arch/arm/core/mpu/cortex_a_r/arm_mpu_internal.h`, a private header of the MPU
driver that is only on the include path of that library (`arch/arm/core/mpu/CMakeLists.txt:12-13`) and is not built for this
board at all. **They cannot be used from the probe**; copy the `mrc` lines, as `soc_r5_fixups.c` does. The generic
`mem_attr_check_buf()` of the `MEM_ATTR` library checks DT attributes, not the live MPU, and is also off here
(`subsys/mem_mgmt/Kconfig:6-8`; **inferred** from its role).

**Decode (inferred; the names are Zephyr's, which agree with it):** `TEX=001, C=0, B=0` is "Normal, outer and inner
non-cacheable" (`NORMAL_OUTER_INNER_NON_CACHEABLE_NON_SHAREABLE`, `arm_mpu_v7m.h:60`; the springboard's comment at
`boot_r5.S:35`). `TEX=001, C=1, B=1` is write-back write-allocate (`arm_mpu_v7m.h:63-64`; `boot_r5.S:34`). `TEX=000, C=0, B=0`
with `S=1` is strongly ordered (`arm_mpu_v7m.h:50`; `boot_r5.S:33`). The architecture table itself was not read.

**Minimal recipe for the print** (not built; the core of it is the loop of `soc_r5_fixups.c:41-52`, with the address lookup
added). It prints the region that decides the attribute of one address, the **highest-numbered enabled region that contains
it** (the priority rule of section 0), and `MPUIR`:

```c
static void print_mpu_for(uintptr_t addr)
{
	uint32_t mpuir, rgnr_saved, nreg, best = 0xffffffffu, b = 0, s = 0, a = 0;

	__asm__ volatile("mrc p15, 0, %0, c0, c0, 4" : "=r"(mpuir));
	nreg = (mpuir >> 8) & 0xff;
	__asm__ volatile("mrc p15, 0, %0, c6, c2, 0" : "=r"(rgnr_saved));
	for (uint32_t r = 0; r < nreg; r++) {
		uint32_t base, size, acc;

		__asm__ volatile("mcr p15, 0, %0, c6, c2, 0" :: "r"(r));
		__asm__ volatile("isb");  /* not in Zephyr's helpers; cheap, and the Arm manual was not read */
		__asm__ volatile("mrc p15, 0, %0, c6, c1, 0" : "=r"(base));
		__asm__ volatile("mrc p15, 0, %0, c6, c1, 2" : "=r"(size));
		__asm__ volatile("mrc p15, 0, %0, c6, c1, 4" : "=r"(acc));
		if ((size & 1u) && (size >> 8) == 0) {  /* enabled, no sub-regions disabled */
			uint32_t n = ((size >> 1) & 0x1f) + 1;  /* region size 2^n */

			if ((addr & ~((1ul << n) - 1)) == (base & ~0x1ful & ~((1ul << n) - 1))) {
				best = r; b = base; s = size; a = acc;
			}
		}
	}
	__asm__ volatile("mcr p15, 0, %0, c6, c2, 0" :: "r"(rgnr_saved));
	printk("MPU nreg=%u region=%d DRBAR=%08x DRSR=%08x DRACR=%08x tex=%u c=%u b=%u s=%u xn=%u\n",
	       nreg, (int)best, b, s, a, (a >> 3) & 7, (a >> 1) & 1, a & 1, (a >> 2) & 1, (a >> 12) & 1);
}
```

Cautions (all inferred): (a) RGNR is saved and restored, as `soc_r5_fixups.c:35`, `:53` do, because it is a selector the
rest of the system may use. (b) Sub-region bits (DRSR 15:8) are not decoded; the springboard sets none
(`DRSR(size)` is `(size << 1) | 1`, `boot_r5.S:25`), so the shortcut above is right for this image only. (c) The readback is
the **configured** attribute. It does not show what the bus did with a store; the A53's mapping is a separate question
(open question 2). (d) The bring-up dump prints at most regions 0 to 7 and only at `CONFIG_LOG_DEFAULT_LEVEL >= 4`
(`soc_r5_fixups.c:36-52`); the probe needs its own print, in the image's `SHARED` line of the design.

## 4. Fallback: cache maintenance with `sys_cache_data_*` on this core

Needed only if the region stays write-back (1d not taken, section outside `LINK_SHM`), or for a test area the R5F reads in
cacheable DDR. The board already has `CONFIG_CACHE_MANAGEMENT=y` and enables the D-cache at early init (section 0), so the
API is live.

| Fact | Source | Tag |
|---|---|---|
| `sys_cache_data_invd_range(addr, size)` calls `cache_data_invd_range` only when both `CONFIG_CACHE_MANAGEMENT` and `CONFIG_DCACHE` are set; otherwise it returns `-ENOTSUP` and does nothing. `sys_cache_data_flush_range` and `sys_cache_data_flush_and_invd_range` are the same shape. The probe must **check the return value**. | `include/zephyr/cache.h:209-220`, `:274-280`, `:336-342` | read from source |
| On Cortex-A/R: `cache_data_invd_range` = `arch_dcache_invd_range`, `cache_data_flush_and_invd_range` = `arch_dcache_flush_and_invd_range`. | `include/zephyr/arch/cache.h:134`, `:159` (the tag's lines; this header differs at `e53873cb`, not read) | read from source |
| `arch_dcache_invd_range` **cleans and invalidates** the partial lines at the start and the end of the range (`L1C_CleanInvalidateDCacheMVA`) and only **invalidates** the whole lines in between (`L1C_InvalidateDCacheMVA`). So a range that is not line-aligned writes back neighbouring dirty data and keeps it, which is safe for the neighbours, but whatever the A53 wrote into those two edge lines is **not** lost, and whatever the R5F wrote there is kept. | `arch/arm/core/cortex_a_r/cache.c:123-159` (`arch_dcache_invd_range`, partial-line code from `:131`) | read from source |
| `arch_dcache_flush_range` rounds the start **down** to a line and cleans while `addr < start + size` (`L1C_CleanDCacheMVA`). | `cache.c:105-121` | read from source |
| The line size comes from the cache type register: `4 << DminLine` (`arch_dcache_line_size_get`), cached in `dcache_line_size`; the Kconfig default is `DCACHE_LINE_SIZE` 32 for every Cortex-A/R except R52 (64). | `arch/arm/core/cortex_a_r/cache.c:34-47`; `arch/arm/core/cortex_a_r/Kconfig:306-309`; `include/zephyr/cache.h:392-399` (`sys_cache_data_line_size_get`) | read from source |
| Each per-line operation ends with `__DMB()` (CMSIS's comment: "ensure the ordering of data cache maintenance operations and their effects"), not `DSB`, and neither `arch_dcache_flush_range` nor `arch_dcache_invd_range` adds a barrier after its loop. | `modules/hal/cmsis/CMSIS/Core_R/Include/core_cr.h:951-962`, `:967-970`; `cache.c:105-159` | read from source |

**Fallback recipe (inferred; not built):**

1. Give every word written by one side its own cache line, as the design does (64-byte control words, `design` section 2). On
   the R5F, the lines it **reads** from the A53 (command entries, `head`, `a53_beat`) must never share a line with a word it
   **writes** (events, `tail`, `r5f_vsyncs`): an invalidate of a shared line would throw away a dirty R5F write.
2. Before reading A53-written lines: `sys_cache_data_invd_range(p, 64)`; then read. For a polled `head`, invalidate in the
   loop on every iteration, or the loop reads its own stale line forever.
3. After writing R5F-written lines: `sys_cache_data_flush_range(p, 64)`; then `barrier_dsync_fence_full()` (from
   `zephyr/sys/barrier.h`, which `cache.c:18` already includes), then publish the index word the same way. Zephyr's own
   clean ends in `DMB`, so the `DSB` is on the caller (the completion rule is inferred, section (c) of
   [`m3-03-cache-coherency-source.md`](m3-03-cache-coherency-source.md)).
4. For a pixel test area read by the R5F: `sys_cache_data_invd_range(area, bytes)` once after the A53's `DONE`, then read; align
   both ends to the line size, to avoid the partial-line clean-and-invalidate.
5. Record in the log that `sys_cache_data_line_size_get()` and the return values were checked, so the report can tag them.

Prefer recipe A over this: the fallback adds a code path (`invd` after every poll) that changes the latency the item is
meant to measure, and a missed invalidate shows as a stale read that looks like an A53 failure (inferred).

## 5. Answers in short

| Question | Answer | Tag |
|---|---|---|
| (1) Can the image get a non-cacheable region over a 64 KiB-aligned section in the carve-out? | **Yes, with no new MPU region and no Kconfig change:** the springboard's region 5 already maps `0x9c600000` + 2 MiB Normal non-cacheable (`boot_r5.S:59`, `DRACR 0x0308`). Put the section there by making `link_shm` a `zephyr,memory-region` (recipe A). Zephyr's `CONFIG_NOCACHE_MEMORY`/`__nocache` and DT `zephyr,memory-attr` do **not** apply: both need `CONFIG_ARM_MPU=y`, which this board forbids (`defconfig:10`) | read from source (the files and lines above); the effect on the core is inferred |
| (2) Is there room for one more region? | Recipe A needs none. Seven of an unknown number are used; the count is **not read** (the TRM is not here): the probe prints MPUIR `DREGION` | read from source (the 7); not read (the count) |
| (3) How does the firmware print the attribute? | `mrc` of RGNR, DRBAR, DRSR, DRACR, MPUIR as in section 3; Zephyr's helpers are private and unusable | read from source |
| (4) Fallback with `sys_cache_data_*`? | Section 4: invalidate before reads, clean and a `DSB` after writes, one writer per 64-byte line, check the `-ENOTSUP` return | read from source (the API); the protocol is inferred |

## 6. What is not answered

- The number of MPU regions of this core (MPUIR), the TEX/C/B decode from the Arm manual, and whether a region may be
  rewritten in place while code runs from it: not read.
- Whether the remoteproc loader maps or zero-fills a `NOLOAD` section placed at `0x9c600000`, and whether the carve-out the
  loader maps reaches `0x9c7fffff` (the DTS header says 15 MiB from `0x9b900000`): from the merged studies, not re-read.
- Whether the A53 sees the same address (the DTS comment says "same address on the A53"; the device-address equals bus-address
  claim is in [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md)): open questions 1 and 2 of the design.
- Nothing was built. The overlay, the section attribute and the print function are untested text.
