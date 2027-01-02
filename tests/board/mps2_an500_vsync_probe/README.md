# The RT1170 vsync probe on an emulated Cortex-M7 with a simulated display (QEMU mps2/an500)

The app of [`rt1170_vsync_probe`](../rt1170_vsync_probe/README.md) built for
Zephyr v4.5.0's `mps2/an500` board and run under QEMU, so that a crash, a hang
or a wrong check shows before a board session. The source is
`../rt1170_vsync_probe/src/main.c`, compiled in place, not copied or changed;
its method and output lines are described there.

> **EVERY TIME VALUE HERE IS MEANINGLESS.** The clocks, the cycle counter and
> the display are simulated. The frame interval in the log is the devicetree
> number that the simulation was given, so `VSYNC-NEAREST candidate=a` answers
> nothing about an RT1170. Do not copy a value into a `docs/` page.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It is not part of CI.

## Build

Prerequisites: a Zephyr v4.5.0 workspace (`scripts/prepare-zephyr.sh`) and the
Zephyr SDK with `arm-zephyr-eabi`. No Rust. From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_vsync_probe <repo>/tests/board/mps2_an500_vsync_probe
```

CMake warns `No SOURCES given to Zephyr library: drivers__display`. That is
expected: NXP's display driver is switched off and no other one is on.

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get install qemu-system-arm`.

```sh
timeout 180 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_vsync_probe/zephyr/zephyr.elf < /dev/null > console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `VSYNC-DONE` line; if it is
missing, give `timeout` more time (a run took 42 to 57 s on the task machine). `-icount` ties the emulated time to the
executed instructions: two runs of the same image printed the same bytes.
Without it, one run also ended `status=ok`, with intervals that vary.

## What this directory adds

- `boards/mps2_an500.overlay`: the nodes the source looks up, with the sizes
  and timings of the shield `rk055hdmipi4ma0`. The frame buffer fits into the
  board's own RAM.
- `sim/sim_display.c`: the devices behind those nodes. A timer sets a
  frame-done flag once per frame period of the devicetree timing (rounded to
  1 us), and a VSYNC flag after the front porch. The events reach the app
  through a real interrupt of the emulated core, raised by software. As
  [`rt1170-elcdif-latch-source.md`](../../../docs/rt1170-elcdif-latch-source.md)
  §2 describes for the real driver:
  - the display runs from init, and flags latch while their interrupt is off,
    so the first event the app gets is an old one;
  - `display_write` blocks until a frame-done with its buffer latched, and
    each interrupt is off again after its event.

  The buffer is latched exactly at frame-done. That is a choice of the
  simulation; the source of the real driver does not state the instant.
  `CONFIG_EMU_VSYNC_ALTERNATE_US` (default 0, off) makes every second frame that
  many microseconds longer.
- `sim/sim_timing.c`: the counter behind `timing_counter_get()`. QEMU 8.2.2 has
  no DWT, so `Kconfig` selects Zephyr's hook for a board's own timing functions,
  and the counter is SysTick. The sibling apps replace `DWT` in the source with
  an `emu_core_shim.h`; this source never names `DWT`, so that would not help.
- `shim/fsl_clock.h`: fake clock roots. M7 is the 25 MHz of that counter; LCDIF
  is what `soc.c` would program. The simulated display does not run from it.
- `dts/bindings/`: a DSI bus without a controller, as the panel's parent.
- `prj.conf`: the RT1170 app's settings, with a boot delay of 100 ms in place of
  45 s, NXP's eLCDIF driver off, and 1 us ticks.

## Emulated runs

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). Every
build exited 0 without a compiler warning. The console output of the normal run
of 2027-01-01 is in [`qemu-run-2027-01-01.txt`](qemu-run-2027-01-01.txt). It ends
with:

```
VSYNC-PARITY even_ns=16035000 odd_ns=16035000 mean_ns=16035000
VSYNC-NEAREST candidate=a candidate_ns=16035354 mean_ns=16035000 distance_ppm=22
VSYNC-DONE status=ok
```

It has 609 frame-done events for 608 writes: the extra one is the old, latched
event, which the source's warm-up drops.

### Simulated alternating interval, 2027-01-01

With `-- -DCONFIG_EMU_VSYNC_ALTERNATE_US=2012` the simulated frames last 16035
and 18047 us in turn. **Simulated, not a property of the RT1170**: whether its
interval alternates is not known.

```
VSYNC-CYCLES min=400870 median=400879 max=451177 core_hz=25000000 off_median_1pct=300
VSYNC intervals=600 us_min=16035 us_median=16035 us_max=18047
VSYNC-PARITY even_ns=16034936 odd_ns=18047064 mean_ns=17041000
VSYNC-NEAREST candidate=b candidate_ns=17041091 mean_ns=17041000 distance_ppm=5
VSYNC-DONE status=ok
```

The median is the shorter length, next to candidate a. The mean, next to b, is
the average frame period that was simulated. With `=80`, where
`off_median_1pct` stays 0, only the parity line shows the alternation:

```
VSYNC-CYCLES min=400871 median=400881 max=402881 core_hz=25000000 off_median_1pct=0
VSYNC-PARITY even_ns=16115000 odd_ns=16035000 mean_ns=16075000
```

### Simulated faults, 2026-12-31

These runs were made before the `VSYNC-PARITY` line was added. Each option is
added to `west build` after `--`:

| Option | The app says | Last line |
|---|---|---|
| `-DCONFIG_EMU_VSYNC_FAULT_EVENTS_STOP=y` | `VSYNC-ERROR no frame-done event for 1000 ms (events=100 of 609)` | `VSYNC-DONE status=fail` |
| `-DCONFIG_EMU_VSYNC_FAULT_LCDIF_ROOT_ZERO=y` | `VSYNC-ERROR a clock root reads 0 Hz` | `VSYNC-DONE status=fail` |
| `-DCONFIG_EMU_VSYNC_FAULT_M7_ROOT_ZERO=y` | `VSYNC-ERROR a clock root reads 0 Hz` | `VSYNC-DONE status=fail` |
| `-DCONFIG_EMU_VSYNC_FAULT_WRITE_ERROR=y` | `VSYNC-ERROR display_write returned -5` | `VSYNC-DONE status=fail` |
| `-DCONFIG_EMU_VSYNC_FAULT_NOT_READY=y` | `VSYNC-INFO display device not ready, nothing measured` | `VSYNC-DONE status=nopanel` |

These faults showed no error in the source.

## Not covered

- NXP's eLCDIF, DSI and panel drivers, the D-cache clean in `display_write`, the
  panel and the picture. No pixel is read here.
- A hang in a display driver's init, a missed event, a FIFO underflow, and a
  cycle counter that does not count or stops in WFI.
- The 45 s wait. The `rk055hdmipi4m` panel (`raydium,rm68200`).
