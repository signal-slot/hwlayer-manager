# Memory cost on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170 that times
plain memory accesses and the D-cache clean, per memory region. It is the
memory time under the blend figures of
[`../rt1170_blend_bench`](../rt1170_blend_bench/README.md), so that a later
page can separate it from the arithmetic.

**Timing evidence only.** It never counts toward M1 to M3, and it does not
choose the M3-06 third target (that stays the owner's decision).

**Status: host build only, not run on a board** (2026-12-30). No figure in
this directory is a measurement. The numbers of the host test are invented.

## Build

Prerequisites: a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`) and the Zephyr SDK with `arm-zephyr-eabi`. No
Rust. From the Zephyr workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the
repository root:

```sh
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_mem_bench_A <repo>/tests/board/rt1170_mem_bench
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_mem_bench_B <repo>/tests/board/rt1170_mem_bench
```

`CONFIG_MEM_BENCH_ITERATIONS` (default 20, 1 to 1000) is the number of timed
passes per case.

Host build of 2026-12-30 (task image, Zephyr v4.5.0, Zephyr SDK 1.0.1): both
commands exit 0 with no compiler warning in the app. Link report:

| `-b` | FLASH | RAM (SDRAM) | DTCM | OCRAM1 | OCRAM2 |
|---|---|---|---|---|---|
| `...@A/...` | 46972 B of 16 MB | 4202048 B of 64 MB | 256 KB of 256 KB | 128 KB of 512 KB | 128 KB of 512 KB |
| `...@B/...` | 47168 B of 64 MB | 4202048 B of 64 MB | 256 KB of 256 KB | 128 KB of 512 KB | 128 KB of 512 KB |

Host build of 2027-01-02, with `ns_median`: both commands exit 0, FLASH 47060 B
(`@A`) and 47256 B (`@B`), RAM unchanged.

The two DTCM buffers fill the whole 256 KiB of the devicetree. That the board's
FlexRAM split really gives that much is not checked from source
(`docs/rt1170-cm7-memory-source.md` §1); if it does not, the DTCM cases fault.

`prj.conf` sets `CONFIG_BOOT_DELAY=45000`, so that the console can be attached
again after a power cycle. Zephyr's own wait for that option
(`lib/os/boot_banner.c` of Zephyr v4.5.0, before `main`) is one `k_busy_wait`
counted in 32-bit cycles, which wraps at 996 MHz and lasts only about 1.9 s
(inferred from source, not measured). So `main` first calls `wait_boot_delay()`,
which busy-waits until **45 s of uptime**.

The console is the board's `zephyr,console` (LPUART1, 115200). Flashing is not
covered here. Capture from reset to the `MEM-DONE` line.

## What is timed

All accesses are 32-bit words. One pass goes once over `bytes`.

| op | Per word | Notes |
|---|---|---|
| `read` | load, add | the sum goes into a volatile sink |
| `write` | store of a constant | |
| `copy` | load src, store dst | |
| `rmw` | load src, load dst, XOR, store dst | the accesses of a premultiplied blend, without its arithmetic |
| `flush-dirty` | `sys_cache_data_flush_range` | the range was just dirtied by an untimed `rmw` |
| `flush-clean` | `sys_cache_data_flush_range` | the same range again, at once |

| region | Buffers (dst / src) | Cached | Sizes | ops |
|---|---|---|---|---|
| `dtcm` | DTCM / DTCM (`__dtcm_noinit_section`) | no | 16 KiB, 128 KiB | read, write, copy, rmw |
| `ocram` | OCRAM1 / OCRAM2 | write-back | 16 KiB, 128 KiB | all six |
| `sdram` | SDRAM / SDRAM (`__noinit`) | write-back | 16 KiB, 128 KiB, 2 MiB | all six |
| `sdram-ocram` | OCRAM1 / SDRAM | both | 16 KiB, 128 KiB | copy |

40 cases. The placement is the bench app's. `ocram` uses the two banks as that
app does (destination in OCRAM1, source in OCRAM2). `read` reads the
destination buffer. `bytes` is the size of the destination range (of the range
read, for `read`), not the bus traffic: `copy` moves it twice, `rmw` three
times.

**Sequence of a case:** fill the buffers, clean and invalidate the whole
D-cache (so that no case pays for lines an earlier one left dirty), one
untimed warm-up pass, then the timed passes; min, median (the lower middle
one) and max. A 16 KiB range is then served from the D-cache where the region
is cached; 128 KiB and 2 MiB are larger than the cache (`dcache_bytes` in the
header, read from `CCSIDR` at run time; the plan takes it to be 32 KiB).
After each `read`, `write`, `copy` and `rmw` case the first and last result
words are checked.

**Flush cases:** each iteration runs `rmw` (untimed), times the clean, then
times a second clean of the same range. The range is dirtied by `rmw` and not
by a fill because the Cortex-M7 can stop allocating lines on a long run of
full-line writes (read-allocate mode; architecture knowledge, not read from
the tree), so a filled range might not be in the cache at all. The same may
show in the `write` figures. **A range larger than the D-cache cannot be fully
dirty:** only about a cache's worth of its last lines still is, so
`flush-dirty` at 128 KiB and 2 MiB is the clean of a range that was just
written, not of that many dirty lines. The Zephyr call ends with a DSB.

**Timing:** DWT `CYCCNT`, set up as in the bench app; the core clock is
`CLOCK_GetRootClockFreq(kCLOCK_Root_M7)` (fallback
`sys_clock_hw_cycles_per_sec()`), printed as `clock_from=`. As in the bench
app, interrupts stay enabled (a SysTick tick may land in a sample) and no
barrier is added around the loops, so stores still in the write buffer or dirty
in the cache are not part of a pass. A pass of 4 s or more is an error (the
counter wraps after about 4.3 s at 996 MHz). After a case, a sample of 0 or a
cleared `TRCENA` or `CYCCNTENA` bit (a debugger that disconnects stops the
counter) is a `MEM-ERROR`: the case gets no result line. The figures include
the loop's own instructions and, for the four loops, the call and dispatch.

## The loops in the disassembly

`main.c` is built with `-O2` (`CMakeLists.txt`; the rest of the image stays at
the default `-Os`, which left two branches per word here). The four loops are
`__noinline` functions that access memory through `volatile` pointers, so the
compiler has to make each load and store, one word at a time. Checked on
2026-12-30 for both revisions:

```sh
arm-zephyr-eabi-objdump -d --no-show-raw-insn <build>/zephyr/zephyr.elf    # <loop_read> <loop_write> <loop_copy> <loop_rmw>
arm-zephyr-eabi-nm -u <build>/CMakeFiles/app.dir/src/main.c.obj            # no memset, memcpy or __aeabi_mem*
```

Each loop is present, has no call in it and one branch back per word, with the
accesses of the table above: `loop_read` one `ldr.w`; `loop_write` one
`str.w`; `loop_copy` one `ldr.w` and one `str.w`; `loop_rmw` two loads (`ldr.w`,
`ldr`), `eor.w` and one `str.w`. No `ldm`, `ldrd` or vector access. Check again
after a compiler change.

## Output and summary

```
MEM-BENCH v1 board=<target> core_hz=<n> clock_from=<m7_root|sys_clock> dcache=<on|off> icache=<on|off> dcache_bytes=<n> iterations=<n>
MEM-INFO ...                                  buffer addresses, DWT check
MEM case=<region>-<op>-<bytes> region=<r> op=<op> bytes=<n> cycles_min=<n> cycles_median=<n> cycles_max=<n> ns_median=<n>
MEM-ERROR ...                                 what failed
MEM-DONE status=<ok|fail> cases=<n> errors=<n>
```

`ns_median` is `cycles_median` at `core_hz` in ns, rounded:
`(cycles_median * 10^9 + core_hz / 2) / core_hz` in integers, as the other
benches compute it. The app computes it after the last timed pass of a case. It
is there so that a digit lost from either figure (or from `core_hz`) is noticed:
`host/summary.py` refuses a line whose two values disagree. The minimum and the
maximum have no ns form.

[`host/summary.py`](host/summary.py) (standard library only) turns a captured
log into a Markdown table with cycles per word and MB/s (10^6 bytes) from the
median:

```sh
python3 -I tests/board/rt1170_mem_bench/host/summary.py console.log
```

It exits 1, with nothing on stdout, for a log that is incomplete (no header, no
`MEM-DONE`, fewer case lines than `cases=`), failed (`MEM-ERROR`,
`status=fail`) or inconsistent (a garbled or repeated line, two runs, an
`ns_median` that is not `cycles_median` at `core_hz`), and 2
for usage or a read error. Its test uses **synthetic** logs written by hand:

```sh
sh tests/board/rt1170_mem_bench/host/summary-test.sh
```
