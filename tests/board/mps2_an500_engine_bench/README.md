# The RT1170 engine bench on an emulated Cortex-M7 (QEMU mps2/an500)

The source of [`rt1170_engine_bench`](../rt1170_engine_bench/README.md),
compiled in place and unchanged, built for Zephyr v4.5.0's `mps2/an500` board
and run under QEMU, to find crashes, wrong checks and lines that
[`scripts/rt1170-engine-producer-report.py`](../../../scripts/rt1170-engine-producer-report-README.md)
rejects before a board session. Its cases and output are described there.

**EVERY CYCLE AND TIME VALUE OF THIS APP IS MEANINGLESS.** The clock and the
cycle counter are fakes, and QEMU models no memory timing and no cache. Never
quote such a value and never put one on a page under `docs/`.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It says nothing about the RT1170 board. It is not part of CI.

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_engine_bench <repo>/tests/board/mps2_an500_engine_bench
```

The build runs cargo itself; `-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`
links a library built beforehand.

## Run

`qemu-system-arm` is needed; the task image lacks it
([how it was installed](../mps2_an500_blend_check/README.md#run)). Start it
directly:

```sh
timeout 10 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_engine_bench/zephyr/zephyr.elf < /dev/null
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `ENGINE-DONE` line.

`-icount shift=3` ties the emulated time to the instructions executed. Without
it the time follows the host's clock, some samples are 0 and the app rightly
ends `status=fail` (seen 2026-12-31).

## What the emulator lacks

Observed 2026-12-31 on QEMU 8.2.2 with a throwaway probe app: after the usual
enable sequence `DEMCR`, `DWT->CTRL` and `DWT->CYCCNT` all read 0 and `CYCCNT`
did not move in 10 ms; the D-cache and I-cache bits of `SCB->CCR` stayed 0
after both caches were enabled; `CLIDR` and `CCSIDR` read 0.

| Lacking | Stand-in here |
|---|---|
| hal_nxp's `fsl_clock.h` | `shim/fsl_clock.h`. **Fake clock: 25 MHz**, the emulated SysTick rate |
| a counting DWT cycle counter | the same header: `CYCCNT` is Zephyr's `k_cycle_get_32()` (SysTick) while both enable bits are set. A write to `CYCCNT` is lost |
| the cache enable bits in `SCB->CCR` | the same header: they read as Zephyr's `CONFIG_DCACHE` and `CONFIG_ICACHE`. **The console's `dcache=on icache=on` is therefore not an observation** |
| `SystemCoreClock` | the same header: 0, only printed |
| FPU and caches in Zephyr's description of the board | `Kconfig` selects `CPU_HAS_FPU`, `CPU_HAS_DCACHE`, `CPU_HAS_ICACHE`; `prj.conf` sets `CONFIG_CACHE_MANAGEMENT` |

The source includes `fsl_clock.h` after `<cmsis_core.h>`, so the header can
replace `DWT`, `DCB` and `SCB` for that file alone.
[`mps2_an500_producer_bench`](../mps2_an500_producer_bench/README.md) holds an
identical copy. `CONFIG_BOOT_DELAY` is 100 ms and there are 100 iterations, the
smallest number allowed.

So these are not tested: the DWT set-up on a real core, `fsl_clock.h`, the
45 s boot wait, and whether the cold cases are cold. The cache calls ran and
returned 0, but there is no cache behind them.

## Emulated run, 2026-12-31

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`), rustc
1.100.1. The build exited 0 without warnings. The console is in
[`qemu-run-2026-12-31.txt`](qemu-run-2026-12-31.txt), below a notice that it is
emulated (added by hand; carriage returns removed). It ends:

```
ENGINE-DONE status=ok cases=13 errors=0
```

It has the 13 `ENGINE-CASE` and 8 `ENGINE-SPAN` lines the source's README
names, and no `ENGINE-ERROR`. The report script reads the raw console and the
committed file, exit status 0, nothing on stderr:

```sh
python3 -I scripts/rt1170-engine-producer-report.py --date 2026-12-31 tests/board/mps2_an500_engine_bench/qemu-run-2026-12-31.txt
```

**Its tables are headed "RT1170 engine-bench" for this log too**; only the
`board` column says `mps2/an500`, and the console itself prints
`soc=nxp,mimxrt1176`, a constant of the source. Do not paste them anywhere.

With QEMU's own registers instead of the stand-ins (temporary copy), the app
printed `ENGINE-ERROR DWT CYCCNT does not count`, ended
`ENGINE-DONE status=fail cases=0 errors=1`, and the script refused the log with
exit status 1.
