# The RT1170 frame bench on an emulated Cortex-M7 (QEMU mps2/an500)

**Emulated. Every cycle count, nanosecond value, share and clock rate this app
prints is meaningless, those in the committed log included. Quote none of them
anywhere.**

The app of [`rt1170_frame_bench`](../rt1170_frame_bench/README.md) built for
Zephyr v4.5.0's `mps2/an500` board and run under QEMU, to find crashes, failed
pixel checks and lines that
[`scripts/rt1170-frame-bench-report.py`](../../../scripts/rt1170-frame-bench-report-README.md)
rejects before a board session. The source is `../rt1170_frame_bench/src/main.c`,
compiled in place, not copied; its cases, checks and output format are described
there.

**Functional evidence only. It never counts toward M1 to M3, and it does not
choose the M3-06 third target** (that stays the owner's decision). It says
nothing about the RT1170: its memories, caches, clocks and console are not
emulated. It is not part of CI.

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_frame_bench <repo>/tests/board/mps2_an500_frame_bench
```

The build runs cargo itself; `-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`
links a library built beforehand.

## Run

`qemu-system-arm` is needed. The task image lacks it (2026-12-31); it was
installed with `sudo apt-get update` and `sudo apt-get install
qemu-system-arm` (QEMU 8.2.2, `1:8.2.2+ds-0ubuntu1.20`).

```sh
timeout 60 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_frame_bench/zephyr/zephyr.elf < /dev/null > frame-bench.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `FRAME-DONE` line.

`-icount shift=3` is needed: it ties the emulated time to the number of
instructions. In the one run without it (2026-12-31), three cases ended with
`cycle counter stopped: ... min=0` and the run with `status=fail`: two readings
around a span had returned the same value. The likely cause (inferred, not
traced) is that QEMU's SysTick stands still at each reload until the host
serves it. The app's guard was right to refuse those cases.

Then, from the repository root, the reader:

```sh
python3 -I scripts/rt1170-frame-bench-report.py --date YYYY-MM-DD frame-bench.log
grep -c '^FRAME-SPAN' frame-bench.log
```

The reader's tables are captioned "RT1170" for any board. Do not keep tables
made from an emulated log.

## What this directory adds

- `boards/mps2_an500.overlay`: the app needs 8 MiB of RAM, and the board's
  `zephyr,sram` has 4. It moves to the 16 MiB of PSRAM that QEMU's machine has
  at `0x60000000`, so all ten cases run at full size. 256 KiB of the old RAM
  become the `DTCM` region. Both are ordinary RAM of the emulator.
- `include/fsl_clock.h`, in place of the NXP HAL's header:
  - **A fake clock:** `CLOCK_GetRootClockFreq` returns 25 MHz, the rate of the
    emulated SysTick, and not a clock of the RT1170. `SystemCoreClock` is 0.
  - **Fake registers.** Checked first, with a small program (QEMU 8.2.2): `DWT`
    and `DCB->DEMCR` read 0 after being written, so there is no cycle counter,
    and `SCB->CCR` does not keep the D-cache bit. The header redefines `DWT`,
    `DCB` and `SCB` for `main.c`: `CYCCNT` follows Zephyr's cycle counter
    (SysTick) while the app has it enabled, and `CCR` always says "caches on".
    So the `CLOCK`, `CACHE` and `DWT` lines of the log show the stand-ins.
- `Kconfig`: declares the FPU (see
  [`mps2_an500_blend_check`](../mps2_an500_blend_check/README.md)) and the
  caches. Zephyr's own cache code therefore runs with the app's ranges, but QEMU
  ignores its operations: **no cache maintenance is tested**.
- `prj.conf`: the original's settings, except `CONFIG_BOOT_DELAY=100`,
  `CONFIG_FRAME_BENCH_ITERATIONS=20` (the smallest the option allows),
  `CONFIG_CACHE_MANAGEMENT=y` (the RT1170's SoC files set it) and a boot banner
  that says the run is emulated.

Because the counter and the uptime both come from SysTick here, the app's
comparison of the two cannot find a fault of the real counter.

## Emulated run, 2026-12-31

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2. The build exited 0 without
warnings. Console, with a header added:
[`qemu-run-2026-12-31.txt`](qemu-run-2026-12-31.txt).

```
FRAME-CHECK case=360x640-opaque ok inside=230400 inside_bad=0 outside=691200 outside_bad=0
FRAME-CHECK case=360x640-premul ok inside=230400 inside_bad=0 outside=691200 outside_bad=0
FRAME-CHECK case=64x64-opaque ok inside=4096 inside_bad=0 outside=917504 outside_bad=0
FRAME-CHECK case=64x64-premul ok inside=4096 inside_bad=0 outside=917504 outside_bad=0
FRAME-CHECK case=no-overlay ok inside=0 inside_bad=0 outside=921600 outside_bad=0
FRAME-CHECK case=360x640-opaque+draw_clean ok inside=230400 inside_bad=0 outside=691200 outside_bad=0
FRAME-CHECK case=360x640-premul+draw_clean ok inside=230400 inside_bad=0 outside=691200 outside_bad=0
FRAME-CHECK case=64x64-opaque+draw_clean ok inside=4096 inside_bad=0 outside=917504 outside_bad=0
FRAME-CHECK case=64x64-premul+draw_clean ok inside=4096 inside_bad=0 outside=917504 outside_bad=0
FRAME-CHECK case=no-overlay+draw_clean ok inside=0 inside_bad=0 outside=921600 outside_bad=0
FRAME-DONE status=ok cases=10 errors=0
```

- 59 `FRAME-SPAN` lines, the number the
  [runbook](../../../docs/rt1170-session-runbook.md) expects, 10 `FRAME-CASE`
  lines and no `FRAME-ERROR`. The reader exited 0 and gave 69 rows: 10 frames
  and 59 spans.
- `main_stack_unused` was 9272 of 24576 bytes.
- With the RT1170's own settings (append
  `-- -DCONFIG_BOOT_DELAY=45000 -DCONFIG_FRAME_BENCH_ITERATIONS=50`, and give
  `timeout` 400 s) the result was the same: first `FRAME` line after the full
  45000 ms of uptime, ten `ok` checks, 59 `FRAME-SPAN` lines, reader exit 0.
- **Whether it can fail:** with a temporary copy of the source whose blender
  shifts the blend by one pixel, all eight cases with an overlay failed their
  `FRAME-CHECK`, the run ended `status=fail` and the reader exited 1.
