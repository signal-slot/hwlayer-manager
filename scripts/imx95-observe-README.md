# imx95-observe.sh

Read-only snapshot of an i.MX95 board (the Verdin iMX95 of the M2 work). POSIX
`sh`, runs ON the board and prints one text report to stdout. It changes
nothing: no file is written, no service is touched, no device node is opened.
The script takes no command-line arguments and has no options; it is
configured only by the environment variables below. Its exit status is that of
the last stage of its output filter (`sed` or `cat`), normally 0, not a verdict
on the board. It defines no exit codes of its own.

    ssh <board> OBSERVE_REDACT='<ssh-address> <ssh-user>' sh -s < scripts/imx95-observe.sh > snapshot.txt

The script is mode 755 with a `#!/bin/sh` shebang. Run from a checkout as
`sh scripts/imx95-observe.sh` or `./scripts/imx95-observe.sh`.

`<board>` is a placeholder for whatever ssh login the board's lease gives you;
do not put a real address, host name, user or serial path in a file or commit.
Dated snapshots go under `docs/imx95-zephyr/` (see
[docs/imx95-zephyr/README.md](../docs/imx95-zephyr/README.md)), named
`observed-<UTC date>.txt`; the date is the board's `date -u`, which the report
prints itself.

## What the report contains

The first line is `# imx95-observe: read-only snapshot`; sections start with
`### `.

| section | source | what is kept |
|---|---|---|
| `date`, `uname -r` | `date -u`, `uname -r` | UTC time and kernel release |
| `remoteproc` | `/sys/class/remoteproc/*` | per device: `name`, `state`, `firmware`; `none` if there is no device |
| `device tree` | `/proc/device-tree` | nodes whose path or `compatible` matches `display`, `dpu`, `ldb`, `lvds`, `dsi`, `remoteproc`, `imx_rproc`, `reserved-memory` or `scmi`; each with `compatible`, `status` and `reg` (hex, 32-bit cells) |
| `dmesg (SM/SCMI/rproc/DPU)` | `dmesg` | lines matching `sm` (as a word), `scmi`, `rproc` or `dpu` |
| `debugfs clk/clk_summary` | `/sys/kernel/debug/clk` | lines matching `disp`, `dpu`, `ldb`, `lvds`, `dsi` or `pix` |
| `debugfs pm_genpd/pm_genpd_summary` | `/sys/kernel/debug/pm_genpd` | same filter |

Anything that cannot be read (no permission for `dmesg` or debugfs, debugfs not
mounted, no device tree) is reported as `not readable`; the script carries on.
Run it as a user that can read these if you need them.

## Redaction

Before anything is printed the report goes through two filters.

1. A pattern filter replaces IPv4 addresses, IPv6 addresses, MAC addresses
   (`:` and `-` separated) and `serial number: …` style values (also
   `serial no`, `serial=`) with `<redacted>`.
2. A literal filter replaces, with `<redacted>`:
   - the host name (`/proc/sys/kernel/hostname`, else `uname -n`), `uname -n`,
     the first line of `/etc/hostname`, and the short host name (up to the
     first `.`);
   - the board serial number (`/proc/device-tree/serial-number`);
   - every value listed in `OBSERVE_REDACT`.

Matching in the literal filter is **case-sensitive**, and the values are taken
as plain text, not as patterns. Values shorter than 3 characters are ignored.

This is a filter, not a guarantee: read the snapshot before committing it.

## Environment variables

| variable | default | meaning |
|---|---|---|
| `OBSERVE_REDACT` | empty | Extra values to redact, separated by spaces (a value cannot contain a space). Format: `OBSERVE_REDACT='value1 value2 ...'`, for example the ssh address and the ssh user. Case-sensitive, at least 3 characters each. The script hard-codes none. |
| `OBSERVE_TEST_HOOKS` | unset | **Test only.** When it is exactly `1`, `DMESG_CMD` is honoured; otherwise `dmesg` is always run. Never set it on a board: it lets the environment choose the command the script executes. |
| `PROC_ROOT` | `/proc` | Root of the proc tree; for the host test's fake tree. |
| `SYSFS_ROOT` | `/sys` | Root of the sysfs tree (debugfs is read below it, under `kernel/debug`); for the host test. |
| `DMESG_CMD` | `dmesg` | Command that prints the kernel log; used only with `OBSERVE_TEST_HOOKS=1`. |

**Callers that run the script over ssh must set `OBSERVE_REDACT`.** The script
runs on the board and cannot know the address or user you connected with, so
the pattern filter alone may leave a user name or other name in the output.
Put the values on the remote command line as in the example at the top
(`ssh <board> OBSERVE_REDACT='...' sh -s`), because ssh does not pass local
environment variables to the board by default.

## Summary table

Pipe a snapshot through the summariser for a short Markdown ownership table:

    python3 -I scripts/imx95-observe-summary.py snapshot.txt
    ssh <board> sh -s < scripts/imx95-observe.sh | python3 -I scripts/imx95-observe-summary.py

It exits 1 when the input does not start with the `# imx95-observe` line. What
the snapshot shows is **observed** on the date it prints; the summary adds no
new evidence.

## Test

    bash scripts/imx95-observe.test.sh

The test runs the script on a fake `/proc` and `/sys` tree under `$TMPDIR`; the
script reads its roots from `PROC_ROOT`, `SYSFS_ROOT` and `DMESG_CMD` for that
purpose (`DMESG_CMD` only together with `OBSERVE_TEST_HOOKS=1`; see above). It checks
that the sections above appear, that unrelated nodes and lines are left out,
that the fake address, MAC, host name and serial number are redacted, that
unreadable sources are reported, and that the script writes no file. The fake
values are synthetic, not board data. The test does not touch a board.

## Board rules

Keep the session short; the board may be in use by another run. Never stop
Weston or change a setting. See [docs/imx95-board.md](../docs/imx95-board.md)
and [docs/imx95-m7-runbook.md](../docs/imx95-m7-runbook.md) for the rules and
for how a board item combines this script with the M7 helper scripts.
