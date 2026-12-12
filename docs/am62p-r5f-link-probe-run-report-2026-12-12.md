# am62p-r5f-run.sh on the Verdin AM62P: the M3-03 link probe after the burst fix, 2026-12-12

Board rerun of the M3-03 link probe ([`tests/board/am62p_r5f_m3_03_link`](../tests/board/am62p_r5f_m3_03_link/README.md)) through [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run.sh) ([README](../scripts/am62p-r5f-run-README.md)), after its stub was changed so that a commit latches only at the stub's vsync timer interrupt (the probe README, section "Burst release count"). The earlier board runs of the probe are in [2026-12-11 (b)](am62p-r5f-run-report-2026-12-11-b.md) and [2026-12-12 (stop file)](am62p-r5f-stop-run-report-2026-12-12.md); both ended `RESULT FAIL` on the four `BURST 11` lines with `released 4 (expected 3)`.

**Result: `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3349)`, and all four `BURST 11` lines end `ok` with `released 3 (expected 3)`** (observed 2026-12-12). `am62p-r5f-run.sh` exited 0, `restore` exited 0, and after a reboot `scripts/am62p-torizon-check.sh` printed `TORIZON UP` (observed 2026-12-12).

**This is not a display result.** The probe's hardware layer is a stub that touches no display register and draws nothing; its `HOLD` lines name what a panel would show, but there is no panel output to photograph (read from source: the probe README). Nothing here measures the M3-03 display behaviour: not measured.

Tags: **observed** = seen in this session, 2026-12-12; **read from source** = stated in the linked file; **inferred** = follows from the two; **not measured: <reason>** = not shown. No address of the board, host name, serial number or UART path is in this file; `<board>` is the board's ssh destination from the lease, `<build-dir>` a directory under the task's `$TMPDIR`.

## Build

Observed 2026-12-12 on the task's x86_64 Linux host, repository at `b3223c80001b` (`main`, which contains the stub fix: `stub.latched` at `src/hw_stub.c:43`, set in `hw_stub_vsync()` at `src/hw_stub.c:125`, read from source):

- Zephyr `v4.5.0` (`41d10b597304`), west v1.5.0 from the Zephyr virtual environment, Zephyr SDK 1.0.1, rustc 1.100.1
- yakogl `main` at `a499d96dbeddd0f97ae48874419ce82ec2eb37a9` (fresh shallow clone, passed as `ZEPHYR_EXTRA_MODULES=<yakogl>/driver`; none of its display drivers is enabled, read from source: the probe README)
- command as in the probe README, `west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir>/probe ...`

`west build` exited 0 (04:26:13Z to 04:26:35Z, about 22 s of host time; observed 2026-12-12). The device-tree step printed the three `unknown vendor prefix` notes the README mentions; there was no compiler or linker warning (observed 2026-12-12). Memory use was the same as in the README's 2026-12-11 table (RAM 4269432 B of 12 MB, ATCM 288 B, RSC_TABLE 68 B, RAM_CONSOLE 16 KB; observed 2026-12-12).

| Image | `zephyr.elf` sha256 (the same on the host and on the board after `scp`, observed 2026-12-12) |
| --- | --- |
| M3-03 link probe | `de474137046312672fe07d4c419027cbe10b1950afd9ed42bf8ab43c8bddcec0` |

## Runs

The core was `offline` before the run, on a board that had been up 44 minutes (observed 2026-12-12). The script and the image were copied to the board's `/tmp` with `scp`; all steps ran as `ssh <board> -- sudo -n ...`, and the exit codes are those of the ssh command, which returns the script's (inferred).

| # | Host time (UTC) | Step | Exit |
| --- | --- | --- | --- |
| 1 | 04:26:47Z to 04:27:42Z (55 s) | `am62p-r5f-run.sh --run-secs 240 /tmp/am62p-m3-03-link.elf 0` (no stop file) | 0 |
| 2 | 04:27:46Z | `am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` | 0 |
| 3 | 04:27:50Z | `systemctl reboot` (the core is left `running`; a second image needs a reboot, read from source: the script README) | 0 |
| 4 | 04:29:26Z | `scripts/am62p-torizon-check.sh --boot-id-before <id> <board>` | 0 |

No serial console was leased: the trace buffer was the only console (observed 2026-12-12). Serial console output: not measured: no serial resource in this session.

### Run 1: script output

Verbatim except the 84 `trace:` lines (below) and two `dmesg:` lines about a Wi-Fi scan, unrelated to the R5F (observed 2026-12-12, exit 0):

```
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=
recorded: state=/tmp/am62p-r5f-run/state
start: firmware=am62p-m3-03-link.elf dir=/tmp
running
state-after-run: running
dmesg: [ 2702.528155] remoteproc remoteproc0: powering up 79000000.r5f
dmesg: [ 2702.531430] remoteproc remoteproc0: Booting fw image am62p-m3-03-link.elf, size 1140624
dmesg: [ 2702.532764] remoteproc remoteproc0: remote processor 79000000.r5f is now up
result: RESULT line seen after 54 trace copies
firmware: name not restored (core state 'running'; the kernel writes it only while offline; core not stopped on purpose)
restored: firmware=kept firmware_class.path=restored
after: state=running firmware=am62p-m3-03-link.elf firmware_class.path=
log: /tmp/am62p-r5f-run/log
state: /tmp/am62p-r5f-run/state (restore units and bindings with: /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state)
```

### Run 1: trace buffer

The 84 `trace:` lines, verbatim with the `trace: ` prefix removed (observed 2026-12-12). The first is the script's own note; the other 83 are the probe's console, the same 83 lines that `/tmp/am62p-r5f-run/log` held after the run (`wc -l`, observed 2026-12-12).

```
/sys/kernel/debug/remoteproc/remoteproc0/trace0 -> /tmp/am62p-r5f-run/log every 1s, until 240s or a RESULT line
am62px: timer @04800000 TSICR 00000004 -> 00000000 (non-posted)
*** Booting Zephyr OS build v4.5.0 ***
m3-03 link probe: stub hardware layer, not a board result
BEGIN hwlayer-manager board test am62p_r5f_m3_03 (scenes 9-12, draft)
SETUP: panel 64x40, safety stride 256, commits 0 latched 0
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
HOLD 9 producer-stop-a: expect app blue, safety rect left; the magenta half-drawn frame must not appear
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 9 producer-stop-a-restart: expect app green, safety rect left
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
HOLD 9 producer-stop-b: expect app green, safety rect left; the yellow frame must not appear
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
HOLD 9 producer-stop-c: expect app yellow, safety rect left
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
HOLD 9 producer-stop-c-restart: expect app blue, safety rect right
SWEEP 10 offset 0 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 2000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 4000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 6000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 8000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 10000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 12000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 14000 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15800 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15810 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15820 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15830 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15840 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15850 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15860 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15870 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15880 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15890 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15900 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15910 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15920 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15930 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15940 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15950 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15960 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 15970 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 15980 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 15990 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16010 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16020 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16030 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16040 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16050 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16060 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16070 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16080 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16090 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16100 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16110 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16120 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16130 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16140 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16150 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16160 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16170 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16180 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SWEEP 10 offset 16190 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 24 mid-write 1 dropped 23, busy retries 0, commits 102 latched 102, failed runs 0: ok
HOLD 10 flip-sweep: expect app blue, safety rect right
BURST 11 rep 0: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 1: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 2: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
BURST 11 rep 3: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
HOLD 11 burst: expect app blue, safety rect right; the other application colour must not stay on
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
HOLD 11 burst-long: expect app blue, safety rect left
FLUSH 12 cache-flush: 5120 bytes, start aligned yes, length aligned yes (line 32 bytes), returned 0: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 12 cache-flush: expect app green, safety rect left
SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 12 cache-no-flush: expect app white, safety rect left; photograph decides: all white = no difference from 12a; the old colour or bands of it = the buffer is cached and the clean is needed
FLUSH 12 cache-no-flush: cleaned after the photograph, returned 0
RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3349)
```

### Restore (step 2)

Verbatim, exit 0 (observed 2026-12-12). There was no stop file, so nothing was stopped or unbound and nothing needed restoring.

```
restored: bindings=0 units=0 state=/tmp/am62p-r5f-run/state
```

## What the run shows

- **BURST 11 passes.** All four `BURST 11 rep N` lines read `dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok`, and `SCENE 11 burst` and `SCENE 11 burst-long` end `ok` (observed 2026-12-12). They match the fixed-stub lines of the host reproducer in the probe README (read from source: the probe README, "Burst release count"). So the `released 4 (expected 3)` of the two earlier board runs came from the old stub, as that README inferred; with the fixed stub it does not occur on the board (inferred from this run and the earlier two).
- **`RESULT PASS`**, every `SCENE`, `SWEEP`, `BURST` and `FLUSH` line ends `ok` (observed 2026-12-12). Ten `HOLD` lines were printed: five in scene 9 (`a`, `a-restart`, `b`, `c`, `c-restart`), one in 10, two in 11, two in 12 (counted from the lines above).
- **Scene 10 saw one mid-write frame start on the board.** At offset 15950 us the sweep printed `before 0 mid-write 1 dropped 0`, and the summary reads `before 24 mid-write 1 dropped 23` (observed 2026-12-12). The probe README's host reproducer under the fixed stub never sees one (`mid-write 0`) and expected that the board's `k_timer` interrupt could fall between two writes (read from source: the probe README). This run shows it happening once in 48 offsets (observed 2026-12-12); whether it repeats at the same offset in other runs: not measured: one run only.
  - Addendum: six more runs of the probe later the same day, all with a scene 10 mid-write (offsets 15930 to 15950 us), are in [the link-probe repeat report](am62p-r5f-link-probe-repeat-run-report-2026-12-12.md) (observed 2026-12-12).
- The run took 3349 stub vsyncs and the `RESULT` line arrived after 54 trace copies (observed 2026-12-12), against 3299 vsyncs and 53 copies in the 2026-12-12 stop-file run under the old stub (read from source: [the stop-file report](am62p-r5f-stop-run-report-2026-12-12.md)).
- `HOLD` states: no photograph, because the stub draws nothing (read from source: the probe README). Camera judgement: not measured: no display output exists for this image.

## What is not shown

- Not measured: anything about the display, the DSS GO bit, or the commit-to-latch latency. The stub latches at its own `k_timer` and touches no register (read from source: the probe README).
- Not measured: the M3-03 image itself (`tests/board/am62p_r5f_m3_03`), which still does not build against unpatched yakogl (read from source: that app's README). The scratch-patched M3-03 image was not run in this item.
- Not measured: repeatability; this is one run.

## Back on Torizon

The board was rebooted in step 3 so that the core is `offline` again for the next user (a core left `running` cannot take a second image; read from source: the script README). The board stayed on its Torizon boot chain throughout: the image was loaded by remoteproc under Torizon (observed 2026-12-12). `sh scripts/am62p-torizon-check.sh --boot-id-before <id> <board>`, 04:29:26Z, exit 0; the `BOOT_ID` line is replaced by `<omitted>`, and it differed from the one read before the run, so the board rebooted (observed 2026-12-12):

```
DATE 2026-12-12T04:29:26Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  04:29:26 up 1 min,  1 user,  load average: 1.48, 0.55, 0.20
BOOT_ID <omitted>
PROC_UPTIME 78.41
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```
