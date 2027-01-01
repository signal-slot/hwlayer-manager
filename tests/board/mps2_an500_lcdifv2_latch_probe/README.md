# The RT1170 LCDIFv2 latch probe on an emulated Cortex-M7 with a simulated LCDIFv2 (QEMU mps2/an500)

The app of [`rt1170_lcdifv2_latch_probe`](../rt1170_lcdifv2_latch_probe/README.md)
built for Zephyr v4.5.0's `mps2/an500` board and run under QEMU against a
simulated LCDIFv2 **whose behaviour is known in advance**. This tests the
measuring method: do the app and
[`rt1170-lcdifv2-report.py`](../../../scripts/rt1170-lcdifv2-report-README.md)
("the reader") find the `display_write` calls that returned before the new frame
was latched? Two sources are compiled in place, not copied or changed:
`../rt1170_lcdifv2_latch_probe/src/main.c` and Zephyr's own driver,
`drivers/display/display_mcux_lcdifv2.c`. Only the controller is a model.

> **NOTHING HERE SAYS WHAT THE REAL LCDIFv2 DOES.** When it loads an update and
> when it sets a flag are inputs (Kconfig), and the clocks, the cycle counter and
> the D-cache clean are simulated. Do not copy a value into a `docs/` page.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It is not part of CI.

## Result, 2027-01-01

**The app was right in every run; the reader was wrong or overconfident in two
behaviours.** "Early" means that the update had not been taken when
`display_write` returned. Cases A, B and C are those of
[the source page](../../../docs/rt1170-lcdifv2-source.md), §4.1.

- **Known answer:** the simulation's own record (`EMU-TRUTH`) of the 195 measured
  calls: 54 in the delay sweep, 141 in the phase sweep.
- **The app's answer:** the sum of `sle_ret` over all `LCDIFV2-POINT` lines. In
  every run it was also equal to the known number at each of the 65 points. Where
  the update was taken after the return, that time lay between `set_last_ns` and
  `clear_first_ns`, which were at most 9.2 us apart.
- All runs ended `LCDIFV2-DONE status=ok cases=65 errors=0`, and the reader
  accepted every log (exit 0).

| Simulated behaviour | Build options | Known answer: early returns | The app | Agrees? | The reader | Agrees? |
|---|---|---|---|---|---|---|
| **1. Returns only after the latch:** load at the blanking start, before the flag (the committed log) | none | 0 | 0 | yes | 54 of 54 delay calls "cleared before the return"; B "did not occur"; 0 calls to look at for A | yes |
| **2. Early, case B:** the flag also sets while its interrupt is disabled | `FLAG_WHEN_DISABLED=y` | 135: the 30 delay calls of one period and more, and the 105 phase calls from -11 us on | 135 | yes | B: 30 of 30 returned without waiting with the load pending; for the phase sweep "every call enabled just after the blanking start also returns at once (that is B)", without a count | yes |
| **2. Early, case C:** load at VSYNC, 196 us after the flag | `LOAD_AT_VSYNC=y` | 96: all 54 delay calls, and the 42 phase calls enabled before the blanking start or after the VSYNC | 96 | yes | 54 of 54 delay calls "returned before the bit cleared", 187840 to 195320 ns after the return (true: 193200) | yes |
| **2. Early, cases B and C together** | `LOAD_AT_VSYNC=y`, `FLAG_WHEN_DISABLED=y` | 195: 135 B, 60 C | 195 | yes | B: 30 of 30; C: 24 of 24 | yes |
| **2. Early, case A:** 5 us between the interrupt enable and the trigger | `WINDOW_US=5` | 18: the phase calls at -17 to -12 us | 18 | yes | 0 calls to look at for A | **no** (fault 1) |
| **2. Early, case A**, with only the time the driver's code takes there | `WINDOW_US=0` | 3: the phase calls at -12 us | 3 | yes | 0 calls to look at for A | **no** (fault 1) |
| **3. Never latches** | `LOAD_NEVER=y` | 195, and none was ever taken | 195, and the bit never cleared (`set_last_ns=end`) | yes | 54 of 54 delay calls "set to the end: [...] the bit does not show the load" | **no** (fault 2) |

Build options: each name follows `CONFIG_EMU_LCDIFV2_`. Everything else is as in
`prj.conf` and `Kconfig`. The phase figures are `at_ns`; the blanking start is
near -12 us there, because the app's anchor contains the interrupt and
thread-switch time, as its README says.

### Fault 1: the reader does not see case A

It prints "Calls with clear_first_ns within T/4 of T while the median of the
other calls of this and the neighbouring points is under T/2: **0**", although
the log holds 18 (or 3) calls with `clear_first_ns` of about one period.

- **Cause:** `case_a()` (`scripts/rt1170-lcdifv2-report.py:443-445`) leaves out of
  that median every call with `clear_first_ns=none`. A call that waited correctly
  has just that, because its bit was clear before it returned. So where the load
  is at the blanking start, the only place where the app's README says case A can
  show, there is nothing left to compare with. With the wider window the
  neighbouring points are early too, which would hide it even with the first
  cause gone.
- **Proposed fix:** compare with the `at` returns of the delay sweep instead of
  the neighbouring points, and count a call whose bit was set in `l5_wait` and
  clear in `l5_ret` as 0. A scratch copy of the script with this change found 18
  of 18 and 3 of 3, and 0 in the runs 1, C and "never". Where the flag sets while
  disabled it lists B calls too (105 in run B), so the report's sentence that the
  two cannot be told apart has to stay. The app's README ("near `T` where the
  neighbouring calls have a much smaller value") needs the same change: they have
  `none`.

### Fault 2: "never loaded" is read as "the bit does not show the load"

- **Cause:** the reader (`C_ROWS`, `:519`) and the app's README ("Bit 30 set to
  the `end`") state one explanation as a fact. The log cannot separate it from
  the other one: the controller never took the update, and every call returned
  early. Nothing else in the report points to that, and `status=ok` stands.
- **Proposed fix:** say "not cleared within two periods: either the bit does not
  show the load, or the update was never taken; no conclusion".

### Smaller point

The app's line `off_returns=0 does not exclude case A` is true but too narrow:
runs C and "never" printed `off_returns=0` with 96 and 195 early returns. It
should name case C as well.

## Build

Prerequisites: a Zephyr v4.5.0 workspace (`scripts/prepare-zephyr.sh`) and the
Zephyr SDK with `arm-zephyr-eabi`. No Rust. From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_lcdifv2_latch_probe <repo>/tests/board/mps2_an500_lcdifv2_latch_probe
```

Options go after `--`, for example `-- -DCONFIG_EMU_LCDIFV2_LOAD_AT_VSYNC=y`:

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_EMU_LCDIFV2_LOAD_AT_BLANKING`, `..._LOAD_AT_VSYNC`, `..._LOAD_NEVER` | the first | When a triggered update is taken |
| `CONFIG_EMU_LCDIFV2_FLAG_WHEN_DISABLED` | n | A flag sets while its interrupt is disabled |
| `CONFIG_EMU_LCDIFV2_WINDOW_US` | -1 | Time added between the interrupt enable and the trigger; 0: only what the code takes; -1: a blanking start there is held back until the trigger, so that case A cannot occur |
| `CONFIG_EMU_LCDIFV2_CLEAN_US` | 300 | Length of the simulated D-cache clean, a made-up figure |

The two repeat options of the app must be equal (the build checks it).

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get install qemu-system-arm`.

```sh
timeout 150 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_lcdifv2_latch_probe/zephyr/zephyr.elf < /dev/null > console.log
python3 -I <repo>/scripts/rt1170-lcdifv2-report.py --date <YYYY-MM-DD> console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The app's result is the `LCDIFV2-DONE` line; the
`EMU-TRUTH` lines follow it, one per `LCDIFV2-POINT` line in the same order, and
a last one with the totals. If they are missing, give `timeout` more time.
`-icount` ties the emulated time to the executed instructions: two runs of the
same source and options printed the same bytes.

## Where the model comes from

**D** = `zephyr/drivers/display/display_mcux_lcdifv2.c`; **H** =
`drivers/lcdifv2/fsl_lcdifv2.h` and **P** =
`devices/RT/RT1170/periph/PERI_LCDIFV2.h`, both under
`modules/hal/nxp/mcux/mcux-sdk-ng/`; **page** =
[`rt1170-lcdifv2-source.md`](../../../docs/rt1170-lcdifv2-source.md) §4.1. All
Zephyr v4.5.0.

| Part | From |
|---|---|
| The driver: clean, address, interrupt enable, display on, trigger, wait; the handler that clears the status, disables the interrupt and gives the semaphore | **Not modelled**: D is compiled as it is (D:57-137, D:226-243). `CONFIG_HAS_MCUX_CACHE` is set as on the RT1170, so D:112 calls the clean |
| Register offsets and bits | P:167-196, P:401, P:465-481, P:705-710 |
| What each HAL call writes | H:352-362 (display on), H:378-393 (interrupt enable and disable), H:414-417 (status, cleared by writing 1), H:500-503 (address), H:512-522 (layer), H:535-538 (trigger) |
| A trigger leaves `SHADOW_LOAD_EN` set until the update is taken | H:524-538 for the trigger. That the bit **clears** then is an assumption of the page and of the app |
| The update is taken at VSYNC / at the blanking start | The comment at H:527-530 says "on VSYNC of next frame"; case C of the page leaves the moment open, so both are options |
| The blanking start comes a vertical front porch before VSYNC | Case C of the page (inferred there) |
| The flag sets only while enabled / always | Case B of the page: not stated by the sources, so both are options |
| Added time between D:125 and D:131 | Case A of the page: a higher-priority thread or interrupt can stretch the window. It is spent in `LCDIFV2_EnableDisplay` (D:128) |
| No blanking, flag or load before the display is switched on | A choice; the page leaves it open ("First call after init") |
| The controller never takes an update | A choice, to try the method; no source suggests it |

## What this directory adds

- `sim/sim_lcdifv2.c`: the controller, the HAL functions that write its
  registers, and the record of the true answers.
- `shim/fsl_lcdifv2.h`, `shim/fsl_clock.h`, `shim/fsl_cache.h`: in place of the
  NXP headers, for the app and the driver. The M7 clock is the 25 MHz of the
  counter below, and the pixel clock is the devicetree's.
- `shim/emu_app_shim.h`: a cycle counter from SysTick, as QEMU has no DWT, and a
  wrapper around the app's `display_write` call that notes when it starts and
  returns.
- `boards/mps2_an500.overlay`: the nodes the source looks up, with the sizes and
  timings of the shield `rk055hdmipi4ma0`. The LCDIFv2 node's address is RAM.
- `dts/bindings/`: a DSI bus without a controller, as the panel's parent.
- `prj.conf`: the RT1170 app's settings, with 3 repeats in place of 20, a fine
  phase sweep of 20 steps of 1 us in place of 40 of 0.5 us, a boot delay of
  100 ms in place of 45 s, and 1 us ticks.

## Emulated runs, 2027-01-01

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). Every
build exited 0 without a compiler warning. The console output of the normal run
(behaviour 1) is in [`qemu-run-2027-01-01.txt`](qemu-run-2027-01-01.txt); the
reader takes that file as it is.

With the app's own sweep settings (20 repeats, 40 steps of 500 ns; 105 points,
2100 measured calls) behaviour 1 gave 0 early returns, and case B 1540, each by
the record and by the app alike, at every point. The reader took both logs. These
runs can need more than the 150 s above.

## Not covered

- What the real LCDIFv2 does, NXP's HAL, clock and DSI code, and the D-cache.
- A `SHADOW_LOAD_EN` that clears at another moment than the load, or does not
  read back: the app's figures rest on that bit, and here it is right by design.
- Blanking interrupts that stop (the app's watcher), an underrun, a cycle counter
  that stops, and a frame period that varies.
- A log without `LCDIFV2-CALL` lines, and the 45 s boot wait.
