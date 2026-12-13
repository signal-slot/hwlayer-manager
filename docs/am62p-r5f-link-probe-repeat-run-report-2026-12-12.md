# M3-03 link probe, six more runs on the Verdin AM62P MCU R5F, 2026-12-12 (addendum)

Addendum to the [2026-12-12 link-probe report](am62p-r5f-link-probe-run-report-2026-12-12.md), which had one board run with `mid-write 1` at scene 10 offset 15950 us. This session ran the same probe ([`tests/board/am62p_r5f_m3_03_link`](../tests/board/am62p_r5f_m3_03_link/README.md), stub hardware layer, no display driver) six more times through [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run-README.md), driven by [`scripts/am62p-r5f-repeat-runs.sh`](../scripts/am62p-r5f-repeat-runs-README.md) as the [runbook](am62p-r5f-linkprobe-repeat-runbook.md) says. The aim was to see how often scene 10's flip sweep reports a mid-write frame.

**Result: all six runs printed `RESULT PASS (scenes 9-12, flush errors 0, ...)`, and all six had a scene 10 mid-write: 1, 3, 3, 2, 2 and 3 mid-write frames, 14 in total, always at offsets 15930 to 15950 us** (observed 2026-12-12). Three of the six runs (2, 3 and 6) had three adjacent mid-write offsets. That contradicts items 1 and 2 of the [scene 10 source note](am62p-r5f-scene10-mid-write-source.md)'s "What would contradict the explanation" list (see [Checks](#checks-against-the-scene-10-note)).

**This is not a display result.** The probe's hardware layer is a stub that touches no display register and draws nothing. Its vsync is a Zephyr `k_timer`, not a display frame start (read from source: the probe README). Nothing here measures the display or real vsync, and nothing counts toward M3: not measured.

Tags: **observed 2026-12-12** = seen in this session on the board (UTC date of the session); **read from source** = stated in the linked file; **inferred** = follows from the two and is not shown by a run; **not measured: <reason>** = not shown. No board address, host name, serial number or UART path is in this file. `<board>` is the board's ssh destination from the lease, and `<build-dir>` is a directory under the task's `$TMPDIR`.

## Build

Observed 2026-12-12 on the task's x86_64 Linux host, repository at `6aaea176a55a` (`main`; the stub fix `stub.latched` is at `src/hw_stub.c:43` and set in `hw_stub_vsync()` at `src/hw_stub.c:125`, read from source):

- Zephyr `v4.5.0` (`41d10b597304`), west v1.5.0 from the Zephyr virtual environment, Zephyr SDK 1.0.1 (`arm-zephyr-eabi-gcc` 14.3.0), rustc 1.100.1 (`20ddd0171 2026-11-25`)
- yakogl `main` at `5fea93dc1c54d68125d7e8397e3d8fe5bcd27dc9` (a fresh clone in the machine's dependency cache, passed as `ZEPHYR_EXTRA_MODULES=<yakogl>/driver`; none of its display drivers is enabled, read from source: the probe README)
- the probe README's command, `west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir>/probe ...`, with no extra conf file (the 2026-12-12 report used none either; `ram_console.c` is built from the probe's own configuration)

`west build` exited 0 (15:42:20Z to 15:47:38Z; observed 2026-12-12). The device-tree step printed the three `unknown vendor prefix 'yakogl'` notes, and there was no compiler or linker warning (observed 2026-12-12). Memory use: RAM 4270824 B of 12 MB (33.94%), ATCM 288 B, RSC_TABLE 68 B, RAM_CONSOLE 16 KB (observed 2026-12-12). RAM is 1392 B more than the 4269432 B of the 2026-12-12 build, and the image is 1151996 B against 1140624 B there (observed 2026-12-12). The repository moved from `b3223c80001b` to `6aaea176a55a`, and yakogl from `a499d96d` to `5fea93dc`. Which change accounts for the difference: not measured.

| Image | `zephyr.elf` sha256 (installed as `am62p-m3-03-link.elf`; the driver compared it on the host and on the board, observed 2026-12-12) |
| --- | --- |
| M3-03 link probe, this session | `2ccb28e62aa7cd575ff1252d9a9070cbd0a3d6965ff68aedf36b91ba71595608` |
| M3-03 link probe, 2026-12-12 report (from that report) | `de474137046312672fe07d4c419027cbe10b1950afd9ed42bf8ab43c8bddcec0` |

## Session

One command (observed 2026-12-12; driver exit 0, every `run-<i>.exit` 0):

```sh
sh scripts/am62p-r5f-repeat-runs.sh --board "$AM62P_SSH_DEST" "$TMPDIR/am62p-m3-03-link.elf" 6 0 -- --run-secs 240
```

- Before the session the board had been up 13 minutes, Torizon was up and the core was `offline` (observed 2026-12-12). The driver therefore did not reboot before run 1. It rebooted before each of runs 2 to 6 and once more after run 6.
- Before each of runs 2 to 6, `am62p-torizon-check.sh --boot-id-before` printed `TORIZON UP` with a new boot id, at `PROC_UPTIME` 44.06, 47.26, 44.17, 43.63 and 46.74 s (checks at 15:50:00Z, 15:52:02Z, 15:54:01Z, 15:56:01Z and 15:58:02Z; observed 2026-12-12). Runs 2 to 6 therefore started less than a minute after boot. Their `dmesg:` lines show the R5F booted at about 46 to 50 s, with docker restarting a container's network at about 55 to 62 s, inside the run (observed 2026-12-12). Run 1 started on a board up about 13.5 minutes (`dmesg` 812.8 s; observed 2026-12-12).
- Each run: `sudo -n sh /tmp/am62p-r5f-run.sh --run-secs 240 /tmp/am62p-m3-03-link.elf 0` (no stop file). Every run script printed `result: RESULT line seen after 54 trace copies` and 84 `trace:` lines, and loaded `am62p-m3-03-link.elf, size 1151996` (observed 2026-12-12).
- A state snapshot ([`am62p-state-snapshot.sh`](../scripts/am62p-state-snapshot-README.md)) taken before the session and again after the driver's final reboot compared `SAME` (observed 2026-12-12). No file was left in `/lib/firmware`, `firmware_class.path` was empty, and the remoteproc read `state=offline firmware=am62p-mcu-r5f0_0-fw`.
- Serial console: the serial resource was leased, but the probe's console is the remoteproc trace buffer, and the serial console was not used or read in this session. Serial output: not measured.
- Camera: one photograph of the panel during run 1 showed the Linux-side demo UI that was already on the panel (observed 2026-12-12). The stub image draws nothing, so the photograph shows only that the probe changed nothing visible. It is not display evidence.

## Per-run scene 10 table

Runs 1 to 6 are observed 2026-12-12 in this session. The last row is quoted from the [2026-12-12 link-probe report](am62p-r5f-link-probe-run-report-2026-12-12.md) (observed 2026-12-12 there, one run, an earlier build) and is not a run of this session. "Boundary" is the lowest offset that reads `before`.

| Run | Run exit | RESULT line | Scene 10 before / mid-write / dropped | Mid-write offsets (us) | Last `dropped` / boundary (us) | Tag |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0 | `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3350)` | 25 / 1 / 22 | 15940 | 15930 / 15950 | observed 2026-12-12 |
| 2 | 0 | `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3351)` | 24 / 3 / 21 | 15930, 15940, 15950 | 15920 / 15960 | observed 2026-12-12 |
| 3 | 0 | `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3351)` | 24 / 3 / 21 | 15930, 15940, 15950 | 15920 / 15960 | observed 2026-12-12 |
| 4 | 0 | `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3350)` | 24 / 2 / 22 | 15940, 15950 | 15930 / 15960 | observed 2026-12-12 |
| 5 | 0 | `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3350)` | 24 / 2 / 22 | 15940, 15950 | 15930 / 15960 | observed 2026-12-12 |
| 6 | 0 | `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3351)` | 24 / 3 / 21 | 15930, 15940, 15950 | 15920 / 15960 | observed 2026-12-12 |
| 2026-12-12 report (from that report) | 0 | `RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3349)` | 24 / 1 / 23 | 15950 | 15940 / 15960 | observed 2026-12-12, that report |

In this session (observed 2026-12-12):

- Runs with a mid-write: 6 of 6. Mid-write frames: 14 over 6 x 48 = 288 sweep offsets, all at 15930 us (3 runs), 15940 us (6 runs) and 15950 us (5 runs) (observed 2026-12-12).
- In every run, every `SCENE`, `SWEEP`, `BURST` and `FLUSH` line ended `ok`, except the informational `FLUSH 12 cache-no-flush: cleaned after the photograph, returned 0` line, which is the same as in the 2026-12-12 report. All four `BURST 11` lines read `released 3 (expected 3)` and end `ok`. Scene 10 read `commits 102 latched 102, failed runs 0` in every run.
- `busy retries` was 0 in every scene 10 line except run 2: `SWEEP 10 offset 15930 us: before 0 mid-write 1 dropped 0, busy retries 1: ok`, and its `SCENE 10` total `busy retries 1` (observed 2026-12-12).

The same table from [`am62p-sweep-summary.py --boundary --cross-run`](../scripts/am62p-sweep-summary-README.md) on the six `run-<i>.log` files (exit 0) gave the same totals and offsets (observed 2026-12-12). Its `RESULT` column showed `line seen after 54 trace copies` for every log, not the probe's `RESULT PASS` line. The run script's own `result: RESULT line seen ...` line comes after the probe's line in the log, and the tool keeps the last line that contains `RESULT` (inferred from the output; a finding for that tool, not changed here). The `RESULT` lines above are copied from the logs.

Note added afterwards (2026-12-12, host-side, not a board observation): the `RESULT` parsing in that tool was fixed after this report was written; see the [sweep summary README](../scripts/am62p-sweep-summary-README.md). The observed figures in this report are unchanged.

## Checks against the scene 10 note

These are the items of "What would contradict the explanation" in the [scene 10 source note](am62p-r5f-scene10-mid-write-source.md), checked against the six runs. The per-run result is observed 2026-12-12; the meaning is inferred.

| Item of the note | Found in this session |
| --- | --- |
| 1. Hit at a coarse offset, or more than about 20 us from the `dropped`/`before` boundary | No coarse hit. Runs 2, 3 and 6 hit 30 us below their boundary (15930 us with boundary 15960 us). `am62p-sweep-summary.py --boundary` prints `CONTRADICTS item 1, 2` for those three and `CONSISTENT` for runs 1, 4 and 5 (observed 2026-12-12) |
| 2. More than two hits in a run, or non-adjacent hits | Runs 2, 3 and 6 have three hits each, adjacent on the 10 us grid (observed 2026-12-12) |
| 3. No `dropped`-to-`before` change, or out of order | Not found: every run reads `dropped`, then `mid-write`, then `before` by rising offset (observed 2026-12-12) |
| 4. A hit with a `FAIL` | Not found: all 14 mid-write `SWEEP` lines end `ok` (observed 2026-12-12) |
| 5. Hit with `irq_lock` held across the window | Not tested: it needs a probe change, which is outside this item |
| 6. Same hit offset in every run | Not found as sets: `--cross-run` printed `CROSSRUN CONSISTENT (... distinct 3 of 6 runs)` (observed 2026-12-12). 15940 us is a hit in all six runs of this session, and 15950 us in five of them and in the 2026-12-12 run. The note calls this item weak |

What this means (inferred, not measured): the note bounded the mid-write window W at "at most about 20 us" from the single 2026-12-12 run. Three runs here show three adjacent hit offsets, so in those runs the window spanned at least two 10 us steps, more than 20 us on the sweep's grid, or the vsync phase moved between sweep steps within one run. These runs cannot tell those two apart. The hit offsets, the boundary (15950 us in run 1, 15960 us in runs 2 to 6 and in the 2026-12-12 run) and the ordering otherwise fit the note's picture of a window just below the vsync. The note's account of the window's position is not contradicted, but its width bound is.

Another inference, from six runs only: run 1, on a board up 13 minutes, had one hit, as did the 2026-12-12 run on a board up 44 minutes (from that report). Runs 2 to 6 started within a minute of boot, with docker still bringing up a container, and had two or three hits each. That would fit a longer `ce_present` path or more interrupt load on the R5F soon after boot. Nothing here shows that the A53 side's boot activity reaches the R5F's timing, so the cause is not measured. The runs are not independent samples (each boot state differs), and N is small. "6 of 6 runs" is a count for these runs, not a rate.

## Not measured

- The display, real vsync and the DSS GO bit: the stub latches at its own `k_timer` and touches no register (read from source: the probe README). Not measured.
- Anything toward M3: the M3-03 display scenes 9 to 12 still need the display path (yakogl B1 to B5). Not measured.
- The length of the mid-write window in microseconds, the thread wake-up latency and the timer jitter: the sweep has a 10 us grid and no cycle counter is read in the window. Not measured.
- The cause of the extra hits in runs 2, 3 and 6, and of the different hit count between a fresh boot and a board up for minutes: inferred at most (above), not measured.
- A per-offset probability: six runs, each after its own boot. Not measured.
- Real DMA-done interrupts: not measured.

## Run logs

Each block below is one run's `SCENE` lines, all 48 `SWEEP 10` lines and the `RESULT` line, copied from that run's trace buffer. The 84 `trace:` lines of each run also hold the `HOLD`, `BURST`, `FLUSH` and banner lines; those match the 2026-12-12 report's lines except the figures noted above (observed 2026-12-12).

### Run 1: console lines

Every `SCENE` line, all 48 `SWEEP 10` lines and the `RESULT` line of the trace buffer, verbatim with the `trace: ` prefix removed; run script exit 0 (observed 2026-12-12):

```
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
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
SWEEP 10 offset 15940 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15950 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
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
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 25 mid-write 1 dropped 22, busy retries 0, commits 102 latched 102, failed runs 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3350)
```

### Run 2: console lines

Every `SCENE` line, all 48 `SWEEP 10` lines and the `RESULT` line of the trace buffer, verbatim with the `trace: ` prefix removed; run script exit 0 (observed 2026-12-12):

```
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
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
SWEEP 10 offset 15930 us: before 0 mid-write 1 dropped 0, busy retries 1: ok
SWEEP 10 offset 15940 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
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
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 24 mid-write 3 dropped 21, busy retries 1, commits 102 latched 102, failed runs 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3351)
```

### Run 3: console lines

Every `SCENE` line, all 48 `SWEEP 10` lines and the `RESULT` line of the trace buffer, verbatim with the `trace: ` prefix removed; run script exit 0 (observed 2026-12-12):

```
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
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
SWEEP 10 offset 15930 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15940 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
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
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 24 mid-write 3 dropped 21, busy retries 0, commits 102 latched 102, failed runs 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3351)
```

### Run 4: console lines

Every `SCENE` line, all 48 `SWEEP 10` lines and the `RESULT` line of the trace buffer, verbatim with the `trace: ` prefix removed; run script exit 0 (observed 2026-12-12):

```
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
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
SWEEP 10 offset 15940 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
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
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 24 mid-write 2 dropped 22, busy retries 0, commits 102 latched 102, failed runs 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3350)
```

### Run 5: console lines

Every `SCENE` line, all 48 `SWEEP 10` lines and the `RESULT` line of the trace buffer, verbatim with the `trace: ` prefix removed; run script exit 0 (observed 2026-12-12):

```
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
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
SWEEP 10 offset 15940 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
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
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 24 mid-write 2 dropped 22, busy retries 0, commits 102 latched 102, failed runs 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3350)
```

### Run 6: console lines

Every `SCENE` line, all 48 `SWEEP 10` lines and the `RESULT` line of the trace buffer, verbatim with the `trace: ` prefix removed; run script exit 0 (observed 2026-12-12):

```
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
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
SWEEP 10 offset 15930 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15940 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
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
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 24 mid-write 3 dropped 21, busy retries 0, commits 102 latched 102, failed runs 0: ok
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 12 cache-no-flush: status 0 (expected 0), commits 205 latched 205 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3351)
```

## Back on Torizon

The driver's last step rebooted the board. Its final check at 16:00:01Z printed `TORIZON UP` with the core `offline` (observed 2026-12-12). After it came the state snapshot (read only), its removal from the board's `/tmp`, and then this check as the last action of the session: `sh scripts/am62p-torizon-check.sh <board>`, 16:00:26Z, exit 0, observed 2026-12-12. The board stayed on its Torizon boot chain throughout: the image was loaded by remoteproc under Torizon, and nothing touched the U-Boot environment, the eMMC boot areas, overlays or ostree (observed 2026-12-12). The boot id value is replaced by `<omitted>`:

```
DATE 2026-12-12T16:00:26Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  16:00:26 up 1 min,  1 user,  load average: 1.53, 0.52, 0.19
BOOT_ID <omitted>
PROC_UPTIME 68.83
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```
