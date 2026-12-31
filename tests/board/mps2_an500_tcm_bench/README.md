# The RT1170 TCM bench on an emulated Cortex-M7 (QEMU mps2/an500)

> **Every cycle and time value this app prints is meaningless.** The clock, the
> cycle counter and the cache state are stand-ins, QEMU does not model the time
> of an instruction or a memory, and nothing here is tightly coupled. No value
> of a log or a summary table may be quoted, compared or put into a `docs/`
> page.

The app of [`rt1170_tcm_bench`](../rt1170_tcm_bench/README.md) built for Zephyr
v4.5.0's `mps2/an500` board and run under QEMU, to find crashes, wrong checks
and lines the log readers refuse before a board session. The source
`../rt1170_tcm_bench/src/main.c` and `../rt1170_tcm_bench/itcm-code.ld` are
used in place, not copied or changed; the cases and output lines are described
there.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It says nothing about the RT1170: its memories, TCM, caches, MPU,
clocks, cycle counter, boot and console are not emulated. It is not part of CI.

## Build

Prerequisites as for [`rt1170_tcm_bench`](../rt1170_tcm_bench/README.md)
(Zephyr v4.5.0 workspace, Zephyr SDK with `arm-zephyr-eabi`, Rust with
`thumbv7em-none-eabihf`). From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
# code where the linker puts it
west build -p always -b mps2/an500 -d <build>/mps2_an500_tcm_bench <repo>/tests/board/mps2_an500_tcm_bench
# ce_blend code in ITCM
west build -p always -b mps2/an500 -d <build>/mps2_an500_tcm_bench_itcm <repo>/tests/board/mps2_an500_tcm_bench -- -DCONFIG_TCM_BENCH_CODE_ITCM=y
```

The options of the RT1170 app work here too (`Kconfig` sources its file).

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get install qemu-system-arm` (after `sudo apt-get update` if the
package index is stale).

```sh
timeout 60 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_tcm_bench/zephyr/zephyr.elf < /dev/null > console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `BENCH-DONE` line, not the exit
status. If the line is missing, give `timeout` more time. `-icount` is needed
for the stand-in cycle counter; the reasons are in
[`mps2_an500_blend_bench`](../mps2_an500_blend_bench/README.md#run).

## Read the log

```sh
sh tests/board/rt1170_blend_bench/host/extract.sh console.log <UTC time> > bench.log
python3 -I scripts/precompose-bench-summary.py bench.log
```

**The output of these scripts does not say that the run was emulated.** The
bench lines carry `soc=nxp,mimxrt1176`, a fixed text of the reused source, so
the summary table looks like one of the board. Only the console log
(`board=mps2/an500`) tells them apart.

`scripts/rt1170-blend-bench-report.py` reads the log of the blend bench only
and refuses this one (below).

## What this directory adds

- `boards/mps2_an500.overlay`: the memory. The 16 MiB of PSRAM at
  `0x60000000`, which Zephyr's device tree does not list, becomes `zephyr,sram`
  in place of the RT1170's SDRAM. DTCM is cut out of the RAM at `0x20000000`,
  at the RT1170's address and size. The RT1170's ITCM is at `0`; here the
  vector table and the image are there, so `flash0` is cut to 2 MiB and ITCM is
  256 KiB at `0x00200000`. All of it is ordinary RAM of the emulator: the
  placement cases check addresses and results, not memories. A call from
  "flash" to ITCM is in direct branch range here and is not on the RT1170,
  where it goes through a linker veneer.
- `Kconfig`: declares the FPU (for the reason given in
  [`mps2_an500_blend_check`](../mps2_an500_blend_check/README.md)) and the
  caches of the Cortex-M7, which Zephyr's `mps2/an500` does not.
- `shim/fsl_clock.h`, in place of `hal_nxp`'s header, as in
  `mps2_an500_blend_bench`:
  - **Fake clock.** `CLOCK_GetRootClockFreq()` returns the emulated board's
    system clock, 25 MHz. `SystemCoreClock` is 0.
  - **Stand-in cycle counter.** QEMU 8.2.2 has no DWT, so `DWT` and `DCB` are
    plain memory and `CYCCNT` follows Zephyr's `k_cycle_get_32()` (SysTick).
    With `-- -DCONFIG_MPS2_AN500_TCM_BENCH_CORE_SHIM=n` the run stops at the
    start-up check: `BENCH-ERROR DWT CYCCNT does not count`.
  - **Fake cache state.** QEMU does not keep the cache enable bits; the `CCR`
    that the source reads has them set. **`dcache=on icache=on` in the log is
    therefore not true.**
- `prj.conf`: the RT1170 app's settings, with a boot delay of 100 ms in place of
  45 s and the D-cache option that is a default on the RT1170.

## Emulated runs, 2026-12-31

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). The
builds exited 0 without compiler warnings.

**Default image** (code in "flash", 16-row bands, 20 iterations). The whole
console output, marked as emulated, is in
[`qemu-run-2026-12-31.txt`](qemu-run-2026-12-31.txt). It has 8 `CASE-CHECK`
lines, all `ok`, no `BENCH-ERROR`, and ends:

```
BENCH-END cases=8
BENCH-DONE status=ok errors=0
```

A second run of the same image printed the same bytes. The committed file went
through the readers:

- `extract.sh`: exit 0.
- `precompose-bench-summary.py`: exit 0, "Verdict: OK, 8 cases parsed from a
  well-formed v1 log; timings only, not a display result."
- `rt1170-blend-bench-report.py`: exit 1,
  `line 8: malformed line: 'BENCH-INFO app=rt1170_tcm_bench ...'`. It accepts
  `app=rt1170_blend_bench` only. With that name changed in a copy of the log it
  refuses the first `CASE-MEM` line, which has `code=` and `stack=` fields.
  This is expected: it is not a reader for this app.

**Other builds**, logs not kept; each ended `BENCH-DONE status=ok errors=0` with
8 cases, and `extract.sh` and the summary script accepted the log:

| `CONFIG_TCM_BENCH_CODE_ITCM` | `..._BAND_ROWS` | `..._ITERATIONS` |
|---|---|---|
| y | 16 | 20 |
| y | 7 (640 is not a multiple) | 2 |
| n | 1 | 1 |
| n | 128 | 3 |

In the ITCM image `ce_blend` is at `0x002000a4` and the ITCM section has 2818
bytes. Its code calls "flash" only for `__aeabi_memclr4` and for the two panic
functions (`arm-zephyr-eabi-objdump -d -j .itcm`).
