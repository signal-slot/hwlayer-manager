# imx95-m7-uart-capture.sh

Captures a serial console (for example the i.MX95 M7 console) for a fixed
time and writes it to a file. It never chooses a device: DEVICE is always an
argument, taken from the serial-console lease or the environment.

    imx95-m7-uart-capture.sh [--seconds N] [--baud B] DEVICE OUTFILE

- `--seconds N`: capture time; default 10, or `$UART_CAPTURE_SECONDS`.
- `--baud B`: default 115200.
- A character device is set with `stty -F DEVICE B raw -echo`; a regular file
  (used by the host test) is read as is.
- OUTFILE starts with `# capture start <UTC ISO date> seconds=N` and ends with
  `# capture end lines=<count>`.

## Exit codes

| code | meaning |
|------|---------|
| 0 | captured (also when the capture is empty) |
| 1 | DEVICE cannot be read, or OUTFILE cannot be written |
| 2 | usage error |

## Example

    sh scripts/imx95-m7-uart-capture.sh --seconds 20 "$UART_DEVICE" /tmp/m7-console.txt

## Test

    sh scripts/imx95-m7-uart-capture.test.sh

Host only, with the fixture in `scripts/testdata/imx95-m7-uart-capture/`.
Not wired into `scripts/check-all.sh`. Not a hardware result.
