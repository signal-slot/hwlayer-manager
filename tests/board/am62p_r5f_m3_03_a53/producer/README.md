# A53 producer for the link probe's ring phase

**Built, not run on a board.** This is the A53 side of §10 step 3 of
[docs/m3-03-a53-producer-design.md](../../../../docs/m3-03-a53-producer-design.md):
a static aarch64 Linux C program that maps the R5F's `.m3_shared` section
through `/dev/mem` and drives the ring phase of the link probe's ring variant
([../../am62p_r5f_m3_03_link/README.md](../../am62p_r5f_m3_03_link/README.md),
"Ring variant"). The probe touches no display register, so nothing it
measures is a display result or an M3 pass.

| File | What it is |
|---|---|
| `m3_a53_ring_producer.c` | The producer. It uses `../m3_shared.h` (layout, ring helpers) and `../m3_ring_probe.h` (the ring phase: PING/PONG argument, sample count, pattern, checksum) |

## What it does

```
m3_a53_ring_producer ADDR [--mem PATH] [--samples N] [--seed X] [--wait-ms MS] [--timeout-ms MS]
```

- `ADDR`: the physical address of `.m3_shared`, the `addr` field of
  `python3 -I scripts/am62p-m3-shared-addr.py zephyr.elf`. It must be page
  aligned. It is the mmap offset in `PATH` (default `/dev/mem`, opened
  `O_RDWR | O_SYNC`). The producer maps `M3_RP_SIZE` (1032192) bytes.
- It waits (`--wait-ms`, default 30000) for `magic` and for `r5f_vsyncs` to
  go up twice with `magic` in place, so that a header left in DDR by an
  earlier run is not taken for a live R5F. Then it checks version, build id,
  size, ring offsets and sizes, buffer offsets, width, height, stride and
  format against its own build, and refuses to go on otherwise.
- It skips old events (`evt_tail = evt_head`), sends HELLO, waits for RESET,
  and then runs the sequence of `../m3_ring_probe.h`: for mode busy and then
  mode vsync, N + 1 PINGs (it sends the next one as soon as it sees the
  PONG), then it answers each of the R5F's N EVT_PINGs with a CMD_PONG. Then,
  for APP_1 and APP_2: ACQUIRE, GRANT, the seeded xorshift32 pattern written
  with aligned 32-bit stores, `DSB ST`, DONE with the FNV-1a checksum of the
  words, and RELEASED with the R5F's checksum. Last comes BYE.
- Every access to the mapping is an aligned 32-bit load or store through a
  `volatile` pointer. The `/dev/mem` mapping of the carve-out is Device
  memory (open question 2, observed 2026-12-13 in
  [the run report](../../../../docs/am62p-r5f-a53-producer-run-report-2026-12-13.md)),
  where unaligned accesses fault. No `memcpy` or `memset` touches it.
- Barriers, from
  [docs/am62p-a53-barrier-source.md](../../../../docs/am62p-a53-barrier-source.md):
  `a53_wmb()` = `DSB ST` after the pixels and the entry, and again after the
  head store. `a53_rmb()` = `DMB LD` after reading the R5F's head
  (`M3_SHARED_BARRIER_CONSUME`). `M3_SHARED_BARRIER_PUBLISH` is `DMB LD`
  then `DSB ST`. The ring helpers of `m3_shared.h` also use PUBLISH before
  the reader's tail store, and there the entry loads have to be ordered
  before the store. `DSB ST` alone does not do that (inferred from the
  barrier study's definitions). On any other target, such as the host test,
  they fall back to C11 fences, and nothing is claimed for the A53.
- Round trips use `CLOCK_MONOTONIC`. During the timed loops it only records.
  Everything is printed after BYE, so stdout does not slow the loops.
- It uses no DRM, opens nothing but `PATH`, and writes only to stdout and
  stderr and into the mapping. On the board it runs from `/tmp`, through
  `scripts/am62p-a53-producer-session.sh`.

Output, in the formats of
[scripts/am62p-a53-ring-summary-README.md](../../../../scripts/am62p-a53-ring-summary-README.md):

- `PROD <us> <op> <buf> <seq>`, one per command (`hello`, `ping`, `pong`,
  `acquire`, `done`, `bye`) and per event (`evt`).
- `PROD <us> pixsum <buf> <seq> sum=0x<8 hex>` before each DONE (the DONE's
  seq).
- `A53 a2r-rtt mode=<busy|vsync> i=<n> ns=<n>`: the A53's own PING-to-PONG
  round trip.
- `A53 r2a-turnaround mode=... i=... ns=...`: from seeing an EVT_PING to its
  CMD_PONG being published.
- One `n= min_ns= median_ns= max_ns=` line per group.
- `A53 pixels app=<n> a53=0x... r5f=0x... ok|FAIL`.
- Last: `PROD summary sent=<n> recv=<n> beat=<n> status=<ok|FAIL>`.

`a53_beat` goes up once per command, and every 10 ms while the producer
waits for an event. Exit status: 0 for `status=ok`, 1 for FAIL (a timeout,
a header that does not match, an unexpected event, a checksum mismatch or a
group short of samples), and 2 for a usage error. `--samples` must equal the
image's `M3_RINGS_SAMPLES` (16 by default on both sides).

## Build for the board (observed 2026-12-13, host only)

From the repository root, on an x86_64 Linux host:

```sh
mkdir -p "$TMPDIR/aarch64"
bash scripts/am62p-aarch64-cc.sh -o "$TMPDIR/aarch64/m3_a53_ring_producer" \
    tests/board/am62p_r5f_m3_03_a53/producer/m3_a53_ring_producer.c \
    -Itests/board/am62p_r5f_m3_03_a53
file "$TMPDIR/aarch64/m3_a53_ring_producer"
```

Observed 2026-12-13, x86_64 Linux host:

- Compiler: the script fetched the Arm GNU Toolchain 14.3.rel1 into
  `$CONNECTED_DEPS_DIR` (`aarch64-none-linux-gnu-gcc (Arm GNU Toolchain
  14.3.Rel1 (Build arm-14.174)) 14.3.1 20250623`). It built with
  `-static -O2 -Wall -Wextra -Werror` and gave no warning.
- `file`: `ELF 64-bit LSB executable, ARM aarch64, version 1 (GNU/Linux),
  statically linked, for GNU/Linux 3.7.0, with debug_info, not stripped`,
  2936232 bytes.
- `objdump -d` shows `dsb st` and `dmb ld` in the producer's code.

It was not run on any board. Whether it works on the Verdin AM62P (the
mapping while the R5F runs, open question 7; the barriers, open question 3;
latency, open question 6) is **not measured**.

## Host build and test

The same source, built with `cc` and run against the host R5F side
(`tests/board/am62p_r5f_m3_03_link/host/ring_host.c` with `src/ring_probe.c`,
the source the image runs), over a file under the test's own temporary
directory:

```sh
cargo test -p composition-twoplane --test m3_03_a53_producer
```

The test checks these things:

- both programs exit 0, the host side prints `RESULT PASS`, and the
  producer's last line is `PROD summary ... status=ok`;
- the formats of the SHARED line, the LAT lines (16 per direction and mode)
  and the PIXELS and PROD lines;
- that the R5F's checksums equal the A53's and the A53's `pixsum` lines;
- that a zeroed section is refused within `--wait-ms`;
- that an unaligned address is a usage error.

On the host, two processes share one coherent memory, and the "cycles" are
nanoseconds of `CLOCK_MONOTONIC`. The test shows the protocol and the line
formats. It says nothing about the A53, the R5F, caches, barriers or
latency.

By hand (observed 2026-12-13, x86_64 Linux host), the summary tool accepts
the two host logs:
`python3 -I scripts/am62p-a53-ring-summary.py r5f.log prod.log` exits 0 and
prints all four LAT groups with 16 samples each and both PIXELS lines `ok`.
These are host figures, not latencies.
