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

## Result, 2027-01-01

**The window widened by the app's own two bounds contains the known deadline in
all 10 runs. The uncorrected pass 2 window contains it in 4.** In the other 6
the known value lay 40 to 1640 ns outside (a line is 12.2 us), always on the
side of `first_no_next_w_ns`. The reader's `g` was never shorter than the known
deadline.

Times are in ns before the frame-done flag, negative after it. Both windows are
printed by [`rt1170-latch-report.py`](../../../scripts/rt1170-latch-report-README.md):

- uncorrected: `-(first_no_next_w_ns + irq_latency_ns)` to
  `-(last_all_next_w_ns + irq_latency_ns)` of pass 2; its upper end is `g`;
- widened: the lower end moved down by `poll_gap_ns_max + store_ns_max`; the
  upper end is the same.

| Deadline, lines | Known | `last_all_next_w_ns` | `first_no_next_w_ns` | `irq_latency_ns` | `poll_gap_ns_max` | `store_ns_max` | Uncorrected window | Contains it? | Widened window | Contains it? | Build options |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 0 | -8240 | 1240 | 160 | 8400 | 1040 | -1400 to 8080 | yes | -10840 to 8080 | yes | `LINES=0` |
| 1 | 12200 | -15200 | -13120 | -680 | 8400 | 1040 | 13800 to 15880 | **no, by 1600** | 4360 to 15880 | yes | `LINES=1` |
| 3 | 36640 | -41120 | -36080 | -680 | 8400 | 1040 | 36760 to 41800 | **no, by 120** | 27320 to 41800 | yes | `LINES=3` |
| 4 | 48880 | -53640 | -49840 | -680 | 8400 | 1040 | 50520 to 54320 | **no, by 1640** | 41080 to 54320 | yes | `LINES=4` |
| 5 (the committed log) | 61080 | -65960 | -60440 | -120 | 8400 | 1040 | 60560 to 66080 | yes | 51120 to 66080 | yes | none |
| 5 | 61080 | -65920 | -60600 | -720 | 8400 | 1040 | 61320 to 66640 | **no, by 240** | 51880 to 66640 | yes | `LINES=5`, the app's own repeats (`COARSE`=50, `FINE`=100) |
| 8 | 97760 | -108600 | -97760 | -680 | 8400 | 1040 | 98440 to 109280 | **no, by 680** | 89000 to 109280 | yes | `LINES=8` |
| 12 | 146640 | -157400 | -146000 | -680 | 8400 | 1040 | 146680 to 158080 | **no, by 40** | 137240 to 158080 | yes | `LINES=12` |
| 20 | 244400 | -267440 | -243840 | 120 | 8400 | 1040 | 243720 to 267320 | yes | 234280 to 267320 | yes | `LINES=20` |
| -16 (16 lines after the flag) | -195520 | 191960 | 199760 | -280 | 8520 | 1080 | -199480 to -191680 | yes | -209080 to -191680 | yes | `LINES=-16` |

Build options: `LINES` is `CONFIG_EMU_LATCH_DEADLINE_LINES`; `COARSE` and `FINE`
are `CONFIG_LATCH_PROBE_COARSE_REPEATS` and `CONFIG_LATCH_PROBE_FINE_REPEATS`.
Everything else is as in `prj.conf` and `Kconfig`, so **every row has
`CONFIG_EMU_LATCH_PRINT_DELAY=n`**. That option changes the code that runs
between the flag and the callback, and with it the figures. (In the table of
2026-12-31 that this one replaces, the rows 0, 20 and -16 came from builds with
it on.)

The uncorrected window of pass 1 missed twice, by 40 ns at 4 lines and by 160 ns
at 8 lines. All these runs ended `status=ok`. A controller that does not take
the address gives no window:

| Controller | The app says | Last line |
|---|---|---|
| never takes an address (`CONFIG_EMU_LATCH_MAX_CHANGES=0`) | `LATCH-ERROR display_write did not return` | `LATCH-DONE status=fail` |
| stops after the first trial's restore (`=5`) | all 130 trials `never`, then `LATCH-ERROR the control (o_lines=-656.000) was not next every time, ...` | `LATCH-DONE status=fail` |

### Why the uncorrected window can miss

Two delays move every write towards "earlier" than it was. Both were checked on
2027-01-01 with a copy of the app (not committed, deadline 5) that also printed
the simulation's own times:

- **`irq_latency_ns` reads low.** The app compares the callback with a polling
  loop that sees the flag late too: 960 to 2560 ns late, median 1720. The
  callback came 1440 ns after the flag, so the app printed -240: a latency below
  zero, which cannot be true.
- **`w_ns` is read before the store**, which landed 480 to 520 ns later. The app
  prints `store_ns_max`, 1040 ns, as a bound for this.

Reading the counter for `poll_gap_ns_max` makes the polling loop longer. Here it
goes through the counter shim, which costs far more than a register read, so
`irq_latency_ns` is lower than in the table of 2026-12-31 (40 to 720 ns) and the
uncorrected window misses in more rows.

### How much the widened window proves here

**The poll bound is loose in this emulator.** In the instrumented copy nearly
all polls were 1 to 2 us apart; about four per frame were longer, up to 8.5 us.
That fits the simulation's own timer interrupts (inferred), and one of them
always comes just before the flag. The bound is therefore several times the
delay that it covers, and the widened window is 12 to 33 us wide. The largest
miss, 1640 ns, is also below the delays seen in that copy (up to 2560 ns for the
poll and 520 ns for the store), so the two causes are large enough without the
looseness. How large these delays are on the board is not measured.

With `CONFIG_EMU_LATCH_PRINT_DELAY=y` the simulation prints the true delay from
the flag to just before the callback: 1200 to 1560 ns for the deadlines 0, 5 and
20, and 1040 to 1320 ns for -16. Those builds printed `irq_latency_ns` of 0 to
240.

## With faults in the simulation, 2027-01-01

Four of the 14 runs in the table print a figure that is wrong, with `status=ok` and without a
warning. The faults are simulated; whether a real eLCDIF shows any of them is
not known.

- **A deadline that alternates between two values** is seen as one fixed
  deadline. `g` can then be too short: 65720 ns with a deadline of up to
  81080 ns.
- **An offset whose trials are all `mixed`** is taken for the first offset that
  was not in time.

*Right* means: `g` is not shorter than the longest known deadline, and the
widened window contains the whole known range. Times are in ns before the
frame-done flag. The base deadline is 5 lines, 61080 ns, except in the row with
`LINES=20`. A fine-pass step is 0.5 lines, 6100 ns, except where noted.

| Fault | Options | Known deadline | Classes of all trials | `LATCH-RESULT pass=2` | `g` | Uncorrected window | Widened window | Verdict |
|---|---|---|---|---|---|---|---|---|
| Variation below a fine step, 5 values | `VARY_NS=3000` | 61080 to 64080 | 88 next, 132 later | -71880, -60560 | 72040 | 60720 to 72040 | 51160 to 72040 | **right** |
| Variation above a fine step, 5 values | `VARY_NS=20000` | 61080 to 81080 | 74 next, 146 later | -84120, -60480 | 84520 | 60880 to 84520 | 51320 to 84520 | **right** |
| Larger still, 5 values (fine step 1.5 lines) | `VARY_NS=60000` | 61080 to 121080 | 88 next, 132 later | -139120, -50440 | 139400 | 50720 to 139400 | 41120 to 139400 | **right** |
| Variation above a fine step, alternating | `VARY_NS=20000`, `VARY_PERIOD=2` | 61080 or 81080 | 90 next, 130 later | -65520, -60480 | **65720** | 60680 to 65720 | 51160 to 65720 | **wrong**: `g` 15360 too short |
| The same with the app's own repeats | and `COARSE`=50, `FINE`=100 | 61080 or 81080 | 600 next, 1600 later | -84080, -79120 | 84240 | 79280 to 84240 | 69760 to 84240 | `g` right, **window wrong**: 61080 is outside |
| The same, downwards | `VARY_NS=-20000`, `VARY_PERIOD=2` | 41080 or 61080 | 90 next, 130 later | -65600, -60480 | 65920 | 60800 to 65920 | 51280 to 65920 | `g` right, **window wrong**: 41080 is outside |
| Variation below a fine step, alternating | `VARY_NS=3000`, `VARY_PERIOD=2` | 61080 or 64080 | 90 next, 130 later | -65640, -60520 | 65840 | 60720 to 65840 | 51200 to 65840 | **right**, but only because no fine offset lies between the two deadlines |
| Underflow in every 7th frame | `UNDERFLOW_EVERY=7` | 61080 | 90 next, 130 later | -65920, -60600 | 66200 | 60880 to 66200 | 51160 to 66200 | **right**; the app counts 320 of 336 |
| Underflow in every frame | `UNDERFLOW_EVERY=1` | 61080 | 90 next, 130 later | -66080, -60280 | 66280 | 60480 to 66280 | 50800 to 66280 | **right**; the app counts 2234 of 2351 |
| Partial frames from the start | `PARTIAL_EVERY=100` | 61080 | no trial ran | none | none | none | none | **refused** by the app and the reader |
| One partial frame, in a control trial | `PARTIAL_EVERY=100000`, `FAULT_FROM=1034` | 61080 | 29 next, 100 later, 1 mixed | none | none | none | none | **refused** by the app and the reader |
| Partial frames here and there in pass 1 | `PARTIAL_EVERY=97`, `FAULT_FROM=1040` | 61080 | 29 next, 96 later, 5 mixed | none (pass 1: `not_monotonic`) | none | none | none | **refused**: `status=ok`, but no figure |
| One partial frame, at the last offset in time | `PARTIAL_EVERY=100000`, `FAULT_FROM=1846` | 61080 | 89 next, 130 later, 1 mixed | -71880, -60560 | 72080 | 60760 to 72080 | 51240 to 72080 | **right**, one step wider |
| Every trial of the last offset in time `mixed` (fine step 2 lines) | `LINES=20`, `PARTIAL_EVERY=54`, `FAULT_FROM=1846` | 244400 | 70 next, 140 later, 10 mixed | -291960, -268040 | 292240 | 268320 to 292240 | 258800 to 292240 | `g` right, **window wrong**: the deadline is 14400 outside |

The options are `CONFIG_EMU_LATCH_...`, with `LINES`, `COARSE` and `FINE` as
above. The two numbers under `LATCH-RESULT` are `last_all_next_w_ns` and
`first_no_next_w_ns`. The fault of the last row with a deadline of 5 lines gives
an uncorrected window of 66400 to 72120, which misses 61080; the widened one,
56880 to 72120, contains it only because the poll bound is loose.

No run had a `bad` trial, and **these faults cannot cause one**: the app sets
`bad` only when a frame-done callback is missing or more than a line late
(`run_trial()` in the source). A CRC does not enter into it, and an underflow
a quarter of a frame before the flag does not delay the callback by a line.

### The lines that show it

Variation below and above a fine step, 5 values: the offsets inside the range
are `next` only some of the time, and the app leaves them out at both ends.

```
VARY_NS=3000
LATCH-OFFSET pass=2 o_lines=-5.500 n=10 next=8 later=2 never=0 mixed=0 bad=0 ...
LATCH-RESULT pass=2 last_all_next_w_ns=-71880 first_no_next_w_ns=-60560 monotonic=1
VARY_NS=20000
LATCH-OFFSET pass=2 o_lines=-6.500 n=10 next=8 later=2 never=0 mixed=0 bad=0 ...
LATCH-OFFSET pass=2 o_lines=-6.000 n=10 next=4 later=6 never=0 mixed=0 bad=0 ...
LATCH-OFFSET pass=2 o_lines=-5.500 n=10 next=2 later=8 never=0 mixed=0 bad=0 ...
LATCH-RESULT pass=2 last_all_next_w_ns=-84120 first_no_next_w_ns=-60480 monotonic=1
```

Alternating deadline: no offset is split, so nothing shows that it moves.

```
EMU-VARY period_frames=2 ns_before_frame_done=61080 to 81080
LATCH-OFFSET pass=2 o_lines=-5.500 n=10 next=10 later=0 never=0 mixed=0 bad=0 ...
LATCH-OFFSET pass=2 o_lines=-5.000 n=10 next=0 later=10 never=0 mixed=0 bad=0 ...
LATCH-RESULT pass=2 last_all_next_w_ns=-65520 first_no_next_w_ns=-60480 monotonic=1
LATCH-DONE status=ok
```

Every trial takes 6 frames, so all trials of a pass meet the same one of the two
deadlines. More repeats do not help: in the run with 100 of them, pass 2 met
only the other one. By the same arithmetic an offset misses some values whenever
the period shares a divisor with the 54 frames (pass 2) or 156 frames (pass 1)
between its repeats.

Underflows: counted, and without effect on the trials. The app and the reader
print the count and no warning. The count is lower than the number raised;
probably flags merge while the app has its interrupt off or no callback yet.

```
LATCH-INFO underflow_events=320 store_ns_max=1040
LATCH-DONE status=ok
EMU-FAULTS frames=2351 underflows=336 partial_frames=0
```

Partial frames, refused:

```
PARTIAL_EVERY=100
LATCH-CAL crc_a=0xfca38f85 crc_b=0x9b4ab975 crc_stable=0 readback_ok=1
LATCH-ERROR the frame CRC does not tell the two buffers apart
LATCH-DONE status=fail
PARTIAL_EVERY=100000 FAULT_FROM=1034
LATCH-OFFSET pass=1 o_lines=-656.000 n=5 next=4 later=0 never=0 mixed=1 bad=0 ...
LATCH-ERROR the control (o_lines=-656.000) was not next every time, so the classes cannot be trusted; no result
LATCH-DONE status=fail
PARTIAL_EVERY=97 FAULT_FROM=1040
LATCH-OFFSET pass=1 o_lines=-256.000 n=5 next=4 later=0 never=0 mixed=1 bad=0 ...
LATCH-RESULT pass=1 none reason=not_monotonic monotonic=0
LATCH-DONE status=ok
```

Partial frames, one harmless and ten not. `first_no_next_w_ns` is the write time
of an offset whose writes were all taken in time (`cur_f1_b=10`); only the
picture of a later frame was broken. A fault that hits one offset in every
repeat was chosen to show this; it needs a period of 54 frames in pass 2.

```
PARTIAL_EVERY=100000 FAULT_FROM=1846
LATCH-OFFSET pass=2 o_lines=-5.500 n=10 next=9 later=0 never=0 mixed=1 bad=0 ...
LATCH-RESULT pass=2 last_all_next_w_ns=-71880 first_no_next_w_ns=-60560 monotonic=1
LINES=20 PARTIAL_EVERY=54 FAULT_FROM=1846
LATCH-OFFSET pass=2 o_lines=-22.000 n=10 next=0 later=0 never=0 mixed=10 bad=0 disagree=10 cur_f1_b=10 w_ns_min=-268040 w_ns_max=-267440
LATCH-RESULT pass=2 last_all_next_w_ns=-291960 first_no_next_w_ns=-268040 monotonic=1
LATCH-DONE status=ok
```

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
| `CONFIG_EMU_LATCH_VARY_NS` | 0 | The deadline steps from its base value to this many ns more (earlier), then starts again; 0: fixed. Not with a negative deadline |
| `CONFIG_EMU_LATCH_VARY_PERIOD` | 5 | Frames, and values, in one such round |
| `CONFIG_EMU_LATCH_UNDERFLOW_EVERY` | 0 | Set the underflow flag in every n-th frame; 0: never |
| `CONFIG_EMU_LATCH_PARTIAL_EVERY` | 0 | Checksum only the upper half of every n-th frame, so that it matches neither buffer; 0: never |
| `CONFIG_EMU_LATCH_FAULT_FROM` | 0 | First frame that the last two options can hit, counted from the start of the simulation |

A build with one of these faults prints an `EMU-FAULTS` line after `LATCH-DONE`,
and with a varying deadline an `EMU-VARY` line with its range at boot.

## Run

`qemu-system-arm` is needed; if it is missing, install it with
`sudo apt-get install qemu-system-arm`.

```sh
timeout 150 qemu-system-arm -machine mps2-an500 -cpu cortex-m7 -icount shift=3,sleep=off -nographic -vga none -monitor none -serial stdio -kernel <build>/mps2_an500_latch_probe/zephyr/zephyr.elf < /dev/null > console.log
python3 -I <repo>/scripts/rt1170-latch-report.py --date <YYYY-MM-DD> console.log
```

The app returns from `main` and the emulator then idles, so `timeout` ends it:
exit status 124 is expected. The result is the `LATCH-DONE` line; if it is
missing, give `timeout` more time; the run with the app's own repeats needs it
(600 was enough). `-icount`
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

## Emulated runs, 2027-01-01

Zephyr v4.5.0, Zephyr SDK 1.0.1, QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`). Every
build exited 0 without a compiler warning. The console output of the normal run
(5 lines) is in [`qemu-run-2027-01-01.txt`](qemu-run-2027-01-01.txt) and ends
with `LATCH-DONE status=ok`. The reader accepts it, recomputes its counts
from the trial lines and prints both windows. It refuses the two `status=fail` logs, as it should.

## Not covered

- When the real eLCDIF latches, its CRC, NXP's drivers and the D-cache clean.
- A missed or late frame-done event and the `bad` trials it would cause, and a
  cycle counter that stops.
- An underflow that also spoils the picture or the timing, a frame made of both
  buffers, and a deadline that varies without a pattern.
- The 45 s boot wait. The `rk055hdmipi4m` panel (`raydium,rm68200`).
