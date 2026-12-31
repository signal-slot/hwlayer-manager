# board-console-capture.py

Captures a board's serial console into a file, from before the reset up to and
including a done line such as `BENCH-DONE status=ok`, then stops. It does not
flash, reset or power a board, and it does not parse the log.

[`imx95-m7-uart-capture.sh`](imx95-m7-uart-capture-README.md) is the tool for a
capture of a fixed time: it has no done line and adds its own header and
trailer lines to the file.

```
python3 -I scripts/board-console-capture.py --out FILE --done PREFIX
    [--device DEVICE] [--baud B] [--timeout SECONDS] [--times FILE] [--force]
```

Python 3 on Linux, standard library only (`termios`); no pyserial.

| Option | Meaning |
|---|---|
| `--device DEVICE` | serial device; default `$UART_DEVICE` |
| `--baud B` | default 115200; 8 data bits, no parity, 1 stop bit, no flow control |
| `--out FILE` | the received bytes, unchanged |
| `--done PREFIX` | first word of the done line |
| `--timeout SECONDS` | total wait from the ready message; default 300 |
| `--times FILE` | also write each line's arrival time, see below |
| `--force` | overwrite an existing `FILE` (of `--out` or `--times`); without it the file is refused and left as it is |

## Use

Start it, wait for `ready: reset the board now` on stderr, then reset the
board. Bytes that were already waiting in the port are discarded before that
message, so an earlier run's done line does not end the capture.

The done line is a line, ended by a newline, that holds `PREFIX` followed by a
space or the line end. Text before `PREFIX` on the line (a Zephyr log prefix,
line noise) is allowed. The file ends with that line; later bytes are not
written.

The script never prints the device path, neither to stderr nor to the file
(the file holds only what the board sent). Keep the path out of the command
lines you copy to a page.

## Arrival times (`--times`)

One text line per newline received, `<seconds> <line number>`:

```
12.345678 7
```

The seconds are the host's monotonic clock since the ready message, taken when
the read that held the line's newline returned; the number counts the log's
lines from 1. Lines that came in one read share a time. A last line without a
newline has no entry. The log is the same bytes with and without the option.

The time is when the host's script got the bytes, so it includes the delays of
the serial line, the USB (or USB/IP) adapter and the host's scheduling.
[`rt1170-clock-check.py`](rt1170-clock-check-README.md) reads this file.

## Exit codes

| code | meaning |
|------|---------|
| 0 | done line with `status=ok` |
| 1 | done line with any other status, or with none |
| 2 | timeout, lost port or interrupt (what was received is kept); or a usage or setup error, such as an existing `FILE` (nothing is written) |

## Examples

Replace `SERIAL_DEVICE` with the board's console device.

For [`rt1170_blend_bench`](../tests/board/rt1170_blend_bench/README.md):

```
python3 -I scripts/board-console-capture.py --device SERIAL_DEVICE --out blend-bench.log --done BENCH-DONE --timeout 600
```

For [`rt1170_blend_check`](../tests/board/rt1170_blend_check/README.md):

```
python3 -I scripts/board-console-capture.py --device SERIAL_DEVICE --out blend-check.log --done CHECK-DONE
```

For [`rt1170_mem_bench`](../tests/board/rt1170_mem_bench/README.md):

```
python3 -I scripts/board-console-capture.py --device SERIAL_DEVICE --out mem-bench.log --done MEM-DONE
```

The timeouts are upper bounds chosen here, not measured run times.

## Test

```
sh scripts/board-console-capture.test.sh
```

A pseudo-terminal stands in for the board; every byte is made up. No serial
device is used and nothing here is a hardware result.
