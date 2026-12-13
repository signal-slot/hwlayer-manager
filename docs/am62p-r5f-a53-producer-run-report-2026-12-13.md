# M3-03 with the producer on the A53: run report, 2026-12-13

This report starts with step 2 of [`m3-03-a53-producer-design.md`](m3-03-a53-producer-design.md) §10. Later steps add their own sections.

Tags: **observed 2026-12-13** (seen on the board that day), **read from source**, **inferred**, **not measured**. As in the design page, regions are named and their absolute physical addresses are left out; the commands use `$CARVE_BASE` for the base of the region. The ssh destination is shown as `<board>`.

**This is not a display result and not an M3 pass.** Step 2 touches no display register and runs no image.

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
