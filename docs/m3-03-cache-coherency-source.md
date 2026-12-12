# Cache and memory ordering between the MCU R5F, the DSS and Linux (source study for M3-03, scene 12)

Status: source read, written 2026-11-29. **This document claims nothing about hardware.** No board was used, nothing
was built or run, nothing was measured, no code or test document is changed, and the private showcase was not read.
Nothing below is `observed`.

It serves [`open-issues.md`](open-issues.md) M3-03 and scene 12 (cache maintenance) of
[`m3-03-board-test-design.md`](m3-03-board-test-design.md) and [`m3-03-test-plan.md`](m3-03-test-plan.md) (T12). The host
test [`m3_03_host.rs`](../backends/twoplane/tests/m3_03_host.rs) says scene 12 has no host content, because its fake
panel reads memory directly. Context: [`am62p-dss-gobit-source.md`](am62p-dss-gobit-source.md),
[`am62p-dt-source.md`](am62p-dt-source.md), [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md),
[`am62p-zephyr-upstream-source.md`](am62p-zephyr-upstream-source.md),
[`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md).

## Tags and pins

- **read from source**: read by this item on 2026-11-29 in the file, section or function named.
- **inferred**: concluded from what was read, or general Arm or Linux knowledge that was not re-read here. Every
  statement about what the hardware does is `inferred`, because the Arm architecture manual and the AM62P TRM were **not
  read** (see the limits).

| Source | Pin | Read how |
|---|---|---|
| Zephyr | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (the version `scripts/prepare-zephyr.sh` pins) | local checkout, exact files and line numbers; CMSIS under `modules/hal/cmsis` of the same workspace (`CMSIS/Core_R/Include/core_cr.h`) |
| Linux tidss, `kernel/dma/coherent.c`, `k3-am62p-main.dtsi` | mainline tag `v6.12` | a helper agent read `raw.githubusercontent.com` text and returned quoted lines; line numbers are approximate and a part of `tidss_dispc.c` came back as a summary, so it is not used here |
| TI `ti-linux-kernel`, branch `ti-linux-6.6.y` | `a7758da1`, as read by the merged studies | only through the repository's own documents named in each row |
| This repository | the tip of `main` at 2026-11-29 | files read directly |

**Limits, not read.**

- The AM62P TRM, in particular its DSS DMA and coherency sections: the document was not available to this item, so
  nothing below cites a TRM section. Where the TRM would decide, the row says so.
- The Arm architecture manual and the Cortex-R5F TRM (cache size, line size, the rule for completion of cache
  maintenance, MPU attribute encodings).
- The Verdin board definition and the SoC glue the image is built with (`verdin_am62p/am62p54/mcu_r5f0_0`, from the
  `YAKOGL_DIR` of [`board-test-am62p-r5f.md`](board-test-am62p-r5f.md)), the demo module's DSS driver, the resource table
  and the image's final linker script. None of them is in this repository or was read.
- The board's kernel (`toradex_ti-linux-6.6.y`) and its device tree; the merged studies read TI's tree and Toradex's
  `k3-am62p-verdin.dtsi` through documents, see [`am62p-dt-source.md`](am62p-dt-source.md).

## What the test does today

| Fact | Tag |
|---|---|
| `tests/board/am62p_r5f/` has no board overlay and no linker script of its own: `prj.conf`, `CMakeLists.txt` and `src/` only. The board, its devicetree, its MPU setup and its memory map come from outside the repository. | read from source: `ls tests/board/am62p_r5f` |
| `prj.conf` sets `CONFIG_SERIAL=n`, `CONFIG_UART_CONSOLE=n`, `CONFIG_RAM_CONSOLE=y`, `CONFIG_PRINTK`, `CONFIG_WATCHDOG=n`, `CONFIG_I2C`, `CONFIG_GPIO`, `CONFIG_FPU`, `CONFIG_FP_HARDABI`, `CONFIG_MAIN_STACK_SIZE=16384`. It does **not** set `CONFIG_DCACHE`, `CONFIG_CACHE_MANAGEMENT`, `CONFIG_ARM_MPU`, `CONFIG_NOCACHE_MEMORY`, `CONFIG_MEM_ATTR` or any cache option. | read from source: `tests/board/am62p_r5f/prj.conf` |
| The application buffers are `static uint16_t app_mem[2][TEST_APP_MAX_WIDTH * TEST_APP_MAX_HEIGHT] __aligned(64)` in `main.c`: plain `.bss`, 2 MB each at the 1280 x 800 default, no section attribute. The address passed to the plane is `app_mem`'s own address. | read from source: `tests/board/am62p_r5f/src/main.c`; `docs/board-test-am62p-r5f.md` (image size paragraph) |
| The two safety buffers belong to the driver: the test asks `safety_buffer()` for them and writes them through the returned pointer. Where the driver allocated them and with what attribute was not read. | read from source: `tests/board/am62p_r5f/src/hw_am62p.c`, `scenes.c`; the driver is private and not read |
| The firmware's console is `CONFIG_RAM_CONSOLE`, a 64 KB region the linker report names `RAM_CONSOLE`. | read from source: `docs/board-test-am62p-r5f.md` |
| The M3-03 app has the same `env_flush` (`sys_cache_data_flush_range`), but returns its result, and its source comment says whether the region is cached by the R5F "is what scene 12 asks; the MPU attributes are to be read on the board". | read from source: `tests/board/am62p_r5f_m3_03/src/main.c` |

## (a) Is the framebuffer the R5F writes mapped cacheable on the R5F?

**Short answer: provisional. Zephyr's generic Cortex-R5 configuration maps the chosen RAM region write-back and
cacheable, with the D-cache on from early init. Whether the Verdin image keeps that, and whether `app_mem` lies inside the
region, depends on the board definition that was not read.**

| Finding | Source | Tag |
|---|---|---|
| The SoC series entry `SOC_SERIES_J722S_R5` selects `CPU_CORTEX_R5` and `CPU_HAS_ARM_MPU`. There is no AM62P SoC upstream. The J722S R5 entry is the nearest one; the AM62P entry of the board test comes from outside the repository. | `soc/ti/k3/j722s/Kconfig`; [`am62p-zephyr-upstream-source.md`](am62p-zephyr-upstream-source.md) (a) | read from source |
| `CONFIG_DCACHE` depends on `CPU_HAS_DCACHE` and defaults to `y`. The Cortex-R5 `CONFIG_CPU_CORTEX_R5` option is in the Cortex-A/R Kconfig next to the other R cores that select `CPU_HAS_DCACHE`. | `arch/Kconfig` (menu "Cache Options", `config DCACHE`) | read from source (the default); `CPU_CORTEX_R5` selecting `CPU_HAS_DCACHE` was not looked at line by line: inferred |
| `CONFIG_CACHE_MANAGEMENT` has no `default y` in `arch/Kconfig`; it depends on `DCACHE` or `ICACHE`. The J722S entry's Kconfig and defconfig do not set it, and `prj.conf` does not. Without it, `sys_cache_data_flush_range()` returns `-ENOTSUP` and does nothing (see (b)). Whether the board definition selects it was not read. | `arch/Kconfig` (`config CACHE_MANAGEMENT`); `soc/ti/k3/j722s/Kconfig`, `Kconfig.defconfig`; `prj.conf` | read from source; the board's own Kconfig: not read |
| `soc_early_init_hook()` of the shared K3 R5 code calls `sys_cache_data_enable()` and `sys_cache_instr_enable()`. So the D-cache is on from early boot, before `main()`. | `soc/ti/k3/common/cortex_r/soc.c` lines 53-59 | read from source |
| `arch_dcache_enable()` for Cortex-A/R sets `SCTLR.C`; if it is already set, it cleans and invalidates the whole D-cache instead. | `arch/arm/core/cortex_a_r/cache.c` lines 49-69 | read from source |
| The shared K3 R5 MPU table has one region, `"SRAM"`, at `DT_CHOSEN_SRAM_ADDR` with size `REGION_SRAM_SIZE`, attribute `NORMAL_OUTER_INNER_WRITE_BACK_WRITE_READ_ALLOCATE_NON_SHAREABLE`, privileged read/write. A `"Device"` region over `0x0` for 2 GB is added **only** for `CONFIG_SOC_AM2434_R5F0_0`. The file is built when `CONFIG_ARM_MPU` is set. | `soc/ti/k3/common/cortex_r/arm_mpu_regions.c` lines 19-27; `soc/ti/k3/common/CMakeLists.txt` line 24 | read from source |
| In the BeagleY-AI MCU R5 board (J722S), `zephyr,sram` is `&ddr1`, a 14 MiB `zephyr,memory-region` `"DRAM"` at `0xa1200000`. So there the whole of `.bss` lives in the region the MPU table makes write-back. The node has no `zephyr,memory-attr`. | `boards/beagle/beagley_ai/beagley_ai_j722s_mcu_r5f0_0.dts` lines 19, 47-51 | read from source (for the BeagleY-AI board, not the Verdin) |
| `z_arm_mpu_init()` programs the table. With `CONFIG_MEM_ATTR` it also programs devicetree regions that carry a `zephyr,memory-attr`, after the static ones. | `arch/arm/core/mpu/arm_mpu.c` (`z_arm_mpu_init`, `mpu_configure_regions_from_dt`) | read from source |
| For Cortex-A/R the SoC MPU table does not name the peripheral space. Peripheral (DSS register) accesses are therefore either covered by the core's default memory map for addresses outside any MPU region, or by a board table that was not read. | same file; the board is not read | inferred |
| A Cortex-R5F L1 D-cache is not coherent with a second bus master such as the DSS. Dirty lines stay in the cache until evicted or cleaned, and the DSS reads the memory behind the cache. | Arm Cortex-R5 documentation, not read | inferred |

Consequences for the test, all **inferred**:

1. If the Verdin board definition reuses the shared K3 table with a `zephyr,sram` that holds `.bss` (as the BeagleY-AI
   board does), then `app_mem` is **cacheable write-back, write-allocate, non-shareable**, and a missing clean leaves
   dirty lines the DSS cannot see.
2. If the board instead lists a `zephyr,memory-attr` of non-cacheable for the carve-out, or places the buffers in a
   no-cache section, the buffers are uncached and `sys_cache_data_flush_range()` is redundant and harmless. Nothing in
   this repository selects that: `prj.conf` has no `CONFIG_NOCACHE_MEMORY` and `main.c` has no section attribute for
   `app_mem`.
3. Whether `.bss` lies inside the region the MPU maps is a property of the board's `zephyr,sram` and the linker. The
   merged study ([`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md)) already says `.bss` must land in the
   firmware carve-out or Linux's memory is written; the MPU region has to cover the same range, or the buffer is
   outside every region. For an address outside every region the Arm background rule applies (privileged access uses the
   default map if the background region is enabled, else a fault). Which applies was not read.
4. The test cannot say which case holds. The M3-03 plan's `region cacheable <0|1|unknown>` field is the right place to
   report it, and today only `unknown` can be printed (plan section 8 says the code that reads it is not written).

## (b) What the R5F must do before the GO bit, and what is done today

**What a producer that writes a framebuffer through a cacheable mapping must do: clean (write back) the D-cache lines of
the written range, and make sure the clean has completed before the register write that makes the DSS read it.**
No invalidate is needed for a buffer the DSS only reads. (**inferred**: Arm cache rules, not re-read; the engine's
buffers are never written by the DSS, see [`m3-03-board-test-design.md`](m3-03-board-test-design.md) 12c.)

| Finding | Source | Tag |
|---|---|---|
| `sys_cache_data_flush_range(addr, size)` returns `cache_data_flush_range()` only when both `CONFIG_CACHE_MANAGEMENT` and `CONFIG_DCACHE` are set. Otherwise it returns `-ENOTSUP` and does nothing. | `include/zephyr/cache.h` lines 209-220 | read from source |
| On Cortex-A/R `cache_data_flush_range` is `arch_dcache_flush_range`. It rounds the start address **down** to the line size, then runs `L1C_CleanDCacheMVA()` on each line while `addr < start + size`, and returns 0. It does not round the end up, but the loop covers the last partial line because the test is `addr < end_addr`. | `include/zephyr/arch/cache.h` lines 108-110; `arch/arm/core/cortex_a_r/cache.c` lines 105-121 | read from source |
| The line size comes from the Cache Type Register: `arch_dcache_line_size_get()` computes `4 << DminLine`. Zephyr's Kconfig default for the Cortex-A/R `DCACHE_LINE_SIZE` is 32, 64 for R52. | `arch/arm/core/cortex_a_r/cache.c` lines 34-47; `arch/arm/core/cortex_a_r/Kconfig` lines 306-309 | read from source |
| `L1C_CleanDCacheMVA()` writes `DCCMVAC` and then executes a `__DMB()` (the CMSIS comment: "ensure the ordering of data cache maintenance operations and their effects"). It does **not** execute a `DSB`. `arch_dcache_flush_range()` adds no barrier after its loop. | `modules/hal/cmsis/CMSIS/Core_R/Include/core_cr.h` lines 951-954; `cache.c` lines 105-121 | read from source |
| `backends/twoplane/ce_twoplane.c` and `ce_twoplane.h` contain no cache call, no barrier and no register write: the backend only calls the driver's functions (`set_app_buffer`, `enable_app_plane`, `safety_flip`, `commit_count`, `latched_count`). The GO write is inside the driver, which is the demo module's and was not read. | grep of `backends/twoplane` for `cache`, `flush`, `dsb`, `dmb`, `barrier`, `fence`: no hit in `ce_twoplane.[ch]` | read from source |
| The cache clean today lives in the test, not in the backend: `fill_app()` and the safety fill in `scenes.c` call `env->flush(base, height * stride_bytes)` after the last pixel is written and before the scene presents. `main.c` binds it to `sys_cache_data_flush_range`, ignoring the return value. | `tests/board/am62p_r5f/src/scenes.c` lines 94 and 109; `main.c` `env_flush` | read from source |
| The M3-03 app does the same for 12a and records the return value, whether the start and the length are multiples of 32 bytes, and then deliberately skips the clean in 12b and cleans afterwards. Its line size is a fixed `M3_CACHE_LINE_BYTES 32u`, not read from the core. | `tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c` (`scene12`, `flush`, `M3_CACHE_LINE_BYTES`) | read from source |
| The engine's contract is that the producer finishes writing, and that the buffer is then registered or handed to the engine: the engine knows nothing of caches. So a clean belongs to the producer or to the backend's `set_app_buffer`, never to the engine core. | `docs/m3-03-board-test-design.md` scene 12; `crates/composition-core` has no cache concept | read from source (design text); the placement is a recommendation: inferred |

Where this leaves the code, as a statement of the gap and not a change:

- The backend does not clean. If the cache is on and the region is cacheable, a producer that does not clean (which the
  C API does not require it to) has no guard from the backend. Today only the board test cleans. A real producer in a
  firmware build (M3-05) would have to, or the backend's `set_app_buffer` would. **inferred**
- Zephyr's clean ends in `DMB`, not `DSB`, so its own code does not wait for completion. **read from source** (CMSIS
  `core_cr.h`); the consequence is **inferred** (see (c)).
- A return of `-ENOTSUP` is possible and means no clean happened. `env_flush` in the eight-scene app discards it, so that
  app cannot tell a missing `CONFIG_CACHE_MANAGEMENT` from a clean that ran. The M3-03 app records it. **read from
  source** for the discard; the consequence is **inferred**.

## (c) Barriers between the register writes and GO

| Finding | Source | Tag |
|---|---|---|
| Zephyr's own `arch_dcache_enable()` and `arch_dcache_disable()` use `barrier_dsync_fence_full()` before writing `SCTLR` and `barrier_isync_fence_full()` after it. They are the places where Zephyr's authors needed completion, and the flush-by-range does not use them. | `arch/arm/core/cortex_a_r/cache.c` lines 49-82 | read from source |
| Order of the GO sequence in Linux: check GO not busy, write the VP and plane registers, take the event lock, set GO, arm the event. GO is a read-modify-write of bit 5 of `DISPC_VP_CONTROL`. Plane register writes are shadowed and taken in at the next copy. | [`am62p-dss-gobit-source.md`](am62p-dss-gobit-source.md) (a), (c) | read from source (merged doc) |
| Linux tidss itself calls no cache maintenance and no `dma_sync_*` for the framebuffer. Its files read (`tidss_plane.c`, `tidss_drv.c`, `tidss_kms.c`) use the DRM GEM DMA helpers: `DRM_GEM_DMA_DRIVER_OPS_VMAP`, `drm_gem_fb_create`, `drm_fb_dma_get_scanout_buffer`. `tidss_dispc.c` calls `dma_set_mask_and_coherent(dev, DMA_BIT_MASK(48))`. | Linux `v6.12` `drivers/gpu/drm/tidss/` (helper-agent quotes; `dma_sync` not found in four files; the unread half of `tidss_dispc.c` is not covered) | read from source (partly) |
| Memory the DSS reads from GEM DMA buffers is coherent for Linux because the DMA API gives the buffer an attribute that matches the device's coherency (coherent mapping, or the device marked `dma-coherent`, or sync calls in the DRM core). Whether the AM62P `dss` node says `dma-coherent` was **not found**: the v6.12 `k3-am62p-main.dtsi` is a short file without a `dss` node, and the shared K3 file was not read. | `k3-am62p-main.dtsi` v6.12 | read from source (absence in that file); the conclusion is inferred |
| The order needed on the R5F: (1) pixel stores, (2) clean by range, (3) a `DSB` so the clean has completed, (4) the register writes for the plane, (5) a barrier that orders them before the GO write if the device mapping does not already order them, (6) the GO write. A `DMB` after each clean (what CMSIS does) orders the clean against later memory accesses but does not by itself wait for completion; a `DSB` waits. | Arm architecture rules for cache maintenance and Device memory, not read | inferred |
| Writes to Device or Strongly-ordered memory are ordered with respect to each other by the architecture, so steps 4 to 6 need no extra barrier if the DSS registers are mapped as Device. The shared K3 MPU table does not name the peripheral space (see (a)), so the attribute of the DSS registers is not known from what was read. | Arm architecture rules, not read; MPU table read | inferred |
| Where the barriers are today: none in the backend; none in the test; the driver's register helpers (and whether `GO` is written through a function that ends in a `DSB`) were not read. | grep of `backends/twoplane` and `tests/board/am62p_r5f*`: no `dsb`, `dmb`, `barrier` | read from source (for the repository); the driver is not read |
| Zephyr offers `barrier_dsync_fence_full()` (`zephyr/sys/barrier.h`), which `cache.c` includes. A `DSB` after `sys_cache_data_flush_range()` is a one-line change in the test or the backend and would remove the question. | `arch/arm/core/cortex_a_r/cache.c` line 18 (include), uses at lines 66, 79 | read from source; the recommendation is inferred |

Answer to (c): a **`DSB`** is needed after the last clean and before the GO write unless the driver already ends its
register path with one. A `DMB` alone is what CMSIS issues after each line, and by the architecture's wording that orders
and does not guarantee completion. All of this is **inferred**; the TRM and the Arm manual were not read. The driver may
already do it, which only the board run or a reading of the driver can show.

## (d) How Linux maps the same carve-out

| Finding | Source | Tag |
|---|---|---|
| Linux does not map the MCU R5F's firmware carve-out for ordinary use. On Verdin and on the SK, `mcu_r5fss0_core0_memory_region` is `0x9b900000`, 15 MiB (`0xf00000`), and `mcu_r5fss0_core0_dma_memory_region` is `0x9b800000`, 1 MiB. Both are in the board's `reserved-memory` node and **`no-map`**; the DMA one is `shared-dma-pool`. | [`am62p-dt-source.md`](am62p-dt-source.md) "Verdin overrides" (TDX 6.6 `k3-am62p-verdin.dtsi`); [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md) section 3 table (TI `a7758da1` `k3-am62p5-sk.dts`) | read from source (merged docs) |
| `no-map`: the region is not part of the kernel's linear mapping, so Linux has no cacheable alias of it. This is the standard meaning of the property. The binding text itself was not re-read (the fetch of `reserved-memory.yaml` returned 404). | `reserved-memory.yaml` (not read) | inferred |
| The driver maps the carve-out only when it loads the firmware: the K3 R5 remoteproc driver gives each static carveout a device address equal to the physical address and maps it with **`ioremap_wc`**. So Linux's own view of the carve-out, while it loads and while the trace buffer is read, is **write-combining, non-cacheable**. | [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md) row "Region 1" (`k3_r5_reserved_mem_init`) | read from source (merged doc) |
| The vring DMA pool is a `shared-dma-pool` with `no-map`. `kernel/dma/coherent.c` `dma_init_coherent_memory()` maps such a pool with `memremap(..., MEMREMAP_WC)`, and `rmem_dma_setup()` refuses `reusable`; the `no-map` requirement is enforced only under `CONFIG_ARM`. | Linux `v6.12` `kernel/dma/coherent.c` (helper-agent quotes) | read from source |
| The Zephyr image's `.bss` (the framebuffers) is zeroed by the loader when Linux loads the ELF: `rproc_elf_load_segments` zero-fills `memsz - filesz` of each `PT_LOAD`. The buffers therefore start cleared if they are in a loaded segment. | [`m3-03-r5f-fault-source.md`](m3-03-r5f-fault-source.md) 3b | read from source (merged doc); that `app_mem` is inside a segment: inferred, the linker script is not read |
| Linux does not use the carve-out for DSS scanout in the test's route. The SK file enables `dss0` and gives it no carve-out; the Verdin file's display wiring was read for wiring only. The remote core programs the DSS itself, with Linux's tidss stopped or unbound as `docs/remoteproc-bringup.md` of the showcase lists (not read here). | [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md); [`am62p-dss-sharing-source.md`](am62p-dss-sharing-source.md) | read from source (merged docs); the showcase's list: not read |
| Same-physical-memory, two views: Linux sees the carve-out write-combining (when it maps it), the R5F sees it write-back cacheable (if (a) holds), the DSS sees the memory behind both. A write-combining Linux view has no stale cache lines to worry about; the R5F's lines are the only ones that can hold data the others cannot see. | combination of the rows above | inferred |
| The 128 MiB `rtos-framebuffer-memory@93500000` region of TI's shared-display overlay is `no-map` too, but nothing in the Verdin files uses it. It is not the test's carve-out. | [`am62p-dt-source.md`](am62p-dt-source.md) | read from source (merged doc) |

Open points for (d): the Verdin `reserved-memory` sizes and addresses come from the Toradex 6.6 file through the merged
document, not from this item's reading; the board kernel may differ; and `.bss`'s address in the final ELF (inside the
15 MiB carve-out, as the merged study says it must be) was not read.

## (e) What a board test can observe if maintenance is missing

All of this is **inferred**; none of it was measured. The photograph is the only direct observation, as the design says.

| Case | What the firmware can see | What the camera can see |
|---|---|---|
| Region cacheable, D-cache on, clean skipped (scene 12b as designed: a full buffer of white drawn over a buffer that held another colour and was cleaned before) | Nothing: status, commit and latched counts are the same as in 12a, because a latch is the registers, not the memory. A read back through the cached mapping returns the new data and proves nothing. | The part of the new data still dirty in the cache is not on the panel; the DSS shows what DDR holds, the **old colour** of that buffer (or whatever the loader zero-filled it with). The part already evicted shows the new colour. |
| Which part is dirty | The buffer is 2 MB at the default size and the R5F's L1 D-cache is small (the Cortex-R5F cache size was not read here; "small" is an assumption). A sequential fill of a buffer many times the cache size evicts the earlier lines through write-back as it goes. Only about the last cache-size of the fill, the **bottom** rows, can still be dirty at the end. | A frame that is the new colour above and the old colour in a **band at the bottom**, a few rows to some tens of rows high at the default panel size, with a sharp edge at a line-size boundary. Not "a mixture at cache-line granularity everywhere" as the design guessed for a buffer the size of a cache. For a small buffer (a few KB, as in the host fake), the whole buffer can still be dirty and the frame would be wholly old. |
| Region cacheable, clean done, no `DSB`, GO written at once | Counts as in 12a. | Normally the new colour. A rare miss would show as the same bottom band for one frame and corrected by the next frame; it would not be repeatable on demand. Whether the hardware allows this window was not read. |
| Region cacheable, `CONFIG_CACHE_MANAGEMENT` not set | The flush returns `-ENOTSUP`. The eight-scene app discards it; the M3-03 app prints it (its `FLUSH` lines carry the return value), so 12a would fail its own line. | The same band as the row above, in 12a as well. |
| Region uncached | 12a and 12b agree in every count. | 12b equals 12a: the plan's "no difference" outcome. The design says this is also an answer. |
| Stale lines in the R5F cache of a buffer another agent wrote | Not possible in this test: the DSS reads and nothing else writes a buffer except the R5F (design 12c, listed under M3-05). | Not applicable. |
| Loader zeroing, not caching | An unflushed 12b shows the loader's zero fill (black) if the buffer was never cleaned in the run, not the previous colour. The firmware cannot tell which. | Black bottom band versus old-colour bottom band. To keep the two apart the 12b buffer should have been cleaned with a known colour before; the M3-03 app's `y` buffer may not have been (it is the other buffer of the pair). **inferred** from `scene12` in `m3_03_scenes.c`. |

What follows for the plan (observations of this study, not changes made):

1. 12b's expected picture is a **bottom band**, not a pattern over the whole frame. `camera-check.py` cannot describe
   it, but a check that samples a row near the bottom edge and a row near the top would separate "all new" from "bottom
   old". **inferred**
2. The `cacheable` field cannot be filled in from the Zephyr configuration alone; it needs the board definition or a read
   of the core's MPU registers (`DRBAR`, `DRSR`, `DRACR`) in the firmware. **inferred**
3. `-ENOTSUP` from the flush should be treated as a failure in both apps. **inferred**
4. Which of 12a's pass conditions ("aligned to the line size the core reports") needs the real line size: the plan reads
   `M3_CACHE_LINE_BYTES` as 32; `arch_dcache_line_size_get()` reads the Cache Type Register. If they differ, the 12a
   alignment line is wrong, not the run. **read from source** for both functions; the effect is **inferred**

## Not answered by any source read

- The AM62P TRM's DSS section on DMA, the cache or coherency of the memory the DSS reads, and whether the DSS has a
  per-frame CRC or capture unit the firmware could read (the design leaves this to the tidss study). Not read.
- The `dma-coherent` property of the AM62P `dss` node in the board's kernel.
- The Verdin board's `zephyr,sram`, `zephyr,memory-attr` nodes, MPU table and the image's linker script, and so whether
  `app_mem` is inside a cacheable region.
- Whether the demo module's DSS driver cleans the safety buffers or ends its register path with a `DSB`.
- The Cortex-R5F D-cache size and the MPU region attribute encodings.

The remaining answers come from a build with a map file (the address of `app_mem` and the MPU settings), a read of the
core's MPU registers from the firmware, and the photographs of scene 12.

## Addendum 2026-12-12: the B6 barrier study and yakogl's DSS cache flush

Source read, written 2026-12-12. **Nothing here is observed.** No board was used, nothing was built or run, and the
board behaviour is **not measured**. Tags as above; **not measured** marks what only the board can show. This section
adds to the 2026-11-29 text and leaves it unchanged. It rests on
[`am62p-r5f-mmio-barriers-source.md`](am62p-r5f-mmio-barriers-source.md) (the B6 study, sections 1, 4, 5 and 6) and on a
second reading of yakogl's DSS driver.

**Pin.** yakogl (<https://github.com/signal-slot/yakogl>) was cloned read-only on 2026-12-12; `main` was commit
`75ef5572142897439eb213d013543b1b9831567b`. The B6 study cites `cff840fa56bc67393457931325f37719f2044849`. In
`driver/drivers/display/display_am62p_dss_rust.c` and `driver/rust/src/mmio.rs` the two commits do not differ
(`git diff` between them was empty), so the lines below hold at both. The flushes are at lines **237**, **362** and
**363**, not at 360-361 as the item text had it. read from source

### What yakogl's flush is

| Finding | Where (yakogl `75ef5572`) | Tag |
|---|---|---|
| `display_write` copies the pixels into the safety front buffer with `memcpy`, then calls `sys_cache_data_flush_range(fb, sizeof(safety_fb0))` on the whole buffer and returns 0. The return value is dropped. | `driver/drivers/display/display_am62p_dss_rust.c:236-238` | read from source |
| At init, both safety buffers are zeroed with `memset` and cleaned (`sys_cache_data_flush_range` at `:362` and `:363`). The source comment says the zeroes must leave the CPU cache, "or whatever the previous OS left at these addresses shows". The return values are dropped. The buffer addresses go into `safety_buf[]` after that. | `display_am62p_dss_rust.c:358-365` | read from source |
| That clean runs before `dss_power_and_clocks()` and `yd_am62p_dss_init()`. No barrier follows it in the driver (`grep` for `barrier` and `dsb` in the file: no hit). | `display_am62p_dss_rust.c:362-371` | read from source |
| The flush is on the **safety layer** buffers. The application plane's buffer belongs to the producer; yakogl does not clean it, the C caller must (as the M3-03 app's scene 12a does). | `display_am62p_dss_rust.c:237`; B6 study section 5 | read from source |
| Without a MMU, a register base is the physical address and no mapping attribute is chosen by yakogl. | `display_am62p_dss_rust.c:345-352` | read from source |
| Non-aarch64 register access is `read_volatile` / `write_volatile` with no barrier. The aarch64 `Hw` has `dmb sy` around every access. | `driver/rust/src/mmio.rs:9`, `:55-110` (aarch64), B6 study section 1 | read from source |
| `sys_cache_data_flush_range` ends, on Cortex-R, in a loop of `DCCMVAC` + `DMB` per line, with no `DSB` after the loop (the earlier part of this document, (b)). So yakogl's flush is a clean that has not been waited for when it returns. | `arch/arm/core/cortex_a_r/cache.c:105-121`, `core_cr.h:951-954` (Zephyr `v4.5.0`) | read from source (earlier sections and B6 study) |

### What it means for scene 12

All **inferred**; the Arm manual and TRMs were not read.

1. **The flush answers the question of the earlier section (b), "does the demo module's DSS driver clean?", for the
   safety layer only.** It does clean, once per `display_write` and at init. The driver this document could not read in
   2026-11 now has a read answer, but only for the safety buffers. For the application buffers (the ones scene 12 draws
   over) nothing in yakogl cleans.
2. **Scene 12 as designed tests the producer's clean, not yakogl's.** 12a (clean, then present) and 12b (skip the clean)
   act on the application buffer; yakogl's flush does not touch it. So yakogl's flush does not change the 12a/12b
   expectation: 12b still shows the new colour above and the old colour in a bottom band if the region is cacheable
   (section (e)), and 12a shows the new colour.
3. **The safety layer is the one place where yakogl's flush can matter to a scene 12 photograph.** If the scene's
   safety buffer is written through `display_write`, the clean is yakogl's. A stale band there would point at the
   missing `DSB` (next point), not at a missing clean.
4. **A clean that is not waited for.** With the `DMB`-only ending, the DSS may be told to scan before the clean has
   completed, in the window between the clean and the GO write (B6 study section 5). Expected: usually invisible, since a
   register write takes time; if it shows, it is a band at the bottom for one frame that the next frame corrects (section
   (e), third row). It would not repeat on demand, and it cannot be separated from 12b by the picture alone. Judge with the
   console and register log, as the procedure requires.
5. **Where the barriers sit decides the 12a expectation.** If yakogl's R5F build gets the `dmb`-based 32-bit `Hw` (B6
   study section 6, item 1), every register write is preceded by `DMB`. `DMB` orders the clean's effects against later
   accesses as seen by observers but, as written in (c), is not documented to wait for completion. So item 1 of the B6
   fix does not by itself close the gap; the `DSB` after the flush (item 2) does. Scene 12a passes either way on the
   expectation "new colour", so a pass of 12a cannot tell the two builds apart. Only a repeated run with and without the
   `DSB` could, and then only if the window is wide enough to show.
6. **The ignored return value.** yakogl drops `-ENOTSUP` from `sys_cache_data_flush_range` at all three sites. If the
   image has no `CONFIG_CACHE_MANAGEMENT`, its own safety flush is a no-op, and the M3-03 app's `FLUSH` line (which prints
   the return value) is the only place it would show. Check that line first when a scene 12 photograph has a stale band.
7. **Init-time clean.** The zero fill is cleaned before the DSS is powered; the same missing `DSB` applies, but the
   effect would be a stale first frame of the safety layer, not a scene 12 result.

### Not measured

- Whether the Verdin image enables `CONFIG_CACHE_MANAGEMENT` and `CONFIG_DCACHE`, so whether either flush does anything.
- Whether the application and safety buffers are cacheable on the R5F (the MPU map of the B6 study, section 3, is read
  from source, not read back from the board).
- Whether a missing `DSB` between the clean and GO changes any photograph, and the width of that window.
- The bottom-band size of 12b on the panel, and the line size the core reports.

Nothing in this addendum changes the scene 12 pass criteria; it names what a failure of 12a would point at.

## Recheck (2026-12-12, yakogl 686abdc82c3d466482f9967b96ca2a3e1ad8cba1)

Source read, 2026-12-12. **Nothing here is observed**; no board was used and nothing was built. The addendum above and the
earlier text are unchanged. yakogl `main` (<https://github.com/signal-slot/yakogl>) was cloned read-only; its head is the
commit named in the heading. It is 30 commits after `75ef5572`.

**Unchanged.** `git diff` of `driver/drivers/display/display_am62p_dss_rust.c` and `driver/rust/src/mmio.rs` between
this head and each of `75ef5572` and `cff840fa56bc` is empty, so every yakogl line cited in the addendum holds as cited:
the `display_write` flush at `:237`, the init-time cleans at `:362` and `:363` with the zeroing and the comment at
`:358-365`, the order before `dss_power_and_clocks()` and `yd_am62p_dss_init()` at `:362-371`, the register-base lines
near `:345-352`, and the no-barrier non-aarch64 / `dmb sy` aarch64 access in `mmio.rs` (`:9`, `:55-110`). The file still
has no `barrier` or `dsb` text. The return values are still dropped at the three sites. read from source

**Changed.** None of the cited yakogl lines. The Zephyr lines in the addendum (`cache.c`, `core_cr.h`, `v4.5.0`) were
not rechecked; they are not yakogl. read from source

**Scene 12.** The conclusion of the addendum still holds: yakogl's flush cleans only the safety buffers, scene 12a and
12b act on the application buffer, so the 12a/12b expectation is unchanged, and the missing `DSB` after the flush remains
the open point. inferred. Whether either flush does anything on the board is still **not measured**.
