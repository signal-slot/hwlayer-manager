# The RT1170 producer bench on an emulated Cortex-M7 (QEMU mps2/an500)

The source of [`rt1170_producer_bench`](../rt1170_producer_bench/README.md),
compiled in place and unchanged, built for Zephyr v4.5.0's `mps2/an500` board
and run under QEMU, to find crashes, wrong checks and lines that
[`scripts/rt1170-engine-producer-report.py`](../../../scripts/rt1170-engine-producer-report-README.md)
rejects before a board session. Its cases and output are described there.

**EVERY CYCLE AND TIME VALUE OF THIS APP IS MEANINGLESS**, `ns_per_px`
included. The clock and the cycle counter are fakes, and QEMU models no memory
timing and no cache. Never quote such a value and never put one on a page under
`docs/`.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It says nothing about the RT1170 board. It is not part of CI.

## Build

Prerequisites: a Zephyr v4.5.0 workspace and the Zephyr SDK with
`arm-zephyr-eabi`. No Rust. From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_producer_bench <repo>/tests/board/mps2_an500_producer_bench
```

## Run

`qemu-system-arm` is needed; the task image lacks it
([how it was installed](../mps2_an500_blend_check/README.md#run)). Start it
directly:

```sh
timeout 40 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_producer_bench/zephyr/zephyr.elf < /dev/null
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `PRODUCER-DONE` line; if it is
missing, the host needs a longer `timeout`. `-icount shift=3` ties the emulated
time to the instructions executed instead of the host's clock.

## What the emulated board lacks

- **Memory** (`boards/mps2_an500.overlay`). The two 1920x1080 buffers need
  16588800 bytes. The board's RAM at `0x20000000` has 4 MiB, so `zephyr,sram`
  is moved to its 16 MiB PSRAM at `0x60000000`, which Zephyr's devicetree does
  not name; the image fills 98.96 % of it. The source's `ocram1` region is
  512 KiB carved out of the 4 MiB, at the RT1170's address. **All 24 cases
  fit.** The names `SDRAM` and `OCRAM` in the output are the source's; both are
  ordinary RAM of the emulator.
- **Clock, cycle counter, cache enable bits** (`shim/fsl_clock.h`, an identical
  copy of the one in
  [`mps2_an500_engine_bench`](../mps2_an500_engine_bench/README.md), whose "What
  the emulator lacks" says what was observed and what each stand-in does).
  **Fake clock: 25 MHz**, the emulated SysTick rate. The console's
  `dcache=on icache=on` is Zephyr's configuration, not an observation.
- **Caches in Zephyr's description of the board**: `Kconfig` selects
  `CPU_HAS_DCACHE` and `CPU_HAS_ICACHE`; `prj.conf` sets
  `CONFIG_CACHE_MANAGEMENT`.

`CONFIG_BOOT_DELAY` is 100 ms; the 20 iterations are the source's default.

So these are not tested: the DWT set-up on a real core, `fsl_clock.h`, the
45 s boot wait, the effect of a cache clean (the calls ran and returned 0, but
there is no cache behind them), and hal_nxp's `memcpy`, which the RT1170 build
links and this one does not.

## Emulated run, 2026-12-31

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). The
build exited 0 without warnings. The console is in
[`qemu-run-2026-12-31.txt`](qemu-run-2026-12-31.txt), below a notice that it is
emulated (added by hand; carriage returns removed). It ends:

```
PRODUCER-DONE status=ok cases=24 errors=0
```

All 24 `PRODUCER-CHECK` lines say `ok`, and there is no `PRODUCER-ERROR`. The
report script reads the raw console and the committed file, exit status 0,
nothing on stderr:

```sh
python3 -I scripts/rt1170-engine-producer-report.py --date 2026-12-31 tests/board/mps2_an500_producer_bench/qemu-run-2026-12-31.txt
```

**Its tables are headed "RT1170 producer-bench" for this log too**; only the
`board` column says `mps2/an500`. Do not paste them anywhere.

With QEMU's own `SCB->CCR` instead of the stand-in (temporary copy), the 15
cases with a clean printed `PRODUCER-ERROR ... D-cache is off, a clean would
measure nothing`, the app ended `PRODUCER-DONE status=fail cases=9 errors=15`,
and the script refused the log with exit status 1.
