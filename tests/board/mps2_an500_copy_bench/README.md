# The RT1170 copy bench on an emulated Cortex-M7 (QEMU mps2/an500)

> **Every cycle and time value this app prints is meaningless.** The clock, the
> cycle counter and the cache state are stand-ins, and QEMU does not model the
> time of an instruction or a memory. No value of a log, and no ratio of two
> values, may be quoted, compared or put into a `docs/` page.

The app of [`rt1170_copy_bench`](../rt1170_copy_bench/README.md) built for
Zephyr v4.5.0's `mps2/an500` board and run under QEMU, to find crashes, wrong
checks and lines the log reader refuses before a board session. The source is
`../rt1170_copy_bench/src/main.c`, compiled in place, not copied or changed; its
cases and output lines are described there.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It says nothing about the RT1170: its memories, D-cache, clocks,
cycle counter and console are not emulated. It is not part of CI.

## Build

Prerequisites as for [`rt1170_copy_bench`](../rt1170_copy_bench/README.md#build).
From the Zephyr workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the
repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_copy_bench <repo>/tests/board/mps2_an500_copy_bench
```

`CONFIG_COPY_BENCH_ITERATIONS` of the RT1170 app works here too (`Kconfig`
sources its file).

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get install qemu-system-arm`.

```sh
timeout 30 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_copy_bench/zephyr/zephyr.elf < /dev/null > console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `COPY-BENCH-DONE` line, not the
exit status. If the line is missing, give `timeout` more time.

`-icount` ties the emulated time to the instruction count. Keep it, and keep
`shift=3`: [`mps2_an500_blend_bench`](../mps2_an500_blend_bench/README.md#run),
which uses the same stand-in counter, records what fails otherwise.

## Read the log

From the repository root:

```sh
python3 -I scripts/rt1170-copy-report.py --date 2027-01-02 tests/board/mps2_an500_copy_bench/qemu-run-2027-01-02.txt
```

The report is titled `NOT AN RT1170 RESULT` and prints no figure of the log.

## Cases

All five cases of the source run; **none is left out**. The three buffers of the
1280x720 output take 10800 KiB, and the emulated board has 16 MiB for them.

## What this directory adds

- `boards/mps2_an500.overlay`: the memory, as in `mps2_an500_blend_bench`. The
  16 MiB of PSRAM at `0x60000000`, which Zephyr's device tree does not list,
  become `zephyr,sram` in place of the RT1170's SDRAM. `DTCM`, `ocram1` and
  `ocram2` are cut out of the RAM at `0x20000000`, at the RT1170's addresses and
  sizes. All of it is the same ordinary RAM of the emulator: the `.dtcm` and
  `.ocram` cases check placement and arithmetic, not memories.
- `Kconfig`: declares the FPU and the caches of the Cortex-M7, which Zephyr's
  `mps2/an500` does not.
- `shim/fsl_clock.h`, in place of `hal_nxp`'s header:
  - **Fake clock.** `CLOCK_GetRootClockFreq()` returns the emulated board's
    system clock, 25 MHz. `SystemCoreClock` is 0.
  - **Stand-in cycle counter.** QEMU 8.2.2 has no DWT. `DWT` and `DCB` are
    redefined as plain memory, and `CYCCNT` follows Zephyr's `k_cycle_get_32()`.
  - **Fake cache state.** The `CCR` that the source reads has both enable bits
    set. **`dcache=on icache=on` in the log is therefore not true.**
- `prj.conf`: the RT1170 app's settings, with a boot delay of 100 ms in place of
  45 s and the cache options that are defaults on the RT1170.

With `-- -DCONFIG_MPS2_AN500_COPY_BENCH_CORE_SHIM=n` the source reads QEMU's own
registers and stops, as it should (observed 2027-01-02): `CACHE dcache=off`,
`BENCH-ERROR DWT CYCCNT does not count`, `COPY-BENCH-DONE status=fail errors=1`.
The report script refuses that log and repeats the `BENCH-ERROR` lines.

## What the run shows

- Both entry points, called from C through the real library, return the covered
  pixel count and leave the same, expected pixels in every case, outside the
  overlay too.
- Every check of the source passes and every line of a good run is printed.
- In the `+sync` runs Zephyr's real `sys_cache_data_flush_range()` is called on
  the written rows and returns 0.

**Not covered:**

- Any effect of a clean. QEMU has no cache, so a missing or wrong clean would not
  be found.
- The comparison of a sample with the uptime: both come from SysTick here, so
  they always agree.
- The unlock of the DWT, the fallback when the M7 root clock reads 0, and the
  45 s boot delay.

## Emulated run, 2027-01-02

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`), the
source's default of 20 iterations. The build exited 0 without warnings. The whole
console output, marked as emulated, is in
[`qemu-run-2027-01-02.txt`](qemu-run-2027-01-02.txt); three runs of the image
printed the same bytes. It has 5 `CASE-CHECK` and 18 `CASE-RESULT` lines, all
`ok`, no `BENCH-ERROR`, and ends:

```
BENCH-END cases=9
COPY-BENCH-DONE status=ok errors=0
```

The run found no fault in the RT1170 source, which is unchanged. A build with 1
iteration ended with the same two lines; that log is not kept.
