# am62p-gobit-sample

Board-side, **read-only** sampler of the AM62P DSS video-port **GO bit**, and a
host parser that turns a captured trace into a set-duration figure. It exists
for the two numbers M3-01 still owes (`docs/open-issues.md`, row M3-01: "the GO
bit right after a commit and commit-to-latch latency were not measured"), which
set the M3-03 scene parameters.

- `am62p-gobit-sample.sh` — runs on the board, prints one line per sample.
- `am62p-gobit-stats.py` — runs on the host, prints the statistics and the
  bound that belongs to them.

**Not run on a board.** Both have only been run on the host, the sampler against
a fake `devmem`. No value it prints has been observed on hardware, and the
sampling-resolution limit below has not been met on real silicon either.

```sh
ssh <board> sh -s < scripts/am62p-gobit-sample.sh > gobits.txt
python3 -I scripts/am62p-gobit-stats.py gobits.txt
sh scripts/am62p-gobit-sample.test.sh    # host self-test
```

## The method

The GO bit is `DISPC_VP_CONTROL` bit 5, one per video port. Linux's
`dispc_vp_go_busy()` and `dispc_vp_go()` read and write `GENMASK(5, 5)` of that
register (`docs/am62p-dss-gobit-source.md`, `tidss_dispc.c:1155-1164`; **read
from source**). The hardware clears it when the shadow-to-work copy has
happened, at the vertical front porch, before the vblank interrupt
(**read from source**, same document). So how long the bit stays set after a
commit is a direct read of "the commit has not been copied yet".

The sampler reads the whole 32-bit register in a tight loop and stamps each
read. The parser picks bit 5 out, finds the clear→set and set→clear transitions,
and reports the set durations.

```
ssh <board> sh -s < scripts/am62p-gobit-sample.sh [ADDR] [COUNT] > gobits.txt
```

`ADDR` defaults to the address `scripts/am62p-dss-regdump.sh` reads for
`VP0 CONTROL` (**read from that file**): `vp1` at `0x3020a000`
(`docs/am62p-dss-source.md`, DSS0 at `0x30200000` + `0xa000`) plus
`DISPC_VP_CONTROL` at `0x04` (`tidss_dispc_regs.h` @ v6.6), that is
`0x3020a004`. `VP1 CONTROL` is the same offset from `0x3020b000`. `COUNT` is
the number of samples, default 4000. The same environment overrides as in
`am62p-dss-regdump.sh` work here (`DSS_BASE_VP0`, `DSS_OFF_VP_CONTROL`), and
reach the board only through `ssh <board> env ...`.

The regdump offsets are themselves unchecked until the `regdump-offsets` item
reports. Until then a sample of this register is a pointer for the reader, not
evidence: the address may name a different register than the one meant.

### Output of the sampler

One line per sample, on stdout:

```
GOSAMPLE <monotonic-ns> <0x%08x value>
```

The stamp is a nanosecond reading of whichever clock was used, and `auto`
(the default) takes the finer of the two available:

- `date +%s%N` — nanoseconds. The usual choice, at the cost of being a wall
  clock: an NTP step can move it backwards, and the parser counts samples whose
  stamp goes backwards as out of order and drops them.
- `/proc/uptime` — monotonic from boot, and a shell builtin read, so no extra
  process per sample. But Linux prints it to **centiseconds**, so a loop that
  samples every millisecond lands on the same stamp most of the time and the
  resolution becomes 10 ms, most of a frame. It is still the right choice when
  a monotonic stamp matters more than the resolution.

A `date` without nanosecond support prints a literal `N`, so that path is
checked for digits before it is used; when it fails the sampler falls back to
`/proc/uptime`. `GOSAMPLE_CLOCK=uptime|date|auto` forces one, and reaches the
board through `ssh <board> env GOSAMPLE_CLOCK=uptime ...`. Which clock a trace
used is worth recording with it, because the parser's `INTERVAL` line reads
differently for each. Notes about the run go to stderr, so `> gobits.txt` keeps
the trace clean.

Note that the default stamp is therefore **not** monotonic: it is epoch
nanoseconds from the board's wall clock. A session that needs a monotonic stamp
forces `GOSAMPLE_CLOCK=uptime` and accepts the coarser resolution, and the
report should say which one a trace used.

Read-only throughout: `devmem <addr> 32`, or `devmem2 <addr> w` when `devmem`
is absent. It never writes a register, never installs anything and writes no
files.

### Skipping

As in `am62p-dss-regdump.sh`, a board that cannot be read is not an error. The
sampler prints `GOSAMPLE SKIP: <reason>` and exits 0 when neither `devmem` nor
`devmem2` exists, when `/dev/mem` is not readable, when no usable clock exists,
or when a register read fails — including one in the middle of the run, after
samples have already been printed. The parser counts the `SKIP` lines it is fed
and says so.

Expected reasons on this board: `STRICT_DEVMEM` refusing the DSS range, and the
DSS being owned by the R5F while the M3-03 image runs. The second is the normal
case for M3-03 and is worth knowing before the session: a sample taken while
the R5F owns the registers still only observes, but it races with the R5F's own
writes.

## The resolution limit

**Every figure from this tool is bounded by the sampling interval, and the
interval is milliseconds, not microseconds.** Each sample forks one process
(the read tool). On the host, with a stub read tool that does nothing but print
`0x00000001`, the loop ran at about 2.4 ms per sample (**host**, measured
2026-12-09; not a board, and the AM62P's own `devmem` is not measured here).
That puts the following limits on the numbers, and they are the reason the
parser prints them next to the figures:

- A true set period is **longer** than the sampled duration and **at most** that
  duration plus two sampling intervals. The sampled duration is a lower bound
  within one interval; the parser prints the upper bound too.
- A set period shorter than the interval can fall entirely between two samples
  and be missed. `periods=0` is **not** a claim that the GO bit never went set;
  it means no set period was long enough, or the run was not aligned with the
  commits.
- The parser prints the interval of the trace it was given (`GOSAMPLE
  INTERVAL`), so a reader sees the bound beside the number rather than having
  to know the tool.

The GO set duration is expected to be a small fraction of a frame, so on this
board the honest outcome is an upper bound, not a measurement. What the number
is good for is the M3-03 parameters: they need to know that a commit's latch is
inside one frame and how close to the frame edge it can be, and an upper bound
of a few milliseconds against a 16.7 ms frame does that.

A read may return the shadow or the work copy of `DISPC_VP_CONTROL`; which one
is **not established** by any source in `docs/am62p-dss-gobit-source.md`. If
the read returns the shadow, the trace says nothing about the latch at all. The
session has to say which reading it took, or not claim a duration.

## The parser

```sh
python3 -I scripts/am62p-gobit-stats.py [OPTIONS] [FILE]
```

Reads `FILE`, or stdin. Exit 0 when the input was read (even with no samples
and no transitions), 2 on a usage or read error. Options:

| Option | Meaning |
|---|---|
| `--gobit N` | bit number of the GO bit, default 5 |
| `--commits FILE` | align the commit times, see below |
| `--commit-time-unit us\|ns` | unit of the times in that file, default `us` |
| `--commit-clock-offset-ns N` | added to every commit time, to bring the console clock onto the sampler clock, default 0 |
| `--commit-window-us N` | how far after a commit to look for its latch, default 200000 (the plan's 200 ms latch timeout, `docs/m3-03-test-plan.md` §3.2) |

Output, one `GOSAMPLE <NAME> ...` line per fact:

- `STATS` — lines read, samples parsed, comments, malformed lines, `SKIP`
  lines, out-of-order samples. Malformed lines are listed on stderr, five of
  them, and counted; they never fail the run. A sample whose stamp is behind
  the previous kept one is counted as out of order and dropped; the ones after
  it stay dropped until the stamps pass that point again, so a wall clock that
  was stepped loses the samples inside the step and the count says how many.
- `RANGE`, `VALUES`, `GO` — what the trace holds, including the distinct
  register values seen, which is how a reader sees whether the register moved.
- `INTERVAL` — min, median and max gap between consecutive samples that moved
  apart, in µs, and how many consecutive samples shared a stamp. This is the
  resolution. Consecutive samples sharing a stamp are the clock's granularity
  (centiseconds, with `/proc/uptime`), not an error, and they are left out of
  the gap figures so that they show as a count instead of hiding the limit.
- `SETPERIODS` — how many set periods were found, how many have both ends, how
  many were already set in the first sample (no measurable start), and how many
  were still set at the end of the trace.
- `SETUS` — min, median and max set duration in µs, or `none`.
- `BOUND` — the two bound lines, always printed.

### Aligning the R5F console's commits

`--commits FILE` reads one commit per line: `<time> <label>`, the time first.
Nothing in this repository produces that file today. **Read from source**: the
board test's console carries no timestamps — the `SCENE` and `RESULT` lines of
`tests/board/am62p_r5f/src/scenes.c` and of the `scripts/testdata/am62p-trace/`
fixtures start with their text, and `scripts/am62p-trace-extract.py` adds none.
Two ways to get the file, both host-side:

- a console build that prints `env_now_us()` next to each commit, which the
  M3-03 scenes already have (`tests/board/am62p_r5f_m3_03/src/main.c`), and
- the host's own time for each trace line, which `docs/m3-03-test-plan.md` §3.2
  already asks for ("each read stored with the host's time").

The two clocks are unrelated unless told otherwise: the sampler's stamp is the
board's Linux clock, an R5F `k_uptime_ticks()` value counts from the R5F's own
start, and a host stamp is the host's. `--commit-clock-offset-ns` is that
difference, in nanoseconds, added to every commit time; with it absent the tool
assumes offset 0 and says so on the output. A session that cannot state the
offset should not report a latency.

For each commit the parser takes the first set period at or after it and prints
`set at +N us`, `clear at +N us` and `commit-to-latch <= N us`, or why there is
none. A commit that lands inside a period already going is reported as such and
not counted, because that period belongs to the earlier commit. `COMMITSUMMARY`
gives min, median and max over the matched commits.

These are **upper bounds** on the true commit-to-latch latency: the clear is
seen at the first sample after it, never before, so the true latency is the
printed figure minus at most one sampling interval.

## Test

```sh
sh scripts/am62p-gobit-sample.test.sh
```

Host only: the sampler against a fake `devmem` on `PATH` (which also stands in
for the board's `/dev/mem` check) and the parser on synthetic traces — no
transition, one, many, an open period, malformed lines, `SKIP`-only, and the
commit alignment. It reads no device and needs no board.

## Caveats

- Reading `/dev/mem` while Linux's tidss or the R5F owns the DSS only observes;
  whether the kernel allows the access at all (`STRICT_DEVMEM`) depends on the
  board image.
- The register offsets come from `tidss_dispc_regs.h` @ v6.6 and were not
  checked against the vendor tree or the AM62P TRM (`scripts/am62p-dss-regdump-README.md`).
- The sampler's clock granularity is part of the resolution. With
  `/proc/uptime` it is centiseconds; with `date +%s%N` it is nanoseconds and
  the loop's own speed sets the limit instead. The `INTERVAL` line of the
  parser says which of the two a trace ran into.