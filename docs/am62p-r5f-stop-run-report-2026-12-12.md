# am62p-r5f-run.sh on the Verdin AM62P: a stop file with real entries, 2026-12-12

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Third board session of [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run.sh) ([README](../scripts/am62p-r5f-run-README.md)) on a Toradex Verdin AM62P running Torizon OS. The earlier sessions are 2026-12-11 and [2026-12-11 (b)](am62p-r5f-run-report-2026-12-11-b.md); both used an empty stop file. This one closes the open part of M3-02: a stop file with entries, and the script's stop path and `restore`.

**Result: the stop path and `restore` work on the board.** Two runs, each with a stop file of two `stop` lines. The script stopped both units, started the core, captured the trace buffer, and exited 0 (observed 2026-12-12). `restore` started both units again, and both were `active` afterwards (observed 2026-12-12). The script was not edited; the copy on the board is the one in this repository.

Tags: **observed** = seen in this session, 2026-12-12; **read from source** = stated in the linked file; **inferred** = follows from the two; **not measured: <reason>** = not shown. No address, host name, serial number or UART path is in this file; `<board>` is the board's ssh destination from the lease, `<repo>` this repository, `<build-dir>` a directory under the task's `$TMPDIR`.

## Stop file

```
# stop file with real entries
stop bluetooth.service
stop ModemManager.service
```

Both units were `active` before (observed 2026-12-12) and neither is used by the R5F images (inferred: the images have no radio or modem path). `unbind` lines: **not measured: no device was found that is safe to unbind and unrelated to the R5F; the unbind branch of the script was not run**.

## Build

Observed 2026-12-12 on the task's host, with `ZEPHYR_WORKSPACE`, `ZEPHYR_SDK_INSTALL_DIR` and west from `/opt/zephyr-venv/bin`; yakogl `main` at `9841812832a68c73493c53c3edc9cbc37fd5f675` (fresh clone, passed as `ZEPHYR_EXTRA_MODULES=<yakogl>/driver`); commands as in the two READMEs, hello with `-DEXTRA_CONF_FILE=ram_console.conf`, `<build-dir>/hello` and `<build-dir>/probe`. Both `west build` exits were 0.

| Image | `zephyr.elf` sha256 (also checked on the board for the hello image) |
| --- | --- |
| hello (`ram_console.conf`) | `f6d852f26ddb72ad853f6fcf1881d4f6e53bbc781079d22657cb5cc3ce8c1856` |
| M3-03 link probe | `1f881985b7d5c865259b5cc5be44b2d2e28dc68404a14e440eb3aecd4880564f` |

The hello build took about 20 s of host time (01:40:01Z to 01:40:21Z). The sums differ from the 2026-12-11 report because yakogl is at a later commit (inferred).

## Runs

| # | Host time (UTC) | Step | Exit | Remoteproc after |
| --- | --- | --- | --- | --- |
| 1 | 01:40:44Z to 01:41:00Z | `am62p-r5f-run.sh --run-secs 15 /tmp/am62p-hello.elf 0 /tmp/stopfile` | 0 | `running` |
| 2 | 01:41:04Z | `am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` | 0 | `running` |
| 3 | 01:41:10Z | `sudo -n systemctl reboot` (a second image needs a reboot; read from source: the script README) | 0 | `offline` after boot |
| 4 | 01:42:31Z to 01:43:26Z | `am62p-r5f-run.sh --run-secs 240 /tmp/am62p-m3-03-link.elf 0 /tmp/stopfile` | 0 | `running` |
| 5 | 01:43:29Z | `am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` | 0 | `running` |
| 6 | 01:43:31Z | `sudo -n systemctl reboot` | 0 | see the check below |

All were run as `ssh <board> -- sudo -n sh /tmp/am62p-r5f-run.sh ...` with the script, the image and the stop file copied to the board's `/tmp` by `scp` (observed 2026-12-12). The exit codes are those of the ssh command, which returns the script's (inferred).

### Run 1: hello, stop file with entries

Script output, verbatim except the ten `tick` lines, which are cut (observed 2026-12-12, exit 0):

```
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=
recorded: state=/tmp/am62p-r5f-run/state
stop: bluetooth.service
stop: ModemManager.service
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
dmesg: [ 1008.425015] remoteproc remoteproc0: powering up 79000000.r5f
dmesg: [ 1008.426364] remoteproc remoteproc0: Booting fw image am62p-hello.elf, size 364864
dmesg: [ 1008.426945] remoteproc remoteproc0: remote processor 79000000.r5f is now up
note: no RESULT line in the log after 16 trace copies
firmware: name not restored (core state 'running'; the kernel writes it only while offline; core not stopped on purpose)
restored: firmware=kept firmware_class.path=restored
after: state=running firmware=am62p-hello.elf firmware_class.path=
log: /tmp/am62p-r5f-run/log
state: /tmp/am62p-r5f-run/state (restore units and bindings with: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state)
```

- Between the run and `restore`, `systemctl is-active` printed `inactive` for both units, and the state file held `unit bluetooth.service active` and `unit ModemManager.service active` besides the `elf=`, `fwname=`, `orig_*`, `rproc=` and `log=` lines (observed 2026-12-12). So the stop path really stopped the units and recorded what to restore.
- The app printed all twelve lines (observed 2026-12-12).

Restore (run 2), verbatim, exit 0:

```
OK start: bluetooth.service
OK start: ModemManager.service
restored: bindings=0 units=2 state=/tmp/am62p-r5f-run/state
```

Afterwards both units were `active` (observed 2026-12-12).

### Run 2: M3-03 link probe, stop file with entries

The probe has the stub hardware layer: it touches no display register and is **not an M3-03 board result** (read from source: its README). Script output without the 84 `trace:` lines (their `RESULT` line is below), verbatim, exit 0 (observed 2026-12-12):

```
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=
recorded: state=/tmp/am62p-r5f-run/state
stop: bluetooth.service
stop: ModemManager.service
start: firmware=am62p-m3-03-link.elf dir=/tmp
running
state-after-run: running
dmesg: [   64.444262] remoteproc remoteproc0: powering up 79000000.r5f
dmesg: [   64.447898] remoteproc remoteproc0: Booting fw image am62p-m3-03-link.elf, size 1140616
dmesg: [   64.449104] remoteproc remoteproc0: remote processor 79000000.r5f is now up
result: RESULT line seen after 53 trace copies
firmware: name not restored (core state 'running'; the kernel writes it only while offline; core not stopped on purpose)
restored: firmware=kept firmware_class.path=restored
after: state=running firmware=am62p-m3-03-link.elf firmware_class.path=
log: /tmp/am62p-r5f-run/log
state: /tmp/am62p-r5f-run/state (restore units and bindings with: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state)
```

(Four further `dmesg:` lines about Wi-Fi scans were in the output; they are unrelated to the R5F and left out.) The app's last line was `RESULT FAIL (4 checks failed, flush errors 0, vsyncs 3299)`: the four failures are the four `BURST 11 rep N` lines, `released 4 (expected 3)`, in the stub's burst scene (observed 2026-12-12). The same probe printed `RESULT FAIL` on 2026-12-11 (b). What this means for the stub or the scene: not measured: not analysed in this item.

Restore (run 5), verbatim, exit 0:

```
OK start: bluetooth.service
OK start: ModemManager.service
restored: bindings=0 units=2 state=/tmp/am62p-r5f-run/state
```

Afterwards both units were `active` (observed 2026-12-12).

## Back on Torizon

The board was rebooted in step 6 (a core left `running` cannot take a second image; read from source: the script README). `sh scripts/am62p-torizon-check.sh --boot-id-before <id> <board>`, 01:44:51Z, exit 0 (the boot id line is replaced by `<omitted>`; it differed from the one before, so the board rebooted: observed 2026-12-12):

```
DATE 2026-12-12T01:44:51Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  01:44:51 up 1 min,  1 user,  load average: 1.26, 0.41, 0.14
BOOT_ID <omitted>
PROC_UPTIME 62.83
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

## What is shown and what is not

- Shown (observed 2026-12-12): a stop file with `stop` entries, the stop of two units, the start, the capture, exit 0, the firmware_class restore, and `restore STATEFILE` starting both units again. This closes the stop-file part of M3-02.
- Not measured: `unbind` lines (no suitable device), exit codes 1, 3, 4 and 5 on the board (not provoked), a stop of a unit that was already inactive.
- The unit stop is not tied to the R5F work: the units were chosen as harmless services (inferred), not because a bring-up document lists them. Which units a display image needs stopped is not measured.
- `restore` left `/tmp/am62p-r5f-run` readable only by root (`ls` as the login user: permission denied), as the 2026-12-11 (b) report found for the log (observed 2026-12-12).
