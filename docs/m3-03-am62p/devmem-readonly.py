#!/usr/bin/python3
# Read-only stand-in for busybox "devmem ADDR 32": one 32-bit read through a
# read-only mmap of /dev/mem. It refuses a value argument (never writes).
import mmap, os, sys
if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "32"):
    sys.exit("usage: devmem ADDR [32]  (read only)")
a = int(sys.argv[1], 0)
pg = mmap.PAGESIZE
fd = os.open("/dev/mem", os.O_RDONLY | os.O_SYNC)
m = mmap.mmap(fd, pg, mmap.MAP_SHARED, mmap.PROT_READ, offset=a & ~(pg - 1))
print("0x%08X" % memoryview(m).cast("I")[(a & (pg - 1)) // 4])
