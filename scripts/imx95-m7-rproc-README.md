# imx95-m7-rproc.sh

Board-side helper that loads an ELF onto the i.MX95 Cortex-M7 through Linux
remoteproc, lets it run, stops it, and puts back every setting it changed.
POSIX `sh`, no packages; it needs only the shell, `cat`, `cp`, `mktemp`,
`sed`, `dmesg` and `systemctl`. It runs on the board as root. How a board item
uses it is in [`docs/imx95-m7-runbook.md`](../docs/imx95-m7-runbook.md). This
README is not a board result: the host test uses a fake sysfs tree.

## Invocation

The script has a `#!/bin/sh` shebang and is mode 644 in git, so run it through
the shell: `sh scripts/imx95-m7-rproc.sh ...` (the examples below do).

## Board rules it follows

From [`docs/imx95-board.md`](../docs/imx95-board.md):

- Write only under `/tmp`. The ELF, the work directory and the state
  directory must be under `/tmp` (no `..`). The only other files it writes are
  the remoteproc `firmware` and `state` files and the `firmware_class` `path`
  parameter in sysfs.
- No `fw_setenv` or `saveenv`: it never touches the U-Boot environment.
- Never `mmcblk0boot0` or `mmcblk0boot1`: it never opens a block device.
- Weston must be active afterwards if it was active before; see
  [Weston restore](#weston-restore).

### Refusal of forbidden targets

Every path-like argument is checked before anything is changed: the ELF, the
remoteproc selector and the `--log` file (one-call form); the image and the
state directory (`start`); the state directory (`stop`). If it contains
`fw_setenv`, `saveenv`, `mmcblk0boot` or `update_uboot` anywhere in the
string, the script prints `refused: '<arg>' names a forbidden target (board
rules)` and exits 2. A path outside `/tmp` (or containing `..`) is refused
with exit 2 as well; the ELF and the state directory must lie under the
allowed root (`RPROC_FW_ROOT`, default `/tmp`).

## Usage

One call, selecting the core by index or by name:

    sh scripts/imx95-m7-rproc.sh [--force-stop] [--timeout SECS] [--run-secs SECS] \
        [--log FILE] ELF REMOTEPROC

`ELF` is a regular file under `/tmp`. `REMOTEPROC` is an index (`3`) or the
contents of the remoteproc `name` file. One call does everything: record,
load, start, wait for `running`, sleep `--run-secs`, print the `dmesg` lines
added since the start (`dmesg: ...`) and the captured log (`log: ...`), then
stop and restore. `--timeout` and `--run-secs` must be non-negative integers.
`--` ends option parsing; any other `-x` is `unknown option` (exit 2). A wrong
number of positional arguments prints the script's header comment and exits 2.

Two steps, for when the core must keep running between calls:

    sh scripts/imx95-m7-rproc.sh start /tmp/<image>.elf
    # ... read the console or rpmsg log, run the measurement ...
    sh scripts/imx95-m7-rproc.sh stop

`start` takes exactly one argument (the image) and finds the M7 itself: the
first remoteproc whose `name` matches a pattern in `M7_NAME_GLOB`. `stop`
takes no arguments.

## Options (one-call form)

| option | meaning |
|---|---|
| `--force-stop` | if the core is not `offline`, record its state and stop it first. Without it the script refuses and changes nothing. |
| `--timeout SECS` | wait for `running` and `offline` (default 10) |
| `--run-secs SECS` | let the core run before collecting (default 3) |
| `--log FILE` | rpmsg tty or log file to `cat` in the background while the core runs; shown as `log:` lines |

## What it changes and how it restores

It first records the remoteproc `state`, its `firmware` name,
`/sys/module/firmware_class/parameters/path` and whether Weston is active.
Then it:

1. (`--force-stop` only) writes `stop` to `state` and waits for `offline`.
2. Points the `firmware_class` search path at the directory of the ELF
   (one-call form), or at a copy of the image in a state directory under
   `/tmp` (`start`).
3. Writes the image file name to `firmware`.
4. Writes `start` to `state` and waits for `running`.

Restore (an `EXIT` trap in the one-call form; the `stop` subcommand
otherwise): write `stop` if the core is not `offline` and wait for it; write
the original `firmware` name and path back and read them again to check; then
the Weston check below. The trap also runs on failure, timeout, `INT`, `TERM`
and `HUP`, and removes the scratch directory. A core that was running before a
`--force-stop` is left `offline`, and the script says so. In the two-step form,
a failed `start` (error, timeout or signal) rolls back through the same stop
logic. The one-call form prints `restored: core=... firmware=...
firmware_class.path=...` and `restored: weston=ok|FAILED`.

### Weston restore

The script never stops Weston, but a load can take it down. After restoring
the other settings it runs `systemctl is-active weston`:

- Weston was active before and is not now: it runs `systemctl start weston`
  and checks again. Prints `weston: was active, now '<state>'; starting it
  again`.
- Weston is active at the end: prints `OK weston-active`.
- One-call form, Weston not active before or after: left alone, not a
  failure.
- `stop`: Weston not active at the end is always `FAIL weston-active`, even
  if it was not active before.

A failed check fails the run (see exit codes).

## State file (`start` and `stop`)

`start` writes `<state dir>/state` (default `/tmp/imx95-m7-rproc`, a symlink
is refused) with these keys, one `key=value` per line:

    rproc=<sysfs path of the M7 remoteproc>
    orig_state=<state before>
    orig_fw=<firmware name before>
    orig_path=<firmware_class path before>
    started=1
    weston_before=<output of systemctl is-active weston before start>

`start` refuses a second run (exit 5) until `stop` has removed the file.
`stop` reads it, prints `OK` or `FAIL` for `core-offline`,
`firmware-restored`, `firmware-class-path-restored` and `weston-active`, and
removes the state directory only if all four are `OK`. State files written
before `weston_before=` existed still work, but then `stop` does not know
whether Weston was active, so it will not start it; it only reports
`weston-active` as `FAIL` if it is not active.

## Exit codes

One-call form: 0 ok and restored; 1 failure (restore still attempted);
2 usage (bad option, non-numeric `--timeout`/`--run-secs`, wrong argument
count, forbidden target, ELF not under `/tmp`, `..` in the path, ELF missing,
unknown remoteproc, missing `firmware_class` path parameter); 3 refused, core
not `offline` and no `--force-stop`; 4 restore failed (a run that would
otherwise exit 0 but could not restore the core, firmware name, path or
Weston). After `INT`, `TERM` or `HUP` the exit is 130, 143 or 129 after
restoring.

`start`: 0 ok; 1 failure (rolled back; includes a signal and a missing
`firmware_class` parameter); 2 usage, forbidden target, image or state
directory outside `/tmp`, image not a file, state directory a symlink; 3 no M7
remoteproc found; 4 core not `offline` (nothing changed); 5 a previous
`start` was not stopped.

`stop`: 0 ok and everything restored; 1 no state file, bad state file
contents, or any `FAIL` line (including Weston not active); 2 forbidden
target or state directory outside `/tmp`.

## Environment

One-call form (test hooks, not for board use): `ROOT` (prefix for `/sys`),
`RPROC_FW_ROOT` (allowed prefix, default `/tmp`), `RPROC_POLL` and
`RPROC_POLLS_PER_SEC` (poll interval and polls per second, defaults 1 and 1),
`DMESG` (default `dmesg`), `SYSTEMCTL` (default `systemctl`).

`start` and `stop`: `SYSFS_ROOT` (default `/sys`, a test hook),
`SYSTEMCTL`, `RPROC_FW_ROOT`, `RPROC_POLL`, `RPROC_POLLS_PER_SEC`,
`M7_NAME_GLOB` (space-separated case patterns matched against each remoteproc
`name`, default `*m7* *M7* *imx-rproc*`), `M7_STATE_DIR` (default
`imx95-m7-rproc` under `RPROC_FW_ROOT`; must stay under it) and `M7_TIMEOUT`
(seconds to wait for a state change, default 10).

## Self-test

    sh scripts/imx95-m7-rproc.test.sh

No board and no root. It builds a fake sysfs tree in a temporary directory and
runs a background loop that turns writes to the fake `state` file into
`running`, `crashed` or `offline`. It checks:

- a normal run by index and by name, with the `dmesg` and log capture;
- a core that crashes on start, and a start that never completes;
- refusal when the core is running, and `--force-stop`;
- rejection of a path outside the allowed root, `..`, a missing ELF and an
  unknown remoteproc, leaving the tree unchanged;
- the `start`/`stop` form: Weston restore and a Weston-down failure, no M7 found, a core already
  running, a double `start`, `stop` without `start`, an image or state
  directory outside the allowed root, and a crash rolled back.

It prints `ok` or `FAIL` per check, then `all passed`, or the number of
failures and exit 1. It generates its fixtures; none are board data.

In notes about runs use placeholders such as `<board>`. Do not put real
addresses, host names, users or serial paths in files or commits
(`scripts/check-no-board-secrets.sh`).
