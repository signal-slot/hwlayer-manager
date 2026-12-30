# RT1170 cm7: what the D-cache clean after a blend consists of (read from source)

Host-only source read, 2026-12-30. No board access, no measurement.
Support for plan #490: `tests/board/rt1170_blend_bench` times the blend alone
(`path=blend`) and with the D-cache clean a non-coherent display master needs
(`path=blend+sync`). This page says what the difference of the two should
consist of, so that the board figures can be judged when they arrive. No cycle
or time figure on this page is a measurement, and none is given.

**Source reading in support of portability and timing evidence only.** It
never counts toward M1 to M3, and the choice of the
M3-06 third target stays with the owner.

Trees: Zephyr `v4.5.0` at `$ZEPHYR_WORKSPACE/zephyr`, and beside it the
`cmsis_6` module (commit `1c1840af7a7e757d6e2fec3ddb0e5ce0dfcc93c8`, the
revision of `west.yml:130-133`) and the NXP HAL. Memory regions, MPU
attributes and placement are in
[`rt1170-cm7-memory-source.md`](rt1170-cm7-memory-source.md) and are not
repeated here.

Tags: **read from source** = stated by the cited line. **inferred** = my
reading or arithmetic, not shown by any one line. **not measured** = needs the
board.
Abbreviations: `Z/` = `zephyr/`, `C/` =
`modules/hal/cmsis_6/CMSIS/Core/Include/`, `H/` =
`modules/hal/nxp/mcux/mcux-sdk-ng/devices/RT/RT1170/MIMXRT1176/`, `bench` =
`tests/board/rt1170_blend_bench/src/main.c`, `blend` =
`crates/composition-blend/src/lib.rs` (the last two in this repository).

## 1. What `sys_cache_data_flush_range` does on the Cortex-M7

The call chain, all **read from source**:

1. `sys_cache_data_flush_range` returns `cache_data_flush_range(addr, size)`
   when `CONFIG_CACHE_MANAGEMENT` and `CONFIG_DCACHE` are set, else
   `-ENOTSUP` (`Z/include/zephyr/cache.h:211-220`).
2. With `CONFIG_ARCH_CACHE` the header included is `zephyr/arch/cache.h`
   (`Z/include/zephyr/cache.h:27-28`), where `cache_data_flush_range` is
   `arch_dcache_flush_range` (`Z/include/zephyr/arch/cache.h:110`).
3. `arch_dcache_flush_range` calls `SCB_CleanDCache_by_Addr(start_addr, size)`
   and returns 0 (`Z/arch/arm/core/cortex_m/cache.c:57-62`; built when
   `CONFIG_ARCH_CACHE` is set, `Z/arch/arm/core/cortex_m/CMakeLists.txt:48`).
4. `SCB_CleanDCache_by_Addr` is in `C/m-profile/armv7m_cachel1.h:392-411`,
   included by `C/core_cm7.h:2458-2459`.

What step 4 does:

| Item | Behaviour | Source (**read from source**) |
|---|---|---|
| Guard | nothing at all, barriers included, when `size <= 0` (the parameter is `int32_t`) | `armv7m_cachel1.h:392,395` |
| Alignment | adds the start's offset in its line to the size: `op_size = dsize + (addr & 31)`. The address is not rounded down; the comment says the register uses bits 31..5 only | `armv7m_cachel1.h:396-397,402` |
| Barrier before | one `DSB` | `armv7m_cachel1.h:399` |
| Loop | per line: one write of the address to `SCB->DCCMVAC` (clean by address to PoC), address `+= 32`, `op_size -= 32`, while `op_size > 0` | `armv7m_cachel1.h:401-405`; register `C/core_cm7.h:508` |
| Barriers after | one `DSB`, one `ISB` | `armv7m_cachel1.h:407-408` |
| Invalidate | none; this is clean only (the clean-and-invalidate form is a separate function) | `armv7m_cachel1.h:402,422-440` |

So one call visits `ceil((size + (addr & 31)) / 32)` lines (**inferred** from
the loop), whether each line is dirty, clean or absent: the loop has no test of
the line's state (**read from source**).

### D-cache line size and size

| Fact | Value | Source | Tag |
|---|---|---|---|
| Line size, devicetree | 32 bytes | `Z/dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx_cm7.dtsi:23` | read from source |
| Line size, HAL device header | 32 bytes (`FSL_FEATURE_L1DCACHE_LINESIZE_BYTE`) | `H/MIMXRT1176_cm7_features.h:309-310` | read from source |
| Line size the CMSIS loop steps by | 32 bytes (`__SCB_DCACHE_LINE_SIZE`) | `C/m-profile/armv7m_cachel1.h:43-45` | read from source |
| A D-cache exists | `__DCACHE_PRESENT 1` | `H/MIMXRT1176_cm7_COMMON.h:342` | read from source |
| **D-cache size** | **not stated** by the headers searched (the HAL's RT1176 device directory, the Zephyr imxrt DTS, SoC and EVK board directories). CMSIS reads the geometry at run time from `SCB->CCSIDR` (`armv7m_cachel1.h:295-303`) | — | read from source (the lines cited); the absence is my search result |
| D-cache size used below | **32 KiB = 1024 lines** | NXP's [i.MX RT1170 fact sheet](https://www.nxp.com/docs/en/fact-sheet/i.MX-RT1170-FS.pdf), "32 KB D-cache w/ ECC" in the Cortex-M7 block (fetched 2026-12-30). It is not in the Zephyr workspace | inferred for this board until `CCSIDR` is read on it |
| Associativity | 4 ways, so 256 sets at 32 KiB | the way field of `DCCSW` is 2 bits wide (`C/core_cm7.h:837-838`), which allows up to 4 ways | inferred |

## 2. What the difference `blend+sync` − `blend` consists of

The timed interval is `ce_blend` then `clean_dst` between two `CYCCNT` reads
(`bench:396-401`). `path=blend` starts after a `ce_blend` with nothing cleaned,
and `blend+sync` makes an untimed `ce_blend` first for the same reason
(`bench:394-397`). `clean_dst` calls `sys_cache_data_flush_range` once per
`range.calls` and checks each return (`bench:360-372`). The range is one call
over all written rows when the overlay is as wide as the destination, else one
call per row (`bench:512-518`). All **read from source**.

So the difference should be the sum of these (**inferred**; each **not
measured**):

1. **The first `DSB`.** It waits for memory accesses the blend left
   outstanding, including write-backs of lines evicted near its end.
   `path=blend` has no barrier before its closing `CYCCNT` read, so that tail
   can fall outside `path=blend` and inside `blend+sync`.
2. **The loop over `N` lines** (`N` in the tables below): one register write
   per line, dirty or not. Grows with the size of the range, without limit.
3. **Write-back of the lines still dirty.** At most `D = min(N, 1024)` lines.
   The other `N − D` or more lines of the range were evicted (or never
   allocated) while the blend ran; their write-back is inside `path=blend`,
   apart from the tail in item 1.
4. **The closing `DSB` and `ISB` of each call**, plus the call overhead, times
   `calls`. A per-row case waits at every row for that row's write-backs, so
   rows do not drain in parallel.
5. The `clean_dst` loop itself.

Not in it: no source invalidate is done or timed (`bench:520-521`), and there
is no line of the source, map or stack in the clean (`bench:514`).

What follows for judging the figures (**inferred**): items 2 and 4 grow with
`N` and `calls`, item 3 stops growing at 1024 lines. So the difference per line
of the range is not expected to be constant from 64x64 to full screen, and a
large case is not expected to cost `N` write-backs. A difference of the order
of the blend itself on a large case would need an explanation. A small case can
have `D = N`: everything it wrote may still be dirty.

`D` is an upper bound, not the number of dirty lines at clean time:

- The blend also allocates lines for the source, and the premultiplied cases
  for the coverage map; all of these take ways from dirty destination lines.
  **inferred**
- The opaque cases load the destination pixel too before storing it
  ([`composition-blend-thumbv7em-codegen.md`](composition-blend-thumbv7em-codegen.md),
  the loop listing and "Opaque is not a copy loop"), so destination lines are
  read into the cache in every kind. The Cortex-M7 option to stop allocating on
  long runs of pure stores (`ACTLR.DISRAMODE` disables it,
  `C/core_cm7.h:968-969`; behaviour from the core's manual) is therefore not
  expected to matter here. **inferred**
- For the ranges below, mapping each line to one of 256 sets and allowing 4 per
  set gives the same bound `min(N, 1024)` in every row, so set conflicts do not
  lower it further. **inferred** (arithmetic; assumes 32-byte-aligned buffers,
  `bench:94,110`, and index = address / 32 mod 256)

## 3. Every `blend+sync` case: bytes, lines, dirty bound

The cases are `bench:148-163` without the DTCM one, which is not cacheable and
has no `blend+sync` form (`bench:133-135,658-661`), times three kinds
(`bench:662-664`): 7 × 3 = 21 per output size. Destination position and size
are `bench:501-518`; `premul25` cleans only the top `ceil(h/4)` rows.

All figures are **inferred** (arithmetic from those lines, the line loop of §1
and, for `D`, the 1024-line assumption). Columns: *bytes* = bytes passed to the
clean, summed over the calls; *calls* = calls of
`sys_cache_data_flush_range`; *N* = lines the CMSIS loop visits; *D* = most
lines of the range that can be dirty at once; *N − D* = at least this many
lines were already out of the cache, or were never in it.

### 1920x1080 (the default output)

| Case | Buffers | bytes | calls | N | D | N − D |
|---|---|---|---|---|---|---|
| `64x64-opaque-blend+sync` | SDRAM | 16384 | 64 | 512 | 512 | 0 |
| `64x64-premul100-blend+sync` | SDRAM | 16384 | 64 | 512 | 512 | 0 |
| `64x64-premul25-blend+sync` | SDRAM | 4096 | 16 | 128 | 128 | 0 |
| `256x256-opaque-blend+sync` | SDRAM | 262144 | 256 | 8192 | 1024 | 7168 |
| `256x256-premul100-blend+sync` | SDRAM | 262144 | 256 | 8192 | 1024 | 7168 |
| `256x256-premul25-blend+sync` | SDRAM | 65536 | 64 | 2048 | 1024 | 1024 |
| `1920x120-opaque-blend+sync` | SDRAM | 921600 | 1 | 28800 | 1024 | 27776 |
| `1920x120-premul100-blend+sync` | SDRAM | 921600 | 1 | 28800 | 1024 | 27776 |
| `1920x120-premul25-blend+sync` | SDRAM | 230400 | 1 | 7200 | 1024 | 6176 |
| `1920x1080-opaque-blend+sync` | SDRAM | 8294400 | 1 | 259200 | 1024 | 258176 |
| `1920x1080-premul100-blend+sync` | SDRAM | 8294400 | 1 | 259200 | 1024 | 258176 |
| `1920x1080-premul25-blend+sync` | SDRAM | 2073600 | 1 | 64800 | 1024 | 63776 |
| `960x540-opaque-blend+sync` | SDRAM | 2073600 | 540 | 64800 | 1024 | 63776 |
| `960x540-premul100-blend+sync` | SDRAM | 2073600 | 540 | 64800 | 1024 | 63776 |
| `960x540-premul25-blend+sync` | SDRAM | 518400 | 135 | 16200 | 1024 | 15176 |
| `64x64-opaque-blend+sync.ocram` | OCRAM | 16384 | 1 | 512 | 512 | 0 |
| `64x64-premul100-blend+sync.ocram` | OCRAM | 16384 | 1 | 512 | 512 | 0 |
| `64x64-premul25-blend+sync.ocram` | OCRAM | 4096 | 1 | 128 | 128 | 0 |
| `256x256-opaque-blend+sync.ocram` | OCRAM | 262144 | 1 | 8192 | 1024 | 7168 |
| `256x256-premul100-blend+sync.ocram` | OCRAM | 262144 | 1 | 8192 | 1024 | 7168 |
| `256x256-premul25-blend+sync.ocram` | OCRAM | 65536 | 1 | 2048 | 1024 | 1024 |

### 720x1280 (`CONFIG_BLEND_BENCH_OUTPUT_720X1280`)

The overlay is clipped to the output (`1920x120` keeps its name at 720 wide).
The half-size case starts 720 bytes into a row, 16 bytes into a line
(`bench:154-158`), so each call visits 46 lines for 1440 bytes: `N × 32` is
more than *bytes* in those three rows only.

| Case | Buffers | bytes | calls | N | D | N − D |
|---|---|---|---|---|---|---|
| `64x64-opaque-blend+sync` | SDRAM | 16384 | 64 | 512 | 512 | 0 |
| `64x64-premul100-blend+sync` | SDRAM | 16384 | 64 | 512 | 512 | 0 |
| `64x64-premul25-blend+sync` | SDRAM | 4096 | 16 | 128 | 128 | 0 |
| `256x256-opaque-blend+sync` | SDRAM | 262144 | 256 | 8192 | 1024 | 7168 |
| `256x256-premul100-blend+sync` | SDRAM | 262144 | 256 | 8192 | 1024 | 7168 |
| `256x256-premul25-blend+sync` | SDRAM | 65536 | 64 | 2048 | 1024 | 1024 |
| `1920x120-opaque-blend+sync` | SDRAM | 345600 | 1 | 10800 | 1024 | 9776 |
| `1920x120-premul100-blend+sync` | SDRAM | 345600 | 1 | 10800 | 1024 | 9776 |
| `1920x120-premul25-blend+sync` | SDRAM | 86400 | 1 | 2700 | 1024 | 1676 |
| `720x1280-opaque-blend+sync` | SDRAM | 3686400 | 1 | 115200 | 1024 | 114176 |
| `720x1280-premul100-blend+sync` | SDRAM | 3686400 | 1 | 115200 | 1024 | 114176 |
| `720x1280-premul25-blend+sync` | SDRAM | 921600 | 1 | 28800 | 1024 | 27776 |
| `360x640-opaque-blend+sync` | SDRAM | 921600 | 640 | 29440 | 1024 | 28416 |
| `360x640-premul100-blend+sync` | SDRAM | 921600 | 640 | 29440 | 1024 | 28416 |
| `360x640-premul25-blend+sync` | SDRAM | 230400 | 160 | 7360 | 1024 | 6336 |
| `64x64-opaque-blend+sync.ocram` | OCRAM | 16384 | 1 | 512 | 512 | 0 |
| `64x64-premul100-blend+sync.ocram` | OCRAM | 16384 | 1 | 512 | 512 | 0 |
| `64x64-premul25-blend+sync.ocram` | OCRAM | 4096 | 1 | 128 | 128 | 0 |
| `256x256-opaque-blend+sync.ocram` | OCRAM | 262144 | 1 | 8192 | 1024 | 7168 |
| `256x256-premul100-blend+sync.ocram` | OCRAM | 262144 | 1 | 8192 | 1024 | 7168 |
| `256x256-premul25-blend+sync.ocram` | OCRAM | 65536 | 1 | 2048 | 1024 | 1024 |

## 4. Alternatives

None of these is in the bench app today, and none is measured.

### 4.1 Clean the whole cache by set and way when the range is larger than the cache

- **What the source says (read from source).** `sys_cache_data_flush_all`
  (`Z/include/zephyr/cache.h:103-109`) reaches `arch_dcache_flush_all`, which
  calls `SCB_CleanDCache` (`Z/arch/arm/core/cortex_m/cache.c:28-33`). That
  selects the L1 data cache, reads `CCSIDR`, writes `DCCSW` once per set and
  way, then `DSB` and `ISB` (`C/m-profile/armv7m_cachel1.h:288-316`). It does
  not invalidate.
- **Inferred.** At 32 KiB that is 1024 register writes whatever the range, with
  one barrier set instead of one per row. It is fewer operations than `N` in
  every row of §3 with `N > 1024`, more in the rows with `N < 1024`. It also
  writes back dirty lines that are not frame buffer (stack, map, kernel data);
  there are still at most 1024 write-backs in all.
- **A board run would have to compare** `ce_blend` + `sys_cache_data_flush_all`
  with the present `blend+sync`, case by case from the same start state, the
  64x64 cases included so that both sides of 1024 lines are seen. It should
  also print `CCSIDR`, which fixes the threshold.

### 4.2 A write-through mapping of the frame buffer

- **What the source says (read from source).**
  `CONFIG_ARM_MPU_SRAM_WRITE_THROUGH` selects write-through instead of
  write-back for SRAM regions (`Z/arch/arm/core/mpu/Kconfig:105-109`). The
  board's table then uses `REGION_RAM_WT_ATTR` for the OCRAM, OCRAM1, OCRAM2
  and SDRAM entries
  (`Z/boards/nxp/common/mpu/rt11xx_cm7_mpu_regions.c:28-32,163-183`;
  attribute `Z/include/zephyr/arch/arm/mpu/arm_mpu_v7m.h:135-137`). See
  section 3 of [`rt1170-cm7-memory-source.md`](rt1170-cm7-memory-source.md).
- **Inferred.** The option is not per buffer: it changes the whole of those
  regions, the source, the map and the kernel's data in SDRAM with them.
  Mapping the frame buffer alone needs an MPU region of its own, which the
  default table does not have. With write-through no line is left dirty, so
  there is no clean to do, but a `DSB` is still needed before the display is
  told to read, to drain outstanding writes; the cost of the stores moves into
  the blend.
- **A board run would have to compare** `path=blend` plus one `DSB` in a
  write-through build with `path=blend+sync` in the default build (that is the
  time until the frame is in memory, on both sides), and `path=blend` of the
  two builds, for every SDRAM and OCRAM case. The premultiplied cases, which
  read the destination, and the opaque ones may move differently. The DTCM
  cases are a control: their region does not change. The build's `.config` must
  show the option.

### 4.3 Clean only the ranges that `touched_ranges` reports

- **What the source says (read from source).** `touched_ranges` returns the
  destination byte ranges `blend` with the same arguments writes, one per
  visited span with adjacent ones merged; if `out` is too small the last entry
  is widened to bound the rest (`blend:436-449,468-482`). Without a map (always
  for an opaque source) a span is the whole clipped row; with one, it is each
  run of set map bits (`blend:317-343,450`). `ce_blend`, which the bench calls,
  does not report them; the C entry point
  [`ce_blend_touched_ranges`](../crates/composition-ffi/include/composition_engine.h)
  does.
- **Inferred.** In the bench's own cases this changes no line count: every
  pixel of a written row has a non-zero alpha, and the bench already cleans
  only the written rows (`bench:501-518`), so the merged ranges are the same
  bytes, one range when the overlay spans the destination and one per row
  otherwise. It differs from a caller that cleans the whole overlay rectangle
  (`premul25`: four times the rows), and on sparse content with gaps inside
  rows, which the bench does not have. There the ranges are more and shorter:
  fewer lines, but a `DSB`, `DSB`, `ISB` set per range, and ranges that share a
  line clean it twice.
- **A board run would have to compare**, on a sparse overlay: the time to build
  the range list (a second walk of the map, plus the array it needs) and to
  clean each range, against one clean per written row, against the whole
  overlay rectangle, and against 4.1. On the present cases it could only show
  the cost of building the list.
