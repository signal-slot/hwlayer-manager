# am62p-r5f-run.sh on the Verdin AM62P: the exit paths not seen before, 2026-12-12

Fifth board session of [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run.sh) ([README](../scripts/am62p-r5f-run-README.md)) on a Toradex Verdin AM62P running Torizon OS 7.6.1. [The unbind run report](am62p-r5f-unbind-run-report-2026-12-12.md) caused exits 1, 2, 3 and 5 and listed as not caused: exit 4, the signal exits 129, 130 and 143, an unbind that fails, a `--timeout` expiry, a failed start write and a stop file that mixes `stop` and `unbind`. This session caused them where the board allows it, following [the exit-paths source note](am62p-r5f-exit-paths-source.md).

Result (observed 2026-12-12): statuses 129, 130 and 143 were caused by signals to the running script, with the core restore done and `restore STATEFILE` working afterwards; an unbind that fails gave status 1; status 4 was caused, but only by an injected read-only bind mount over the `firmware_class` path attribute (in memory, undone with `umount` and the reboot); the failed start write gave status 1; a mixed stop file stopped a unit, unbound a device and was restored. A `--timeout` expiry was **not caused**: on this kernel the core is `running` as soon as the `start` write returns. One script bug was found (a signal while the stop file is applied killed the script without the restore hint; the caller saw status 255), fixed, covered by a host regression case and re-run on the board. The board ended on its Torizon boot chain with `TORIZON UP` (observed 2026-12-12).

Tags: **observed** = seen in this session, 2026-12-12; **read from source** = stated in the linked file; **inferred** = follows from the two; **not measured: <reason>** = not shown. No address, host name, serial number or UART path is in this file. `<board>` is the board's ssh destination from the lease; `<sensor>` is the i2c client of the `lm75` driver that was unbound (the carrier board's TMP75C, the same one as in the unbind report).

## Build

Observed 2026-12-12 on the task's host: `ZEPHYR_WORKSPACE`, `ZEPHYR_SDK_INSTALL_DIR` and west from `/opt/zephyr-venv/bin`, yakogl `main` at `e0a6a1c42c1e824c7b8dcde0ca47167225e22fa8` (fresh clone into the host's dependency cache, passed as `ZEPHYR_EXTRA_MODULES=<yakogl>/driver`). Command as in the [hello README](../tests/board/am62p_r5f_hello/README.md), with `-DEXTRA_CONF_FILE=ram_console.conf` and the build directory under the task's `$TMPDIR`. `west build` exit 0, no `warning:` line in the build log, host time 14:50:54Z to 14:58:54Z.

| File | sha256 prefix | Size |
| --- | --- | --- |
| hello (`ram_console.conf`), `zephyr.elf` | `72f1d375cadaa9e7` | 364960 bytes |
| `am62p-r5f-run.sh` at `main` (runs 1 to 6) | `3663d9b4acd2a462` | |
| `am62p-r5f-run.sh` with the fix below (runs 7 onwards) | `913ac20032794632` | |

All three figures observed 2026-12-12. The image differs from the 2026-12-12 unbind session's (`f6d852f26ddb72ad`, 364864 bytes), which was built from an older yakogl commit (inferred: the yakogl `driver/` module changed in between). The board's copies under `/tmp` had the same sums as the host's after every `scp` (observed 2026-12-12; `/tmp` is emptied by each reboot, so the files were copied again after each one).

Board facts read this session (observed 2026-12-12): `/bin/sh` is bash (`/bin/sh -> /usr/bin/bash.bash`), `sudo` is 1.9.17p2, the R5F is `remoteproc0` (`79000000.r5f`), `offline` with firmware `am62p-mcu-r5f0_0-fw` after every boot, and the `firmware_class` path is empty.

## Method

As in the unbind report: the run script, the image and the stop files were copied to the board's `/tmp` with `scp`, and every run went through `ssh <board> -- sudo -n sh /tmp/am62p-r5f-run.sh ARGS`. For the signal runs the command was wrapped so the script's `sh` process id could be read from a second ssh session:

```
ssh <board> -- "sudo -n sh -c 'echo \$\$ >/tmp/run.pid; exec sh /tmp/am62p-r5f-run.sh ARGS'" &
sleep N; ssh <board> -- "sudo -n sh -c 'kill -SIG \$(cat /tmp/run.pid)'"
```

The `exec` keeps the script a foreground child of `sudo`, so it starts with `SIGINT` at its default (inferred: POSIX shells ignore `SIGINT` in background jobs when job control is off; run 15 confirms it on this board). The signal went to the script's `sh`, not to `sudo`. After each run a read-only helper printed the `firmware_class` path, the core state and firmware name, the `lm75` driver directory, the `bluetooth.service` state, the listing (with modes) of `/tmp/am62p-r5f-run` and the state file. A run that started the core was followed by `restore` and `sudo -n systemctl reboot`, so every core start was on a fresh boot with the core `offline`.

Stop files (device name redacted):

```
# /tmp/stop-failunbind: uevent is a file of the driver directory, not a device
unbind lm75 uevent

# /tmp/stop-mixed: one stop line and one unbind line
stop bluetooth.service
unbind lm75 <sensor>
```

`/tmp/am62p-notelf.bin` was a one-line text file (`this is not an ELF image`).

## Runs

Every row was observed 2026-12-12. Host times are UTC on the task's host. "Exit" is the status of the local ssh command unless the row says otherwise.

| # | Host time | ARGS or action (redacted) | Exit | Message lines |
| --- | --- | --- | --- | --- |
| 1 | 14:59:56Z | `/tmp/am62p-hello.elf 0 /tmp/stop-failunbind` | 1 | `FAIL unbind: uevent still bound to lm75`, then `stop file: failed to stop or unbind; core untouched; run: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` |
| 2 | 15:00:07Z | `restore /tmp/am62p-r5f-run/state` | 0 | `OK rebind: uevent (still bound)`, `restored: bindings=1 units=0 ...` |
| 3 | 15:00:15Z | as run 1, `HUP` 2 s after the launch (script at `main`) | 255 | output ends after `recorded: state=/tmp/am62p-r5f-run/state`; no other line |
| 4 | 15:00:33Z | `restore /tmp/am62p-r5f-run/state` | 0 | `OK rebind: uevent (still bound)`, `restored: bindings=1 units=0 ...` |
| 5 | 15:00:36Z | `/tmp/am62p-notelf.bin 0` | 1 | `/tmp/am62p-r5f-run.sh: line 60: printf: write error: Invalid argument`, `start: write failed`, `restored: firmware=restored firmware_class.path=restored`, `after: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=` |
| 6 | after run 5 (time not recorded) | `restore /tmp/am62p-r5f-run/state` | 0 | `restored: bindings=0 units=0 ...` |
| 7 | 15:02:42Z | as run 3, with the fixed script | 129 | `interrupted before the start; core untouched; run: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` |
| 8 | 15:02:47Z | `restore /tmp/am62p-r5f-run/state` | 0 | `OK rebind: uevent (still bound)`, `restored: bindings=1 units=0 ...` |
| 9 | 15:02:53Z | `--timeout 0 --run-secs 60 /tmp/am62p-hello.elf 0 /tmp/stop-mixed`, `HUP` at 15:03:03Z | 129 | see "Run 9" below |
| 10 | 15:03:09Z | `restore /tmp/am62p-r5f-run/state` | 0 | `OK rebind: <sensor>`, `OK start: bluetooth.service`, `restored: bindings=1 units=1 ...` |
| 11 | 15:03:12Z | `sudo -n systemctl reboot` (not the script) | 0 | `TORIZON UP` at 15:04:09Z, new boot id |
| 12 | 15:04:17Z | `--run-secs 60 /tmp/am62p-hello.elf 0`, `INT` at 15:04:27Z | 130 | `firmware: name not restored (core state 'running'; ...)`, `restored: firmware=kept firmware_class.path=restored`, `after: state=running firmware=am62p-hello.elf firmware_class.path=`, `log:` and `state:` lines |
| 13 | 15:04:29Z | `restore /tmp/am62p-r5f-run/state` | 0 | `restored: bindings=0 units=0 ...` |
| 14 | 15:04:35Z | `sudo -n systemctl reboot` | 0 | `TORIZON UP` at 15:05:34Z, new boot id |
| 15 | 15:05:42Z | `sudo -n sh -c 'sh /tmp/am62p-r5f-run.sh --run-secs 60 /tmp/am62p-hello.elf 0 & pid=$!; sleep 8; kill -INT $pid; sleep 4; kill -0 $pid && echo STILL RUNNING after INT; kill -TERM $pid; wait $pid; echo EXIT $?'` | 143 (the wrapper's `wait`; ssh 0) | `STILL RUNNING after INT`, then the same cleanup lines as run 12, then `EXIT 143` |
| 16 | 15:05:56Z | `restore /tmp/am62p-r5f-run/state` | 0 | `restored: bindings=0 units=0 ...` |
| 17 | 15:06:05Z | `sudo -n systemctl reboot` | 0 | `TORIZON UP` at 15:07:20Z, new boot id |
| 18 | 15:07:26Z | `--run-secs 20 /tmp/am62p-hello.elf 0`, read-only bind mount at about 15:07:35Z | 4 | see "Run 18" below |
| 19 | 15:07:55Z | `umount` of the attribute, write of the original empty path, `restore` | 0 | `restored: bindings=0 units=0 ...` |
| 20 | 15:08:00Z | `sudo -n systemctl reboot` | 0 | `TORIZON UP` at 15:09:14Z, new boot id |

Notes on the runs (observed 2026-12-12 unless tagged otherwise):

- Run 1: the core stayed `offline`, the firmware name and the empty `firmware_class` path were unchanged, both `lm75` clients stayed bound, and the state file held the usual `elf=`, `fwname=`, `orig_*`, `rproc=` and `log=` lines plus `bind /sys/bus/i2c/drivers/lm75 uevent bound`. No device was unbound: writing `uevent` to the driver's `unbind` file named no device, so the `uevent` entry stayed and the script's wait for it to disappear ran out (inferred from the source note, cause 1). The state directory was 0700 and the state file 0644 (the cleanup that sets 0600 is installed only after the stop file is applied, read from source).
- Run 3 (the bug): after the `HUP`, nothing more was printed, the local ssh returned 255, the core was `offline`, the path and name unchanged, and the state file was left as in run 1. `sudo` re-sends to itself a signal that killed its command (read from source: sudo(8), quoted in the source note), and ssh returns 255 for a remote command killed by a signal (inferred). So the caller saw neither the script's status nor how to undo the stop file.
- Run 5: the kernel refused the text file (`dmesg`: `remoteproc remoteproc0: Image is too small`, `Boot failed: -22`, read with a separate `dmesg` after the run); the script does not print `dmesg` lines on this branch (read from source). The core stayed `offline`, so the firmware name was written back; no reboot was needed (the next start, run 9, worked).
- Runs 9, 12, 15 and 18 each started the core on a fresh boot with the core `offline`: run 9 on the session's first boot (no core start before it; runs 1 to 8 never reached `running`), the others after reboots 11, 14 and 17.
- Run 12: nine `R5F: tick` lines were copied before the `INT`. Afterwards the `firmware_class` path was empty again, the core `running` with firmware `am62p-hello.elf`, `/tmp/am62p-r5f-run` mode 0755 with `log` 0644 and `state` 0600, and the state file held no unit or binding lines (no stop file).
- Run 15: `kill -INT` to the script started with `&` by a non-interactive shell did nothing: four seconds later the script was still running and copying (`R5F: done` arrived after the `INT`). The `TERM` then ended it with status 143 and the cleanup lines. Same modes and path as run 12.
- Runs 9, 12 and 15 printed no `state-after-run:` and no `dmesg:` lines: the script prints them only after the trace loop ends normally (read from source).

### Run 9: `HUP` during the trace copy, with the mixed stop file and `--timeout 0`

Verbatim except the ticks 2 to 8:

```
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=
recorded: state=/tmp/am62p-r5f-run/state
stop: bluetooth.service
unbind: <sensor> from lm75
start: firmware=am62p-hello.elf dir=/tmp
running
trace: /sys/kernel/debug/remoteproc/remoteproc0/trace0 -> /tmp/am62p-r5f-run/log every 1s, until 60s or a RESULT line
trace: am62px: timer @04800000 TSICR 00000004 -> 00000000 (non-posted)
trace: *** Booting Zephyr OS build v4.5.0 ***
trace: R5F: hello from verdin_am62p/am62p54/mcu_r5f0_0
trace: R5F: tick 1 uptime 1000 ms
trace: R5F: tick 9 uptime 9000 ms
firmware: name not restored (core state 'running'; the kernel writes it only while offline; core not stopped on purpose)
restored: firmware=kept firmware_class.path=restored
after: state=running firmware=am62p-hello.elf firmware_class.path=
log: /tmp/am62p-r5f-run/log
state: /tmp/am62p-r5f-run/state (restore units and bindings with: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state)
```

Between run 9 and its restore: the `firmware_class` path was empty, the core `running`, `bluetooth.service` `inactive`, the `lm75` directory listed only the module's client, `/tmp/am62p-r5f-run` was 0755 with `log` 0644 and `state` 0600, the scratch directory `/tmp/am62p-r5f-run.XXXXXX` was gone, and the state file held `unit bluetooth.service active` and `bind /sys/bus/i2c/drivers/lm75 <sensor> bound`. After run 10 both clients were bound and `bluetooth.service` was `active`.

With `--timeout 0` the script printed `running` right after the `start` line: the one state read it makes already saw `running` (read from source: `wait_state` reads before it counts).

### Run 18: status 4 through an injected read-only mount

Before the run, `/tmp/fwpath-ro` held one line `x`. About nine seconds after the launch, in the trace loop, a second ssh session ran `sudo -n mount --bind /tmp/fwpath-ro /sys/module/firmware_class/parameters/path` and `sudo -n mount -o remount,bind,ro` on the same path. Both returned 0; `findmnt` showed the attribute as a read-only `tmpfs[/fwpath-ro]` mount, reading it gave `x`, and a test write as root failed with `Read-only file system`. The run's last lines, verbatim (the `dmesg:` lines of the Wi-Fi scan left out):

```
trace: R5F: done
state-after-run: running
dmesg: [   64.461562] remoteproc remoteproc0: powering up 79000000.r5f
dmesg: [   64.462767] remoteproc remoteproc0: Booting fw image am62p-hello.elf, size 364960
dmesg: [   64.463270] remoteproc remoteproc0: remote processor 79000000.r5f is now up
note: no RESULT line in the log after 21 trace copies
firmware: name not restored (core state 'running'; the kernel writes it only while offline; core not stopped on purpose)
restored: firmware=kept firmware_class.path=FAILED
after: state=running firmware=am62p-hello.elf firmware_class.path=x
log: /tmp/am62p-r5f-run/log
state: /tmp/am62p-r5f-run/state (restore units and bindings with: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state)
```

Nothing went to stderr besides these lines; status 4 is reported only through `firmware_class.path=FAILED`. Undo (run 19): one `umount` removed the mount (`findmnt` then found none), the kernel's own attribute still held `/tmp` (the script's write at the start had gone through before the mount), a root write of an empty line set it back to empty, `/tmp/fwpath-ro` was removed and `restore` exited 0. The reboot of run 20 would have undone all of it anyway: the mount and the file were in memory only (inferred: `/tmp` is a tmpfs, `findmnt` above).

## Exit table

| Exit | Case | Result |
| --- | --- | --- |
| 0 | normal end; `restore` | runs 2, 4, 6, 8, 10, 13, 16, 19, observed 2026-12-12 |
| 1 | stop-file line whose unbind cannot happen (`unbind lm75 uevent`) | failed unbind: observed 2026-12-12, run 1, status 1, `FAIL unbind: uevent still bound to lm75`; core untouched; `restore` exit 0 |
| 1 | `start` write refused by the kernel (IMAGE is a text file) | observed 2026-12-12, run 5, `start: write failed`, name and path restored, core `offline` |
| 1 | `--timeout` expiry | not caused: a `start` write that succeeds returns only once the core reads `running` (run 9 used `--timeout 0` and printed `running` at once) and a refused start takes the `start: write failed` branch (run 5); no harmless way to keep the state off `running` after a good write was found. The branch is covered on the host by `scripts/am62p-r5f-run-signals.test.sh` (host-covered) |
| 2, 3, 5 | usage, core not offline, previous run not restored | not repeated here; observed 2026-12-12 in [the unbind report](am62p-r5f-unbind-run-report-2026-12-12.md) |
| 4 | exit 4 (core restore failed) | observed 2026-12-12, run 18, status 4, caused by an injected read-only bind mount over the `firmware_class` path attribute during the trace copy, not by a natural condition; `restored: firmware=kept firmware_class.path=FAILED`; undone by `umount` and the reboot |
| 129 | exit 129 (`HUP`) | observed 2026-12-12, run 9, status 129, during the trace copy; core restore ran, state file kept, `restore` exit 0 (run 10); also run 7, before the start, with the fix |
| 130 | exit 130 (`INT`) | observed 2026-12-12, run 12, status 130, during the trace copy; core restore ran, `restore` exit 0 (run 13) |
| 143 | exit 143 (`TERM`) | observed 2026-12-12, run 15, status 143 (seen by the wrapper's `wait`), during the trace copy; core restore ran, `restore` exit 0 (run 16) |
| 255 | ssh's status for a script killed by an untrapped signal | run 3, observed 2026-12-12; gone with the fix (run 7) |

A stop file mixing `stop` and `unbind` lines: run 9 stopped `bluetooth.service` and unbound `<sensor>`, and run 10 restored both (observed 2026-12-12).

## Fix

- **Bug (run 3, observed 2026-12-12):** the traps were installed only after the stop file had been applied, so a signal while units were being stopped or devices unbound took the shell's default action: no restore hint, no status of the script's own, and through `sudo` and ssh the caller saw 255. Listed units could stay stopped and devices unbound with nothing saying so.
- **Change:** `scripts/am62p-r5f-run.sh` now installs `INT`, `TERM` and `HUP` traps just before it writes the state file. They print `interrupted before the start; core untouched; run: <script> restore <state file>` to stderr and end with status 130, 143 or 129. The start traps replace them unchanged. The script header and the README's exit list now name 129, 130 and 143. The README's text for status 4 now says what the source does: the path failure counts whatever the core state, and only after an otherwise good run.
- **Regression:** case 7b of `scripts/am62p-r5f-run.test.sh` sends `HUP` and `TERM` during a slow fake `systemctl stop` and checks the status, the hint, the untouched core, the kept state file and the `restore`. With the old script the two hint checks fail (host, 2026-12-12); with the fix all checks pass.
- **Board re-run:** run 7, same case with the fixed script: status 129 and the hint (observed 2026-12-12).

## Findings not fixed (for the planner)

- A signal sent with `kill -INT` to a script started with `&` from a non-interactive shell is ignored (run 15, observed 2026-12-12). The plan's example form `sh ... & pid=$!; kill -HUP $pid` works for `HUP` and `TERM` but cannot give 130. `scripts/am62p-r5f-exit-session.sh` starts the run with `exec` in the foreground of `sudo`, so it is not affected (read from source: that script).
- `scripts/am62p-r5f-exit-session.sh` runs its timeout case as `--timeout 1` with the hello image and expects 1. Run 9 shows the core is `running` at once, so that case should end with 0 and print `DIFF` (inferred). Its expectation needs changing (not this item's file).
- Status 4 prints nothing to stderr (run 18, observed 2026-12-12); the reason is only on stdout in `restored: ...=FAILED`. Matches the source; not changed.
- The refused start (run 5) prints the shell's own `printf: write error: Invalid argument` line, and not the kernel's reason (`Image is too small`), which the script prints as `dmesg:` lines only on the timeout and normal-end paths (observed 2026-12-12; read from source). A possible improvement.
- On exit paths before the cleanup is installed (runs 1, 3, 7) and on the refused start (run 5, no log), the state file is mode 0644 inside a 0700 root directory (observed 2026-12-12). Not readable by others, because of the directory (inferred); same family as the unbind report's 0700-directory note.
- A signal in the start wait was not caused: on this board the wait is one read (inferred from run 9). The host test covers it.

## What is not measured

- `SIGPIPE` or a hang-up from a dropped ssh connection (methods B and C of the source note), a `TERM` relayed through `sudo`, and an interactive `Ctrl-C`: not measured, not needed for the listed exits.
- A real device whose unbind fails or blocks: not measured, on purpose; the source note gives no harmless candidate, and run 1 used a non-device entry.
- Exit 1 from `cannot set firmware_class.path` or `cannot set firmware name`: not measured.
- Status 4 from a natural condition: not measured; none is known (read from source: the exit-paths source note).
- Display, DMA-done interrupts, the readiness app, and anything that counts toward M3: not measured; this session ran only the display-less hello image.

## Back on Torizon

Each core start was followed by `restore` and `sudo -n systemctl reboot`; nothing in the U-Boot environment, eMMC, boot files, device-tree overlays or ostree was touched (inferred: no command in this session writes them). After each reboot `sh scripts/am62p-torizon-check.sh --boot-id-before <id> <board>` exited 0 with a boot id different from the one read before it (the boot-id line left out). After the last reboot the hwmon devices were `tmp1075`, `tmp75c`, `ina219` and `usb_charger_0`, and `bluetooth.service` and `ModemManager.service` were `active` (observed 2026-12-12). The board was not touched after the 15:09:14Z check except for a read-only listing of hwmon, the two units and `/tmp`; the check was then run once more, and that last run, after the session's last board action, is below (observed 2026-12-12). The boot id is the same as at 15:09:14Z (no reboot in between) and differs from the one read before the last reboot:

```
DATE 2026-12-12T15:11:19Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  15:11:19 up 3 min,  1 user,  load average: 1.22, 0.64, 0.26
PROC_UPTIME 181.42
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```
