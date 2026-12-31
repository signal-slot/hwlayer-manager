# The RT1170 blend bench on an emulated Cortex-M7 (QEMU mps2/an500)

> **Every cycle and time value this app prints is meaningless.** The clock, the
> cycle counter and the cache state are stand-ins, and QEMU does not model the
> time of an instruction or a memory. No value of a log, a summary table or a
> report made from it may be quoted, compared or put into a `docs/` page.

The app of [`rt1170_blend_bench`](../rt1170_blend_bench/README.md) built for
Zephyr v4.5.0's `mps2/an500` board and run under QEMU, to find crashes, wrong
checks and lines the log readers refuse before a board session. The source is
`../rt1170_blend_bench/src/main.c`, compiled in place, not copied or changed;
its cases and output lines are described there.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It says nothing about the RT1170: its memories, D-cache, clocks,
cycle counter and console are not emulated. It is not part of CI.

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_blend_bench <repo>/tests/board/mps2_an500_blend_bench
```

The options of the RT1170 app work here too (`Kconfig` sources its file), for
example `-- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y`.

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get install qemu-system-arm`.

```sh
timeout 60 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_blend_bench/zephyr/zephyr.elf < /dev/null > console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `BENCH-DONE` line, not the exit
status. If the line is missing, give `timeout` more time.

**`-icount` is required.** It ties the emulated time to the instruction count.

- Without it, the counter of this app can stand still. Of seven such runs (with
  5 iterations), three ended `status=fail`: two with a sample of 0 cycles
  (`cycle counter stopped: ... min=0`), one at the start-up check
  (`DWT CYCCNT does not count`). The likely cause (inferred, not traced) is that
  QEMU's SysTick reads 0 between its expiry and the moment the host serves it.
  It is a fault of the emulation, not of the RT1170 source.
- With `shift=5` or more, a full-output blend takes more than 4 s of emulated
  time, and the source refuses the sample (`CYCCNT may wrap`). `shift=3` and
  `shift=4` pass.
- With `-icount` two runs of the same image printed the same bytes.

## Read the log

```sh
sh tests/board/rt1170_blend_bench/host/extract.sh console.log <UTC date> > bench.log
python3 -I scripts/precompose-bench-summary.py bench.log
python3 -I scripts/rt1170-blend-bench-report.py console.log
```

**The output of these scripts does not say that the run was emulated.** The
bench lines carry `soc=nxp,mimxrt1176`, a fixed text of the reused source, so
the summary table looks like one of the board. Only the console log
(`board=mps2/an500`) and the report's `board target` row tell them apart.

## What this directory adds

- `boards/mps2_an500.overlay`: the memory. The emulated board has 16 MiB of
  PSRAM at `0x60000000`, which Zephyr's device tree does not list; it becomes
  `zephyr,sram` in place of the RT1170's SDRAM. The 1920x1080 build fits,
  with less than 1 % to spare. `DTCM`, `ocram1` and `ocram2` are cut out of the
  RAM at `0x20000000`, at the RT1170's addresses and sizes. All of it is the
  same ordinary RAM of the emulator: the `.dtcm` and `.ocram` cases check
  placement and arithmetic, not memories.
- `Kconfig`: declares the FPU (for the reason given in
  [`mps2_an500_blend_check`](../mps2_an500_blend_check/README.md)) and the
  caches of the Cortex-M7, which Zephyr's `mps2/an500` does not.
- `shim/fsl_clock.h`, in place of `hal_nxp`'s header:
  - **Fake clock.** `CLOCK_GetRootClockFreq()` returns the emulated board's
    system clock, 25 MHz. `SystemCoreClock` is 0.
  - **Stand-in cycle counter.** QEMU 8.2.2 has no DWT: with
    `-- -DCONFIG_MPS2_AN500_BLEND_BENCH_CORE_SHIM=n` the source reads QEMU's
    own registers, `CTRL` stays 0 after the write, `CYCCNT` does not count, and
    the run stops at the start-up check. So `DWT` and `DCB` are redefined as
    plain memory, and `CYCCNT` follows Zephyr's `k_cycle_get_32()` (SysTick).
  - **Fake cache state.** Zephyr enables both caches at boot, but QEMU does not
    keep the enable bits (`CACHE dcache=off icache=off` with the option above).
    The `CCR` that the source reads has them set. **`dcache=on icache=on` in the
    log is therefore not true.**
- `prj.conf`: the RT1170 app's settings, with a boot delay of 100 ms in place of
  45 s and the cache options that are defaults on the RT1170.

### The blend+sync cases

They run, and they make the calls they would make on the board:
`sys_cache_data_flush_range()` is Zephyr's real function and issues one
`DCCMVAC` write per line, which QEMU ignores. There is no cache, so nothing is
cleaned and nothing can be observed to be cleaned. What the run shows is that
the ranges pass the source's checks, that every call returns 0 and that the
pixels are right afterwards. A missing or wrong clean would not be found. The
"D-cache sync cost" of the report is only the emulated instructions of that
loop.

### Not covered

- The unlock of the DWT (`LSR` reads 0) and the fallback when the M7 root clock
  reads 0.
- The comparison of each sample with the uptime: here both come from SysTick,
  so they always agree.
- The wrap of Zephyr's own boot delay at 996 MHz, and the console loss at a
  power cycle.

## Emulated run, 2026-12-31

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`), 1920x1080,
the source's default of 20 iterations. The build exited 0 without warnings. The
whole console output, marked as emulated, is in
[`qemu-run-2026-12-31.txt`](qemu-run-2026-12-31.txt). It has 45 `CASE-CHECK`
lines, all `ok`, no `BENCH-ERROR`, and ends:

```
BENCH-END cases=45
BENCH-DONE status=ok errors=0
```

The committed file went through the three commands above:

- `extract.sh`: exit 0.
- `precompose-bench-summary.py`: exit 0, "Verdict: OK, 45 cases parsed from a
  well-formed v1 log; timings only, not a display result."
- `rt1170-blend-bench-report.py`: exit 0.

The 720x1280 build ended `BENCH-DONE status=ok errors=0` with 45 cases as well,
its 360x640 `blend+sync` cases included, whose rows start inside a cache line;
the readers took its log the same way. That log is not kept.

The logs of failed runs (a stopped counter, a counter that does not count, a
sample over 4 s) were refused by `extract.sh` and by the report script, both
with exit 1 and the `BENCH-ERROR` lines.
