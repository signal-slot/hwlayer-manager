# The RT1170 eLCDIF underflow probe on an emulated Cortex-M7 with a simulated eLCDIF (QEMU mps2/an500)

The app of
[`rt1170_elcdif_underflow_probe`](../rt1170_elcdif_underflow_probe/README.md)
built for Zephyr v4.5.0's `mps2/an500` board and run under QEMU against a
simulated eLCDIF **whose behaviour is known in advance**. This tests the method:
do the app and
[`rt1170-elcdif-underflow-report.py`](../../../scripts/rt1170-elcdif-underflow-report-README.md)
("the reader") give the right answer? The source is
`../rt1170_elcdif_underflow_probe/src/main.c`, compiled in place, not copied or
changed; its method and output lines are described there.

> **NOTHING HERE SAYS WHAT THE REAL eLCDIF DOES.** Whether the frame-done flag
> sets while its interrupt is off, whether an injection works and when underflows
> come are inputs (`Kconfig`). The clocks, the cycle counter, the D-cache clean
> and the controller are simulated. Do not copy a value into a `docs/` page.

**Functional evidence from an emulator only. It never counts toward M1 to M3,
and it does not choose the M3-06 third target** (that stays the owner's
decision). It is not part of CI.

## Result, 2027-01-01

**The app and the reader gave the known answer for each of the four simulated
behaviours, also for underflows during the D-cache clean at the start of
`display_write`.** An earlier run the same day found that the app missed those;
see [Fixed](#fixed-underflows-during-the-clean-were-not-seen).

"The path" is the one of
[`docs/rt1170-elcdif-latch-source.md`](../../../docs/rt1170-elcdif-latch-source.md)
§6.2: frame-done pending, then an underflow, then an early return. The known
answer is the setting, and the simulation's own record of what happened
(`EMU-UF-TRUTH`, `EMU-UF-EVENT`). All runs ended `status=ok` and the reader
accepted every log. Counts are for the sizes in `prj.conf`.

| Simulated behaviour | Build options | Known answer | The app's lines | The reader's answer | Agree? |
|---|---|---|---|---|---|
| **1.** The flag sets while its interrupt is off; injections work (the committed log) | none | Path exists. 40 of 50 injections leave an old count: all but the 10 of part 3 made before the next frame-done event. 60 early writes | `fd_set_en_clear=5`; control `not_latched=0`; injected `fd1=30 fd1_not_latched=30 fd0=10 fd0_not_latched=0`; follow-long `5,5,5,5,5`, follow-short `5,0,0,0,0`; 60 early returns in all | "(a) holds"; "The path exists"; out of step for at least four more writes (long), in step again (short); part 5 (`cb_writes=0`) not settled, no underflow seen | yes |
| **2.** The flag does not set while its interrupt is off | `FLAG_WHILE_OFF=n` | No path. 50 injections run the handler, none leaves a count; no early write | `fd_clear_en_clear=5`; injected `ran=40 fd1=0 not_latched=0`; `first_not_latched=0` twice | "(a) does not hold"; "The path does not exist" | yes |
| **3a.** Injections set the flag, no interrupt follows | `INJECTION_FLAG_ONLY=y` | The path exists, but injections cannot show it: the right answer is "open" | `fd_set_en_clear=5`; `injection had no effect`, `no_effect=40`; `used=0` | "(a) holds"; parts 3 and 4 not settled; bit 10 set in 40 of 40; "leaves the question open" | yes |
| **3b.** Injections do nothing at all | `INJECTION_IGNORED=y` | As 3a | As 3a | As 3a, but bit 10 set in 0 of 40 | yes |
| **3c.** As 3b, and the flag does not set while off | `INJECTION_IGNORED=y`, `FLAG_WHILE_OFF=n` | No path, but no injection to confirm it | `fd_clear_en_clear=5`; `no_effect=40` | "(a) does not hold"; path left open without an injection that ran | yes, the cautious answer |
| **4a.** One natural underflow in frame 501: after write `n=9`, frame-done pending | `FIRST=501` | It leaves a count; `n=10` and all later writes of part 5 are early | `cb_writes=1 cb_wait=1 underflow_writes=1 uf_wait=1 not_latched=50`; `cb_wait=1` at `n=9`, first early return at `n=10` | "The path exists on real hardware events", first at `n=10`, after `n=9` | yes |
| **4b.** One in frame 500: after `n=9`, before the next frame-done event | `FIRST=500` | Underflow, no count left, no early write in part 5 | `cb_writes=1 cb_wait=1 underflow_writes=1 uf_wait=1 not_latched=0` | "reported 1, in 1 of 60 writes"; no early return, not settled | yes |
| **4c.** One in frame 502 while `n=10` waits for its latch | `FIRST=502` | As 4b | `cb_writes=1 cb_call=1 underflow_writes=1 uf_call=1 not_latched=0` | As 4b | yes |
| **4d.** As 4a, and the flag does not set while off | `FIRST=501`, `FLAG_WHILE_OFF=n` | Underflow, no path | `cb_writes=1 underflow_writes=1 not_latched=0`; `fd_clear_en_clear=5` | "The path does not exist"; part 5: 1 underflow, no early return | yes |
| **4e.** As 4a, and injections set the flag only | `FIRST=501`, `INJECTION_FLAG_ONLY=y` | The path exists, shown by part 5 alone | `no_effect=40`; `cb_wait=1 uf_wait=1 not_latched=50` | Parts 3 and 4 not settled; part 5: "The path exists on real hardware events" | yes |
| **4f.** One in frame 502 during the D-cache clean of `n=10` | `FIRST=502`, `US=4500` | 1 underflow, no count left | `cb_writes=1 cb_call=1`; `underflow_writes=0 not_latched=0` | "reported 1, in 1 of 60 writes", "CTRL1 alone shows them in 0 writes"; no early return, not settled | yes |
| **4g.** As 4f, in 20 writes | `COUNT=20`, `FIRST=502`, `EVERY=3`, `US=4500` | 20 underflows in 20 of 60 writes | `cb_writes=20 cb_call=20`; `underflow_writes=0 not_latched=0` | "reported 20, in 20 of 60 writes"; otherwise as 4f | yes |
| **4h.** 64 underflows, one every 13 frames from frame 5, through all parts | `COUNT=64`, `FIRST=5`, `EVERY=13` | Path exists. 12 underflows in part 5, one of them in the clean | `uf_seen=2` (flag) and `5` (control), `not_armed=10`; control `not_latched=0`; `fd1=20 fd1_not_latched=20`; `cb_writes=12 cb_call=2 cb_wait=10`; `underflow_writes=11 not_latched=51` | "The path exists", from part 3 and from part 5; "reported 12, in 12 of 60 writes" | yes |

Options are short for `CONFIG_EMU_UF_...`, and `COUNT`, `FIRST`, `EVERY` and `US`
for `CONFIG_EMU_UF_NATURAL_...`. 4a to 4f have `COUNT=1`. In rows 4a to 4g the
frame numbers were chosen for the sizes of `prj.conf`: write `n` of part 5
returns at frame 473 + 3`n` as long as the calls are in step.

Behaviour 1 also ran with the app's own sizes (20, 20, 20 and 600): 980 cases,
`fd1=120 fd1_not_latched=120`, `20,20,20,20,20` and `20,0,0,0,0`, 240 early
writes in the app's lines and in the simulation's record, and the same readings.

In every run without a natural underflow, the number of early returns in the
trial lines equals `old_count_writes` of the simulation. In 4a and 4e the
simulation has one more and in 4h two more: writes made by the app to get in
step again, which it does not print.

### Fixed: underflows during the clean were not seen

- **What it was:** the first run, with the app as it was then, printed
  `underflow_writes=0` for 4f and 4g, and the reader called that a result.
- **Cause:** the app found underflows by their trace in `CTRL1`, the cleared
  enable bit. The handler clears the flag and the enable, and the same
  `display_write` sets the enable again (after the clean), before the app reads
  `CTRL1`. The fields `underflow_writes`, `uf_call` and `uf_wait` still work that
  way and still read 0 in 4f and 4g.
- **Fix:** in part 5 the app registers the driver's event callback for
  `DISPLAY_EVENT_FIFO_UNDERFLOW`, which only counts, and prints the counts as
  `cb_writes`, `cb_call` and `cb_wait`. The reader judges part 5 by these.
- **Parts 1 to 4 run without the callback.** Their counts and readings in row 1
  are those of the first run; only times differ, by less than 1 us.
- **The path's answer was not affected:** an underflow during the clean gives no
  early return, because the driver has already set `active_fb` to the new buffer.

Two smaller points about wording, not wrong answers:

- In 4a one underflow gives "50 early return(s)". The reader does not say that
  they may all follow from a single underflow, although part 4 shows it. It could
  print the number of writes with `cb_wait` above 0 beside the number of early
  returns.
- "The path does not exist on this hardware" (2) rests on the trials of one run.
  "In this run" would be the safer wording.

## Build

Prerequisites: a Zephyr v4.5.0 workspace (`scripts/prepare-zephyr.sh`) and the
Zephyr SDK with `arm-zephyr-eabi`. No Rust. From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mps2/an500 -d <build>/mps2_an500_elcdif_underflow_probe <repo>/tests/board/mps2_an500_elcdif_underflow_probe
```

CMake warns `No SOURCES given to Zephyr library: drivers__display`. That is
expected: NXP's display driver is switched off and no other one is on. Options
go after `--`, for example `-- -DCONFIG_EMU_UF_FLAG_WHILE_OFF=n`:

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_EMU_UF_FLAG_WHILE_OFF` | y | The frame-done flag sets while its interrupt is off |
| `CONFIG_EMU_UF_INJECTION_IRQ`, `..._FLAG_ONLY`, `..._IGNORED` | `IRQ` | What the app's store to `CTRL1_SET` does: flag and interrupt, flag only, nothing |
| `CONFIG_EMU_UF_NATURAL_COUNT` | 0 | Number of natural underflows, up to 64 |
| `CONFIG_EMU_UF_NATURAL_FIRST`, `..._EVERY` | 1, 1 | Frame of the first one; frames from one to the next |
| `CONFIG_EMU_UF_NATURAL_US` | 8000 | Time from the start of that frame (its frame-done event) to the underflow, us |
| `CONFIG_EMU_UF_CLEAN_US` | 1000 | Length of the simulated D-cache clean, us. A made-up value |

## Run

`qemu-system-arm` is needed. The task image lacks it (2027-01-01); it was
installed with `sudo apt-get update` and `sudo apt-get install qemu-system-arm`.

```sh
timeout 150 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_elcdif_underflow_probe/zephyr/zephyr.elf < /dev/null > console.log
python3 -I <repo>/scripts/rt1170-elcdif-underflow-report.py --date <YYYY-MM-DD> console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The log is complete when it has `EMU-UF-END`, after
25 to 60 s here; the run with the app's own sizes took 106 s in one run and
157 s in another, so give that one a longer `timeout`. `-icount` ties the
emulated time to the executed instructions: two runs of the same image printed
the same bytes.

The simulation adds these lines, which the reader ignores:

| Line | Content |
|---|---|
| `EMU-UF-SETUP` | The options, at boot |
| `EMU-UF-TRUTH` | After the app's end: frames, `display_write` calls, calls that took a count given before their wait, injections, injections that left such a count, natural underflows |
| `EMU-UF-EVENT` | One natural underflow: frame, number of the last `display_write` entered (1 is the first of the run), where the caller was, whether frame-done was pending, whether it left a count |
| `EMU-UF-OLD-COUNT` | A run of `display_write` calls that took an old count, at most 128 lines |

## What this directory adds

- `sim/sim_elcdif.c`: the controller and its display driver, adapted from
  [`../mps2_an500_latch_probe`](../mps2_an500_latch_probe/README.md). At each
  frame boundary `CUR_BUF` takes `NEXT_BUF`; there is no latch deadline here. The
  driver part follows Zephyr's `display_mcux_elcdif.c` in the order of its
  register accesses, with no driver buffers: it sets `active_fb`, cleans, stores
  `NEXT_BUF`, starts the controller at the first write, enables the interrupts
  and waits. Its handler calls a registered event callback where the real one
  does, after it has cleared the flags and enables; the underflow event only.
- `shim/fsl_elcdif.h`: the registers and bits the source uses, at the offsets of
  hal_nxp's `PERI_LCDIF.h`. The registers are RAM, so a store to `CTRL1_SET` acts
  at the next read of `CTRL1`, which in the source follows at once.
- `shim/fsl_cache.h`: a clean that only takes time.
- `shim/emu_dwt_shim.h`, `shim/fsl_clock.h`, `boards/`, `dts/bindings/`: as in the
  latch probe's directory: a cycle counter from SysTick, fake clock roots, the
  display nodes and a DSI bus without a controller.
- `prj.conf`, `Kconfig`: the RT1170 app's settings, with 5, 5, 5 and 60 in place
  of 20, 20, 20 and 600, a boot delay of 100 ms in place of 45 s, NXP's eLCDIF
  driver off, and 1 us ticks.

## Emulated runs, 2027-01-01

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). Every
build exited 0 without a compiler warning. The console output of the normal run
(row 1) is in [`qemu-run-2027-01-01.txt`](qemu-run-2027-01-01.txt). The app's
last line is `ELCDIF-UF-DONE status=ok cases=155 errors=0`; only the `EMU-UF`
record of the simulation follows it. The reader accepts the file.
The logs of the other rows are not committed; the options above repeat them.

## Not covered

- What the real eLCDIF, NXP's drivers and the real D-cache clean do.
- A flag that sets only sometimes while its interrupt is off, injections that
  work only sometimes, and early returns from another cause than the path.
- A latch that takes more than one frame (`latch_frames` was 1).
- A hang of `display_write`, a stopped cycle counter, the 45 s boot wait, and the
  `rk055hdmipi4m` panel (`raydium,rm68200`).
