# The RT1170 sync bench on an emulated Cortex-M7 (QEMU mps2/an500)

The sync-bench app of [`rt1170_sync_bench`](../rt1170_sync_bench/README.md)
built for Zephyr v4.5.0's `mps2/an500` board and run under QEMU, so that a
crash, a wrong check or a line that the log reader rejects shows before a board
session. The source is `../rt1170_sync_bench/src/main.c`, compiled in place, not
copied; its cases and output format are described there.

> **EVERY CYCLE AND TIME VALUE HERE IS MEANINGLESS.** The clock, the cycle
> counter and the D-cache are fakes of this directory, and the fake cache copies
> memory while the app times it. The `cycles_*` values, and every µs or
> percentage that a script computes from them, say nothing about any core or
> about which clean is cheaper. Do not copy one into a `docs/` page.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It says nothing about the RT1170, its memories or its caches. It is
not part of CI.

## Build

Prerequisites as for [`rt1170_sync_bench`](../rt1170_sync_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_sync_bench <repo>/tests/board/mps2_an500_sync_bench
```

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get update` and `sudo apt-get install qemu-system-arm`.

```sh
timeout 50 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=0 -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_sync_bench/zephyr/zephyr.elf < /dev/null > console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `SYNC-DONE` line. `-icount` makes
the emulator's time follow the executed instructions, so that two runs print the
same log; without it the app passes too.

## What this directory adds

QEMU 8.2.2's Cortex-M7 was probed first (2026-12-31): `DWT->CTRL`, `CYCCNT` and
`DCB->DEMCR` read 0 and keep no write; `SCB->CCR` does not keep the cache enable
bits; `CCSIDR` is 0; the cache maintenance registers accept writes and do
nothing.

- `shim/fsl_clock.h`: stands in for the MCUXpresso header. **Fake clock:
  1000000000 Hz**, a constant. It also defines `SystemCoreClock`, which the
  RT1170's device header declares.
- `shim/emu_core_shim.h`: read before the source (`-include`); the same file as
  in [`mps2_an500_mem_bench`](../mps2_an500_mem_bench/README.md).
  - `CONFIG_EMU_SHIM_CYCLE_COUNTER` (default y): a fake `DWT` and `DCB` for the
    source only. `CYCCNT` is Zephyr's system timer scaled to the fake clock,
    plus 1 per access.
  - `CONFIG_EMU_SHIM_DCACHE` (default y): a fake `SCB` for the source only, with
    the cache enable bits set and a size of 32 KiB.
- `shim/emu_dcache_model.h` (also `CONFIG_EMU_SHIM_DCACHE`): a write-back cache
  for the two destination buffers. The app's check invalidates a destination
  after a clean and expects that a missed line is lost; QEMU loses nothing, so
  its control would rightly fail. Here each destination has a second copy,
  "memory": a clean copies whole lines to it, an invalidate copies them back.
  Nothing is ever evicted, so **every** line that a clean misses is lost:
  stricter than a real cache, and not a model of the RT1170's. Zephyr's own
  function is called first each time.
- `Kconfig`: selects `CPU_HAS_DCACHE`, `CPU_HAS_ICACHE` and `CPU_HAS_FPU` (the
  hard-float library needs it), which Zephyr's board does not declare. It also
  reads the RT1170 app's own `Kconfig`, so `CONFIG_SYNC_BENCH_ITERATIONS` is the
  same option (20).
- `boards/mps2_an500.overlay`: DTCM (256 KiB), OCRAM1 and OCRAM2 (512 KiB each)
  and a region for part of the "memory" copy, carved out of the RAM at
  `0x20000000`; the default RAM (SDRAM on the RT1170) is the 16 MiB that QEMU
  has at `0x60000000`. All of it is ordinary RAM.
- `prj.conf`: `CONFIG_BOOT_DELAY=100` instead of 45000. The long wait is not
  covered: Zephyr's own wait is over before the app's `wait_boot_delay()` starts.

## Without the shims

Correct refusals of the app, observed on 2026-12-31 (without `-icount`). Both
end with `SYNC-DONE status=fail cases=0 errors=1`:

| Added to `west build` after `--` | Result |
|---|---|
| `-DCONFIG_EMU_SHIM_CYCLE_COUNTER=n -DCONFIG_EMU_SHIM_DCACHE=n` | `SYNC-BENCH error start-up failed (abi=1 range=1 dcache=0 hz=1000000000)`: the cache is reported off |
| `-DCONFIG_EMU_SHIM_CYCLE_COUNTER=n` | `SYNC-BENCH error DWT CYCCNT does not count` |

`host/summary.py` refuses both logs (exit 1) and repeats the error lines.

## Emulated run, 2027-01-02

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). The
build exited 0 without warnings. The console output, below a header that marks
it as emulated, is in [`qemu-run-2027-01-02.txt`](qemu-run-2027-01-02.txt). It
ends with:

```
SYNC-DONE status=ok cases=8 errors=0
```

All eight `check` lines have `rect=ok ranges=ok all=ok`, with `control=differs`
for the six cases that write and `control=none` for the two empty ones.
`covered`, `ranges`, `rect_lines` and `range_lines` are those of the table in
the RT1170 README.

The fake clock is 1 GHz, so here every `ns_median` equals its `cycles_median`:
the run does not exercise the rounding.

That the check can fail was tried on 2026-12-31 on a scratch copy of the source
(not kept) whose `clean_ranges` left out the last range: `ranges=fail` in all six
cases that write, `SYNC-DONE status=fail cases=2 errors=6`, and
`host/summary.py` exited 1.

One script reads this log, run from the repository root:

```sh
python3 -I tests/board/rt1170_sync_bench/host/summary.py tests/board/mps2_an500_sync_bench/qemu-run-2027-01-02.txt
```

It exits 0 with 8 rows of facts and 48 rows of times, and does not complain.
**Its table of times is as meaningless as the log.**
