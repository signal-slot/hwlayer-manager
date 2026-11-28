# i.MX95 M7 board runbook (observe and remoteproc start/stop)

Written 2026-11-28.

**This runbook is not a hardware result.** No step in it has been run on a
board by the item that wrote it. The two scripts were only exercised on the
host against fake trees (`scripts/imx95-observe.test.sh`,
`scripts/imx95-m7-rproc.test.sh`). Nothing here may be quoted as an observed
board fact until a board item has run it and recorded the output in a dated
file as described in "Where the outputs go".

Evidence tags used below: *read from source* means read from the two scripts
in this repository; *inferred* means derived from them without running them.
There are no *observed* statements in this file.

Board rules come from [imx95-board.md](imx95-board.md); this file does not
replace them. The summary that matters here: write only under `/tmp`, install
no packages, no `fw_setenv`/`saveenv`, no `update_uboot`, never write
`mmcblk0boot0` or `mmcblk0boot1`, take every login detail from the lease, stop
any M7 core you started, and put no addresses, host names, users, serial or
UART paths or credentials in files or commits. Weston owns the display: the
procedure below never stops it and never commits on the display. If anything
you do does touch Weston (any step of another item, or a failed check), restore
it before you leave and confirm `systemctl is-active weston` prints `active`;
if you cannot, say so in the report.

In commands, `<board>` stands for the ssh destination from the lease and
`<name>` for the image file name. They are placeholders; never replace them in
a file.

## Corrections (2026-11-28)

The first version of this runbook was audited against the board rules and the
scripts as they are on the tip (commit e80ee0f). Re-derived problems, all fixed
in this file only:

- The rules summary said "never stop Weston", which contradicts
  [imx95-board.md](imx95-board.md) (stopping is allowed with restore and
  confirmation). It now says what this procedure does (never stops it) and what
  to do if Weston was touched. It also lacked `update_uboot`, the rule to stop
  a started M7 core, UART paths and credentials; added.
- Files copied to `/tmp` on the board were never removed, although `/tmp` is
  memory and the board rules say to remove what you copied. A cleanup step and
  a before/after `/tmp` listing were added.
- The log capture step named no tool; `scripts/imx95-m7-log.sh` exists on the
  tip. Its usage, output file rule and exit codes are now described.
- The placeholder `<lease>` for the ssh destination was replaced with
  `<board>`, as in [imx95-board.md](imx95-board.md).
- The rproc script also has a one-shot mode (`ELF REMOTEPROC`, with
  `--force-stop`, `--timeout`, `--run-secs`, `--log`) with different exit codes
  (3 refused, 4 restore failed). The runbook now says to use only `start` and
  `stop`, why, and that `--force-stop` must not be used (it would stop a core
  someone else started).
- The statement of what the scripts write was incomplete: besides the sysfs
  and module parameters they write an image copy and a state file under
  `/tmp/imx95-m7-rproc`. Corrected.
- `scripts/imx95-session.sh` and `scripts/display-guard.sh` were not covered.
  They stop and restore the display; they are not part of this procedure. How
  to recover with them if Weston was touched is below.
- The runbook ended with output-placement notes. It now ends with explicit
  post-run checks: Weston active, remoteproc offline, `firmware_class` path
  restored, nothing written outside `/tmp`.

Nothing here claims that a run happened.

## What the two scripts are

| Script | Role | Writes on the board |
|---|---|---|
| `scripts/imx95-observe.sh` | read-only snapshot: remoteproc, device tree, dmesg, clk and genpd debugfs | nothing (read from source) |
| `scripts/imx95-m7-rproc.sh` | `start IMAGE` / `stop` of the M7 through remoteproc, with restore | the remoteproc `firmware` and `state` files and the `firmware_class` path parameter (all restored by `stop`), plus an image copy and a state file under `/tmp/imx95-m7-rproc` (read from source) |
| `scripts/imx95-m7-log.sh` | `SECS OUTFILE`: capture the rpmsg tty and the remoteproc trace buffer into one file | only `OUTFILE`, which must be under `/tmp` (read from source) |

All three are POSIX `sh`. Context for the M7 load path is in
[imx95-m7-rproc-load.md](imx95-m7-rproc-load.md); the feasibility verdict is in
[imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md). Run the rproc
script only if those documents allow starting the M7 without touching the
rootfs, U-Boot environment or boot partitions.

## 0. Preconditions

- The board item holds the board through its lease. Take the login details
  from the lease; this runbook and your files never contain them. Below,
  `<board>` stands for that ssh destination.
- No other item holds the board for an exclusive capability.
- The M7 ELF was built on the host (see [board-tests.md](board-tests.md)) and
  is a regular file on the host.
- The M7 remoteproc must be `offline`. `start` refuses otherwise and changes
  nothing (exit 4). Do not work around that with `--force-stop`.
- You will leave the board as you found it: the checks at the end of this file
  are part of the procedure, not optional.

## 1. Copy scripts and image to /tmp

Use the lease's ssh/scp access (`scp <file> <board>:/tmp/<file>`), one file at
a time, destination `/tmp` only:

- `scripts/imx95-m7-rproc.sh` to `/tmp/imx95-m7-rproc.sh`
- `scripts/imx95-m7-log.sh` to `/tmp/imx95-m7-log.sh`
- the M7 ELF to `/tmp/<name>.elf`
- optionally `scripts/imx95-observe.sh` to `/tmp/imx95-observe.sh`

Before the run, record what `/tmp` holds and mark the start time, so the last
check can compare:

```sh
ssh <board> 'ls -la /tmp; touch /tmp/imx95-m7-run.marker' > tmp-before.txt
```

Keep `tmp-before.txt` on the host; do not commit it.

The rproc script accepts the image and its state directory only under `/tmp`
(exit 2 otherwise), so do not choose another directory. The observe script
needs no copy: `ssh <board> sh -s < scripts/imx95-observe.sh` also works and
leaves nothing on the board, so prefer the pipe.

## 2. Snapshot before

Run `imx95-observe.sh` on the board and save its stdout **on the host**.

It prints these section headers (read from source): `### date`,
`### uname -r`, `### remoteproc`, `### device tree`,
`### dmesg (SM/SCMI/rproc/DPU)`, and two `### debugfs` sections (clk summary
and genpd summary). A section whose source cannot be read prints
`not readable`; with no remoteproc devices the `### remoteproc` section prints
`none`. The script redacts address-like values, the hostname and the serial
number before printing. Still run the secrets check (below) before committing
anything derived from it.

To summarise a snapshot as a short ownership table (read from source:
[scripts/imx95-observe-summary.py](../scripts/imx95-observe-summary.py)), pipe
it straight through on the host:

```sh
ssh <board> sh -s < scripts/imx95-observe.sh | python3 -I scripts/imx95-observe-summary.py
```

Check in the "before" output that a remoteproc entry for the M7 exists, its
`state:` is `offline`, and note its `firmware:` value.

## 3. Start

Run `ssh <board> sh /tmp/imx95-m7-rproc.sh start /tmp/<name>.elf`.

Use only the `start IMAGE` and `stop` subcommands. The script also has a
one-shot mode (`[--force-stop] [--timeout S] [--run-secs S] [--log FILE] ELF
REMOTEPROC`; exit 0 ok, 1 failure, 2 usage, 3 refused because not offline,
4 restore failed). Its exit codes differ from the ones below and `--force-stop`
would stop a core someone else started, so this runbook does not use it.
`start` never stops or starts Weston.

Lines printed on success (read from source):

- `recorded: rproc=... state=offline firmware=... firmware_class.path=...`
  the original values, also saved to the state file under
  `/tmp/imx95-m7-rproc`;
- `start: running firmware=<name>`;
- a final `state=running firmware=<name> firmware_class.path=...` line.

Failures print `FAIL <check>: ...` on stderr. Exit codes of `start` and `stop`:
0 ok, 1 failure, 2 usage or path outside `/tmp`, 3 no M7 remoteproc found,
4 core not offline, 5 a previous start was never stopped (run `stop` first).
If the core does not reach `running`, the script calls `stop` itself to roll
back and exits 1; still run `stop` and the checks in step 6.

While the core runs, capture its log by the route the image supports (UART or
rpmsg; see [imx95-m7-console.md](imx95-m7-console.md) and
[imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md)). For the rpmsg route:

```sh
ssh <board> sh -s -- <secs> /tmp/<name>.log < scripts/imx95-m7-log.sh
```

`<secs>` is a positive integer. The output file must be under `/tmp` without
`..` (exit 2 otherwise); exit 1 means no rpmsg tty exists, so the image or
the running core does not provide one. The file starts with
`# date: YYYY-MM-DD`, then the tty bytes, then any remoteproc trace buffer; on
success it prints `OK log <file>`. It changes nothing but that file. Fetch it
with `ssh <board> cat /tmp/<name>.log > <name>.log`; step 6 deletes it. A UART
console is read on the host through the lease's serial resource, not through
this runbook. Take `dmesg` lines for rproc from the "after" snapshot. Keep the
run short.

## 4. Stop and restore

Run `ssh <board> sh /tmp/imx95-m7-rproc.sh stop`. It stops the core (if `start` did),
restores the firmware name and the `firmware_class` path from the state file,
checks the display service and prints one line per check (read from source):

```
OK core-offline
OK firmware-restored
OK firmware-class-path-restored
OK weston-active
```

Each is `FAIL <check>` instead on failure, and the exit status is 1. Only when
all four are `OK` does the script delete its state file and work directory
under `/tmp`; on any `FAIL` they are kept so `stop` can be repeated. `stop`
without a recorded `start` prints `FAIL state-file` and exits 1. It only reads
Weston's state; it never starts it. If `weston-active` fails, see "If Weston
was touched".

## 5. Snapshot after, and compare

Run `imx95-observe.sh` again (same pipe as step 2) and save it next to the
first. On the host, diff
the two. Expected (inferred, not yet observed): the `### remoteproc` entry is
`offline` with the original `firmware:` value again, and the debugfs and
device-tree sections are unchanged except for counters. The `### dmesg`
section will show the rproc start and stop lines of the run; that is the
evidence of the run, not a regression.

## Which lines prove c8

The plan's check c8 asks for four things after an M7 run. Use these lines,
all from the `stop` run unless noted:

| c8 claim | Line to quote | Strength |
|---|---|---|
| M7 stopped | `OK core-offline` from `stop`, and `state: offline` in the after-snapshot `### remoteproc` | script verdict plus independent snapshot |
| firmware path restored | `OK firmware-class-path-restored` and `OK firmware-restored`, and the after-snapshot `firmware:` equal to the before-snapshot one | script verdict plus snapshot |
| Weston active | `OK weston-active` | script verdict only (it asks `systemctl is-active weston`); additionally run the same query by hand once and quote its output |
| nothing written outside /tmp | no script emits a verdict line for this | see below |

The last row has **no verdict line** from the scripts; step 6 gives checks to
run by hand. What exists is a design property (read
from source): the scripts accept the image and state directory only under
`/tmp`, and otherwise write only the three sysfs/module parameters that
`stop` restores. The board item must say that in its report as the basis, and
must not claim a measurement it did not make. Step 6 lists `/tmp` before and
after and looks for files newer than a run marker in system directories;
report that output as it is, as a heuristic and not as proof.

`imx95-observe.sh` has no pass/fail verdict lines at all, only the section
headers above; do not describe its output as passing.

A `FAIL` in any of the four `stop` lines means c8 is not met; report it
as is.

## If Weston was touched

This procedure does not stop Weston. If another step did, or `stop` printed
`FAIL weston-active`, restore it. The helpers on the tip (read from source):

- `IMX95_SSH=<board> scripts/imx95-session.sh display-owner status` shows the
  unit and whether a stop is recorded. `... display-owner start` restarts it
  only if it was active before the recorded stop, waits up to 30 s, and exits 1
  if it is still not active. Its records on the board are
  `/tmp/imx95-session.display` and `/tmp/imx95-session.files`;
  `imx95-session.sh cleanup` removes only the files it recorded. Its `run`
  subcommand refuses commands mentioning `fw_setenv`, `saveenv`,
  `mmcblk0boot*` or a package manager; that is a coarse guard, not a sandbox.
- `scripts/display-guard.sh` runs on the board. `restore STATEFILE` (the file
  its `stop` wrote, under `/tmp`) starts the recorded units and waits `--wait N`
  seconds (default 15) for each. It prints `DISPLAY-GUARD restored <unit>
  active` or `restore-failed`; exit 2 (`no-state-file`) is not success.
- Or by hand: `ssh <board> 'systemctl start weston'`.

In every case confirm with `systemctl is-active weston` (step 6, check 1).

## If the board stops answering

There is no remote power control for this board. If `ssh` hangs, drops, or the
`stop` command cannot be run or its output is lost:

1. Do not retry in a loop, do not power-cycle, do not attempt other routes
   into the board.
2. Report exactly what ran and when, the last output received, and that the
   state of the M7, the firmware name, the `firmware_class` path and Weston
   is unknown.
3. Stop the item there. Recovery by a person is the only way back, and the
   report should say so.

A single retry of `stop` after a short pause is fine if the connection comes
back; its `OK` lines are then the proof.

## Where the outputs go

Raw outputs are committed only after the checks below and with a date in the
file name or heading (the format is YYYY-MM-DD, for example 2026-11-28).

| Output | Destination | Tag |
|---|---|---|
| before and after snapshots | a dated file under `docs/imx95-zephyr/` (for example `observed-2026-11-27.txt`, as the existing observation items do), not into [imx95-board.md](imx95-board.md) | tag as observed only with the run date |
| `start` and `stop` output, dmesg lines of the run, the M7 log | the same dated file, as a separate section | tag as observed only with the run date |
| conclusions (what the M7 could or could not do) | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) with a date and a pointer to the dated file | tag as observed (with the run date) or inferred, as it is |
| anything about display ownership or latch timing | [imx95-linux-zephyr-compare.md](imx95-linux-zephyr-compare.md) or [m2-linux-zephyr-comparison.md](m2-linux-zephyr-comparison.md) only if a comparison was actually run | tag as observed only with the run date |
| new open questions | [open-issues.md](open-issues.md) | inferred |

Before committing, run `scripts/check-no-board-secrets.sh` and
`scripts/check-doc-links.sh`; both must report nothing. Item owners of the
files above (running items) must be respected: add to a file only if your
item owns it.

## 6. Post-run checks and cleanup

Run these last, after `stop` and the "after" snapshot. All are read-only
except the final `rm`. Save each output on the host with the date. Every check
must give the stated result; any other result means the board is not restored:
report it as it is, do not claim c8, and do not retry in a loop.

1. **Weston is active.**

   ```sh
   ssh <board> 'systemctl is-active weston'
   ```

   Expected: `active` (and `OK weston-active` from `stop`). If not, follow "If
   Weston was touched" and run this command again.

2. **The M7 remoteproc is offline, with its original firmware name.**

   ```sh
   ssh <board> 'for d in /sys/class/remoteproc/*; do echo "$(cat $d/name) $(cat $d/state) $(cat $d/firmware)"; done'
   ```

   Expected: the M7 entry's state is `offline` and its firmware name equals
   the `firmware=` value of the `recorded:` line of `start` (and the
   `firmware:` of the "before" snapshot). No core you started may be left
   running.

3. **The `firmware_class` path is restored.**

   ```sh
   ssh <board> 'cat /sys/module/firmware_class/parameters/path'
   ```

   Expected: exactly the `firmware_class.path=` value of the `recorded:` line
   of `start` (possibly empty).

4. **Nothing was written outside `/tmp`.**

   ```sh
   ssh <board> 'find /etc /usr /boot /lib /opt -xdev -newer /tmp/imx95-m7-run.marker 2>/dev/null'
   ssh <board> 'ls -la /tmp; ls -d /tmp/imx95-m7-rproc 2>&1'
   ```

   Expected: the `find` prints nothing; the `/tmp` listing differs from
   `tmp-before.txt` only by the files you copied or created (the three scripts,
   the ELF, the log, the marker) and short-lived system files; and
   `/tmp/imx95-m7-rproc` does not exist. The `find` is a heuristic: it cannot
   see a boot partition or U-Boot environment write. For those, quote the
   list of commands you ran over the lease and state that none of them was
   `fw_setenv`, `saveenv`, `update_uboot` or a write to `mmcblk0boot0` or
   `mmcblk0boot1`.

5. **Remove what you copied, then confirm `/tmp` is clean.** Only the names
   you created; `/tmp` is memory.

   ```sh
   ssh <board> 'rm -f /tmp/imx95-m7-rproc.sh /tmp/imx95-m7-log.sh /tmp/imx95-observe.sh /tmp/<name>.elf /tmp/<name>.log /tmp/imx95-m7-run.marker'
   ssh <board> 'ls -la /tmp'
   ```

   Expected: the listing matches `tmp-before.txt` again.
