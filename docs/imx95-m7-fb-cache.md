# i.MX95 M7: cache maintenance and memory attributes for a DPU framebuffer

Source study for the M2 scanout path (SoW §5.1 "Zephyr second", WP3). Written
2026-11-29, host only: no board was accessed, nothing was built or run, and
**nothing was measured**. No timing or cost figure appears in this file.

This file complements, and does not edit,
[imx95-m7-fb-memory.md](imx95-m7-fb-memory.md),
[imx95-m7-memory-map.md](imx95-m7-memory-map.md),
[imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) and
[zephyr-workspace.md](zephyr-workspace.md). Where this file differs from them,
it says so in section 7.

## 1. Sources and tags

Each finding is tagged **read from source** (read in the pinned file by this
item on 2026-11-29) or **inferred** (reasoning from those files or from general
Arm architecture knowledge that was not re-read here). Arm architecture
documents and the NXP reference manual were not read, so every statement about
what the hardware does is **inferred**.

Pinned Zephyr source: the repository's pin in `scripts/prepare-zephyr.sh`
(`ZEPHYR_TAG=v4.5.0`).

- Repository: https://github.com/zephyrproject-rtos/zephyr
- Tag `v4.5.0`: tag object `d6e5dc6ae358a6bbe05d040e0428e4161f09d006`, commit
  `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (both from `git ls-remote`,
  2026-11-29).
- Files were fetched from
  `https://raw.githubusercontent.com/zephyrproject-rtos/zephyr/v4.5.0/<path>`.
  The text below calls this `Z` and gives paths relative to the Zephyr root.
  Browse a file at `https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/<path>`.

NXP MCUX SDK sources were **not re-read** by this item. Section 6 repeats what
[imx95-mcux-display.md](imx95-mcux-display.md) recorded from these pins, and is
tagged "via that doc":

| Short | Repository | Pin |
|---|---|---|
| EX | https://github.com/nxp-mcuxpresso/mcuxsdk-examples | commit `cc8974f843f496ac0ec959c55164766fd0d489bd` |
| CORE | https://github.com/nxp-mcuxpresso/mcuxsdk-core | commit `19b4cd9c4151edd6165306c82e750b06a9a4c54b` |

## 2. The M7 data cache and Zephyr's cache API

| Finding | Source | Tag |
|---|---|---|
| `SOC_MIMX9596_M7` selects `CPU_CORTEX_M7`, `CPU_HAS_ICACHE`, `CPU_HAS_DCACHE`, `CPU_HAS_ARM_MPU`, `ARM_MPU` | `Z soc/nxp/imx/imx9/imx95/Kconfig` | read from source |
| `CACHE_MANAGEMENT` defaults to `y` for the M7 SoC. Verified 2026-12-08 from files fetched over HTTPS at `v4.5.0`: `Kconfig.defconfig.mimx95.m7` line 61-62 is `configdefault CACHE_MANAGEMENT` / `default y` (`configdefault` is Zephyr's Kconfig keyword for setting a default of an existing symbol; it sits inside `if SOC_MIMX9596_M7` at lines 4-81). The symbol is declared in `arch/Kconfig` line 1401 with `depends on DCACHE \|\| ICACHE`. `DCACHE` and `ICACHE` are `default y` when `CPU_HAS_DCACHE` / `CPU_HAS_ICACHE` are set (`arch/Kconfig` lines 1364-1374), and `SOC_MIMX9596_M7` selects both (`soc/nxp/imx/imx9/imx95/Kconfig` lines 10-11). The default therefore holds for this target. Not checked: board defconfigs or application `prj.conf` that could override it | `Z soc/nxp/imx/imx9/imx95/Kconfig.defconfig.mimx95.m7` lines 4, 61-62; `Z arch/Kconfig` lines 1364-1374, 1401-1405; `Z soc/nxp/imx/imx9/imx95/Kconfig` lines 4, 10-11 | read from source |
| `soc_early_init_hook()` calls `sys_cache_data_enable()` and `sys_cache_instr_enable()` under `CONFIG_CACHE_MANAGEMENT`. So the D-cache is **on** from early boot, before any application code | `Z soc/nxp/imx/imx9/imx95/m7/soc.c` lines 167-173 | read from source |
| The M7 backend is the core's own SCB controller. `arch_dcache_flush_range` is `SCB_CleanDCache_by_Addr`, `arch_dcache_invd_range` is `SCB_InvalidateDCache_by_Addr`, `arch_dcache_flush_and_invd_range` is `SCB_CleanInvalidateDCache_by_Addr`, `arch_dcache_flush_all` is `SCB_CleanDCache`, `arch_dcache_flush_and_invd_all` is `SCB_CleanInvalidateDCache` | `Z arch/arm/core/cortex_m/cache.c` lines 28-76 | read from source |
| `arch_dcache_invd_all()` returns `-ENOTSUP`; its comment says a whole-cache invalidate at run time can discard dirty lines of the stack and other state | same file, lines 35-48 | read from source |
| Public API: `sys_cache_data_flush_range(addr, size)` is "clean to memory"; it returns `-ENOTSUP` unless both `CONFIG_CACHE_MANAGEMENT` and `CONFIG_DCACHE` are set. Likewise `sys_cache_data_flush_all`, `sys_cache_data_invd_range`. Zephyr's own comment: writing back is non-destructive, so an unaligned address or an unpadded size is not a problem for a flush. For an invalidate, an unaligned range is "undefined" | `Z include/zephyr/cache.h` lines 95-109, 191-220, 251-281 | read from source |
| The helpers `sys_cache_is_ptr_cached`, `sys_cache_is_ptr_uncached`, `sys_cache_cached_ptr_get`, `sys_cache_uncached_ptr_get` exist in the same header. Whether they are meaningful on this SoC (they depend on an address-alias scheme) was not read | `Z include/zephyr/cache.h` lines 448-526 | read from source (existence only) |
| The D-cache line size is not in the i.MX95 M7 devicetree node (no `d-cache-line-size`), so Zephyr's default applies. [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md) records that default as 32 bytes (`Z arch/Kconfig`); this item did not re-open that Kconfig symbol's text | `Z dts/arm/nxp/imx/nxp_imx95_m7.dtsi` | read from source (absence); 32 B figure via that doc |
| The CMSIS by-address functions work on whole lines, and issue the barriers themselves | CMSIS `core_cm7.h`, not read | inferred |
| A Cortex-M7 L1 D-cache is not coherent with a second bus master (the DPU). Dirty lines written by the M7 stay in the cache until evicted or cleaned, and the DPU reads DDR, not the cache | Arm Cortex-M7 documentation, not read | inferred |

Consequence (inferred): with the D-cache on and the buffer cacheable, writes the
M7 makes to a framebuffer reach DDR only after a clean (or an eviction at an
unknown time). The only cache operation a scanout-only producer needs is a
**clean** (`sys_cache_data_flush_range`). It needs no invalidate, because the
DPU never writes the buffer in scanout (the engine's states in
`crates/composition-core/src/presentation.rs` have no device-written buffer).

## 3. MPU attributes for DDR, OCRAM and TCM in Zephyr's i.MX95 M7 support

| Finding | Source | Tag |
|---|---|---|
| The SoC directory has no MPU region table. The generic file programs region 1 `SRAM_0` from the chosen `zephyr,sram` node (and a flash region 0 only with `CONFIG_XIP`) | `Z arch/arm/core/mpu/arm_mpu_regions.c`; `Z soc/nxp/imx/imx9/imx95/m7/` (only `CMakeLists.txt`, `linker.ld`, `soc.c`, `soc.h` per [imx95-m7-memory-map.md](imx95-m7-memory-map.md)) | read from source |
| `REGION_RAM_ATTR` is Normal memory, outer and inner write-back, write/read allocate, non-shareable, read/write for privileged code. So the SRAM region is **cacheable write-back** | `Z include/zephyr/arch/arm/mpu/arm_mpu_v7m.h` lines 132-134 | read from source |
| `CONFIG_ARM_MPU_SRAM_WRITE_THROUGH` selects `REGION_RAM_WT_ATTR` (write-through) for that region instead | `Z arch/arm/core/mpu/arm_mpu_regions.c` lines 12-16; `Z include/zephyr/arch/arm/mpu/arm_mpu_v7m.h` lines 135-137 | read from source |
| `REGION_RAM_NOCACHE_ATTR` is Normal, outer and inner non-cacheable, non-shareable, XN, privileged read/write | `Z include/zephyr/arch/arm/mpu/arm_mpu_v7m.h` lines 138-139 and line 60 | read from source |
| A devicetree node with `zephyr,memory-attr = <DT_MEM_ARM(ATTR_MPU_RAM_NOCACHE)>` becomes an MPU region with that attribute (under `CONFIG_MEM_ATTR`); an assert rejects combining it with `DT_MEM_CACHEABLE`. DT regions are programmed after the static regions | `Z arch/arm/core/mpu/arm_mpu.c` lines 105-139, 526-539 (the `CONFIG_MEM_ATTR` block of `z_arm_mpu_init`) | read from source |
| `CONFIG_NOCACHE_MEMORY`: `z_arm_mpu_init` first cleans and invalidates the D-cache (`SCB_CleanInvalidateDCache()` when `CONFIG_ARCH_CACHE` and the cache is enabled) and then programs the MPU; a `_nocache_ram_start/size` partition gets `K_MEM_PARTITION_P_RW_U_NA_NOCACHE` | `Z arch/arm/core/mpu/arm_mpu.c` lines 490-514; `Z arch/arm/core/mpu/arm_core_mpu.c` lines 78-85 | read from source |
| `CONFIG_ARM_MPU_CM7_UNMAPPED_REGION` (a CM7-only option) programs region 0 as a 4 GB no-access catch-all, so explicit regions override it. Whether the i.MX95 M7 enables it was not checked | `Z arch/arm/core/mpu/Kconfig` lines 54-62 | read from source (option only) |
| The v7-M region size is rounded up to the next power of two | `Z arch/arm/core/mpu/arm_mpu_v7_internal.h` lines 84-110 (`size_to_mpu_rasr_size`) | read from source |

**DDR.** The `imx95_evk/mimx9596/m7/ddr` board sets `zephyr,sram` to a 42 MiB
`memory@80000000` node and deletes `zephyr,flash` (`Z
boards/nxp/imx95_evk/imx95_evk_mimx9596_m7_ddr.dts` lines 11-22). So the whole
image, including `.bss` and every static buffer, is in a region programmed with
`REGION_RAM_ATTR` (cacheable write-back), and, because of the power-of-two
rounding, probably a 64 MiB region rather than 42 MiB (the rounding is read from
source; the resulting size is **inferred**). Unless a later, higher-numbered
region overrides part of it, a framebuffer in DDR is cacheable write-back.
(Higher-numbered MPU regions win on overlap: **inferred**, Arm ARMv7-M, not
re-read.)

**OCRAM.** The i.MX95 M7 devicetree defines no OCRAM node and no MPU entry for
one (searched `ocram`, `Z dts/arm/nxp/imx/nxp_imx95_m7.dtsi`; **read from
source**, absence of a node, not of hardware). The SoC description's OCRAM
carve-outs are recorded in [imx95-m7-memory-map.md](imx95-m7-memory-map.md) as
96 KiB, outside the M7's grants, and too small for a panel-sized buffer. This
item did not re-read them. Zephyr therefore sets **no attribute** for OCRAM;
whatever the MPU does for an address with no region is the background map or a
fault (**inferred**, depends on `ARM_MPU_CM7_UNMAPPED_REGION` and the
background-map setting, which were not resolved for this SoC).

**TCM.** The ITCM (256 KiB at 0) and DTCM (256 KiB at `0x20000000`) nodes exist
in `Z dts/arm/nxp/imx/nxp_imx95_m7.dtsi` lines 134-143 (**read from source**).
Neither is given a `zephyr,memory-attr`, so TCM data is covered only by the
chosen `zephyr,sram` region when it is the TCM board. TCM sits behind the core
and is not cached by the L1 cache (**inferred**; Arm TCM behaviour, not read).

## 4. Does the stock driver flush caches?

**No.** `Z drivers/display/display_socionext_dpu.c` contains no `sys_cache_*`,
`arch_dcache_*` or `SCB_*` call (searched `cache`: no match; **read from
source**). What `dpu_write()` does (lines 66-137):

1. If the write covers the full frame at x=y=0, the pitch matches and the
   pointer is 32-byte aligned, it stores the caller's pointer as `active_fb`
   without copying (lines 74-87).
2. Otherwise it `memcpy`s into one of its own `static uint8_t __aligned(32)`
   frame buffers, sized for 4 bytes per pixel (lines 90-116, 340-343).
3. It writes `(uint32_t)(uintptr_t)active_fb` to the fetch unit and triggers the
   shadow load (lines 125-127). The pointer is passed as a CPU address with no
   translation.
4. It blocks on a semaphore given by the interrupt handler on
   `kDPU_Group0ExtDst0ShadowLoadInterrupt` (lines 134, 195-206).

So both paths leave the pixels in the data cache whenever the memory is
cacheable, and the DPU is told to fetch them from DDR. The `memcpy` in path 2 is
also a CPU write that is never cleaned. This is **read from source**. That
stale or partial frames appear on the panel is **inferred** (not run, not
measured), and depends on the buffer's MPU attribute.

Also read from source: the driver's static buffers are plain `.bss`, so on the
DDR board they fall in the cacheable `SRAM_0` region of section 3.

## 5. Can the DPU reach the M7's TCM?

**Not found.** No file read says whether the display bus masters can address
the M7 ITCM/DTCM aliases. Zephyr's driver never passes a TCM address; the only
buffer memory it uses is image RAM, and the only large-RAM board is the DDR
variant (sections 3 and 4). [imx95-m7-memory-map.md](imx95-m7-memory-map.md)
records that the NXP SDK display examples place framebuffers in DDR, never TCM
(read from source there, via the MCUX doc). TCM capacity is also too small: a
256 KiB DTCM cannot hold a 1280x800 four-byte frame (about 4 MB; **inferred**,
arithmetic). The Linux side's TRDC/domain rules for DPU bus masters are the
subject of a separate item and were not read here.

Rule (inferred): treat TCM as unreachable by the DPU until it is shown on the
board; never put a scanout buffer there.

## 6. NXP MCUX SDK display examples (via `imx95-mcux-display.md`, not re-read)

The following is what that doc recorded from EX/CORE at the pins in section 1;
this item did not open those repositories, so each row is **inferred** from a
secondary record, with the primary tag shown in parentheses.

| Practice | Primary tag in that doc |
|---|---|
| The Verdin DPU examples keep framebuffers in DDR, either at fixed addresses from `0x80000000` or in a non-cacheable linker section; the fetch-decode example declares its frames with `AT_NONCACHEABLE_SECTION_ALIGN(..., 32)` | read from source (EX) |
| The board linker script has an `m_ncache` region at `0x80000000` (128 MiB) that receives the `NonCacheable` sections | read from source (EX) |
| `board.c` programs MPU region 1 as device-like for the 512 MB at `0x80000000`, region 10 as non-cacheable shareable for the `NonCacheable` section, and region 9 (64 MB at `0x80000000`) as cacheable only under `USE_SDRAM` | read from source (EX) |
| The examples do their own latch handling with a pending flag; that doc does not record any D-cache clean before a shadow load | read from source (EX), absence not verified |

Reading (inferred): NXP's M7 examples solve the coherency question by **memory
attribute (non-cacheable section)**, not by cleaning before each commit. This
does not carry over to Zephyr automatically; the equivalent in Zephyr is a
`zephyr,memory-attr` nocache region or `__nocache` (section 3), which has not
been tried for this SoC.

## 7. Differences from the existing notes

- [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md) records the region ordering for the
  `__nocache` section (the higher-numbered region wins); this item agrees on the
  mechanism but points out that `CONFIG_NOCACHE_MEMORY` cleans and invalidates
  the whole D-cache before reprogramming (`Z arch/arm/core/mpu/arm_mpu.c` lines
  490-514), which that note's table only mentions in passing.
- This item adds that `sys_cache_data_flush_range` returns `-ENOTSUP` unless
  `CONFIG_DCACHE` is set (`Z include/zephyr/cache.h`), so an app should check
  the return value rather than assume the flush happened.
- It adds that `arch_dcache_invd_all()` is `-ENOTSUP` for this core and that
  an unaligned range invalidate is undefined, which rules out an invalidate on a
  framebuffer that shares lines with other data.

## 8. Recommendations for the M7 apps (design note)

Everything here is **inferred** and untested; none of it has been built or run.

1. **Framebuffer region.** Put scanout buffers in DDR, in a dedicated region
   that no other data shares: a `zephyr,memory-region` node (as the ITCM node
   does) in a board overlay or the out-of-tree board, aligned to a power of two
   and at least a cache line (32 B), sized as a whole number of lines, and
   outside the carve-outs Linux owns (see
   [imx95-m7-memory-map.md](imx95-m7-memory-map.md)). Do not use TCM or OCRAM.
2. **First bring-up: nocache region.** Give that region
   `zephyr,memory-attr = <DT_MEM_ARM(ATTR_MPU_RAM_NOCACHE)>`. It needs no cache
   call, so a missing flush cannot be the cause of a blank or torn panel. Add a
   `static_assert`-style check on size and alignment, and read back the return
   of `sys_cache_is_ptr_cached()` only if section 2's alias question is settled.
   Expect XN on that region (`REGION_RAM_NOCACHE_ATTR` sets it), so no code may
   live there.
3. **Cacheable variant for the comparison.** If the producer does heavy CPU
   drawing, keep the buffer cacheable and call
   `sys_cache_data_flush_range(buf, size)` **once per commit, after the last
   CPU write and before the register write that selects the buffer**, and check
   that it returns 0. Use `sys_cache_data_flush_all()` only if the buffer is
   larger than the cache. No invalidate is needed for a CPU-written, DPU-read
   buffer.
4. **Order per commit.** write pixels, then clean (variant 3 only), then the
   fetch-address write and shadow-load trigger, then no CPU write to that buffer
   until the latch interrupt has reported it replaced. This maps onto the
   engine's Writable -> Ready -> Submitted -> Scanning -> Released states.
5. **Do not call the stock `dpu_write()` on a cacheable buffer** without a
   clean in the caller, since it does none (section 4).
6. **Cost.** Which of variants 2 and 3 is cheaper for the WP3 scene is **not
   measured** and must be measured on the board, with the method of
   [m2-comparison-plan.md](m2-comparison-plan.md), before any claim is made.
7. **Open questions to settle before relying on this** (all unresolved here):
   whether the display bus masters reach DDR through the cache-coherent or the
   non-coherent path on this SoC; whether the `ddr` board's 64 MiB cacheable
   region and a nocache sub-region link and program as intended; whether the
   rpmsg shared memory and the framebuffer overlap any Linux carve-out.

## 9. What was and was not done

- **read from source:** the Zephyr `v4.5.0` files named in sections 2-4.
- **inferred:** hardware behaviour, MPU overlap precedence, TCM reach, NXP
  practice (section 6) and every recommendation.
- **not measured:** no cache-clean time, no scanout result, no tearing, no
  latch timing. No board was used and nothing was built.

## 10. Summary table: how a Zephyr v4.5.0 M7 app treats a DPU-scanned framebuffer

Written 2026-11-30 as a time-boxed retry (fbcache-doc2). It restates sections
2-4 and 8 as one table with a full URL per row. Rows tagged **read from source**
were read on 2026-11-29 (see section 1); the line ranges were re-checked on
2026-11-30 (see section 11).
Base for every `Z` URL: `https://github.com/zephyrproject-rtos/zephyr/blob/v4.5.0/`
(tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`).

| Topic | Rule for the M7 app | Source URL (tag v4.5.0) | Tag |
|---|---|---|---|
| D-cache state | On from early boot; the app need not enable it | `Z`+`soc/nxp/imx/imx9/imx95/m7/soc.c` (lines 167-173) | read from source |
| Default attribute of DDR | Cacheable write-back, so CPU writes sit in the cache until cleaned | `Z`+`include/zephyr/arch/arm/mpu/arm_mpu_v7m.h` (132-134) and `Z`+`boards/nxp/imx95_evk/imx95_evk_mimx9596_m7_ddr.dts` (11-22) | read from source |
| Option A: non-cacheable region | `zephyr,memory-attr = <DT_MEM_ARM(ATTR_MPU_RAM_NOCACHE)>` on the framebuffer node; no cache call needed; region is XN | `Z`+`arch/arm/core/mpu/arm_mpu.c` (105-139, 526-539), `Z`+`include/zephyr/arch/arm/mpu/arm_mpu_v7m.h` (138-139) | read from source; that it links and programs on this SoC is inferred |
| Option B: explicit clean | `sys_cache_data_flush_range(buf, size)` once per commit, after the last CPU write and before the fetch-address write; check for 0 | `Z`+`include/zephyr/cache.h` (95-109, 191-220) | read from source; the need for it is inferred |
| Invalidate | Not needed for a CPU-written, DPU-read buffer; `arch_dcache_invd_all()` is `-ENOTSUP` | `Z`+`arch/arm/core/cortex_m/cache.c` (28-76) | read from source |
| Stock DPU driver | Does no cache maintenance, so never pass it a cacheable buffer without a clean in the caller | `Z`+`drivers/display/display_socionext_dpu.c` (66-137) | read from source; the visible effect is inferred |
| MPU table in the SoC dir | None; only the generic region from `zephyr,sram` | `Z`+`arch/arm/core/mpu/arm_mpu_regions.c` | read from source |
| TCM | Never a scanout buffer; DPU reach not found | `Z`+`dts/arm/nxp/imx/nxp_imx95_m7.dtsi` (134-143) | read from source (nodes); reach inferred |
| Where the framebuffer goes | The 16 MiB `m7_reserved` carve-out at DDR base `0x80000000`; two ARGB8888 frames take 7.813 MiB; the `m7/ddr` board's 42 MiB window is too large for this DT | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) section 5 (Toradex kernel DT, pins in that doc) | inferred (recommendation); carve-out nodes read from source there |

## 11. Not checked

- Arm Cortex-M7 and ARMv7-M documents: cache non-coherence with the DPU, MPU
  overlap precedence and TCM behaviour are all inferred.
- The NXP i.MX95 reference manual: which bus path the DPU uses to reach DDR,
  and whether it can address TCM or OCRAM.
- Whether `ARM_MPU_CM7_UNMAPPED_REGION` is set for the i.MX95 M7, and the MPU
  background-map setting.
- Whether a second `zephyr,memory-region` over DDR links and programs as
  intended on `m7/ddr` or the out-of-tree Verdin board.
- Whether the Verdin SM configuration or the live device tree matches the
  carve-out addresses in the memory-map doc.
- The D-cache line size Kconfig text (32 B taken from
  [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md)).
- Everything on a board: no build, run, tearing check, flush cost or latch
  timing exists for this topic (**not measured**).
- Line ranges re-checked against v4.5.0 on 2026-11-30 (read from source): each
  cited file was fetched from `raw.githubusercontent.com` at the tag and the
  cited lines were compared with the text. Several ranges were corrected (in
  `cache.h`, `arm_mpu_regions.c`, `arm_mpu.c`, `arm_mpu_v7_internal.h` and
  `display_socionext_dpu.c`); the rest matched. Only line numbers were
  checked; the absence claims (no OCRAM node, no `d-cache-line-size` in
  `nxp_imx95_m7.dtsi`) were not re-searched.
