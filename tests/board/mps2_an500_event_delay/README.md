# The RT1170 event-delay app on an emulated Cortex-M7 with a simulated eLCDIF (QEMU mps2/an500)

The app of [`rt1170_event_delay`](../rt1170_event_delay/README.md) built for
Zephyr v4.5.0's `mps2/an500` board and run under QEMU against a simulated
eLCDIF **that knows when each frame event really happened**. This tests the
measuring method: is each span taken between the right points? The source is
`../rt1170_event_delay/src/main.c`, compiled in place, not copied or changed.

> **NO TIME HERE IS TIMING EVIDENCE.** The clocks, the cycle counter and the
> controller are simulated. Do not copy a cycle count or a time from the logs
> into any page.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It is not part of CI.

## Result, 2027-01-02

**Every span lies between the right points, in both committed runs.** Both end
`EVENT-DELAY-DONE status=ok cases=3 errors=0`. No defect was found in the app.

| Run | Build options | What it reaches | Log |
|---|---|---|---|
| default | none | the normal path of the three cases | [`qemu-run-2027-01-02.txt`](qemu-run-2027-01-02.txt) |
| late and inside | `CONFIG_EMU_STALL_EVERY=97`, `CONFIG_EMU_HOLD_EVERY=7` | `late=6` in each case, `inside_poll=15` in `poll` | [`qemu-run-late-inside-2027-01-02.txt`](qemu-run-late-inside-2027-01-02.txt) |

A third run, with `CONFIG_EMU_LATCH_UNDERFLOW_EVERY=7` and a 200 us polling
period, also ended `ok` with all spans right (not committed).

## How the true points are known

`sim/event_truth.c` catches each point from outside the app, between two
readings of the counter that the app uses too:

| Point | Not before | Not after |
|---|---|---|
| frame event | the simulation's own time, just before it sets the flag | |
| handler | the interrupt code calls the app's callback | the callback calls `ELCDIF_EnableInterrupts` |
| client running | the kernel switched to the client's thread | the client calls `ce_poll_event` |
| latch reported | `ce_poll_event` returned it | the client's next call of it |

The event that belongs to a latch is the first one after the engine called the
backend's commit. This gives, for every frame, the least and the most that each
span can be. Both lists are sorted as the app sorts its samples, so the app's
minimum, median and maximum must lie between the two numbers in the `EMU-TRUTH`
lines (`<least>..<most>`, in cycles). `event_to_handler` is the true delay from
the event; the app's `event_to_handler_at_most` must be no less than that.
`late` and `inside_poll` are counted in the same way.

[`scripts/rt1170-event-delay-report.test.sh`](../../../scripts/rt1170-event-delay-report-README.md)
makes this comparison on both logs, 48 values each.

### The comparison can fail

Six copies of the app, each with one fault put in, were built with the options
of the second run and run on 2027-01-02 (not committed). **Each was found.**

| Fault put in | Wrong values, of 48 |
|---|---|
| handler time read after the interrupt is enabled again | 16 |
| newest event taken instead of the first after the commit | 10 |
| client time read after the poll | 19 |
| end time read before the poll | 18 |
| an event inside the poll not treated as one | 5 |
| the event's bound taken next to the handler | 6 |

The second one shows only in late frames: the default run alone would miss it
(inferred: its events and latches are one to one).

## Build

Prerequisites: a Zephyr v4.5.0 workspace (`scripts/prepare-zephyr.sh`), the
Zephyr SDK with `arm-zephyr-eabi`, and Rust with `thumbv7em-none-eabihf`; the
build runs cargo itself. From the Zephyr workspace (`cd "$ZEPHYR_WORKSPACE"`),
with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_event_delay <repo>/tests/board/mps2_an500_event_delay
```

For the second run add `-- -DCONFIG_EMU_STALL_EVERY=97 -DCONFIG_EMU_HOLD_EVERY=7`.
CMake warns `No SOURCES given to Zephyr library: drivers__display`, as for
`../mps2_an500_latch_probe`; NXP's display driver is off.

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_EMU_STALL_EVERY` | 0 | After every n-th frame event a thread above the client is busy for `CONFIG_EMU_STALL_US`; 0: never |
| `CONFIG_EMU_STALL_US` | 20000 | More than a frame makes the latch `late` |
| `CONFIG_EMU_HOLD_EVERY` | 0 | After every n-th frame event the client is held until 0 to 12 us before the next one, so that it polls while that one comes; 0: never |
| `CONFIG_EMU_LATCH_UNDERFLOW_EVERY` | 0 | Set the underflow flag in every n-th frame; 0: never. Prints an `EMU-FAULTS` line after the done line |

The app's own options work as well.

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get install qemu-system-arm`.

```sh
timeout 90 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_event_delay/zephyr/zephyr.elf < /dev/null > console.log
python3 -I <repo>/scripts/rt1170-event-delay-report.py --date <YYYY-MM-DD> console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. If the `EVENT-DELAY-DONE` line is missing, give it
more time; the runs here took 32 to 46 s. The reader accepts the log and prints
counts, but no times. `-icount` ties the emulated time to the executed
instructions: both runs, built and run twice, printed the same bytes.

## What this directory adds

- `sim/event_truth.c`: includes `../mps2_an500_latch_probe/sim/sim_elcdif.c`,
  the simulated controller and its driver, for its flag time. The linker's
  `--wrap` sends four of the app's calls through this file, which notes the time
  and passes them on. It also holds the client back, if asked to.
- `CMakeLists.txt`: takes the display nodes, the NXP header stand-ins and the
  cycle counter from `../mps2_an500_latch_probe` by path.
- `prj.conf`: the RT1170 app's settings, with a boot delay of 100 ms in place of
  45 s, NXP's eLCDIF driver off, 1 us ticks, and the kernel's thread-switch hook.

## Emulated runs, 2027-01-02

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). Every
build exited 0 without a compiler warning. Five header lines were added to each
committed log.

## Not covered

- Any real time, NXP's driver and its interrupt code, caches, and the latch
  itself: when the real eLCDIF takes an address is the latch probe's question.
- How tight `event_to_handler_at_most` is: only that it is never too short.
- A stopped cycle counter and missing events; the app's README has those runs.
- The 45 s boot wait.
