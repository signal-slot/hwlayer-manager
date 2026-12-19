# redact-session-logs

Cleans text logs collected on a board session (remoteproc trace dumps, dmesg,
ssh command output) before they are committed, so that
`check-no-board-secrets.sh` and `check-no-farm-ids.sh` find nothing in them.
POSIX `sh` plus `sed`; it needs no bash, awk or python and is written for
busybox.

```
sh scripts/redact-session-logs.sh [--out DIR] [--host NAME]... [--user NAME]... [PATH...]
```

- `PATH`: a file, or a directory searched recursively. With no `PATH` the
  script filters stdin to stdout.
- Without `--out` the files are rewritten in place. With `--out DIR` the
  inputs stay as they are; a directory keeps its layout under `DIR`, a file
  lands under its base name.
- `--host NAME` (repeatable) and the environment variable `REDACT_HOSTS`
  (blank or comma separated) name host names to redact. A name matches as a
  whole word (`NAME.lan` becomes `<host>.lan`, `xNAMEy` is left alone) and is
  case sensitive.
- `--user NAME` (repeatable) names user names to redact. A name matches as a
  whole word, also inside `/home/NAME` and `/run/user/NAME` paths given by
  name (`/home/NAME/.config` becomes `/home/<user>/.config`, `NAME7` and
  `xNAMEx` are left alone), and is case sensitive. As the login of a
  `user@host` target the name goes with the target, which stays a whole
  `<host>`.
- Options go before the paths.
- Exit status: 0 done, 2 usage error or missing path, 3 a binary file was
  skipped (it is neither rewritten nor copied; look at it by hand).

## What is replaced

| Placeholder | Replaces |
|---|---|
| `<ip>` | IPv4 dotted quads (also loopback), IPv6 addresses with `::` or eight groups, with a `%zone` suffix |
| `<mac>` | six hex pairs joined by `:` or by `-` (a time range such as `19:44:22-19:45:12` is not one) |
| `<host>` | ssh-style targets: a user name, an at sign and a host name or address (the user goes with it), Toradex default host names that embed a board serial (`verdin-<soc>-<8 digits>` and the other families), every `--host`/`REDACT_HOSTS` name |
| `<user>` | every `--user` name, as a whole word — including inside `/home/NAME` and `/run/user/NAME` path segments |
| `<uart>` | every path under the device directory whose name starts with tty (USB, ACM, S, ...), the serial by-id and by-path links, and the bare kernel names (S, USB, ACM, AMA, O, MXC, SAC or TCU plus digits, after `tty`) as dmesg prints them. The rpmsg tty node is not a UART but is replaced too, since the rule is the prefix |
| `<serial>` | the value after `serial`, `Serial Number`, `serial_no`, `serial#` (8 or more digits), a 12 or more digit hex value after the keyword (`/proc/cpuinfo` style), and a line that is only 8 to 12 digits (the output of `cat /proc/device-tree/serial-number`) |
| `<secret>` | the value after `password=`, `passwd=`, `token=`, `secret=`, `api_key=` |
| `<private-key>` | a whole line holding `-----BEGIN ... PRIVATE KEY` |

A line without such a token is copied byte for byte, so the `SCENE` and
`RESULT` lines of the board test stay identical unless one of them carries an
address, host name or the like.

## Kept on purpose

The patterns follow what the two scanners treat as false positives, so these
survive: `@` followed only by hex digits (device-tree unit addresses such as
`gpio@600000`, pins such as `repo@af1e3702`), `WxH@Hz` mode strings
(`1920x1080@60`), `getty@`, `serial-getty@` and `modprobe@` instance names,
and driver names such as `serial8250`. On a line that mentions `ssh`, `scp`,
`sftp` or `rsync` the hex-only rule does not apply (an ssh target such as a
hex-looking host name is redacted), as in `check-no-board-secrets.sh`.

## Limits

- Only what is listed above. A name nobody told the script about (a host name
  that is not Toradex-style and not passed with `--host`, or a user name not
  passed with `--user`) is not found; run the two scanners afterwards, as the
  self-test does.
- A line that is just a run of 8 to 12 digits is taken for a serial number.
- `token=` values are redacted wherever they appear, trace lines included,
  because the scanners flag them wherever they appear.
- The result is not reversible and there is no mapping file.
- Binary dumps (a raw `trace0` image) are skipped; extract the text first
  (`am62p-trace-extract.py`) and redact the extract.

## Self-test

`sh scripts/redact-session-logs.test.sh` builds its fixtures under `$TMPDIR`
from documentation addresses (RFC 5737, RFC 3849-style IPv6) and invented
names, assembled from pieces so the test file itself passes both scanners. It
checks every placeholder, that clean `SCENE`/`RESULT` lines stay
byte-identical, `--out` / in place / stdin, `--host` and `REDACT_HOSTS`,
`--user` (journal line, `/home` and `/run/user` paths, look-alikes left
alone), idempotence, and the binary and error exits; finally it commits the
redacted output into a scratch git repository and runs both scanners on it
(they pass), and the raw fixture (they must fail).
