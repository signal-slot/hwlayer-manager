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
all 10 runs. The uncorrected pass 2 window contains it in 3.** In the other 7
the known value lay 40 to 1600 ns outside (a line is 12.2 us), always on the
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
| 0 | 0 | -8200 | 1640 | -640 | 8400 | 1080 | -1000 to 8840 | yes | -10480 to 8840 | yes | `LINES=0` |
| 1 | 12200 | -15120 | -13120 | -680 | 8400 | 1040 | 13800 to 15800 | **no, by 1600** | 4360 to 15800 | yes | `LINES=1` |
| 3 | 36640 | -41400 | -36000 | -680 | 8400 | 1040 | 36680 to 42080 | **no, by 40** | 27240 to 42080 | yes | `LINES=3` |
| 4 | 48880 | -53680 | -48320 | -680 | 8400 | 1040 | 49000 to 54360 | **no, by 120** | 39560 to 54360 | yes | `LINES=4` |
| 5 (the committed log) | 61080 | -65920 | -60480 | -640 | 8400 | 1040 | 61120 to 66560 | **no, by 40** | 51680 to 66560 | yes | none |
| 5 | 61080 | -65920 | -60520 | 80 | 8400 | 1040 | 60440 to 65840 | yes | 51000 to 65840 | yes | `LINES=5`, the app's own repeats (`COARSE`=50, `FINE`=100) |
| 8 | 97760 | -108600 | -97240 | -680 | 8400 | 1040 | 97920 to 109280 | **no, by 160** | 88480 to 109280 | yes | `LINES=8` |
| 12 | 146640 | -157640 | -146280 | -680 | 8400 | 1040 | 146960 to 158320 | **no, by 320** | 137520 to 158320 | yes | `LINES=12` |
| 20 | 244400 | -267400 | -243800 | -760 | 8400 | 1040 | 244560 to 268160 | **no, by 160** | 235120 to 268160 | yes | `LINES=20` |
| -16 (16 lines after the flag) | -195520 | 190520 | 199760 | -280 | 8520 | 1080 | -199480 to -190240 | yes | -209080 to -190240 | yes | `LINES=-16` |

Build options: `LINES` is `CONFIG_EMU_LATCH_DEADLINE_LINES`; `COARSE` and `FINE`
are `CONFIG_LATCH_PROBE_COARSE_REPEATS` and `CONFIG_LATCH_PROBE_FINE_REPEATS`.
Everything else is as in `prj.conf` and `Kconfig`, so **every row has
`CONFIG_EMU_LATCH_PRINT_DELAY=n`**. That option changes the code that runs
between the flag and the callback, and with it the figures. (In the table of
2026-12-31 that this one replaces, the rows 0, 20 and -16 came from builds with
it on.)

The uncorrected window of pass 1 missed once, by 40 ns at 1 line. All these runs
ended `status=ok`. A controller that stops taking addresses gives no figure in
pass 2. Its trials keep their 6 frames all the same: where a pass ran, `f1_last`
is 1725 in pass 1 and 2335 in pass 2, as in the normal run, and the reader
accepts the logs with `status=ok`.

| Controller | The app says | Last line |
|---|---|---|
| never takes an address (`CONFIG_EMU_LATCH_MAX_CHANGES=0`) | `LATCH-ERROR display_write did not return` | `LATCH-DONE status=fail` |
| stops in the last round of pass 1 (`=245`) | 100 trials `never`; pass 2 `none reason=no_offset_all_next` | `LATCH-DONE status=ok` |
| stops in pass 2 (`=301` and `=341`, both with `LINES=-16`) | 72 and 52 trials `never`; pass 2 `none reason=no_offset_all_next` | `LATCH-DONE status=ok` |
| stops after the first trial's restore (`=5`) | all 130 trials `never`, then `LATCH-ERROR the control (o_lines=-656.000) was not next every time, ...` | `LATCH-DONE status=fail` |

### Why the uncorrected window can miss

Two delays move every write towards "earlier" than it was. Both were checked on
2027-01-01 with a copy of the app (not committed, deadline 5, from before the
frames between the trials were added) that also printed the simulation's own
times:

- **`irq_latency_ns` reads low.** The app compares the callback with a polling
  loop that sees the flag late too: 960 to 2560 ns late, median 1720. The
  callback came 1440 ns after the flag, so the app printed -240: a latency below
  zero, which cannot be true.
- **`w_ns` is read before the store**, which landed 480 to 520 ns later. The app
  prints `store_ns_max`, 1040 ns, as a bound for this.

Reading the counter for `poll_gap_ns_max` makes the polling loop longer. Here it
goes through the counter shim, which costs far more than a register read, so
`irq_latency_ns` is lower than in the table of 2026-12-31 (40 to 720 ns) and the
uncorrected window missed in more rows.

### How much the widened window proves here

**The poll bound is loose in this emulator.** In the instrumented copy nearly
all polls were 1 to 2 us apart; about four per frame were longer, up to 8.5 us.
That fits the simulation's own timer interrupts (inferred), and one of them
always comes just before the flag. The bound is therefore several times the
delay that it covers, and the widened window is 11 to 33 us wide. The largest
miss, 1600 ns, is also below the delays seen in that copy (up to 2560 ns for the
poll and 520 ns for the store), so the two causes are large enough without the
looseness. How large these delays are on the board is not measured.

With `CONFIG_EMU_LATCH_PRINT_DELAY=y` the simulation prints the true delay from
the flag to just before the callback: 1200 to 1560 ns for the deadlines 0, 5 and
20, and 1040 to 1320 ns for -16. Those builds printed `irq_latency_ns` of 0 to
240. (Run again with the current source: the same figures.)

## With faults in the simulation, 2027-01-01

**One of the 18 runs in the table prints a wrong figure, with `status=ok` and
without a warning: the deadline that repeats every 61 frames.** That is the one
short period that pass 2 cannot see
([`rt1170_latch_probe`](../rt1170_latch_probe/README.md), "Which frames a trial
meets"); the row is there to show it. The other 17 are right or refused. The
faults are simulated; whether a real eLCDIF shows any of them is not known.

Two faults of the app that an earlier version of this section found are fixed:

- **A deadline that alternates between two values** was seen as one fixed
  deadline, and `g` could be 15360 ns too short: every trial took 6 frames, so
  all trials of a pass met the same one of the two. Now some trials start a
  frame later, every offset meets both, and the app reports `depends=1`.
- **An offset whose trials are all `mixed`** was taken for the first offset that
  was not in time, and the window missed the deadline by 14400 ns. Now the next
  offset without a `mixed` trial is taken.

*Right* means: `g` is not shorter than the longest known deadline, and the
widened window contains the whole known range. Times are in ns before the
frame-done flag. The base deadline is 5 lines, 61080 ns, except in the rows with
`LINES=20`. A fine-pass step is 0.5 lines, 6100 ns, except where noted.

| Fault | Options | Known deadline | Classes of all trials | `LATCH-RESULT pass=2` | `g` | Uncorrected window | Widened window | Verdict |
|---|---|---|---|---|---|---|---|---|
| Variation below a fine step, 5 values | `VARY_NS=3000` | 61080 to 64080 | 90 next, 130 later | -65920, -60440 | 66160 | 60680 to 66160 | 51120 to 66160 | **right** |
| Variation above a fine step, 5 values | `VARY_NS=20000`, `VARY_PERIOD=5` | 61080 to 81080 | 73 next, 147 later | -84320, -60440 | 84640 | 60760 to 84640 | 51200 to 84640 | **right** |
| Larger still, 5 values (fine step 1.5 lines) | `VARY_NS=60000` | 61080 to 121080 | 88 next, 132 later | -139000, -48200 | 139240 | 48440 to 139240 | 38880 to 139240 | **right** |
| Variation above a fine step, alternating | `VARY_NS=20000`, `VARY_PERIOD=2` | 61080 or 81080 | 75 next, 145 later | -84080, -60440 | 84240 | 60600 to 84240 | 51080 to 84240 | **right**; 3 offsets with `depends=1` |
| The same with the app's own repeats | and `COARSE`=50, `FINE`=100 | 61080 or 81080 | 750 next, 1450 later | -84080, -60520 | 84320 | 60760 to 84320 | 51240 to 84320 | **right**; 3 offsets with `depends=1` |
| The same, downwards (fine step 0.75 lines) | `VARY_NS=-20000`, `VARY_PERIOD=2` | 41080 or 61080 | 82 next, 138 later | -68600, -42320 | 68880 | 42600 to 68880 | 33080 to 68880 | **right**; 1 offset of pass 1 and 2 of pass 2 with `depends=1` |
| Variation below a fine step, alternating | `VARY_NS=3000`, `VARY_PERIOD=2` | 61080 or 64080 | 86 next, 134 later | -71960, -60440 | 72240 | 60720 to 72240 | 51200 to 72240 | **right**; 1 offset with `depends=1` |
| A period longer than the 10 repeats | `VARY_NS=20000`, `VARY_PERIOD=25` | 61080 to 81080 | 73 next, 147 later | -84080, -60440 | 84400 | 60760 to 84400 | 50680 to 84400 | **right**, but an offset met only 10 of the 25 values |
| **The period of a round of pass 2** | `VARY_NS=20000`, `VARY_PERIOD=61` | 61080 to 81080 | 70 next, 150 later | -77720, -72680 | 78240 | 73200 to 78240 | 63120 to 78240 | **wrong**: `g` 2840 too short, and no offset is split |
| Underflow in every 7th frame | `UNDERFLOW_EVERY=7` | 61080 | 90 next, 130 later | -65440, -60560 | 65720 | 60840 to 65720 | 51120 to 65720 | **right**; the app counts 335 of 351 |
| Underflow in every frame | `UNDERFLOW_EVERY=1` | 61080 | 90 next, 130 later | -66080, -60600 | 66240 | 60760 to 66240 | 51080 to 66240 | **right**; the app counts 2339 of 2456 |
| Partial frames from the start | `PARTIAL_EVERY=100` | 61080 | no trial ran | none | none | none | none | **refused** by the app and the reader |
| One partial frame, in a control trial | `PARTIAL_EVERY=100000`, `FAULT_FROM=1198` | 61080 | 29 next, 100 later, 1 mixed | none | none | none | none | **refused** by the app and the reader |
| Partial frames here and there in pass 1 | `PARTIAL_EVERY=97`, `FAULT_FROM=1041` | 61080 | 28 next, 99 later, 3 mixed | none (pass 1: `not_monotonic`) | none | none | none | **refused**: `status=ok`, but no figure |
| One partial frame, at the last offset in time | `PARTIAL_EVERY=100000`, `FAULT_FROM=1884` | 61080 | 89 next, 130 later, 1 mixed | -71880, -60440 | 72200 | 60760 to 72200 | 51240 to 72200 | **right**, one step wider |
| Every trial of the last offset in time `mixed` (fine step 2 lines) | `LINES=20`, `PARTIAL_EVERY=61`, `FAULT_FROM=1884` | 244400 | 70 next, 140 later, 10 mixed | -291960, -243800 | 292240 | 244080 to 292240 | 234560 to 292240 | **right**, one step wider |
| Every trial of the first offset not in time `mixed` | `LINES=20`, `PARTIAL_EVERY=61`, `FAULT_FROM=1891` | 244400 | 80 next, 130 later, 10 mixed | -267400, -219320 | 267680 | 219600 to 267680 | 210080 to 267680 | **right**, one step wider |
| Partial frames in six offsets of pass 2 | `LINES=20`, `PARTIAL_EVERY=54`, `FAULT_FROM=1884` | 244400 | 74 next, 140 later, 6 mixed | none (`no_offset_all_next`) | none | none | none | **refused**: `status=ok`, but no figure |

The options are `CONFIG_EMU_LATCH_...`, with `LINES`, `COARSE` and `FINE` as
above. The two numbers under `LATCH-RESULT` are `last_all_next_w_ns` and
`first_no_next_w_ns`. In the row with `VARY_NS=-20000` the uncorrected window
misses 41080 by 1520, for the reasons above. `FAULT_FROM` is counted from the
start of the simulation; in these builds it is 118 more than the app's own frame
number (`f1_first` in `LATCH-SEQ`).

No run had a `bad` trial, and **these faults cannot cause one**: the app sets
`bad` only when a frame-done callback is missing or more than a line late
(`run_trial()` in the source). A CRC does not enter into it, and an underflow
a quarter of a frame before the flag does not delay the callback by a line.

### The lines that show it

Variation below and above a fine step: the offsets inside the range
are `next` only some of the time, and the app leaves them out at both ends.

```
VARY_NS=3000 VARY_PERIOD=2
LATCH-OFFSET pass=2 o_lines=-5.500 n=10 next=6 later=4 never=0 mixed=0 bad=0 ...
LATCH-RESULT pass=2 last_all_next_w_ns=-71960 first_no_next_w_ns=-60440 monotonic=1
VARY_NS=20000 VARY_PERIOD=5
LATCH-OFFSET pass=2 o_lines=-6.500 n=10 next=7 later=3 never=0 mixed=0 bad=0 ...
LATCH-OFFSET pass=2 o_lines=-6.000 n=10 next=4 later=6 never=0 mixed=0 bad=0 ...
LATCH-OFFSET pass=2 o_lines=-5.500 n=10 next=2 later=8 never=0 mixed=0 bad=0 ...
LATCH-PARITY pass=2 dependent_offsets=0
LATCH-RESULT pass=2 last_all_next_w_ns=-84320 first_no_next_w_ns=-60440 monotonic=1
```

Alternating deadline: the offsets between the two values are `next` in every
second frame, and the app says so.

```
EMU-VARY period_frames=2 ns_before_frame_done=61080 to 81080
LATCH-SEQ pass=2 seed=1 trial_frames=6 extra=011101111 round_frames=61 f1_first=1731 f1_last=2335
LATCH-OFFSET pass=2 o_lines=-7.000 n=10 next=10 later=0 never=0 mixed=0 bad=0 ...
LATCH-OFFSET pass=2 o_lines=-6.500 n=10 next=5 later=5 never=0 mixed=0 bad=0 ...
LATCH-OFFSET pass=2 o_lines=-5.500 n=10 next=5 later=5 never=0 mixed=0 bad=0 ...
LATCH-OFFSET pass=2 o_lines=-5.000 n=10 next=0 later=10 never=0 mixed=0 bad=0 ...
LATCH-PARITY pass=2 o_lines=-6.500 even_next=5 even_later=0 ... odd_next=0 odd_later=5 ... depends=1
LATCH-PARITY pass=2 dependent_offsets=3
LATCH-RESULT pass=2 last_all_next_w_ns=-84080 first_no_next_w_ns=-60440 monotonic=1
LATCH-DONE status=ok
```

A period of 61 frames, the length of a round of pass 2: each offset meets one
value only, so no offset is split. Pass 1, with 163 frames, does not show it
either, because no coarse offset lies in the range.

```
EMU-VARY period_frames=61 ns_before_frame_done=61080 to 81080
LATCH-PARITY pass=2 dependent_offsets=0
LATCH-RESULT pass=2 last_all_next_w_ns=-77720 first_no_next_w_ns=-72680 monotonic=1
LATCH-DONE status=ok
```

Underflows: counted, and without effect on the trials. The app and the reader
print the count and no warning. The count is lower than the number raised;
probably flags merge while the app has its interrupt off or no callback yet.

```
LATCH-INFO underflow_events=335 store_ns_max=1040
LATCH-DONE status=ok
EMU-FAULTS frames=2456 underflows=351 partial_frames=0
```

Partial frames, refused:

```
PARTIAL_EVERY=100
LATCH-CAL crc_a=0xfca38f85 crc_b=0x9b4ab975 crc_stable=0 readback_ok=1
LATCH-ERROR the frame CRC does not tell the two buffers apart
LATCH-DONE status=fail
PARTIAL_EVERY=100000 FAULT_FROM=1198
LATCH-OFFSET pass=1 o_lines=-656.000 n=5 next=4 later=0 never=0 mixed=1 bad=0 ...
LATCH-ERROR the control (o_lines=-656.000) was not next every time, so the classes cannot be trusted; no result
LATCH-DONE status=fail
PARTIAL_EVERY=97 FAULT_FROM=1041
LATCH-OFFSET pass=1 o_lines=-256.000 n=5 next=4 later=0 never=0 mixed=1 bad=0 ...
LATCH-RESULT pass=1 none reason=not_monotonic monotonic=0
LATCH-DONE status=ok
```

Partial frames at the offsets next to the deadline. In the first two runs the
writes were all taken in time (`cur_f1_b=10`); only the picture of a later frame
was broken. A fault that hits one offset in every repeat needs a period of 61
frames in pass 2. Each time the window gets one step wider and contains the
deadline.

```
PARTIAL_EVERY=100000 FAULT_FROM=1884
LATCH-OFFSET pass=2 o_lines=-5.500 n=10 next=9 later=0 never=0 mixed=1 bad=0 ...
LATCH-RESULT pass=2 last_all_next_w_ns=-71880 first_no_next_w_ns=-60440 monotonic=1
LINES=20 PARTIAL_EVERY=61 FAULT_FROM=1884
LATCH-OFFSET pass=2 o_lines=-22.000 n=10 next=0 later=0 never=0 mixed=10 bad=0 disagree=10 cur_f1_b=10 w_ns_min=-268040 w_ns_max=-267440
LATCH-RESULT pass=2 last_all_next_w_ns=-291960 first_no_next_w_ns=-243800 monotonic=1
LINES=20 PARTIAL_EVERY=61 FAULT_FROM=1891
LATCH-OFFSET pass=2 o_lines=-20.000 n=10 next=0 later=0 never=0 mixed=10 bad=0 disagree=0 cur_f1_b=0 w_ns_min=-243840 w_ns_max=-243200
LATCH-RESULT pass=2 last_all_next_w_ns=-267400 first_no_next_w_ns=-219320 monotonic=1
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
