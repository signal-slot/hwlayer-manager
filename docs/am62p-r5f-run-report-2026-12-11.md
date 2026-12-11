# am62p-r5f-run.sh on the Verdin AM62P with the R5F hello app, 2026-12-11

First use of [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run.sh) ([README](../scripts/am62p-r5f-run-README.md)) on a Toradex Verdin AM62P, with the display-less app [`tests/board/am62p_r5f_hello`](../tests/board/am62p_r5f_hello/README.md) built with `ram_console.conf` (console = remoteproc trace buffer). Goal: the open part of M3-02, "the run script on a board".

**Result: the script cannot start a run on this board.** It refuses with exit status 2, `trace buffer missing: /sys/kernel/debug/remoteproc/remoteproc0/trace0`, before it records any state or touches the core (observed 2026-12-11, twice, in two boots). It checks that `trace0` exists while the core is still `offline`, but the kernel creates `trace0` only when it boots the core. The script was not changed (it is outside this item). The fault is recorded below under "Script bug".

**The image itself works.** A manual run on the same board, doing the script's sysfs writes in the script's order but skipping that one check, loaded the image through remoteproc. The trace buffer showed the hello line, ten ticks 1000 ms apart in R5F uptime, and `R5F: done` (observed 2026-12-11). The board was then rebooted into Torizon, and `scripts/am62p-torizon-check.sh` printed `TORIZON UP` with a new boot id (observed 2026-12-11).

> **Update (2026-12-11, later the same day): the `trace0` bug below is fixed.** Item `run-trace0-fix` changed `scripts/am62p-r5f-run.sh` to wait for `trace0` after the start instead of requiring it before; the wait is `AM62P_TRACE_WAIT` seconds (see [am62p-r5f-run-README.md](../scripts/am62p-r5f-run-README.md)). The script then ran on the board: see [am62p-r5f-run-report-2026-12-11-b.md](am62p-r5f-run-report-2026-12-11-b.md). The text of this report is the historical record from before the fix and is unchanged; "open" and "still open" below describe that state.

Tags: **observed** = seen in this session, 2026-12-11; **read from source** = stated in the linked file; **inferred** = follows from the two; **not measured** = not shown, with the reason. Placeholders: `<board>` is the board's ssh destination from the lease, `<repo>` this repository, `<build-dir>` the build directory. No network address, host name, serial number or UART path is in this file.

## What ran, in order (host clock, UTC, 2026-12-11)

| # | Host time | What | Exit | Tag |
| --- | --- | --- | --- | --- |
| 1 | 17:05:35Z to 17:06:01Z | `west build` of the hello app with `ram_console.conf` | 0 | observed 2026-12-11 |
| 2 | 17:06:23Z | `scripts/am62p-torizon-check.sh <board>` (starting state) | 0, `TORIZON UP` | observed 2026-12-11 |
| 3 | 17:06:34Z | `am62p-r5f-run.sh --run-secs 20 /tmp/am62p-hello.elf <index> /tmp/am62p-stopfile` | **2** | observed 2026-12-11 |
| 4 | 17:07:10Z to 17:07:33Z | manual run, the script's steps without the `trace0` pre-check | 0 | observed 2026-12-11 |
| 5 | 17:07:41Z | `am62p-r5f-run.sh`, same command, core now `running` | **3** | observed 2026-12-11 |
| 6 | 17:07:47Z | `sudo -n systemctl reboot` | 0 | observed 2026-12-11 |
| 7 | 17:08:43Z | `scripts/am62p-torizon-check.sh --boot-id-before <id> <board>` | 0, `TORIZON UP` | observed 2026-12-11 |
| 8 | 17:08:50Z | retry after the reboot: same command as #3 on a fresh boot | **2** | observed 2026-12-11 |
| 9 | 17:08:55Z | closing `scripts/am62p-torizon-check.sh --boot-id-before <id> <board>` | 0, `TORIZON UP` | observed 2026-12-11 |

## Build

Observed 2026-12-11 on the session's x86_64 Linux host: this repository at `7f27a7beaed1`, Zephyr `v4.5.0` (`41d10b597304`), Zephyr SDK 1.0.1, yakogl `cff840fa56bc67393457931325f37719f2044849` (its `main` on that day, a fresh clone).

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir> <repo>/tests/board/am62p_r5f_hello \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR" \
       -DEXTRA_CONF_FILE=ram_console.conf
```

- `west` exit status 0 (observed 2026-12-11). No compiler warning. The device tree step printed the three known `unknown vendor prefix 'yakogl'` notes for the disabled display nodes.
- Memory: RAM 27216 B of 12 MB, ATCM 288 B of 32 KB, RSC_TABLE 68 B of 64 KB, RAM_CONSOLE 64 KB of 64 KB (observed 2026-12-11; the same as the README's host build record).
- `zephyr.elf`: 364976 bytes, sha256 `bd38ea61be5d227a1cf2b933fc9a58c21ad809d1af5482943fdbf42ed9602792`. ELF32 ARM, `.resource_table` section of 0x44 bytes (observed 2026-12-11, `readelf`).
- `scripts/check-am62p-r5f-elf.sh` was run and printed `PASS`. It links the scene app `tests/board/am62p_r5f` and takes no ELF argument (read from source: its header), so it says nothing about this image (inferred).

## Board and starting state

Observed 2026-12-11, `scripts/am62p-torizon-check.sh <board>` at 17:06:23Z, exit 0:

```
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
KERNEL 6.6.138-7.6.1
BOOT_ID 5a5ce8bf-3509-442a-9f01-faef62293c8f
PROC_UPTIME 3372.04
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

- The MCU R5F is `remoteproc0`, by its `name` file `79000000.r5f`, the only remoteproc instance (observed 2026-12-11).
- `firmware_class` path: empty (observed 2026-12-11).
- debugfs mounted. `/sys/kernel/debug/remoteproc/remoteproc0/` lists `carveout_memories coredump crash name recovery resource_table`, with **no `trace0`** while the core is offline (observed 2026-12-11, read as root).
- `sudo -n` works for the `torizon` user. The script was run as root through it (observed 2026-12-11).

## What was stopped or unbound

Nothing. The STOPFILE `/tmp/am62p-stopfile` was empty (0 bytes; observed 2026-12-11). The hello app has no display and drives no I2C or other peripheral of Linux's: it uses the console (here a RAM buffer) and the timer (read from source: [`tests/board/am62p_r5f_hello/README.md`](../tests/board/am62p_r5f_hello/README.md)). The 2026-11-30 unbind of `20010000.i2c` was for the display image's bridge access ([board-test-am62p-r5f.md](board-test-am62p-r5f.md), "Run"; [m3-am62p-runbook.md](m3-am62p-runbook.md) §4), so it does not apply here (inferred).

## The am62p-r5f-run.sh runs

Files copied to the board's `/tmp` with `scp`: `am62p-r5f-run.sh`, `am62p-hello.elf` (sha256 on the board equal to the build's, observed 2026-12-11), `am62p-stopfile`.

Command, run #3 (17:06:34Z) and run #8 (17:08:50Z, after the reboot):

```sh
ssh <board> -- sudo -n sh /tmp/am62p-r5f-run.sh --run-secs 20 /tmp/am62p-hello.elf <index> /tmp/am62p-stopfile
```

`<index>` was `0`. Output of both runs, complete, exit status **2** (observed 2026-12-11):

```
trace buffer missing: /sys/kernel/debug/remoteproc/remoteproc0/trace0
```

There were no `before:`, `trace:` or `dmesg:` lines, and no verdict line. The script stopped at the pre-check, before it read the core state. Afterwards the core was still `offline` with firmware `am62p-mcu-r5f0_0-fw`, and there was no `/tmp/am62p-r5f-run` directory, so no state file was written (observed 2026-12-11, both times).

Run #5 (17:07:41Z), the same command while the core was `running` with the hello image from the manual run (so `trace0` existed). Exit status **3** (observed 2026-12-11):

```
before: state=running firmware=am62p-hello.elf firmware_class.path=
refused: core state is 'running', not offline; this script never stops the core
```

This is the documented refusal of a core that is not offline. It shows that the script's path past the `trace0` check, as far as the state check, works on the board. No state file was written (observed 2026-12-11).

### Script bug: `trace0` checked before the core is booted

- `scripts/am62p-r5f-run.sh` line 283: `[ -f "$trace0" ] || { echo "trace buffer missing: $trace0" >&2; exit 2; }`. This runs before `orig_state` is read and long before `start` is written (read from source, this repository at `7f27a7beaed1`).
- The kernel creates the `traceN` debugfs files while it boots the core (`rproc_fw_boot` -> `rproc_handle_resources`) and removes them at stop (read from source: [am62p-r5f-remoteproc-source.md](am62p-r5f-remoteproc-source.md), §3 row 5). On the board `trace0` is absent while the core is offline and present once it is `running` (observed 2026-12-11, run #4 below).
- So on a real board the start flow can only reach the start when the core is already running, and then it refuses with exit 3. **The start flow can never load an image on this board** (inferred from the two points above and runs #3, #5, #8).
- The host tests [`scripts/am62p-r5f-run.test.sh`](../scripts/am62p-r5f-run.test.sh) and [`scripts/am62p-r5f-run-hello.test.sh`](../scripts/am62p-r5f-run-hello.test.sh) create `trace0` in the fake tree before the run, so they cannot see this (read from source: `: > "$TR"` in their per-case setup, `am62p-r5f-run.test.sh` line 103, `am62p-r5f-run-hello.test.sh` line 104).
- Fix (not made here; scripts are outside this item): after the start, wait until `trace0` appears instead of requiring it before. For example, move the check after `wait_state ... running` with a short poll, and keep "trace buffer missing" as an exit 1 path that still restores the firmware_class path. The fake-sysfs tests should then create `trace0` only when `start` is written (inferred).

## Manual run (the script's steps, without the pre-check)

To learn whether the image and the rest of the route work, run #4 (17:07:10Z to 17:07:33Z, host clock) did by hand, as root, what the script does after its checks, in its order (read from source: `am62p-r5f-run.sh` lines 421 to 470). It wrote `/tmp` to `/sys/module/firmware_class/parameters/path` and `am62p-hello.elf` to `remoteproc0/firmware`, then `start` to `remoteproc0/state`. It copied `trace0` once a second for 21 polls, printed the new `dmesg` lines, and wrote the original (empty) firmware_class path back. **This is not a run of `am62p-r5f-run.sh`.**

Observed 2026-12-11:

```
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path= trace0_exists=no
start: 17:07:11.741036875Z
start-write-exit 0
state: running at 17:07:11.766515272Z trace0_exists=yes
```

R5F trace lines (the bracket is the board's clock when the poll copied the line; the board's `trace0` content verbatim after it):

```
trace[17:07:11.795]: am62px: timer @04800000 TSICR 00000004 -> 00000000 (non-posted)
trace[17:07:11.803]: *** Booting Zephyr OS build v4.5.0 ***
trace[17:07:11.810]: R5F: hello from verdin_am62p/am62p54/mcu_r5f0_0
trace[17:07:12.840]: R5F: tick 1 uptime 1000 ms
trace[17:07:13.870]: R5F: tick 2 uptime 2000 ms
trace[17:07:14.901]: R5F: tick 3 uptime 3000 ms
trace[17:07:15.929]: R5F: tick 4 uptime 4000 ms
trace[17:07:16.957]: R5F: tick 5 uptime 5000 ms
trace[17:07:17.984]: R5F: tick 6 uptime 6000 ms
trace[17:07:19.012]: R5F: tick 7 uptime 7000 ms
trace[17:07:20.039]: R5F: tick 8 uptime 8000 ms
trace[17:07:21.067]: R5F: tick 9 uptime 9000 ms
trace[17:07:22.094]: R5F: tick 10 uptime 10001 ms
trace[17:07:22.101]: R5F: done
state-after-run: running
dmesg: [ 3419.816277] remoteproc remoteproc0: powering up 79000000.r5f
dmesg: [ 3419.817495] remoteproc remoteproc0: Booting fw image am62p-hello.elf, size 364976
dmesg: [ 3419.818028] remoteproc remoteproc0: remote processor 79000000.r5f is now up
after: state=running firmware=am62p-hello.elf firmware_class.path=[] orig=[]
```

- **Tick timing**, observed 2026-12-11: the R5F's own `k_uptime_get` advanced 1000 ms per tick (1000 to 10001 ms over ten ticks). The R5F system timer runs, which the hello README listed as "not checked". The board-side copy times are about 1.03 s apart. That spacing is the poll loop (`sleep 1` plus the copy), not a measurement of the R5F (inferred). The ratio of the R5F's millisecond to the A53's wall clock: not measured: no common time base was read, and the poll granularity is 1 s.
- The timer line `TSICR ... (non-posted)` comes from the SoC boot code before Zephyr's banner (observed 2026-12-11; the source of the line was not looked up).
- The whole run fit in the 64 KB trace buffer with no wrap: 14 lines (observed 2026-12-11).
- After the run the core stayed `running` with firmware `am62p-hello.elf`. As the README says, the firmware name cannot be written back while the core runs, so a reboot was needed (observed 2026-12-11; read from source: [am62p-r5f-run-README.md](../scripts/am62p-r5f-run-README.md)). The firmware_class path was back to empty (observed 2026-12-11).
- The stop path was not tried. A stop was not needed, and a second stop fails on this board ([m3-am62p-runbook.md](m3-am62p-runbook.md)). Whether this image acks `RP_MBOX_SHUTDOWN`: not measured: no stop was written.

## Restore

`am62p-r5f-run.sh restore <statefile>` was not run, because no run wrote a state file: `/tmp/am62p-r5f-run` did not exist after runs #3, #5 and #8 (observed 2026-12-11). Nothing had been stopped or unbound. The restore path on the board: not measured: never reached.

The core was put back by the reboot (run #6, `sudo -n systemctl reboot`, exit 0, 17:07:47Z). The U-Boot environment, the eMMC boot areas and packages were not touched. After the retry (#8) the copied files were removed from the board's `/tmp` (observed 2026-12-11).

## Torizon after the session

Observed 2026-12-11, `sh scripts/am62p-torizon-check.sh --boot-id-before 5a5ce8bf-3509-442a-9f01-faef62293c8f <board>`. The first pass was at 17:08:43Z, after the reboot (`PROC_UPTIME 39.10`). The closing pass at 17:08:55Z, after the retry, follows, exit 0:

```
DATE 2026-12-11T17:08:55Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
BOOT_ID cfe08399-b21d-4ce5-b3ad-9516f9f069b8
PROC_UPTIME 50.95
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

- BOOT_ID before: `5a5ce8bf-3509-442a-9f01-faef62293c8f`. After: `cfe08399-b21d-4ce5-b3ad-9516f9f069b8`. They differ, so the board rebooted (observed 2026-12-11).
- `PROC_UPTIME 50.95`. Same ostree deployment as before. The core is `offline` with its original firmware name (observed 2026-12-11).
- A state snapshot comparison (`scripts/am62p-state-snapshot.sh`): not measured: not taken in this session. The torizon-check lines above match the starting ones except for the boot id, the uptime and the date (observed 2026-12-11).

## What M3-02 still needs

- The run script on a board: **still open**. The script does not reach the start on this board (observed 2026-12-11, exit 2). The route it implements works when done by hand (observed 2026-12-11, run #4). That covers the firmware_class path, the firmware name, `start`, the `trace0` copy and the dmesg lines.
- The R5F hello image, the remoteproc load, the trace buffer console (`ram_console.conf`) and the R5F system timer: shown on the board (observed 2026-12-11).
