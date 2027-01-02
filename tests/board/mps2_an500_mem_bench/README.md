# The RT1170 memory bench on an emulated Cortex-M7 (QEMU mps2/an500)

The mem-bench app of [`rt1170_mem_bench`](../rt1170_mem_bench/README.md) built
for Zephyr v4.5.0's `mps2/an500` board and run under QEMU, so that a crash, a
wrong check or a line that the log readers reject shows before a board session.
The source is `../rt1170_mem_bench/src/main.c`, compiled in place, not copied;
its cases and output format are described there.

> **EVERY CYCLE AND TIME VALUE HERE IS MEANINGLESS.** The clock, the cycle
> counter and the D-cache are fakes of this directory. The `cycles_*` values,
> and every cycles/word, MB/s or ratio that a script computes from them, say
> nothing about any core or memory, even where they look plausible. Do not copy
> one into a `docs/` page.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It says nothing about the RT1170, its memories or its caches. It is
not part of CI.

## Build

Prerequisites: a Zephyr v4.5.0 workspace (`scripts/prepare-zephyr.sh`) and the
Zephyr SDK with `arm-zephyr-eabi`. No Rust. From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_mem_bench <repo>/tests/board/mps2_an500_mem_bench
```

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get update` and `sudo apt-get install qemu-system-arm`.

```sh
timeout 20 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=0 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_mem_bench/zephyr/zephyr.elf < /dev/null > console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `MEM-DONE` line. `-icount` makes
the emulator's time follow the executed instructions, so that two runs print the
same log; without it the app passes too.

## What this directory adds

QEMU 8.2.2's Cortex-M7 was probed first (2026-12-31): `DWT->CTRL`, `CYCCNT` and
`DCB->DEMCR` read 0 and keep no write; `SCB->CCR` does not keep the cache enable
bits; `CCSIDR` is 0; the cache maintenance registers accept writes and do
nothing.

- `shim/fsl_clock.h`: stands in for the MCUXpresso header. **Fake clock:
  1000000000 Hz**, a constant.
- `shim/emu_core_shim.h`: read before the source (`-include`).
  - `CONFIG_EMU_SHIM_CYCLE_COUNTER` (default y): a fake `DWT` and `DCB` for the
    source only. `CYCCNT` is Zephyr's system timer scaled to the fake clock,
    plus 1 per access.
  - `CONFIG_EMU_SHIM_DCACHE` (default y): a fake `SCB` for the source only, with
    the cache enable bits set and a size of 32 KiB.
- `Kconfig`: selects `CPU_HAS_DCACHE` and `CPU_HAS_ICACHE`, which Zephyr's board
  does not declare, so that Zephyr's real cache functions are compiled and
  called; under QEMU they do nothing. So the flush cases only show that the
  calls return 0 and that the lines are printed. It also reads the RT1170 app's
  own `Kconfig`, so `CONFIG_MEM_BENCH_ITERATIONS` is the same option (20).
- `boards/mps2_an500.overlay`: DTCM (256 KiB), OCRAM1 and OCRAM2 (512 KiB each)
  carved out of the RAM at `0x20000000`; the default RAM (SDRAM on the RT1170)
  is the 16 MiB that QEMU has at `0x60000000`. All of it is ordinary RAM.
- `prj.conf`: `CONFIG_BOOT_DELAY=100` instead of 45000. The long wait is not
  covered: Zephyr's own wait is over before the app's `wait_boot_delay()` starts.

## Without the shims

Correct refusals of the app, observed on 2026-12-31 (without `-icount`):

| Added to `west build` after `--` | Result |
|---|---|
| `-DCONFIG_EMU_SHIM_CYCLE_COUNTER=n -DCONFIG_EMU_SHIM_DCACHE=n` | `MEM-ERROR DWT CYCCNT does not count`, then `MEM-DONE status=fail cases=0 errors=1` |
| `-DCONFIG_EMU_SHIM_DCACHE=n` | the 30 cases without a flush run; each of the 5 flush pairs is `MEM-ERROR <region> D-cache is off, a clean would measure nothing`; `MEM-DONE status=fail cases=30 errors=5` |

`host/summary.py` refuses both logs (exit 1) and repeats the `MEM-ERROR` lines.

## Emulated run, 2027-01-02

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). The
build exited 0 without warnings. The console output, below a header that marks
it as emulated, is in [`qemu-run-2027-01-02.txt`](qemu-run-2027-01-02.txt). It
ends with:

```
MEM-DONE status=ok cases=40 errors=0
```

40 is the number of cases that the RT1170 README gives. Runs with 1, 3 and 1000
iterations, without `-icount`, ended with the same line on 2026-12-31 (before
`ns_median` was added; not repeated).

The fake clock is 1 GHz, so here every `ns_median` equals its `cycles_median`:
the run does not exercise the rounding (the host test does).

The scripts that read this log, run from the repository root:

```sh
python3 -I tests/board/rt1170_mem_bench/host/summary.py tests/board/mps2_an500_mem_bench/qemu-run-2027-01-02.txt
python3 -I scripts/rt1170-blend-vs-memory.py BLEND_LOG tests/board/mps2_an500_mem_bench/qemu-run-2027-01-02.txt
```

The first exits 0 with 40 rows. The second also needs a blend-bench log at the
same core clock; it was given the synthetic one that
`scripts/rt1170-blend-vs-memory.test.sh` writes (invented figures, 1000000000
Hz, hence the fake clock) and exits 0 with its 5 rows. Neither complains.
**Their tables are as meaningless as the log.**
