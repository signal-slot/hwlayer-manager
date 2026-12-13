# am62p-r5f-run.sh on the Verdin AM62P: the unbind path and the non-zero exits, 2026-12-12

Fourth board session of [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run.sh) ([README](../scripts/am62p-r5f-run-README.md)) on a Toradex Verdin AM62P running Torizon OS 7.6.1. The stop path was shown in [the stop-run report](am62p-r5f-stop-run-report-2026-12-12.md); this session closes the rest of M3-02: the `unbind` lines of the stop file and the script's non-zero exits.

**Result: the unbind path and its `restore` work on the board, and exits 1, 2, 3 and 5 were each caused and seen on the board** (observed 2026-12-12). Exit 4 and the signal exits were not caused (not measured, see below). The script was not edited; the copy on the board had the same sha256 as this repository's (`3663d9b4acd2...`, observed 2026-12-12). The board ended on its Torizon boot chain with `TORIZON UP` (observed 2026-12-12).

Tags: **observed** = seen in this session, 2026-12-12; **read from source** = stated in the linked file; **inferred** = follows from the two; **not measured: <reason>** = not shown. No address, host name, serial number or UART path is in this file. `<board>` is the board's ssh destination from the lease; `<sensor>` is the name of the i2c client that was unbound (see "Unbind target").

## Build

Observed 2026-12-12 on the task's host: `ZEPHYR_WORKSPACE`, `ZEPHYR_SDK_INSTALL_DIR` and west from `/opt/zephyr-venv/bin`, yakogl `main` at `5d45fbf018058a2ad412bbea7606594e41d1318d` (fresh clone, passed as `ZEPHYR_EXTRA_MODULES=<yakogl>/driver`). Command as in the [hello README](../tests/board/am62p_r5f_hello/README.md), with `-DEXTRA_CONF_FILE=ram_console.conf` and the build directory under the task's `$TMPDIR`. `west build` exit 0, host time 04:53:24Z to 04:53:44Z (about 20 s).

| Image | sha256 prefix | Size |
| --- | --- | --- |
| hello (`ram_console.conf`), `zephyr.elf` | `f6d852f26ddb72ad` | 364864 bytes |

The sum is the same as in the stop-run report, which was built from an earlier yakogl commit (observed 2026-12-12); the hello app does not use the yakogl code that changed in between (inferred). The board's copy at `/tmp/am62p-hello.elf` had the same sum (observed 2026-12-12).

## Unbind target

Read on the board before the run (observed 2026-12-12): the i2c driver `lm75` had two clients bound, the module's TMP1075 and the carrier board's TMP75C temperature sensor; `/sys/class/hwmon` listed `ina219`, `tmp1075`, `tmp75c` and `usb_charger_0`; the three thermal zones were `main0-thermal`, `main1-thermal` and `main2-thermal` (the SoC's sensors, not the `lm75` clients). The carrier board's TMP75C client (`<sensor>` below) was chosen: a temperature sensor read only through hwmon, used by no thermal zone, unrelated to the R5F and the display (inferred). Its hwmon device disappeared after the unbind and came back after `restore` (observed 2026-12-12).

Stop file (`/tmp/stop-unbind`), with the device name redacted:

```
# unbind path: the carrier temperature sensor, twice (second is the skip branch)
unbind lm75 <sensor>
unbind lm75 <sensor>
```

The second line is the same binding on purpose: it exercises the `skip unbind ... (not bound)` branch (read from source: the script, the apply loop).

## Runs

All commands ran as `ssh <board> -- sudo -n sh /tmp/am62p-r5f-run.sh ARGS`, with the script, the image and the stop files copied to the board's `/tmp` by `scp` (observed 2026-12-12). The exit codes are those of the ssh command, which returns the remote command's (inferred). Host times are UTC on the task's host.

| # | Host time | ARGS (redacted) | Exit | Summary line (stderr or last line) |
| --- | --- | --- | --- | --- |
| 1 | 04:54:10Z | `/tmp/no-such.elf 0` | 2 | `ELF not found: /tmp/no-such.elf` |
| 2 | 04:54:11Z | `/home/torizon/x.elf 0` | 2 | `ELF must be under /tmp` |
| 3 | 04:54:12Z | `/tmp/../etc/x.elf 0` | 2 | `ELF path must not contain ..` |
| 4 | 04:54:12Z | `--bogus /tmp/am62p-hello.elf 0` | 2 | `unknown option: --bogus` |
| 5 | 04:54:13Z | `--run-secs abc /tmp/am62p-hello.elf 0` | 2 | `numeric option expected` |
| 6 | 04:54:14Z | `/tmp/am62p-hello.elf` (no REMOTEPROC) | 2 | the usage text (no error line) |
| 7 | 04:54:15Z | `/tmp/am62p-hello.elf 7` | 2 | `remoteproc '7' not found` |
| 8 | 04:54:15Z | `/tmp/am62p-hello.elf 0 /tmp/no-such-stopfile` | 2 | `stop file not found: /tmp/no-such-stopfile` |
| 9 | 04:54:16Z | `/tmp/am62p-hello.elf 0 /tmp/stop-bad` (line `reboot now please`) | 2 | `stop file: bad line: reboot now please` |
| 10 | 04:54:17Z | `/tmp/am62p-hello.elf 0 /tmp/stop-nodrv` (line `unbind no_such_driver x`) | 2 | `stop file: driver not found: no_such_driver` |
| 11 | 04:54:17Z | `--log /var/log/x /tmp/am62p-hello.elf 0` | 2 | `log must be under /tmp` |
| 12 | 04:54:18Z | `restore /tmp/am62p-r5f-run/state` (no state file) | 2 | `state file not found: /tmp/am62p-r5f-run/state` |
| 13 | 04:54:19Z | `restore /etc/passwd` | 2 | `state file must be under /tmp` |
| 14 | 04:54:26Z | `/tmp/am62p-hello.elf 0` with a placeholder state file present | 5 | `refused: previous run not restored; run: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` |
| 15 | 04:54:28Z | `/tmp/am62p-hello.elf 0 /tmp/stop-nounit` (line `stop am62p-no-such-unit.service`) | 1 | `stop file: failed to stop or unbind; core untouched; run: ... restore /tmp/am62p-r5f-run/state` |
| 16 | 04:54:30Z | `restore /tmp/am62p-r5f-run/state` | 0 | `restored: bindings=0 units=0 state=/tmp/am62p-r5f-run/state` |
| 17 | 04:54:36Z to 04:54:52Z | `--run-secs 15 /tmp/am62p-hello.elf 0 /tmp/stop-unbind` | 0 | `note: no RESULT line in the log after 16 trace copies` (the hello app prints none) |
| 18 | 04:54:56Z | `/tmp/am62p-hello.elf 0` (core still running) | 3 | `refused: core state is 'running', not offline; this script never stops the core` |
| 19 | 04:54:57Z | `restore /tmp/am62p-r5f-run/state` | 0 | `restored: bindings=2 units=0 state=/tmp/am62p-r5f-run/state` |
| 20 | 04:55:02Z | `sudo -n systemctl reboot` (not the script) | 0 | board back at 04:56:02Z, `TORIZON UP` at 04:56:03Z |
| 21 | 04:56:09Z to 04:56:12Z | `env AM62P_TRACE_WAIT=2 AM62P_TRACEFS=/tmp/am62p-no-trace` before `sh`, ARGS `--run-secs 5 /tmp/am62p-hello.elf 0` | 1 | `trace buffer missing: /tmp/am62p-no-trace/remoteproc0/trace0` |
| 22 | 04:56:17Z | `restore /tmp/am62p-r5f-run/state` | 0 | `restored: bindings=0 units=0 state=/tmp/am62p-r5f-run/state` |
| 23 | 04:56:18Z | `sudo -n systemctl reboot` (not the script) | 0 | board back at 04:57:16Z, `TORIZON UP` at 04:57:17Z |

Notes on the runs (observed 2026-12-12 unless tagged otherwise):

- Runs 1 to 15 left the core `offline` and the `firmware_class` path empty; runs 1 to 13 left no `/tmp/am62p-r5f-run` behind.
- Run 14: the placeholder state file was made with `sudo -n mkdir -m 700 /tmp/am62p-r5f-run` and a one-line file `elf=placeholder`, and removed again right after the run. The script printed its `before:` line, then refused, and touched nothing else.
- Run 15: the state file recorded `unit am62p-no-such-unit.service inactive` (`systemctl is-active` prints `inactive` for a unit that does not exist), `systemctl stop` failed, and the script exited 1 with the core `offline` and the `firmware_class` path unchanged. Run 16 printed `skip start: am62p-no-such-unit.service (was inactive)` and removed the state file and directory.
- Run 21 forced the trace0 wait to time out through two of the script's documented environment hooks (read from source: the README, "Test hooks"): `AM62P_TRACEFS` pointed at a directory that does not exist, so the real core was started with the hello image but the script looked for trace0 elsewhere. The core reached `running` and the real trace0 held the hello lines (`R5F: hello from ...` read with `sudo cat` after the run). The cleanup ran: `restored: firmware=kept firmware_class.path=restored`, `after: state=running ...`. A core started this way needs a reboot before another image (read from source: the README), so the board was rebooted (run 23).

### Run 17: the unbind path, verbatim except the ticks 2 to 9

```
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=
recorded: state=/tmp/am62p-r5f-run/state
unbind: <sensor> from lm75
skip unbind: <sensor> (not bound)
start: firmware=am62p-hello.elf dir=/tmp
running
trace: /sys/kernel/debug/remoteproc/remoteproc0/trace0 -> /tmp/am62p-r5f-run/log every 1s, until 15s or a RESULT line
trace: am62px: timer @04800000 TSICR 00000004 -> 00000000 (non-posted)
trace: *** Booting Zephyr OS build v4.5.0 ***
trace: R5F: hello from verdin_am62p/am62p54/mcu_r5f0_0
trace: R5F: tick 1 uptime 1000 ms
trace: R5F: tick 10 uptime 10001 ms
trace: R5F: done
state-after-run: running
dmesg: [ 1588.906457] remoteproc remoteproc0: powering up 79000000.r5f
dmesg: [ 1588.907724] remoteproc remoteproc0: Booting fw image am62p-hello.elf, size 364864
dmesg: [ 1588.908222] remoteproc remoteproc0: remote processor 79000000.r5f is now up
note: no RESULT line in the log after 16 trace copies
firmware: name not restored (core state 'running'; the kernel writes it only while offline; core not stopped on purpose)
restored: firmware=kept firmware_class.path=restored
after: state=running firmware=am62p-hello.elf firmware_class.path=
log: /tmp/am62p-r5f-run/log
state: /tmp/am62p-r5f-run/state (restore units and bindings with: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state)
```

One further `dmesg:` line, a Wi-Fi scan result, was in the output and is left out. All twelve app lines were captured (ten ticks, 1000 ms apart, tick 10 at 10001 ms; observed 2026-12-12).

Between run 17 and the restore: the `lm75` driver directory listed only the module's client, `/sys/class/hwmon` no longer had the `tmp75c` device, and the state file held (device name redacted) besides the `elf=`, `fwname=`, `orig_*`, `rproc=` and `log=` lines:

```
bind /sys/bus/i2c/drivers/lm75 <sensor> bound
bind /sys/bus/i2c/drivers/lm75 <sensor> bound
```

Both lines say `bound` because the script records every binding before it unbinds any (read from source: the script, the recording block comes before the apply loop). The state directory held `log` (mode 0644) and `state` (mode 0600).

### Run 19: restore of the bindings, verbatim

```
OK rebind: <sensor>
OK rebind: <sensor> (still bound)
restored: bindings=2 units=0 state=/tmp/am62p-r5f-run/state
```

Afterwards both `lm75` clients were bound and `/sys/class/hwmon` listed `tmp75c` again. The state file was removed; `/tmp/am62p-r5f-run` stayed (it still held the log) with mode 0755.

## Exit codes seen

| Exit | Meaning (read from source: the script header and README) | Caused by | Seen |
| --- | --- | --- | --- |
| 0 | ok | runs 16, 17, 19, 22 | observed 2026-12-12 |
| 1 | failure | run 15 (a `stop` that fails, core untouched); run 21 (trace0 does not appear after the start) | observed 2026-12-12 |
| 2 | usage or refused input | runs 1 to 13 | observed 2026-12-12 |
| 3 | refused, core not offline | run 18 | observed 2026-12-12 |
| 4 | core restore failed | not caused | not measured: needs the firmware name or the `firmware_class` path write to fail while the core is offline; no harmless way to cause it from outside the script |
| 5 | previous run not restored | run 14 | observed 2026-12-12 |
| 129, 130, 143 | HUP, INT, TERM during a run (read from source: the script's traps; not in the README's list) | not caused | not measured: not in this item's scope |

Also not measured: exit 1 from a failed `unbind` (a device that stays bound), from a failed start write, and from a core that does not reach `running` within `--timeout`; a stop file that mixes `stop` and `unbind` lines.

## Things seen in the script (not fixed here)

- After run 21 (exit 1, trace0 missing) the state directory stayed mode 0700 and owned by root, so the login user could not list it (`Permission denied`, observed 2026-12-12). The cleanup makes the directory 0755 only when the log exists (read from source: the script, `cleanup`), and on this path the log is never created, because the script creates it only after trace0 appears (read from source). This is harmless (nothing useful is in the directory then) but differs from the README's sentence that the log is handed back to the login user; whether that is wanted is not measured.
- On the trace0 failure, the script prints the `state:` line and leaves a state file even when the stop file was empty; `restore` then succeeds with `bindings=0 units=0` (observed 2026-12-12). This is consistent with the README (inferred).
- Run 6: a missing REMOTEPROC argument prints the usage text and exits 2, without an error line saying what was missing (observed 2026-12-12). Not a bug (inferred).

## Back on Torizon

The board was rebooted twice (runs 20 and 23), each time with `sudo -n systemctl reboot`; nothing in the U-Boot environment, eMMC, boot files or device-tree overlays was touched (inferred: no command in this session writes them). After each reboot `sh scripts/am62p-torizon-check.sh --boot-id-before <id> <board>` exited 0 and the boot id differed from the one read before (the `BOOT_ID` line is left out). The last check, 04:57:17Z (observed 2026-12-12):

```
DATE 2026-12-12T04:57:17Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  04:57:17 up 0 min,  1 user,  load average: 1.12, 0.32, 0.11
PROC_UPTIME 42.51
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

After it, the hwmon devices were `ina219`, `tmp1075`, `tmp75c` and `usb_charger_0`, and `bluetooth.service` and `ModemManager.service` were `active` (observed 2026-12-12).

## What is shown and what is not

- Shown (observed 2026-12-12): a stop file with `unbind` lines, the unbind of a bound device, the `skip unbind` branch, the start and capture with exit 0, and `restore STATEFILE` rebinding the device (`OK rebind`, and `still bound` for the duplicate line). With the stop path from the stop-run report, this closes the stop-file part of M3-02.
- Shown (observed 2026-12-12): exits 1 (two causes), 2 (thirteen causes), 3 and 5 on the board, each with its message.
- Not measured: exit 4, the signal exits, the other exit-1 causes listed above, and which devices a display image needs unbound.
