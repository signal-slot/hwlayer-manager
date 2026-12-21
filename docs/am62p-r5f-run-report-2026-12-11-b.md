# am62p-r5f-run.sh on the Verdin AM62P: R5F hello and the M3-03 link probe, 2026-12-11 (b)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Second board session of [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run.sh) ([README](../scripts/am62p-r5f-run-README.md)) on a Toradex Verdin AM62P running Torizon OS, the first after the `trace0` fix (the script now waits for `trace0` after `running`). The first session, the same day, is `am62p-r5f-run-report-2026-12-11.md`; there the script stopped with exit 2 before the start.

**Result: the script works on the board.** Both images were loaded, started and captured through the trace buffer by `am62p-r5f-run.sh` itself, exit status **0** for both runs (observed 2026-12-11). This closes the "run script on a board" part of M3-02 as far as the start flow, the trace capture, the firmware_class restore and `restore STATEFILE` with an empty stop file go (inferred from the runs below).

**The probe run used the stub hardware layer.** Image 2 is [`tests/board/am62p_r5f_m3_03_link`](../tests/board/am62p_r5f_m3_03_link/README.md): the M3-03 scenes 9 to 12, the two-plane backend and the engine with `src/hw_stub.c`, a hardware layer that touches no DSS register and reports every commit as latched at once (read from source: that README and `hw_stub.c`). The panel shows nothing of it, the latch timing in its lines is fake, and **it is not an M3-03 board result**. Its `RESULT FAIL` line says nothing about the display (inferred).

Tags: **observed** = seen in this session, 2026-12-11; **read from source** = stated in the linked file; **inferred** = follows from the two; **not measured** = not shown, with the reason. Placeholders: `<board>` is the board's ssh destination from the lease, `<repo>` this repository, `<build-dir>` a build directory under the task's `$TMPDIR`. No network address, host name, serial number, UART path or boot id is in this file; the `BOOT_ID` lines of the torizon checks are replaced by `<omitted>`.

## What ran, in order (host clock, UTC, 2026-12-11)

| # | Host time | What | Exit | Tag |
| --- | --- | --- | --- | --- |
| 1 | 20:31:00Z to 20:31:03Z | `sh scripts/am62p-torizon-check.sh <board>` (starting state) | 0, `TORIZON UP` | observed 2026-12-11 |
| 2 | 20:31:13Z to 20:37:24Z | `west build` of the hello app with `ram_console.conf` | 0 | observed 2026-12-11 |
| 3 | 20:37:24Z to 20:38:21Z | `west build` of the M3-03 link probe | 0 | observed 2026-12-11 |
| 4 | 20:38:43Z to 20:39:00Z | `am62p-r5f-run.sh --run-secs 15 /tmp/am62p-hello.elf 0 /tmp/am62p-stopfile` | **0** | observed 2026-12-11 |
| 5 | 20:39:02Z | `am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` | 0 | observed 2026-12-11 |
| 6 | 20:39:05Z | `sudo -n systemctl reboot` (core left `running` by design) | 0 | observed 2026-12-11 |
| 7 | 20:39:59Z | `sh scripts/am62p-torizon-check.sh --boot-id-before <id> <board>` | 0, `TORIZON UP` | observed 2026-12-11 |
| 8 | 20:40:05Z to 20:40:59Z | `am62p-r5f-run.sh --run-secs 240 /tmp/am62p-m3-03-link.elf 0 /tmp/am62p-stopfile` | **0** | observed 2026-12-11 |
| 9 | 20:41:12Z | `am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` | 0 | observed 2026-12-11 |
| 10 | 20:41:13Z | `sudo -n systemctl reboot` | 0 | observed 2026-12-11 |
| 11 | 20:42:13Z | closing `sh scripts/am62p-torizon-check.sh --boot-id-before <id> <board>` | 0, `TORIZON UP` | observed 2026-12-11 |

## Build

Observed 2026-12-11 on the task's x86_64 Linux host: this repository at `a36eab4db9d3`, Zephyr `v4.5.0` from `$ZEPHYR_WORKSPACE`, Zephyr SDK 1.0.1 from `$ZEPHYR_SDK_INSTALL_DIR`, rustc 1.100.1 with the `armv7r-none-eabihf` target, yakogl `main` at `03b1d7ae2ef9e600478fd2cacdb45503653389e2` (a fresh clone of <https://github.com/signal-slot/yakogl>, passed as `YAKOGL_DIR`). The commands are the ones in the two READMEs:

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir>/hello <repo>/tests/board/am62p_r5f_hello \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR" \
       -DEXTRA_CONF_FILE=ram_console.conf
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir>/probe <repo>/tests/board/am62p_r5f_m3_03_link \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

| Image | `west` exit | RAM | RSC_TABLE | RAM_CONSOLE | `zephyr.elf` size | sha256 |
| --- | --- | --- | --- | --- | --- | --- |
| hello (`ram_console.conf`) | 0 | 27216 B of 12 MB | 68 B | 64 KB of 64 KB | 364896 B | `9b396307f986bb5c048760bbdfab7a2b62c84d63d113f5427f2a42b9bd6da736` |
| link probe | 0 | 4269432 B of 12 MB | 68 B | 16 KB of 64 KB | 1140652 B | `c6c04092b325a6a273c45db1f0c219bccdfd407ed8e78494be9088802a779aac` |

- Both observed 2026-12-11. No compiler or linker warning in either build log. Both ELFs have a 0x44-byte `.resource_table` section (`readelf`). The memory figures equal the ones the two READMEs record.
- The hello image is 80 bytes smaller than the one of the first session (364976 B); the yakogl commit differs (inferred cause, not looked into).
- The hello build took about six minutes of host time, the probe about one (observed 2026-12-11). Why the first was slow: not measured.

## Board and starting state

Observed 2026-12-11, `sh scripts/am62p-torizon-check.sh <board>` at 20:31:03Z, exit 0:

```
DATE 2026-12-11T20:31:03Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  20:31:03 up 10 min,  1 user,  load average: 1.20, 1.17, 0.70
BOOT_ID <omitted>
PROC_UPTIME 613.17
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

- The MCU R5F is `remoteproc0` (`79000000.r5f`), `offline`, firmware `am62p-mcu-r5f0_0-fw` (observed 2026-12-11).
- `sudo -n` works for the `torizon` user; the script ran as root through it. `/tmp` on the board is a tmpfs, and `/tmp/am62p-r5f-run` did not exist before run #4 (observed 2026-12-11).
- Copied to the board's `/tmp` with `scp`: `am62p-r5f-run.sh` (this repository's, unchanged), `am62p-hello.elf`, `am62p-m3-03-link.elf` and `am62p-stopfile`. The sha256 sums on the board equal the build's (observed 2026-12-11). After the reboot of #6 the tmpfs was empty, so the script, the probe image and the stop file were copied again before #8 (observed 2026-12-11).
- The stop file was empty (0 bytes): neither image uses a peripheral that Linux holds (read from source: the two READMEs; the probe has no display path and no I2C or GPIO). Nothing was stopped or unbound (observed 2026-12-11: no `stop:` or `unbind:` line).

## Run 1: R5F hello through am62p-r5f-run.sh

Command (run #4, 20:38:43Z to 20:39:00Z, 17 s host time):

```sh
ssh <board> -- sudo -n sh /tmp/am62p-r5f-run.sh --run-secs 15 /tmp/am62p-hello.elf 0 /tmp/am62p-stopfile
```

Output, verbatim and complete (stdout and stderr together), exit status **0** (observed 2026-12-11):

```
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=
recorded: state=/tmp/am62p-r5f-run/state
start: firmware=am62p-hello.elf dir=/tmp
running
trace: /sys/kernel/debug/remoteproc/remoteproc0/trace0 -> /tmp/am62p-r5f-run/log every 1s, until 15s or a RESULT line
trace: am62px: timer @04800000 TSICR 00000004 -> 00000000 (non-posted)
trace: *** Booting Zephyr OS build v4.5.0 ***
trace: R5F: hello from verdin_am62p/am62p54/mcu_r5f0_0
trace: R5F: tick 1 uptime 1000 ms
trace: R5F: tick 2 uptime 2000 ms
trace: R5F: tick 3 uptime 3000 ms
trace: R5F: tick 4 uptime 4000 ms
trace: R5F: tick 5 uptime 5000 ms
trace: R5F: tick 6 uptime 6000 ms
trace: R5F: tick 7 uptime 7000 ms
trace: R5F: tick 8 uptime 8000 ms
trace: R5F: tick 9 uptime 9000 ms
trace: R5F: tick 10 uptime 10001 ms
trace: R5F: done
state-after-run: running
dmesg: [ 1074.452937] remoteproc remoteproc0: powering up 79000000.r5f
dmesg: [ 1074.454130] remoteproc remoteproc0: Booting fw image am62p-hello.elf, size 364896
dmesg: [ 1074.454651] remoteproc remoteproc0: remote processor 79000000.r5f is now up
dmesg: [ 1079.269990] wlan: mlan0 START SCAN
dmesg: [ 1084.535210] wlan: SCAN COMPLETED: scanned AP count=8
note: no RESULT line in the log after 16 trace copies
firmware: name not restored (core state 'running'; the kernel writes it only while offline; core not stopped on purpose)
restored: firmware=kept firmware_class.path=restored
after: state=running firmware=am62p-hello.elf firmware_class.path=
log: /tmp/am62p-r5f-run/log
state: /tmp/am62p-r5f-run/state (restore units and bindings with: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state)
```

- The restore line is `restored: firmware=kept firmware_class.path=restored`: the firmware_class path is back to empty, and the firmware name stays `am62p-hello.elf` because the core is `running`, as the README says (observed 2026-12-11).
- The `trace:` lines are the hello app's full console: the SoC timer line, the Zephyr banner, the hello line, ten ticks with R5F uptime 1000 to 10001 ms, and `R5F: done`. They equal the first session's manual run, line for line (observed 2026-12-11).
- No `trace buffer missing` line: `trace0` appeared within the script's wait after `running` (observed 2026-12-11). How long that took: not measured (the script prints no time).
- The hello app prints no `RESULT` line, so the capture ran its 15 s and ended with the `note:` line, which the README documents as a normal end with exit 0 (observed 2026-12-11; read from source: the README).
- The `wlan:` dmesg lines are the board's Wi-Fi driver, not the R5F (inferred).

Restore (run #5, 20:39:02Z), exit 0, verbatim:

```
restored: bindings=0 units=0 state=/tmp/am62p-r5f-run/state
```

The state file held only the `elf=`, `fwname=`, `orig_*`, `rproc=` and `log=` lines (empty stop file). `restore` removed it; the directory `/tmp/am62p-r5f-run` stayed, because the log is still in it (observed 2026-12-11; the `rmdir` in the script only removes an empty directory, read from source). The core was then put back by the reboot of #6.

## Run 2: M3-03 link probe (stub hardware layer) through am62p-r5f-run.sh

**Stub hardware layer: not an M3-03 board result.** Nothing was drawn on the panel, no DSS register was written, and every `latched` count and every "presented" in these lines comes from `hw_stub.c`, which latches at once (read from source: [the probe's README](../tests/board/am62p_r5f_m3_03_link/README.md), "Limits"). The vsync is a 16 ms `k_timer` in the probe's `main.c`, not the panel (read from source).

`--run-secs` sizing (read from source: [`m3_03_scenes.c`](../tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c) and the probe's `CMakeLists.txt`): ten `HOLD` states of `TEST_HOLD_MS` = 5000 ms each (50 s), plus `M3_STOP_C_MS` 1000 ms, `M3_STOP_FRAMES` 10 vsyncs twice, the sweep (8 coarse plus 20 fine offsets of `M3_SWEEP_FINE_WINDOW_US` 200 / `M3_SWEEP_FINE_STEP_US` 10) and the bursts, a few seconds at 16 ms a frame. That is about a minute; 240 s left a wide margin, and the script stops at the first `RESULT` line anyway (inferred).

Command (run #8, 20:40:05Z to 20:40:59Z, 54 s host time):

```sh
ssh <board> -- sudo -n sh /tmp/am62p-r5f-run.sh --run-secs 240 /tmp/am62p-m3-03-link.elf 0 /tmp/am62p-stopfile
```

Output, verbatim and complete (stdout and stderr together), exit status **0** (observed 2026-12-11):

```
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=
recorded: state=/tmp/am62p-r5f-run/state
start: firmware=am62p-m3-03-link.elf dir=/tmp
running
trace: /sys/kernel/debug/remoteproc/remoteproc0/trace0 -> /tmp/am62p-r5f-run/log every 1s, until 240s or a RESULT line
trace: am62px: timer @04800000 TSICR 00000004 -> 00000000 (non-posted)
trace: *** Booting Zephyr OS build v4.5.0 ***
trace: m3-03 link probe: stub hardware layer, not a board result
trace: BEGIN hwlayer-manager board test am62p_r5f_m3_03 (scenes 9-12, draft)
trace: SETUP: panel 64x40, safety stride 256, commits 0 latched 0
trace: SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
trace: SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
trace: SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
trace: HOLD 9 producer-stop-a: expect app blue, safety rect left; the magenta half-drawn frame must not appear
trace: SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
trace: HOLD 9 producer-stop-a-restart: expect app green, safety rect left
trace: SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
trace: HOLD 9 producer-stop-b: expect app green, safety rect left; the yellow frame must not appear
trace: SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
trace: SCENE 9 producer-stop-c: stopped for 64 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
trace: HOLD 9 producer-stop-c: expect app yellow, safety rect left
trace: SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
trace: HOLD 9 producer-stop-c-restart: expect app blue, safety rect right
trace: SWEEP 10 offset 0 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 2000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 4000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 6000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 8000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 10000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 12000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 14000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15800 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15810 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15820 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15830 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15840 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15850 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15860 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15870 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15880 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15890 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15900 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15910 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15920 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15930 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15940 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15950 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15960 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15970 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15980 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 15990 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16010 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16020 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16030 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16040 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16050 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16060 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16070 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16080 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16090 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16100 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16110 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16120 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16130 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16140 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16150 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16160 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16170 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16180 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SWEEP 10 offset 16190 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
trace: SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 48 mid-write 0 dropped 0, busy retries 0, commits 102 latched 102, failed runs 0: ok
trace: HOLD 10 flip-sweep: expect app blue, safety rect right
trace: BURST 11 rep 0: presents 3, crossed a frame start no, dropped 0 presented 3, released 4 (expected 3), commits +4 (expected +4), busy retries 0: FAIL
trace: BURST 11 rep 1: presents 3, crossed a frame start no, dropped 0 presented 3, released 4 (expected 3), commits +4 (expected +4), busy retries 0: FAIL
trace: BURST 11 rep 2: presents 3, crossed a frame start no, dropped 0 presented 3, released 4 (expected 3), commits +4 (expected +4), busy retries 0: FAIL
trace: BURST 11 rep 3: presents 3, crossed a frame start no, dropped 0 presented 3, released 4 (expected 3), commits +4 (expected +4), busy retries 0: FAIL
trace: SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: FAIL
trace: HOLD 11 burst: expect app blue, safety rect right; the other application colour must not stay on
trace: SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
trace: HOLD 11 burst-long: expect app blue, safety rect left
trace: FLUSH 12 cache-flush: 5120 bytes, start aligned yes, length aligned yes (line 32 bytes), returned 0: ok
trace: SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
trace: HOLD 12 cache-flush: expect app green, safety rect left
trace: SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
trace: HOLD 12 cache-no-flush: expect app white, safety rect left; photograph decides: all white = no difference from 12a; the old colour or bands of it = the buffer is cached and the clean is needed
trace: FLUSH 12 cache-no-flush: cleaned after the photograph, returned 0
trace: RESULT FAIL (4 checks failed, flush errors 0, vsyncs 3298)
state-after-run: running
dmesg: [   44.198160] remoteproc remoteproc0: powering up 79000000.r5f
dmesg: [   44.201715] remoteproc remoteproc0: Booting fw image am62p-m3-03-link.elf, size 1140652
dmesg: [   44.202839] remoteproc remoteproc0: remote processor 79000000.r5f is now up
dmesg: [   47.937864] wlan: SCAN COMPLETED: scanned AP count=9
dmesg: [   47.940724] wlan: sched scan start
dmesg: [   47.964252] wlan: wfd0 START SCAN
dmesg: [   50.742555] docker0: port 1(vethd9b8601) entered disabled state
dmesg: [   50.743115] veth750d16b: renamed from eth0
dmesg: [   50.926788] docker0: port 1(vethd9b8601) entered disabled state
dmesg: [   50.933041] vethd9b8601 (unregistering): left allmulticast mode
dmesg: [   50.933078] vethd9b8601 (unregistering): left promiscuous mode
dmesg: [   50.933117] docker0: port 1(vethd9b8601) entered disabled state
dmesg: [   51.155338] docker0: port 1(veth0bafe00) entered blocking state
dmesg: [   51.155442] docker0: port 1(veth0bafe00) entered disabled state
dmesg: [   51.155536] veth0bafe00: entered allmulticast mode
dmesg: [   51.158350] veth0bafe00: entered promiscuous mode
dmesg: [   51.159217] docker0: port 1(veth0bafe00) entered blocking state
dmesg: [   51.159252] docker0: port 1(veth0bafe00) entered forwarding state
dmesg: [   51.726902] eth0: renamed from vethc83d1fc
dmesg: [   51.786360] docker0: port 1(veth0bafe00) entered disabled state
dmesg: [   51.788709] docker0: port 1(veth0bafe00) entered blocking state
dmesg: [   51.788750] docker0: port 1(veth0bafe00) entered forwarding state
dmesg: [   53.204509] wlan: SCAN COMPLETED: scanned AP count=9
dmesg: [   53.424893] wlan: sched scan stop
dmesg: [   53.427829] wlan: mlan0 START SCAN
dmesg: [   58.667977] wlan: SCAN COMPLETED: scanned AP count=9
dmesg: [   58.670502] wlan: wfd0 START SCAN
dmesg: [   63.910737] wlan: SCAN COMPLETED: scanned AP count=9
dmesg: [   73.094427] wlan: mlan0 START SCAN
dmesg: [   78.335469] wlan: SCAN COMPLETED: scanned AP count=9
dmesg: [   78.338636] wlan: wfd0 START SCAN
dmesg: [   83.578415] wlan: SCAN COMPLETED: scanned AP count=9
result: RESULT line seen after 53 trace copies
firmware: name not restored (core state 'running'; the kernel writes it only while offline; core not stopped on purpose)
restored: firmware=kept firmware_class.path=restored
after: state=running firmware=am62p-m3-03-link.elf firmware_class.path=
log: /tmp/am62p-r5f-run/log
state: /tmp/am62p-r5f-run/state (restore units and bindings with: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state)
```

### The probe's SCENE, HOLD and RESULT lines (stub)

Taken from the output above, the `trace: ` prefix removed; **stub hardware layer, not a display result** (observed 2026-12-11):

```
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
HOLD 9 producer-stop-a: expect app blue, safety rect left; the magenta half-drawn frame must not appear
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 9 producer-stop-a-restart: expect app green, safety rect left
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
HOLD 9 producer-stop-b: expect app green, safety rect left; the yellow frame must not appear
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 64 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
HOLD 9 producer-stop-c: expect app yellow, safety rect left
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
HOLD 9 producer-stop-c-restart: expect app blue, safety rect right
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 48 mid-write 0 dropped 0, busy retries 0, commits 102 latched 102, failed runs 0: ok
HOLD 10 flip-sweep: expect app blue, safety rect right
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: FAIL
HOLD 11 burst: expect app blue, safety rect right; the other application colour must not stay on
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
HOLD 11 burst-long: expect app blue, safety rect left
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 12 cache-flush: expect app green, safety rect left
SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 12 cache-no-flush: expect app white, safety rect left; photograph decides: all white = no difference from 12a; the old colour or bands of it = the buffer is cached and the clean is needed
RESULT FAIL (4 checks failed, flush errors 0, vsyncs 3298)
```

- The capture ended at the `RESULT` line after 53 trace copies, as the README says (observed 2026-12-11). The board's `/tmp/am62p-r5f-run/log` and a copy of `trace0` taken after the run both held 83 lines, 7392 bytes, so the 16 KB trace buffer did not wrap (observed 2026-12-11).
- `RESULT FAIL (4 checks failed ...)`. The four failed checks are the four `BURST 11 rep` lines: each reports `dropped 0 presented 3, released 4 (expected 3)`; every other `SCENE`, `SWEEP` and `FLUSH` line ends in `ok` (observed 2026-12-11). The burst check expects, for a burst that did not cross a frame start, that two of the three submissions are dropped and one presented (read from source: `burst()` in `m3_03_scenes.c`). With a stub that latches each commit at once, every submission is presented, so those counts cannot hold (inferred). Whether the host fake-panel check passes the same scene with the same constants: not checked in this session.
- `SCENE 10 flip-sweep: period 16000 us` is the probe's `k_timer` period (inferred from `main.c`), not a panel frame period. No GO-bit timing and no commit-to-latch latency were measured: the stub has neither (not measured).
- `HOLD 12 cache-no-flush` asks the photograph to decide; there is no picture of a stub (not measured, by design).
- `__aeabi_memclr4` and the other helpers ran without a fault on the R5F (the sequence reached `RESULT`); which object supplied them is the probe README's link record, not re-read from this build's map (observed 2026-12-11 for the run; the map: not re-checked).

Restore (run #9, 20:41:12Z), exit 0, verbatim:

```
restored: bindings=0 units=0 state=/tmp/am62p-r5f-run/state
```

Afterwards the core was still `running` with firmware `am62p-m3-03-link.elf`, and the firmware_class path was empty (observed 2026-12-11). The reboot of #10 put the core back.

## What the script needs

Nothing to make it start a run: the `trace0` fix works on the board (observed 2026-12-11, runs #4 and #8). Two small points for a later item (inferred; the script was not changed, it is outside this item):

- `restore` removes the state file but leaves `/tmp/am62p-r5f-run` with the log in it. A second run is still accepted (the check is on the state file only, read from source), so this is cosmetic.
- The script prints no time between `running` and the first `trace:` line, so the `trace0` delay after the start stays not measured. A timestamp on the `running` line and on the first copy would measure it.

The stop path, a stop file with real `stop` or `unbind` lines, and exits 1, 4 and 5 on the board: not measured (not exercised in this session).

## Torizon after the session

Observed 2026-12-11, `sh scripts/am62p-torizon-check.sh --boot-id-before <id> <board>` at 20:42:13Z, after the reboot of #10, exit 0 (the boot id given was the one after #6; the line `BOOT_ID` is replaced by `<omitted>`):

```
DATE 2026-12-11T20:42:13Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  20:42:13 up 0 min,  1 user,  load average: 1.77, 0.50, 0.17
BOOT_ID <omitted>
PROC_UPTIME 42.73
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

- The boot id differs from the one before the reboot, so the board rebooted (observed 2026-12-11; the ids are not written here).
- Same ostree deployment and the same remoteproc state as at the start: `remoteproc0` `offline` with firmware `am62p-mcu-r5f0_0-fw` (observed 2026-12-11). The board's `/tmp` held no file of this session afterwards (observed 2026-12-11).
- The check after the first reboot (#7, 20:39:59Z) also printed `TORIZON UP` with the same `remoteproc0` line (observed 2026-12-11).
- The U-Boot environment, the eMMC boot areas and packages were not touched (read from source: the script's README; nothing else was written on the board but `/tmp` and, through the script, the sysfs files it names).

## What M3-02 and M3-03 have from this

- M3-02, the run script on a board: shown for the start flow, the trace-buffer capture, the `RESULT` stop, the firmware_class restore and `restore` with an empty stop file (observed 2026-12-11). Not shown: a stop file with entries, the stop path (not measured).
- M3-03 on the board: **nothing**. The probe ran the M3-03 sequence code on the R5F against a stub; the scenes' display behaviour, the GO bit and the commit-to-latch latency are not measured. The M3-03 app still does not build for the R5F (read from source: [its README](../tests/board/am62p_r5f_m3_03/README.md)).
