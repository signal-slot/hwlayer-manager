# The RT1170 scanout bench on an emulated Cortex-M7 with a simulated eLCDIF (QEMU mps2/an500)

The app of [`rt1170_scanout_bench`](../rt1170_scanout_bench/README.md) built for
Zephyr v4.5.0's `mps2/an500` board and run under QEMU against a simulated eLCDIF
that can be started and stopped. This tests the app's logic: do the blocks run
in the right state, are underflows counted, and does a controller that
misbehaves end the run? The source is `../rt1170_scanout_bench/src/main.c`,
compiled in place, not copied or changed.

> **NO TIME HERE IS TIMING EVIDENCE**, and no register value is real. The clocks,
> the cycle counter, the SDRAM controller and the eLCDIF are simulated. The
> simulated scanout reads almost nothing, so **the difference between off and on
> says nothing about scanout**. Do not copy a number from the logs into any page.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It is not part of CI.

## Result, 2027-01-02

**The app runs all 8 cases and 72 blocks to `SCANOUT-DONE status=ok errors=0`,
and each simulated fault of the controller ends in `status=fail`.** No defect was
found in the app.

| Run | Build option (`CONFIG_EMU_SCANOUT_...`) | Last line | Answer of the [report script](../../../scripts/rt1170-scanout-report-README.md) |
|---|---|---|---|
| good, [`qemu-run-2027-01-02.txt`](qemu-run-2027-01-02.txt) | none | `status=ok errors=0` | accepted, `NOT AN RT1170 RESULT`, no timing |
| RGB565 on screen | none; `CONFIG_SCANOUT_BENCH_SCAN_RGB565=y` | `status=ok errors=0` | the same |
| underflows | `UNDERFLOW_EVERY=7` | `status=ok errors=0` | accepted, every case marked "starved the panel" |
| **never stops**, [`qemu-run-never-stops-2027-01-02.txt`](qemu-run-never-stops-2027-01-02.txt) | `FAULT_NEVER_STOPS=y` | `status=fail errors=1` | refused |
| frames after the stop | `FAULT_FRAMES_AFTER_STOP=y` | `status=fail errors=1` | refused |
| no frames | `FAULT_NO_FRAMES=y` | `status=fail errors=1` | refused |

Only the two linked logs are committed. In the runs that ended `ok` the
simulation counted 17 starts and 17 stops: one for the frame period and two per
case.

### A fault run: the controller never stops

`RUN` stays set after the app has cleared `DOTCLK_MODE`. The `pre` blocks are in
the log by then; the app gives up at the first stop:

```
SCANOUT-ERROR the controller did not stop in 200 ms, CTRL=0x00000001
SCANOUT-INFO at=end uptime_ms=33217
SCANOUT-DONE status=fail errors=1
EMU-SCANOUT-TRUTH starts=1 stops=0 frames=137 underflows=0
```

The script then exits 1, with nothing on stdout:

```
refused: line 45: the app reported: SCANOUT-ERROR the controller did not stop in 200 ms, CTRL=0x00000001
```

The two others stop with `a frame ended after the stop, CTRL=0x00000000` and
`no frame-done flag for 200 ms, CTRL=0x00020001 CTRL1=0x04007000`.

## Build

Prerequisites: a Zephyr v4.5.0 workspace (`scripts/prepare-zephyr.sh`), the
Zephyr SDK with `arm-zephyr-eabi`, and Rust with `thumbv7em-none-eabihf`; the
build runs cargo itself. From the Zephyr workspace (`cd "$ZEPHYR_WORKSPACE"`),
with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_scanout_bench <repo>/tests/board/mps2_an500_scanout_bench
```

For a fault add, for example, `-- -DCONFIG_EMU_SCANOUT_FAULT_NEVER_STOPS=y`.
CMake warns `No SOURCES given to Zephyr library: drivers__display`; NXP's display
driver is off.

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_EMU_SCANOUT_FAULT_NEVER_STOPS` | n | `RUN` stays set after a stop, and frames go on |
| `CONFIG_EMU_SCANOUT_FAULT_FRAMES_AFTER_STOP` | n | `RUN` clears, but frames go on |
| `CONFIG_EMU_SCANOUT_FAULT_NO_FRAMES` | n | No frame ends after a start |
| `CONFIG_EMU_SCANOUT_UNDERFLOW_EVERY` | 0 | Set the underflow flag in the middle of every n-th frame; 0: never |

At most one fault can be chosen. The app's own options work as well.

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get update` and
`sudo apt-get install --no-install-recommends qemu-system-arm`.

```sh
timeout 120 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_scanout_bench/zephyr/zephyr.elf < /dev/null > console.log
python3 -I <repo>/scripts/rt1170-scanout-report.py --date <YYYY-MM-DD> console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The log is complete when it has
`EMU-SCANOUT-TRUTH`, after about 42 s here (under 10 s for the fault runs). If it is
missing, give it more time. `-icount` ties the emulated time to the executed
instructions: the good run, built and run twice, printed the same bytes.

The simulation adds two lines, which the script ignores: `EMU-SCANOUT` at boot
with its settings, and `EMU-SCANOUT-TRUTH` after the app's end with the starts,
stops, frames and underflows that really happened.

## What this directory adds

- `sim/sim_elcdif.c`: the controller and the parts of its display driver that the
  app calls. A start begins a frame; at its end the CRC register gets a checksum,
  `CUR_BUF` takes `NEXT_BUF` and the frame-done flag sets, then the VSYNC flag.
  After a stop the frame in progress ends as usual and then `RUN` clears. That
  the hardware does the same is inferred from NXP's driver, not known.
- `shim/fsl_elcdif.h`: the registers and bits the source uses, at the offsets of
  hal_nxp's `PERI_LCDIF.h`. They are RAM: the app's store to `CTRL_CLR` takes
  effect through a timer 1 us later.
- `shim/fsl_clock.h`: fake clock roots, and fake `SEMC` registers with values that
  start with `0xeeee`.
- `boards/mps2_an500.overlay`: a region for the DTCM buffers, in ordinary RAM.
- `CMakeLists.txt`: takes the display nodes and the cycle counter from
  [`../mps2_an500_latch_probe`](../mps2_an500_latch_probe/README.md) by path.
- `prj.conf`, `Kconfig`: the RT1170 app's settings, with a boot delay of 100 ms in
  place of 45 s, NXP's eLCDIF driver off and 1 us ticks. The D-cache options are
  on so that Zephyr's cache calls return 0; QEMU has no cache, and the log says
  `dcache=off`.

## Emulated runs, 2027-01-02

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). Every
build exited 0 without a compiler warning. Five header lines were added to each
committed log.

## Not covered

- Any real time, what scanout costs, and whether the real eLCDIF stops and starts
  again in this way.
- NXP's driver, the D-cache, the bus and the SDRAM controller.
- A bus error, a stopped cycle counter, and the 45 s boot wait.
- The `rk055hdmipi4m` panel (`raydium,rm68200`).
