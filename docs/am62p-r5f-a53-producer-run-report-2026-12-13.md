# M3-03 with the producer on the A53: run report, 2026-12-13

This report starts with step 2 of [`m3-03-a53-producer-design.md`](m3-03-a53-producer-design.md) §10. Later steps add their own sections.

Tags: **observed 2026-12-13** (seen on the board that day), **read from source**, **inferred**, **not measured**. As in the design page, regions are named and their absolute physical addresses are left out; the commands use `$CARVE_BASE` for the base of the region. The ssh destination is shown as `<board>`.

**This is not a display result and not an M3 pass.** Step 2 touches no display register and runs no image. Step 3 runs the link probe's ring variant: the probe touches no display register; this is not a display result and not an M3 pass.

## Step 2: /dev/mem check

Board: Verdin AM62P under Torizon OS 7.6.1, kernel `6.6.138-7.6.1` (observed 2026-12-13, `uname -r`).

### Method (all read-only)

- No image was loaded or started. Nothing was written to `/dev/mem` or to the carve-out. No DRM, udev, seat, device-tree, boot-chain or U-Boot change. No reboot.
- The check script was piped to `sudo python3 -` over ssh from the host (stdin, never stored on the board), so nothing was left under `/tmp`.
- Mappings are `PROT_READ`, `MAP_SHARED`, one page (4096 bytes) at the first page of the region. The script calls libc `mmap` through ctypes (Python's `mmap` module cannot give a raw address on a read-only map). Each access test runs in a forked child so a signal is attributable.

Commands (`<board>` is the lease's ssh destination; `$CARVE_BASE` is the base of region 1 as found in step b):

```
ssh <board> -- 'uname -r; for d in /sys/class/remoteproc/*; do echo $d $(cat $d/name) $(cat $d/state); done'
ssh <board> -- 'sudo sh -c "cd /sys/firmware/devicetree/base; od -An -tx1 <r5f node>/memory-region; od -An -tx1 reserved-memory/memory@*/reg; od -An -tx1 reserved-memory/memory@*/phandle; grep reserved /proc/iomem"'
ssh <board> -- 'sudo sh -c "zcat /proc/config.gz | grep -E \"CONFIG_(DEVMEM|STRICT_DEVMEM|IO_STRICT_DEVMEM)[ =]|IO_STRICT_DEVMEM is not\""'
ssh <board> -- 'sudo python3 - $CARVE_BASE' < devmem-page-check.py     # script kept on the host only
scripts/am62p-torizon-check.sh <board>
```

### (a) Core state

| Fact | Value | Tag |
|---|---|---|
| remoteproc entries on the board | one (the MCU R5F core, found by its `name` file, as `scripts/am62p-r5f-run.sh` does) | observed 2026-12-13 |
| its `state` | `offline` before and after the check | observed 2026-12-13 |

No image ran during the check.

### (b) Region 1 (firmware carve-out)

| Fact | Value | Tag |
|---|---|---|
| The MCU R5F node's `memory-region` lists two phandles; the second one's `reserved-memory` node is `no-map`, `shared-dma-pool`, size 15 MiB (0xf00000) | region 1, the firmware carve-out | observed 2026-12-13 |
| The first phandle's node is 1 MiB (0x100000), `no-map` | region 0, the vring DMA pool | observed 2026-12-13 |
| Both sit next to each other (region 0 immediately below region 1) | as the design describes them | observed 2026-12-13; matches `am62p-r5f-remoteproc-source.md` §4 (read from source) |
| `/proc/iomem` lists the range around both regions as one `reserved` resource, not as System RAM | no RAM claim on region 1 | observed 2026-12-13 |
| A second R5F cluster's node refers to two other `no-map` regions | not used here | observed 2026-12-13 |

### (c) open, mmap and access

| Test | Result | Tag |
|---|---|---|
| `open("/dev/mem", O_RDONLY)` as root | succeeds | observed 2026-12-13 |
| `open("/dev/mem", O_RDWR\|O_SYNC)` as root (the design's flags; nothing was written) | succeeds | observed 2026-12-13 |
| `mmap` one page of region 1, `PROT_READ`, with either descriptor | succeeds (no errno) | observed 2026-12-13 |
| aligned 32-bit read at offset 0 | succeeds; the value is non-zero (stale content of RAM; not interpreted) | observed 2026-12-13 |
| unaligned 32-bit read at offset 1 (child process) | **killed by SIGBUS**, with either descriptor | observed 2026-12-13 |
| 64-byte read at offset 0 (libc `memcpy`-style, child) | succeeds | observed 2026-12-13 |
| 64-byte read at offset 1 (child) | **killed by SIGBUS** | observed 2026-12-13 |

### Kernel configuration

`/proc/config.gz` exists (observed 2026-12-13).

| Option | Value | Tag |
|---|---|---|
| `CONFIG_DEVMEM` | `y` | observed 2026-12-13 |
| `CONFIG_STRICT_DEVMEM` | `y` | observed 2026-12-13 |
| `CONFIG_IO_STRICT_DEVMEM` | not set | observed 2026-12-13 |

As `zcat /proc/config.gz` printed them: `CONFIG_DEVMEM=y`, `CONFIG_STRICT_DEVMEM=y`, `# CONFIG_IO_STRICT_DEVMEM is not set` (observed 2026-12-13).

This agrees with the 2026-12-11 record in [`m3-03-am62p-report-2026-12-11.md`](m3-03-am62p-report-2026-12-11.md) (read from source).

### (d) Naming the attribute

- Empirical: an unaligned access that faults with SIGBUS cannot be a Normal-memory mapping on arm64 Linux user space (Normal memory, cacheable or not, allows unaligned accesses there), so the mapping is Device. Aligned 32-bit and 64-byte aligned reads work. **inferred** from the observed 2026-12-13 results and general Arm architecture knowledge.
- Kernel path expected for `6.6.138` (`drivers/char/mem.c` `mmap_mem` calls `phys_mem_access_prot`; `arch/arm64/mm/mmap.c` returns `pgprot_noncached` when `pfn_is_map_memory()` is false, and a `no-map` range is not in the linear map): this is **inferred** from general kernel knowledge. This item did not read that kernel's source. The `devmem-kernel-source` item of the plan is the place that reads it. The same path would explain why `O_SYNC` made no difference. `pgprot_noncached` on arm64 is Device-nGnRnE (inferred); the observation alone does not tell the Device sub-type apart.
- `STRICT_DEVMEM=y` did not refuse the range: the range is not System RAM, which is the case the option allows (inferred; the observed open and mmap success is the evidence).

### Consequences for the design (inferred)

- §5 "Mapping of `.m3_shared`": the `/dev/mem` route is open, and rpmsg is not needed for the mapping.
- The producer must use only aligned 32- or 64-bit accesses on the mapping. No `memcpy` with unaligned head or tail, and no unaligned struct member.
- Device mapping stores are not cacheable on the A53 side, so 12b/12c are about the R5F's side and the ordering of the A53's stores, not about A53 cache maintenance. Whether the R5F sees the A53's stores in order and in time is **not measured**.
- Read-only mapping success says nothing about a write mapping while the R5F runs (open question 7 stays open), and nothing about timing (open question 6, **not measured**).

### Torizon state

The board was not rebooted. Boot time before the check and uptime after it (about 50 minutes) agree, and `am62p-torizon-check.sh` printed the line below on 2026-12-13 (observed 2026-12-13). Nothing was left under `/tmp` (the script came over stdin; a listing of `/tmp` showed only the systemd private directories).

```
SYSTEMD running
REMOTEPROC remoteproc0 ... state offline
TORIZON UP
```

### Verdicts

DEVMEM ALLOWED
MAPPING: Device

## Step 3: ring variant of the link probe with the A53 producer

Board: the same Verdin AM62P under Torizon OS 7.6.1 (`7.6.1-build.38`), kernel `6.6.138-7.6.1`, MCU R5F core `offline` before the session (observed 2026-12-13, `scripts/am62p-torizon-check.sh`).

**The probe touches no display register; this is not a display result and not an M3 pass.** The scenes after the ring phase run against the probe's stub hardware layer, as on 2026-12-12; their `RESULT` line says nothing about a display. The `vsync` of the ring phase is the probe's own timer tick, not a display vsync.

### Limits kept (design §5)

- No DRM use, no change to udev, seat, device tree, boot chain or U-Boot. The producer opens only `/dev/mem` and maps only the `.m3_shared` section.
- Everything copied to the board lived in `/tmp/am62p-a53-producer-session` and `/tmp/am62p-r5f-run`; `restore` removed both before the reboot, and `/tmp` held only the systemd private directories afterwards (observed 2026-12-13, `ls /tmp` after `TORIZON UP`).

### Image and producer build (observed 2026-12-13, x86_64 Linux host)

- Zephyr `v4.5.0` (`41d10b597304`), west v1.5.0, Zephyr SDK 1.0.1 (`arm-zephyr-eabi-gcc` 14.3.0), yakogl `main` checked out at `837305c42bae` (the commit of the build-only record in `tests/board/am62p_r5f_m3_03_link/README.md`), this repository at `698a3281`.
- Command: the README's ring-variant `west build` with `-DM3_A53_RINGS=ON` and defaults otherwise (`M3_RINGS_SAMPLES` 16, `M3_RINGS_HELLO_MS` 45000). The link succeeded with no warning; the memory table showed `M3_SHARED: 1008 KB of 2 MB (49.22%)` and `RAM_CONSOLE: 32 KB of 64 KB`.
- `zephyr.elf`: 1179632 bytes, sha256 `4a2cac87f0d1…`. `readelf -l` lists `.m3_shared`'s own `PT_LOAD` with `FileSiz 0`, `MemSiz 0xfc000`, `RW`, alignment 65536.
- `python3 -I scripts/am62p-m3-shared-addr.py zephyr.elf --carveout <firmware carve-out>` printed `M3_SHARED addr <M3_SHARED_ADDR> size 1032192 section-align 65536` and exited 0. `<M3_SHARED_ADDR>` is the value recorded in the link probe README (the last 2 MiB of the firmware carve-out).
- Producer: `bash scripts/am62p-aarch64-cc.sh -o m3_a53_ring_producer tests/board/am62p_r5f_m3_03_a53/producer/m3_a53_ring_producer.c -Itests/board/am62p_r5f_m3_03_a53`. The script fetched the Arm GNU Toolchain 14.3.rel1 into the dependency cache (checksum `OK`). `file`: `ELF 64-bit LSB executable, ARM aarch64, ... statically linked`, 2936232 bytes, sha256 `b42624aedea1…`.

### Commands

`<board>` is the lease's ssh destination.

```
export AM62P_SSH=<board>
sh scripts/am62p-a53-producer-session.sh run --run-secs 150 --out "$OUT" \
    "$BUILD/zephyr/zephyr.elf" "$TMPDIR/aarch64/m3_a53_ring_producer" -- <M3_SHARED_ADDR>
grep -v '^BEGIN hwlayer-manager board test' "$OUT/run.log" > "$OUT/run.nobegin.log"
python3 -I scripts/am62p-a53-ring-summary.py "$OUT/run.nobegin.log" "$OUT/producer.out"
sh scripts/am62p-a53-producer-session.sh restore
sh scripts/am62p-torizon-check.sh <board>
```

### First attempt: the run script never started (observed 2026-12-13)

The first `run` (14:14 UTC) printed `RUN-EXIT timeout` and `PRODUCER-EXIT 1`. The producer said (the `# observed` note is added here):

```
m3_a53_ring_producer: no live R5F in 30000 ms (magic 0xffffffff, vsyncs 4294967295)    # observed 2026-12-13
PROD summary sent=0 recv=0 beat=0 status=FAIL
```

On the board, `run.out` was empty, there was no `run.exit`, no `/tmp/am62p-r5f-run` state directory, and the core was still `offline`: the backgrounded run script had been killed before it wrote anything. Three probes over ssh (a plain `( ... ) &`, the same under `setsid`, and one with `sudo -n`) each tried to write a file 4 s after the ssh session closed; none of the files appeared, so Torizon's logind ends a session's processes when the ssh session closes (observed 2026-12-13; the cause is inferred from that, `logind.conf` was only read, not changed). The probe files were removed. No image had started, so no reboot was needed before the second attempt.

**Fix (code change needed to run):** `scripts/am62p-a53-producer-session.sh` now keeps the ssh that runs `am62p-r5f-run.sh` open in the background on the host for the whole run, waits until the board's `run.out` exists before it starts the producer, and waits for that ssh after the run ends (it kills it on a timeout). The dry-run test's fake `ssh` answers the new `run.out` check; `sh scripts/am62p-a53-producer-session-dryrun.test.sh` prints `ALL OK`. The session README says the same.

### Second attempt: the run (observed 2026-12-13)

Session from 14:22:57 to 14:24:22 UTC. Session output:

```
SETUP
RUN-START
PRODUCER-START
WAIT
COLLECT
RUN-EXIT 0
PRODUCER-EXIT 0
```

Exit statuses: `am62p-r5f-run.sh` 0 (it stopped at the `RESULT` line, "after 63 trace copies"), producer 0, session script 0 (observed 2026-12-13). The kernel accepted the image with its zero-size `.m3_shared` load segment: `remoteproc remoteproc0: remote processor 79000000.r5f is now up`.

Trace lines (from `run.log`; `LAT` samples in the table below; the `# observed` notes are added here and are not part of the trace):

```
RING cal: pmu 80000679 cycles over 2500020 timer cycles at 25000000 Hz (busy wait 100 ms): 800000 cycles per ms    # observed 2026-12-13
SHARED off=0xd00000 size=1032192 attr=normal-noncacheable,region=5,nreg=16,dracr=0x0308
RING waiting for HELLO (45000 ms), 16 samples per group    # observed 2026-12-13
RING HELLO seq 1: epoch 1
PIXELS app=1 a53=0x74436ff1 r5f=0x74436ff1 ok
RING pixels app=1: 512000 bytes read with 32-bit loads in 23041422 cycles    # observed 2026-12-13
PIXELS app=2 a53=0x790ac786 r5f=0x790ac786 ok
RING pixels app=2: 512000 bytes read with 32-bit loads in 23083344 cycles    # observed 2026-12-13
RING done: hello yes, bye yes, lat a2r busy 16 r2a busy 16 a2r vsync 16 r2a vsync 16, pixels ok 2 FAIL 0, badcmd 0, epoch 1
RESULT PASS (scenes 9-12, flush errors 0, vsyncs 3349)
```

All lines in this block: observed 2026-12-13. The `RESULT` line belongs to the stub scenes that follow the ring phase; it is not a display result and not an M3 pass.

- `SHARED`: the section sits 0xd00000 above the resource table, in MPU region 5 of 16, read back as Normal non-cacheable (`DRACR 0x0308`), the springboard's existing `LINK_SHM` region (observed 2026-12-13). This is the configured attribute, not a bus measurement.
- Core clock: 800000 PMU cycles per ms against the 25 MHz system timer, that is 800 MHz (observed 2026-12-13, one calibration).
- R5F read of each 512000-byte application buffer with 32-bit loads from the non-cacheable section: 23041422 and 23083344 cycles, about 28.8 ms each (observed 2026-12-13; the ms value is computed from the calibration).

Producer summary lines (`producer.out`, observed 2026-12-13):

```
A53 header ok: magic 0x4853334d version 1 build_id 0x20261213 size 1032192
A53 pixels app=1 a53=0x74436ff1 r5f=0x74436ff1 ok
A53 pixels app=2 a53=0x790ac786 r5f=0x790ac786 ok
A53 a2r-rtt mode=busy n=16 min_ns=3655 median_ns=3965 max_ns=6240
A53 a2r-rtt mode=vsync n=16 min_ns=14445875 median_ns=16003180 max_ns=16004025
A53 r2a-turnaround mode=busy n=16 min_ns=1000 median_ns=1010 max_ns=27911
A53 r2a-turnaround mode=vsync n=16 min_ns=740 median_ns=885 max_ns=1990
PROD summary sent=72 recv=71 beat=144 status=ok
```

The producer printed 145 `PROD <us> ...` lines (74 commands, 71 events), among them `PROD 792389 pixsum 1 69 sum=0x74436ff1` and `PROD 840215 pixsum 2 71 sum=0x790ac786` (observed 2026-12-13).

### Latency (open question 6)

`scripts/am62p-a53-ring-summary.py` reads only the text after the last `BEGIN hwlayer-manager board test` line of the run log. The ring variant prints its ring phase before the scenes' `BEGIN` line, so on the raw `run.log` the tool found no `SHARED`, `LAT` or `PIXELS` line and exited 1. The summary below was made from a copy of `run.log` with the one `BEGIN` line removed (command above); it exited 0 with "Verdict: all parts present, pixels ok." (observed 2026-12-13). The tool was not changed.

Ring summary, R5F PMU at 800 MHz, every sample a round trip on the R5F's clock (`basis=rt`), 16 samples per group, one run (all observed 2026-12-13):

| direction | mode | count | min cyc | median cyc | max cyc | min µs | median µs | max µs | tag |
|---|---|---|---|---|---|---|---|---|---|
| a2r (A53 ring write as the R5F reads it) | busy | 16 | 1407 | 1497 | 7565 | 1.76 | 1.87 | 9.46 | observed 2026-12-13 |
| a2r | vsync-drained | 16 | 11554604 | 12800631.5 | 12801138 | 14443.25 | 16000.79 | 16001.42 | observed 2026-12-13 |
| r2a (R5F event as the A53 sees it) | busy | 16 | 1225 | 1452 | 21321 | 1.53 | 1.81 | 26.65 | observed 2026-12-13 |
| r2a | vsync-drained | 16 | 12800739 | 12802263 | 12802751 | 16000.92 | 16002.83 | 16003.44 | observed 2026-12-13 |

What the figures mean:

- Both directions are round trips measured on the R5F alone. The A53 and R5F clocks are unrelated, so no one-way time was measured. Half the busy round trip gives about 0.94 µs (a2r) and 0.91 µs (r2a) one way: **inferred**, assuming a symmetric path, which is not shown.
- Busy-poll round trips are about 1.8 to 1.9 µs at the median, with single outliers of 9.46 µs (a2r, sample 2) and 26.65 µs (r2a, sample 8) (observed 2026-12-13). The cause of the outliers (Linux scheduling of the producer is the obvious candidate) is not measured.
- Vsync-drained round trips are one tick of the probe's 16 ms timer, because the R5F takes only entries published before the tick (observed 2026-12-13: medians 16000.79 µs and 16002.83 µs). Halving them gives no one-way time: the wait for the next tick dominates (inferred). The first a2r vsync sample, 14443.25 µs, started part-way through a tick (inferred).
- The A53's own view (`CLOCK_MONOTONIC`, observed 2026-12-13): PING-to-PONG round trip median 3965 ns in busy mode (3655 to 6240 ns), 16003180 ns in vsync mode; from seeing an EVT_PING to publishing its CMD_PONG median 1010 ns (busy) and 885 ns (vsync). The A53's round trip includes its own `DSB ST` and polling and is not comparable sample by sample with the R5F's (inferred).

### Pixels

Both application buffers (APP_1 and APP_2, 640 x 400 RGB565, 512000 bytes each), written by the A53 through the `/dev/mem` Device mapping with aligned 32-bit stores and `DSB ST` while the R5F ran, then checksummed (FNV-1a) by the R5F with 32-bit loads from its Normal non-cacheable region: **both checksums equal** (`PIXELS app=1 ... ok`, `PIXELS app=2 ... ok`, and the A53's `pixsum` lines agree), observed 2026-12-13, one run. So the A53 could write the carve-out while the R5F ran (open question 7), and the pixels arrived intact in this run. One clean run is evidence for the barriers (open question 3), not proof.

### Not measured

- Anything about a display, the DSS, or scenes 9 to 12 on the real display path.
- One-way latency across the two cores (no common clock).
- A repeat of the run; any rate or distribution beyond these 16 samples per group.
- The cause of the busy-mode outliers; latency under load on the A53.
- The Device sub-type of the A53 mapping, and what the interconnect does with the R5F's non-cacheable reads beyond the checksum result.

### Restore and Torizon state

`sh scripts/am62p-a53-producer-session.sh restore` ran right after the session (14:24 to 14:25 UTC): it ran `am62p-r5f-run.sh restore` on the recorded state (the core was left `running`, as the run script does by design), removed both `/tmp` directories, rebooted with `systemctl reboot`, and polled `am62p-torizon-check.sh --boot-id-before` until it printed:

```
REBOOT
TORIZON UP
```

Exit 0 (observed 2026-12-13). A separate `scripts/am62p-torizon-check.sh <board>` right after (14:25:26 UTC) printed `OS_ID torizon`, `OS_VERSION_ID 7.6.1-build.38`, `OSTREE * torizon ...`, `SYSTEMD running`, `REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw` and, after the reboot:

TORIZON UP 2026-12-13 (after the final reboot, `scripts/am62p-torizon-check.sh`)

The board is back on its Torizon boot chain; no boot-chain setting was changed at any point.

### Step 3 verdicts

- RING PHASE: complete (HELLO, 64 `LAT` samples, 2 `PIXELS ok`, BYE, `badcmd 0`), observed 2026-12-13.
- PIXELS: intact (2 of 2 checksums equal), observed 2026-12-13.
- The probe touches no display register; this is not a display result and not an M3 pass.

### Raw LAT samples

All observed 2026-12-13, one run; `cyc` are R5F PMU cycles and `µs` the same values at 800000 cycles per ms.

| i | a2r busy cyc | a2r busy µs | r2a busy cyc | r2a busy µs | a2r vsync cyc | a2r vsync µs | r2a vsync cyc | r2a vsync µs |
|---|---|---|---|---|---|---|---|---|
| 1 | 2251 | 2.813 | 1290 | 1.612 | 11554604 | 14443.255 | 12802322 | 16002.902 |
| 2 | 7565 | 9.456 | 1281 | 1.601 | 12801003 | 16001.253 | 12802079 | 16002.598 |
| 3 | 1595 | 1.993 | 1234 | 1.542 | 12801107 | 16001.383 | 12802751 | 16003.438 |
| 4 | 1879 | 2.348 | 1576 | 1.970 | 12800888 | 16001.110 | 12802223 | 16002.778 |
| 5 | 1737 | 2.171 | 1946 | 2.432 | 12800471 | 16000.588 | 12801043 | 16001.303 |
| 6 | 1503 | 1.878 | 1763 | 2.203 | 12799445 | 15999.306 | 12802303 | 16002.878 |
| 7 | 1411 | 1.763 | 1505 | 1.881 | 12801055 | 16001.318 | 12802129 | 16002.661 |
| 8 | 1493 | 1.866 | 21321 | 26.651 | 12800503 | 16000.628 | 12802201 | 16002.751 |
| 9 | 1467 | 1.833 | 1241 | 1.551 | 12801138 | 16001.422 | 12802455 | 16003.068 |
| 10 | 1417 | 1.771 | 1225 | 1.531 | 12800259 | 16000.323 | 12800739 | 16000.923 |
| 11 | 1537 | 1.921 | 1239 | 1.548 | 12799327 | 15999.158 | 12802747 | 16003.433 |
| 12 | 1409 | 1.761 | 1664 | 2.080 | 12801061 | 16001.326 | 12801620 | 16002.025 |
| 13 | 1413 | 1.766 | 1227 | 1.533 | 12800760 | 16000.950 | 12802527 | 16003.158 |
| 14 | 1407 | 1.758 | 1808 | 2.260 | 12800845 | 16001.056 | 12802635 | 16003.293 |
| 15 | 1501 | 1.876 | 1441 | 1.801 | 12800441 | 16000.551 | 12800989 | 16001.236 |
| 16 | 1437 | 1.796 | 1463 | 1.828 | 12799195 | 15998.993 | 12802635 | 16003.293 |
