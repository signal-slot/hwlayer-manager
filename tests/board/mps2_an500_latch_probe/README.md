# The RT1170 latch probe on an emulated Cortex-M7 with a simulated eLCDIF (QEMU mps2/an500)

The app of [`rt1170_latch_probe`](../rt1170_latch_probe/README.md) built for
Zephyr v4.5.0's `mps2/an500` board and run under QEMU against a simulated
eLCDIF **whose latch deadline is known in advance**. This tests the measuring
method: does the app find that deadline? The source is
`../rt1170_latch_probe/src/main.c`, compiled in place, not copied or changed;
its method and output lines are described there.

> **NOTHING HERE SAYS WHEN THE REAL eLCDIF LATCHES.** The deadline is an input
> (`CONFIG_EMU_LATCH_DEADLINE_LINES`), and the clocks, the cycle counter and the
> controller are simulated. Do not copy a value into a `docs/` page.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It is not part of CI.

## Result, 2026-12-31

**The app finds a deadline that is known in advance, to about a fifth of a line,
but its pass 2 window does not always contain it.** In 7 of the 10 runs below it did;
in 3 the known value lay 0.4 to 2.1 us outside (a line is 12.2 us), always on
the side of `first_no_next_w_ns`. The cause is known, see below. The reader's
`g` was never shorter than the known deadline.

Times are in ns before the frame-done flag, negative after it. The window is
`-(first_no_next_w_ns + irq_latency_ns)` to `-(last_all_next_w_ns +
irq_latency_ns)` of pass 2; its upper end is the `g` of
[`rt1170-latch-report.py`](../../../scripts/rt1170-latch-report-README.md).

| Deadline, lines | Known, ns | `last_all_next_w_ns` | `first_no_next_w_ns` | `irq_latency_ns` | Window, ns | Contains it? |
|---|---|---|---|---|---|---|
| 0 | 0 | -8760 | 1640 | 720 | -2360 to 8040 | yes |
| 1 | 12200 | -15200 | -13120 | 80 | 13040 to 15120 | **no, by 840** |
| 3 | 36640 | -41120 | -38840 | 80 | 38760 to 41040 | **no, by 2120** |
| 4 | 48880 | -53680 | -49360 | 80 | 49280 to 53600 | **no, by 400** |
| 5 (the committed log) | 61080 | -65960 | -60440 | 80 | 60360 to 65880 | yes |
| 5, the app's own 50 and 100 repeats | 61080 | -65920 | -60600 | 40 | 60560 to 65880 | yes |
| 8 | 97760 | -108600 | -97760 | 80 | 97680 to 108520 | yes |
| 12 | 146640 | -157400 | -146000 | 80 | 145920 to 157320 | yes |
| 20 | 244400 | -267480 | -243920 | 480 | 243440 to 267000 | yes |
| -16 (16 lines after the flag) | -195520 | 190240 | 198960 | 640 | -199600 to -190880 | yes |

The window of pass 1 contained the known value every time. All these runs ended
`status=ok`. A controller that does not take the address gives no window:

| Controller | The app says | Last line |
|---|---|---|
| never takes an address (`CONFIG_EMU_LATCH_MAX_CHANGES=0`) | `LATCH-ERROR display_write did not return` | `LATCH-DONE status=fail` |
| stops after the first trial's restore (`=5`) | all 130 trials `never`, then `LATCH-ERROR the control (o_lines=-656.000) was not next every time, ...` | `LATCH-DONE status=fail` |

### Why the window can miss

Two delays move every write towards "earlier" than it was, and neither is in the
two printed times:

- **`irq_latency_ns` reads low.** The app compares the callback with a polling
  loop that sees the flag late too. The simulation knows the true delay from
  flag to callback: 1040 to 1560 ns (`CONFIG_EMU_LATCH_PRINT_DELAY=y`; deadlines
  0, 5, 20 and -16). The app printed 40 to 720 ns.
- **`w_ns` is read before the store**, which lands up to `store_ns_max` (here
  1040 to 1080 ns) later.

Moving the lower end of the window by both (1560 and 1080 ns, 2.6 us) makes it
contain the known value in all ten rows. The app's README names both limits, but
the size matters: a step of pass 2 can be 1/8 of a line, 1.5 us. These delays
are instruction counts at an emulated 125 million instructions a second. How
large they are on the board is not measured.

## Build

Prerequisites: a Zephyr v4.5.0 workspace (`scripts/prepare-zephyr.sh`) and the
Zephyr SDK with `arm-zephyr-eabi`. No Rust. From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_latch_probe <repo>/tests/board/mps2_an500_latch_probe
```

CMake warns `No SOURCES given to Zephyr library: drivers__display`. That is
expected: NXP's display driver is switched off and no other one is on. Options
go after `--`, for example `-- -DCONFIG_EMU_LATCH_DEADLINE_LINES=20`:

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_EMU_LATCH_DEADLINE_LINES` | 5 | The deadline, -31 to 600 lines before the frame-done flag |
| `CONFIG_EMU_LATCH_MAX_CHANGES` | -1 | Take no address after this many changes of `CUR_BUF`; -1: no limit |
| `CONFIG_EMU_LATCH_PRINT_DELAY` | n | One `EMU-DELAY` line after `LATCH-DONE` |

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get install qemu-system-arm`.

```sh
timeout 150 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_latch_probe/zephyr/zephyr.elf < /dev/null > console.log
python3 -I <repo>/scripts/rt1170-latch-report.py --date <YYYY-MM-DD> console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `LATCH-DONE` line; if it is
missing, give `timeout` more time (a run took about 1 to 1.5 minutes). `-icount`
ties the emulated time to the executed instructions: two runs of the same source
and options printed the same bytes.

## What this directory adds

- `boards/mps2_an500.overlay`: the nodes the source looks up, with the sizes and
  timings of the shield `rk055hdmipi4ma0`. The eLCDIF node's address is RAM.
- `sim/sim_elcdif.c`: the controller and its display driver. At each frame
  boundary it copies `NEXT_BUF` to `CUR_BUF`, unless the store came after the
  deadline: the store's time is recorded and compared, so the deadline does not
  depend on interrupt timing. A flag sets whether or not its interrupt is
  enabled; that is a choice of the simulation, so `frame_done=1 frame_done_en=0`
  in the log answers nothing about the real one. `CRC_STAT` is a checksum of 16
  pixels of the scanned buffer. The driver part follows Zephyr's
  `display_mcux_elcdif.c`. It prints `EMU-DEADLINE`, the answer, at boot.
- `shim/fsl_elcdif.h`: the registers, bits and `ELCDIF_*` functions the source
  uses, at the offsets of hal_nxp's `PERI_LCDIF.h`.
- `shim/emu_dwt_shim.h`: a cycle counter from SysTick; QEMU has no DWT.
- `shim/fsl_clock.h`: fake clock roots. M7 is the 25 MHz of that counter.
- `dts/bindings/`: a DSI bus without a controller, as the panel's parent.
- `prj.conf`: the RT1170 app's settings, with 5 and 10 repeats in place of 50
  and 100, a boot delay of 100 ms in place of 45 s, NXP's eLCDIF driver off, and
  1 us ticks.

## Emulated runs, 2026-12-31

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). Every
build exited 0 without a compiler warning. The console output of the normal run
(5 lines) is in [`qemu-run-2026-12-31.txt`](qemu-run-2026-12-31.txt) and ends
with `LATCH-DONE status=ok`. The reader accepts it and recomputes its counts
from the trial lines. It refuses the two `status=fail` logs, as it should.

## Not covered

- When the real eLCDIF latches, its CRC, NXP's drivers and the D-cache clean.
- An underflow, a missed event, a cycle counter that stops, `mixed` and `bad`
  trials, and a deadline that varies from frame to frame.
- The 45 s boot wait. The `rk055hdmipi4m` panel (`raydium,rm68200`).
