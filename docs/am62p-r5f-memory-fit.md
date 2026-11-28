# Does the engine plus the board test fit the MCU R5F memory? (M3-05 input)

Desk study, 2026-11-29. **No build and no board measurement is behind any number in this file.** Every figure is one of:

* **read from source**: copied from the named file and line of this repository (which in turn quotes the device tree and the kernel source);
* **inferred**: computed here from read figures, or a reading of how the pieces fit;
* **not recorded**: no figure exists in the repository.

Nothing was built, linked or run for this document. One image-build record exists (`docs/board-test-am62p-r5f.md` line 89). It is quoted as a record, tagged as such, and neither repeated nor checked here. The lab's board addresses are not used. The SoC addresses are the public ones from the device tree.

## 1. Memory the MCU R5F can use (size from source)

| Region | SoC address | Size | Tag and source |
|---|---|---|---|
| MCU R5F ATCM | `0x79000000` | 32 KiB (`0x8000`) | read from source: `docs/am62p-dt-source.md` line 170; `docs/am62p-r5f-remoteproc-source.md` line 140. The DT has `ti,atcm-enable = <0>` (dt-source line 173; remoteproc-source line 140: "disabled for the core") |
| MCU R5F BTCM | `0x79020000` | 32 KiB (`0x8000`) | read from source: `docs/am62p-dt-source.md` lines 170 and 173; `docs/am62p-r5f-remoteproc-source.md` line 141 (BTCM enabled, at R5F address 0 with `ti,loczrama = <0>`) |
| MCU SRAM (`mcu_ram`) | `0x79100000` | 512 KiB (`0x80000`) | read from source: `docs/am62p-dt-source.md` line 174; `docs/am62p-r5f-remoteproc-source.md` line 142 |
| Region 0, vring DMA pool | `0x9b800000` | 1 MiB (`0x100000`) | read from source: `docs/am62p-dt-source.md` lines 17 and 185-186 (Verdin override); `docs/am62p-r5f-remoteproc-source.md` line 143. `no-map`, not loadable |
| Region 1, firmware carve-out | `0x9b900000` | 15 MiB (`0xf00000`) | read from source: `docs/am62p-dt-source.md` lines 17 and 187-188 (Verdin override); `docs/am62p-r5f-remoteproc-source.md` line 144. Image sections and the trace buffer may be placed here (same line) |
| Code and data must fit | `0x9b900000` to `0x9c800000` | 15 MiB | read from source: `docs/am62p-dt-source.md` lines 208-209 |

Remarks:

* The Verdin carve-out size comes from the Toradex Verdin dtsi quoted in `docs/am62p-dt-source.md` (c). The remoteproc study cites the SK board file for the same addresses and sizes (lines 143-144), and its line 153-155 says it is not known whether the Verdin carve-out has the SK's size. The dt study states the Verdin figures. The running board's device tree is **not recorded**; the board run reads it (section 5).
* `docs/am62p-dt-source.md` line 216 says mainline v6.18 moves the carve-outs and leaves the MCU core disabled. Which tree the booted kernel uses is **not recorded**.
* The CI linker script (`backends/twoplane/arm/cortex-r5.ld` lines 7-8: 1 MiB FLASH at `0x0`, 256 KiB RAM at `0x00100000`) is a stand-in for no board (`docs/m3-05-firmware-link-plan.md` line 80). It says nothing about the AM62P.

## 2. What the image puts in memory

Where the framebuffers live is read from the board test's C and build files.

| Item | Size | Placed in | Tag and source |
|---|---|---|---|
| Two application buffers `app_mem[2][W*H]`, `uint16_t` (RGB565), `__aligned(64)`, static, no section attribute | 1280 x 800 x 2 B = 2,048,000 B each, 4,096,000 B (3.91 MiB) together | zero-initialised data (`.bss`, or what Zephyr's linker script gives an uninitialised static). No source places them in TCM | read from source: `tests/board/am62p_r5f/src/main.c` line 41 (declaration) and lines 18-23 (defaults), `tests/board/am62p_r5f/CMakeLists.txt` lines 49-50 (1280 and 800). Size **inferred** (product). Region **inferred** from the absence of any section attribute and from `docs/board-test-am62p-r5f.md` line 66 ("in `.bss`, 2 MB each") |
| Safety frame buffers (two, ARGB8888, panel size) | **not recorded**: the DSS driver allocates them and it is outside this repository. At 1280 x 800 ARGB8888 would be 4,096,000 B each (**inferred**, 1280 x 800 x 4); the panel size is not recorded | decided by the driver (the demo module's DSS driver passed in `ZEPHYR_MODULES`); the test only receives pointers | read from source: `tests/board/am62p_r5f/src/scenes.c` lines 233-236 and 244-247 (pointers and stride come from the driver); `CMakeLists.txt` lines 4-6 (driver not in this repository). Size and region: **not recorded** |
| Engine storage `storage[CE_ENGINE_SIZE]`, aligned 8 | 28,672 B (28 KiB) | `.bss` | read from source: `scenes.c` line 45; `docs/m3-05-firmware-link-plan.md` line 78 |
| Backend record table, `RECORDS = 5` records | 5 x 32 = 160 B | `.bss` | read from source: `scenes.c` lines 36 and 42; `backends/twoplane/ce_twoplane.h` lines 55-63 (eight 32-bit fields; `pa` is `uintptr_t`, 4 B on the R5F). Size **inferred** (8 x 4 B per record, no padding) |
| `foreign_mem[16]` (`uint32_t`) | 64 B | `.bss` | read from source: `scenes.c` line 48 |
| `backend` and `port` structures | **not recorded** (small by construction, inferred) | `.bss` | read from source: `scenes.c` lines 43-44 |
| Main thread stack | 16,384 B (16 KiB) | Zephyr kernel stack in the image's RAM (placement **inferred**) | read from source: `tests/board/am62p_r5f/prj.conf` line 27 (`CONFIG_MAIN_STACK_SIZE=16384`). A setting, not a measurement (`docs/m3-05-firmware-link-plan.md` line 84) |
| Console | `CONFIG_RAM_CONSOLE=y` (`prj.conf` line 14); `CONFIG_RAM_CONSOLE_BUFFER_SIZE` is not set there, so the buffer size is **not recorded** in the sources read for this study | RAM; offered to Linux as the trace buffer, so its device address must lie in ATCM/BTCM, `sram` or carve-out region 1, not region 0 | read from source: `docs/am62p-zephyr-upstream-source.md` lines 90-93 (trace entry size is the buffer size); `docs/am62p-r5f-remoteproc-source.md` line 112 (address rule). The image-build record (below) mentions 64 KB |
| Engine library code (`libcomposition_engine.a`, release, `armv7r-none-eabihf`) | **not recorded** | wherever the image's linker script places `.text` | `docs/m3-05-firmware-link-plan.md` line 80: "no figure in this repository". No `scripts/measure-ffi-staticlib-size*` script or README is on this tip (a search of `scripts/` finds none) |
| Test C code, twoplane backend C, Zephyr kernel, DSS driver, rodata | **not recorded** | `.text`, `.rodata` | no source states a size |
| Heap | none used by the engine | | read from source: `docs/m3-05-firmware-link-plan.md` line 73; that line is itself "inferred", to be confirmed by an `nm` check (C4) not made here |

The image-build record, quoted for orientation only: `docs/board-test-am62p-r5f.md` line 89 lists, from the ELF section headers of an earlier build, text 80,412 B, data 192 B, bss 4,093,336 B, noinit 4,936,256 B, RAM_CONSOLE 65,536 B, ATCM 288 B of 32 KB, and the linker's report "RAM 9142656 B of 12 MB (72.66%)". These are that document's figures, from a build not repeated here. They differ from section 1 in one place (a 12 MB RAM region against the 15 MiB carve-out), which section 4 takes up.

## 3. Table: region, size, content, margin

All margins are **inferred** (subtraction) from the figures tagged in sections 1 and 2. No build and no board measurement is behind them.

| Region | Size (read from source) | What the image puts there | Margin | Tag |
|---|---|---|---|---|
| ATCM | 32,768 B | nothing that the source places there; the record in section 2 lists 288 B | 32,768 B free, or 32,480 B if the record holds | inferred; the 288 B is a quoted record |
| BTCM | 32,768 B | nothing that the source places there; not recorded | at most 32,768 B | inferred |
| MCU SRAM | 524,288 B | nothing that the source places there. The two application buffers (4,096,000 B) do **not** fit it | the buffers alone exceed it by 3,571,712 B | inferred (4,096,000 - 524,288) |
| Carve-out region 1 | 15,728,640 B | the figured static data: app buffers 4,096,000 + engine storage 28,672 + records 160 + foreign 64 + main stack 16,384 = 4,141,280 B. Plus the safety buffers if the driver puts them here (up to 2 x 4,096,000 = 8,192,000 B at 1280 x 800, inferred). Code, rodata and console: sizes not recorded | figured data only: 11,587,360 B free (73.7 %). With two such safety buffers: 3,395,360 B free. Code, rodata and console not yet subtracted | inferred; the margin shrinks by the not-recorded sizes |
| Vring DMA pool | 1,048,576 B | none of the image's static data | not recorded | inferred; not loadable (remoteproc-source line 143) |

Reading of the table:

1. **Only the 15 MiB carve-out can hold the framebuffers.** The two RGB565 application buffers are 3.91 MiB; ATCM, BTCM and MCU SRAM together are 576 KiB. The buffers sit in zero-initialised data, so the image's link must put that data in the carve-out. `docs/am62p-r5f-remoteproc-source.md` lines 153-155 warns that a linker script placing `.bss` elsewhere would put it into memory Linux owns [read from source].
2. **On the figures alone the image fits the 15 MiB carve-out with room to spare**, if the safety buffers and the code stay near the sizes assumed. The unknowns: the code size, the safety buffer placement and size (driver), and the panel size.
3. **A larger panel is refused by design.** The buffers are sized by `TEST_APP_MAX_WIDTH x TEST_APP_MAX_HEIGHT`; `scenes.c` lines 240-244 end the run with `SETUP: panel ... needs ...` when a panel needs more bytes [read from source].
4. **The engine's own data is small**: 28 KiB of storage, no heap [read from source]. Whether the engine's code alone would fit the 64 KiB TCM is **not recorded** (no code-size figure). The record's whole-image text of 80,412 B is larger than 64 KiB of TCM (inferred: 80,412 > 65,536), so the image as built would not fit TCM alone.

## 4. Differences between the sources to settle on the board

* The image-build record says RAM "12 MB", the dt study says region 1 is 15 MiB. The percentage in the record (9,142,656 B is 72.66 % of 12,582,912 B) suggests 12 MiB [inferred]. The linker's RAM region may be smaller than the carve-out, or the device-tree layout may differ [inferred, not established]. If it is smaller, the margin in section 3 holds against that region: 12,582,912 - 9,142,656 = 3,440,256 B (inferred from the record).
* The record's `noinit` of 4,936,256 B is more than section 2 explains (the RGB565 buffers are 4,096,000 B; two ARGB8888 safety buffers at 1280 x 800 would be 8,192,000 B). What is in `noinit` is **not recorded**.
* The remoteproc study doubts the Verdin carve-out size; the dt study states it. The running kernel's `carveout_memories` settles it.

## 5. Facts the board run must read

Nothing in this file may be quoted as a result before these are read.

| Fact | How |
|---|---|
| Size of each ELF section and each `PT_LOAD` segment (text, rodata, data, bss, noinit, RAM console, resource table), with addresses | `arm-zephyr-eabi-size -A` and `readelf -lS` on the built image; compare the segment addresses with `0x9b900000` to `0x9c800000` and the TCM ranges |
| Link map: the region each section lands in, and the linker's usage report | the build output and `zephyr.map`; check `app_mem` (and the safety buffers if static) are inside the carve-out |
| Size of the engine library's code | `size` and `nm --size-sort` of the `.a` members and of the final ELF; this also fills the "not recorded" code size (`docs/m3-05-firmware-link-plan.md` check C8) |
| Where the driver's safety buffers are, their size, and the panel size | the run's `SETUP:` console line (`scenes.c` line 271 prints panel size and safety stride); the buffers' address from the driver or a map symbol |
| Carve-outs as the running kernel has them | the `carveout_memories` file in the remoteproc debugfs directory while the image runs, with `resource_table` beside it (`docs/am62p-r5f-remoteproc-source.md` line 109 names the directory and files) |
| Memory nodes of the booted device tree | `reserved-memory` of the booted tree (`dtc -I fs /proc/device-tree`): the MCU regions' addresses and sizes against section 1 |
| Trace buffer size and device address | the `trace0` entry in `resource_table`; the address must lie in a region the driver resolves (section 2, console row) |
| Stack high-water mark of the main thread | a stack analysis after all scenes (`docs/m3-05-firmware-link-plan.md` line 87), against 16,384 B |
| No allocator in the image | `nm` for `__rust_alloc` and `__rdl_alloc` (check C4 of the same plan) |

## 6. For the planner

* The paper study finds no reason why the image should not fit the carve-out, and it cannot confirm a fit. The decisive unknowns are the code size, the safety buffer placement, and the 12 MiB against 15 MiB difference.
* Outside this item's contract: a library-size measurement script (none merged on this tip) and a linker-script check. The ELF read and the `carveout_memories` read in section 5 turn this document into a result.
