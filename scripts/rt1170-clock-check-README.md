# rt1170-clock-check.py

Compares the time an RT1170 app reports between its two uptime lines with the
time the host saw between them, to find a core clock that is read as one value
and is really another. The cycle counts of such a run stay right; every ns
figure is off by the ratio.

```
python3 -I scripts/board-console-capture.py --device SERIAL_DEVICE --out blend-bench.log \
    --times blend-bench.times --done BENCH-DONE --timeout 600
python3 -I scripts/rt1170-clock-check.py blend-bench.log blend-bench.times
    [--latency SECONDS] [--max-resolution PERCENT]
```

Python 3, standard library only. It reads two files and opens no device. See
[`board-console-capture.py`](board-console-capture-README.md) for the times
file, which must be of the same capture as the log.

## Apps

| App | Uptime lines | Clock of the ns figures |
|---|---|---|
| blend-bench, tcm-bench | `BENCH-INFO at=header`, `at=end` | `CLOCK ns_from=… hz=` |
| engine-bench | `ENGINE-INFO at=header`, `at=end` | the same |
| producer-bench | `PRODUCER-INFO at=header`, `at=end` | the same |
| frame-bench | `FRAME-INFO at=header`, `at=end` | the same |
| latch-probe | `LATCH-INFO at=start`, `at=end` | `LATCH-INFO core_hz=` |
| lcdifv2-latch-probe | `LCDIFV2-INFO at=start`, `at=end` | `LCDIFV2-PROBE v1 … core_hz=` |

blend-check, mem-bench, sync-bench and vsync-probe print no such pair.

## What is compared

- **Board interval:** the difference of the two `uptime_ms`. The uptime is
  Zephyr's `k_uptime_get()`, driven by SysTick on the processor clock, and
  turned into time with the build-time constant
  `sys_clock_hw_cycles_per_sec` (996000000), not with the clock the app reads
  at run time (read from source,
  [`cortex-m7-dwt-timing-source.md`](../docs/cortex-m7-dwt-timing-source.md)).
- **Host interval:** the difference of the two lines' arrival times.
- **Ratio:** board / host. `system timer clock seen by the host` is the
  build-time constant times this ratio.
- **Expected ratio:** the clock of the ns figures over the build-time constant.
  It is 1 when the app reads 996 MHz. If the app reads another clock, its ns
  figures use that one and the uptime still converts with 996 MHz, so this is
  the ratio a right reading gives. lcdifv2-latch-probe does not print the
  constant; 996000000 is assumed for it.

## The limit

The smallest error the interval resolves is

```
(latency + 0.001 s) / (host interval - latency)
```

`--latency` (default 0.1 s) is an **assumption, not a measurement**: the
largest difference between the delays of the two lines through the board's
UART, the debug probe's USB, USB/IP if the adapter is on the network, and the
host's scheduling. It also has to cover the difference in the two lines' length
(engine-bench and frame-bench print a longer end line: about 4 ms more at
115200 baud). The 0.001 s is the two uptimes rounded down to whole ms.

A run agrees only if the limit is `--max-resolution` (default 1 %) or finer;
with the defaults that takes a host interval of about 10.2 s. A difference
larger than the limit is reported as a disagreement even from a shorter run.

## Exit codes

| code | meaning |
|------|---------|
| 0 | the difference is within the limit, and the limit is fine enough |
| 1 | the difference is larger than the limit |
| 2 | too short to tell; an uptime or clock line is missing or repeated; a reboot between the lines; the times file is not of this log; unreadable file or usage error |

## What it proves and what it does not

Exit 0 shows that, **on average over the interval**, the clock that drives
SysTick is the clock the ns figures were computed with, to within the printed
limit and under the latency assumption.

It does **not** show:

- **that the DWT cycle counter counts that clock.** The ratio never reads
  `CYCCNT`. That SysTick and `CYCCNT` both count the processor clock is read
  from source and inferred, not shown by this check. The apps' own comparison
  of samples with the uptime allows 2 ms either way, so it is no finer test for
  short samples;
- a clock error smaller than the limit;
- that the clock was constant: a change that lasted part of the run is averaged,
  and one outside the two lines is not seen;
- anything about single cycle counts or ns figures, or about bus, memory or
  display clocks.

A disagreement does not by itself say the clock is wrong. A wrong `--latency`
assumption (a stalled USB/IP link, a loaded host) gives one too, and so would
an uptime that lost ticks, for example with interrupts masked longer than
SysTick's 24-bit period, about 17 ms at 996 MHz (inferred). Repeat the run
before concluding.

## Test

```
sh scripts/rt1170-clock-check.test.sh
```

Every log line and time is generated. No board or serial device is used and
nothing here is a hardware result.
