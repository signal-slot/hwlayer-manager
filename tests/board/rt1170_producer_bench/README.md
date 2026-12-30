# Full-redraw producer timing on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170 that times a
CPU producer redrawing a whole destination buffer D: the term `p` of
[`docs/precomposition-latch-budget.md`](../../../docs/precomposition-latch-budget.md)
(§2, §3 and §6 item 3). It times three producers with the DWT cycle counter,
each alone and with the D-cache clean a non-coherent display master needs after
it: by address over D and, for D in SDRAM, also of the whole D-cache. It does not blend, links no engine library and does not touch the display.

**These are the simplest producers, so their times are a lower bound for a real
user interface renderer** (inferred).

**Portability and timing evidence only.** It never counts toward M1 to M3, and
it does not choose the M3-06 third target (that stays the owner's decision).

**Status: host build only, not run on a board** (2026-12-30). No board figure
exists yet: **not measured**, for any of the three paths. Which of the two cleans
is cheaper is not known.

[`../rt1170_mem_bench`](../rt1170_mem_bench/README.md) times plain `volatile`
word reads, writes and copies of 16 KiB to 2 MiB; those cases are not repeated
here. This app times whole frames drawn by ordinary compiled C and the libc
`memcpy`.

## Build

Prerequisites: a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`) and the Zephyr SDK with `arm-zephyr-eabi`. No
Rust. From the Zephyr workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the
repository root:

```sh
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_producer_bench_A <repo>/tests/board/rt1170_producer_bench
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_producer_bench_B <repo>/tests/board/rt1170_producer_bench
```

Revision A is the MIMXRT1170-EVK, revision B the MIMXRT1170-EVKB.

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_PRODUCER_BENCH_ITERATIONS` | 20 | Timed redraws per case after one untimed warm-up (20 to 1000) |

Host build of 2026-12-30 (task image, Zephyr v4.5.0, Zephyr SDK 1.0.1): both
commands exit 0 with no compiler warning. Link report:

| `-b` | FLASH | RAM (SDRAM) | DTCM | OCRAM1 |
|---|---|---|---|---|
| `...@A/...` | 47832 B of 16 MB | 16596416 B of 64 MB | 0 | 256 KB of 512 KB |
| `...@B/...` | 48028 B of 64 MB | 16596480 B of 64 MB | 0 | 256 KB of 512 KB |

## Cases

24 cases: three producers, three sizes, each `draw` and `draw+clean` (18), and
`draw+clean-all` for the two SDRAM sizes (6). Every pixel is 32 bits and every
redraw covers the whole buffer (stride = width). **None has been measured.**

| Case | Size | Bytes | Destination | Source |
|---|---|---|---|---|
| `fill-720x1280-sdram-draw`, `fill-720x1280-sdram-draw+clean`, `fill-720x1280-sdram-draw+clean-all` | 720x1280 | 3686400 | SDRAM | none |
| `gradient-720x1280-sdram-draw`, `gradient-720x1280-sdram-draw+clean`, `gradient-720x1280-sdram-draw+clean-all` | 720x1280 | 3686400 | SDRAM | none |
| `memcpy-720x1280-sdram-draw`, `memcpy-720x1280-sdram-draw+clean`, `memcpy-720x1280-sdram-draw+clean-all` | 720x1280 | 3686400 | SDRAM | SDRAM |
| `fill-1920x1080-sdram-draw`, `fill-1920x1080-sdram-draw+clean`, `fill-1920x1080-sdram-draw+clean-all` | 1920x1080 | 8294400 | SDRAM | none |
| `gradient-1920x1080-sdram-draw`, `gradient-1920x1080-sdram-draw+clean`, `gradient-1920x1080-sdram-draw+clean-all` | 1920x1080 | 8294400 | SDRAM | none |
| `memcpy-1920x1080-sdram-draw`, `memcpy-1920x1080-sdram-draw+clean`, `memcpy-1920x1080-sdram-draw+clean-all` | 1920x1080 | 8294400 | SDRAM | SDRAM |
| `fill-256x256-ocram-draw`, `fill-256x256-ocram-draw+clean` | 256x256 | 262144 | OCRAM1 | none |
| `gradient-256x256-ocram-draw`, `gradient-256x256-ocram-draw+clean` | 256x256 | 262144 | OCRAM1 | none |
| `memcpy-256x256-ocram-draw`, `memcpy-256x256-ocram-draw+clean` | 256x256 | 262144 | OCRAM1 | SDRAM |

720x1280 is the size of the EVK's RK055 panel. The 256x256 size is the
comparison with on-chip memory; it has no SDRAM case of the same size, so
compare it per pixel (all sizes are several times a 32 KiB D-cache, inferred).

### The producers

| `op` | What a redraw does |
|---|---|
| `fill` | stores one colour in every pixel (`0xFF002080` XOR the redraw's number) |
| `gradient` | computes every pixel: `0xFF000000 \| y<<12 \| x`, XOR the redraw's number. A ramp in x and in y; no two pixels of a frame are equal |
| `memcpy` | `memcpy` of a complete frame of the same size from a second SDRAM buffer |

`main.c` is built with `-O2` (`CMakeLists.txt`; the rest of the image stays at
`-Os`). Read from the disassembly of the revision B build (2026-12-30): the
inner loops of `draw_fill` and `draw_gradient` store one word per step with
`str.w`, with no `memset`, `stm` or `strd`. The linked `memcpy` is hal_nxp's
`fsl_memcpy.S` (`CONFIG_MCUX_OPTIMIZED_MEMCPY=y`), not picolibc's; with both
buffers word aligned, as here, it copies 16 bytes per step with `ldmia` and
`stmia`. A producer that uses block stores or a 2D engine could be faster than
these.

### What is timed

- `draw`: the redraw alone. Stores still in the write buffer, and dirty lines
  still in the D-cache, are not part of it.
- `draw+clean`: the redraw and then one `sys_cache_data_flush_range` over the
  written rows, which are the whole buffer (contiguous), inside the same two
  `CYCCNT` reads. The Zephyr call ends with a DSB.
- `draw+clean-all`: the redraw and then one `sys_cache_data_flush_all`, inside
  the same two reads. It writes back every dirty line of the D-cache, not only
  lines of D (see "The whole-cache clean").
- Before a case: the destination is filled with `0xDEADBEEF`, the `memcpy`
  source is drawn, the whole D-cache is cleaned and invalidated, and one
  untimed warm-up redraw runs.
- `draw+clean` and `draw+clean-all` run one more untimed redraw before each
  timed one, so that all paths start from the cache state a redraw leaves, not
  from lines the previous clean left clean.
- The source of `memcpy` is not cleaned or invalidated: the CPU wrote it. Each
  redraw first writes its number into the source's first pixel (untimed).
- Code runs from flash through the I-cache; the main stack is in SDRAM.
  Interrupts stay enabled, so a SysTick interrupt lands in long samples.
- Each sample is checked against the uptime around it (within 2 ms, under 4 s,
  before the 32-bit counter wraps), and after a case the counter must still be
  enabled with no sample 0.
- After the timed redraws of a case, a checksum (FNV-1a over the words) of the
  whole destination is compared with one computed from what the last redraw
  must have written. So the compiler cannot drop the writes unnoticed.

The core clock is `CLOCK_GetRootClockFreq(kCLOCK_Root_M7)` (fallback
`sys_clock_hw_cycles_per_sec()`), computed from the clock registers, not
measured. The D-cache and I-cache are at the board default, printed in `CACHE`.

### The whole-cache clean

Read from source in the Zephyr v4.5.0 workspace (2026-12-30). Paths are under
`zephyr/`, except the CMSIS header, under `modules/hal/cmsis_6/CMSIS/Core/`.

- **It exists for this SoC.** `sys_cache_data_flush_all`
  (`include/zephyr/cache.h:103-109`) calls `cache_data_flush_all` when
  `CONFIG_CACHE_MANAGEMENT` and `CONFIG_DCACHE` are set, else returns
  `-ENOTSUP`. That name is `arch_dcache_flush_all`
  (`include/zephyr/arch/cache.h:61`). The RT11xx cm7 uses the architecture's
  cache functions: only the cm4 defaults to `EXTERNAL_CACHE`
  (`soc/nxp/imxrt/imxrt11xx/Kconfig.defconfig:43-45`), and
  `soc/nxp/imxrt/Kconfig.defconfig:86` turns cache management on. The `.config`
  of both builds above has `CONFIG_CACHE_MANAGEMENT=y`, `CONFIG_DCACHE=y` and
  `CONFIG_ARCH_CACHE=y`.
- **What it does.** `arch_dcache_flush_all`
  (`arch/arm/core/cortex_m/cache.c:28-33`) calls CMSIS `SCB_CleanDCache` and
  returns 0. That function (`Include/m-profile/armv7m_cachel1.h:288-316`) reads
  the cache's sets and ways from `CCSIDR`, writes `DCCSW` (clean by set/way)
  once for each, and ends with DSB and ISB. Its number of operations depends on
  the size of the cache, not of D (inferred). In the disassembly of the
  revision B build, `run_case` calls `arch_dcache_flush_all` between the two
  `CYCCNT` reads, and that function stores to `DCCSW` in a loop.
- **Interrupts enabled, stack cached.** A clean writes dirty lines to memory and
  discards nothing. Zephyr's comment in `arch_dcache_invd_all`
  (`arch/arm/core/cortex_m/cache.c:37-46`) rejects a whole-cache *invalidate*
  because it can lose dirty lines of the running stack, and names the whole-cache
  clean and clean-invalidate as the safe ones. An interrupt during the loop may
  dirty a line the loop has already passed; that line stays dirty in the cache.
  D is written before the loop starts and no interrupt handler writes it, so D
  still reaches memory (inferred). The app does not lock interrupts.
- A non-zero return is reported as `PRODUCER-ERROR` and the case gets no result.

The time of `draw+clean-all` includes writing back whatever else is dirty, for
example the stack. In a real program that can be more than here (inferred).

## Run

Not done here. The console is the board's `zephyr,console` (LPUART1, 115200).
`CONFIG_BOOT_DELAY=45000`: nothing is printed before 45 s of uptime, so that the
console can be attached again (`main` waits for what Zephyr's own wrapping wait
leaves; see "Boot delay" in
[`../rt1170_blend_bench`](../rt1170_blend_bench/README.md)). Capture from reset
to the `PRODUCER-DONE` line.

## Output

```
PRODUCER-BENCH v1 board=<target> iterations=<n>
PRODUCER-INFO buffers sdram_dst=<addr> sdram_src=<addr> ocram_dst=<addr>
CLOCK m7_root_hz=<n> sys_clock_hw_cycles_per_sec=<n> SystemCoreClock=<n> (unused)
CLOCK ns_from=<m7_root|sys_clock_hw_cycles_per_sec> hz=<n>
CACHE dcache=<on|off> icache=<on|off> ccr=<hex> (board default, not changed by the app)
DWT lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n> read_overhead_cycles=<n>
PRODUCER-INFO at=header uptime_ms=<n>
PRODUCER-CASE case=<name> op=<fill|gradient|memcpy> path=<draw|draw+clean|draw+clean-all> size=<WxH> bytes=<n> dst=<SDRAM|OCRAM> src=<SDRAM|none>
PRODUCER-CHECK case=<name> <ok|fail> sum=<hex> want=<hex>
PRODUCER-RESULT case=<name> cycles_min=<n> cycles_median=<n> cycles_max=<n> ns_min=<n> ns_median=<n> ns_max=<n> ns_per_px_median=<n.nnn>
PRODUCER-ERROR ...                            what failed
PRODUCER-INFO at=end uptime_ms=<n>
PRODUCER-DONE status=<ok|fail> cases=<n> errors=<n>
```

`cases=` counts the `PRODUCER-RESULT` lines (24 in a good run). The median is
the lower middle sample. A case with an error gets no `PRODUCER-RESULT` line and
the run ends `status=fail`. These are not blend timings, so the app prints no
`PRECOMPOSE-BENCH` line.
