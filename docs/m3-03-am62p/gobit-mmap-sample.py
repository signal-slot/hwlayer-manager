#!/usr/bin/python3
"""Read-only in-process sampler of one 32-bit DSS register (the VP CONTROL
register, for its GO bit, bit 5), through a read-only mmap of /dev/mem.

Usage (on the board, as root): gobit-mmap-sample.py ADDR COUNT [full|edges]

Session tool of the 2026-12-11 AM62P session. It exists because the board
image has no devmem tool, and a process per read is too slow to see a GO
period. It never writes a register and writes no file.

full:  one "GOSAMPLE <monotonic-ns> <0x%08x>" line per sample, the format of
       scripts/am62p-gobit-sample.sh, for scripts/am62p-gobit-stats.py.
edges: only the first and last sample and, at every change of the value, the
       sample before it and the sample that shows it, as
       "GOEDGE <ns-before> <0x-before> <ns-after> <0x-after>", then a
       "GOSUMMARY samples=<n> span_ns=<n> max_gap_ns=<n>" line.
"""
import mmap, os, sys, time
from array import array

addr = int(sys.argv[1], 0)
count = int(sys.argv[2])
mode = sys.argv[3] if len(sys.argv) > 3 else "full"
pg = mmap.PAGESIZE
fd = os.open("/dev/mem", os.O_RDONLY | os.O_SYNC)
m = mmap.mmap(fd, pg, mmap.MAP_SHARED, mmap.PROT_READ, offset=addr & ~(pg - 1))
reg = memoryview(m).cast("I")
idx = (addr & (pg - 1)) // 4
ts = array("Q", bytes(8 * count))
vs = array("I", bytes(4 * count))
now = time.monotonic_ns
for i in range(count):
    vs[i] = reg[idx]
    ts[i] = now()
out = sys.stdout
if mode == "full":
    for i in range(count):
        out.write("GOSAMPLE %d 0x%08x\n" % (ts[i], vs[i]))
else:
    out.write("GOSAMPLE %d 0x%08x\n" % (ts[0], vs[0]))
    gap = 0
    for i in range(1, count):
        d = ts[i] - ts[i - 1]
        if d > gap:
            gap = d
        if vs[i] != vs[i - 1]:
            out.write("GOEDGE %d 0x%08x %d 0x%08x\n" % (ts[i - 1], vs[i - 1], ts[i], vs[i]))
    out.write("GOSAMPLE %d 0x%08x\n" % (ts[-1], vs[-1]))
    out.write("GOSUMMARY samples=%d span_ns=%d max_gap_ns=%d\n" % (count, ts[-1] - ts[0], gap))
