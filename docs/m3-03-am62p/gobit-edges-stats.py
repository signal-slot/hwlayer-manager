#!/usr/bin/python3
"""Statistics of a GOEDGE trace from gobit-mmap-sample.py (edges mode).

Usage: python3 -I gobit-edges-stats.py gobit-edges.txt [PERIOD_GUESS_US]

Prints the GO set durations (from the sample that first shows the bit set to
the last sample that still shows it: a lower bound), the upper bound with the
two sample gaps added, a 2 ms histogram, and the frame period fitted to the
clear edges. PERIOD_GUESS_US (default 16960) only tells the fit how many
periods lie between two clears; the fitted value is printed.
"""
import statistics as st
import sys
from collections import Counter

guess = float(sys.argv[2]) if len(sys.argv) > 2 else 16960.0
sets, clears, other = [], [], 0
summary = ""
for line in open(sys.argv[1]):
    p = line.split()
    if p and p[0] == "GOSUMMARY":
        summary = line.strip()
    if not p or p[0] != "GOEDGE":
        continue
    before, vb, after, va = int(p[1]), int(p[2], 16), int(p[3]), int(p[4], 16)
    if (vb ^ va) & ~0x20:
        other += 1
    if (vb >> 5 & 1) == (va >> 5 & 1):
        continue
    (sets if va >> 5 & 1 else clears).append((before, after))
print(summary)
print("EDGES set=%d clear=%d changes-of-other-bits=%d" % (len(sets), len(clears), other))
dur, unc = [], []
ci = 0
for sb, sa in sets:
    while ci < len(clears) and clears[ci][1] < sa:
        ci += 1
    if ci == len(clears):
        break
    cb, ca = clears[ci]
    dur.append((cb - sa) / 1e3)
    unc.append(((ca - cb) + (sa - sb)) / 1e3)
print("SETUS n=%d min=%.1f median=%.1f max=%.1f (lower bounds)" % (len(dur), min(dur), st.median(dur), max(dur)))
print("GAPUS median=%.2f max=%.2f (the two sample gaps around a set period)" % (st.median(unc), max(unc)))
print("SETUS-UPPER max=%.1f (longest set period plus its two gaps)" % max(d + u for d, u in zip(dur, unc)))
hist = Counter(int(d // 2000) * 2 for d in dur)
print("HIST-2MS " + " ".join("%d:%d" % (k, hist[k]) for k in sorted(hist)))
ct = [c[1] for c in clears]
iv = [(b - a) / 1e3 for a, b in zip(ct, ct[1:])]
print("CLEAR-TO-CLEAR-US min=%.1f median=%.1f max=%.1f" % (min(iv), st.median(iv), max(iv)))
period = guess
for _ in range(3):
    ks = [round(x / period) for x in iv]
    period = (ct[-1] - ct[0]) / 1e3 / sum(ks)
mult = Counter(ks)
print("PERIOD-US %.2f (%.3f Hz) over %d periods; periods between clears: %s"
      % (period, 1e6 / period, sum(ks), " ".join("%d:%d" % (k, mult[k]) for k in sorted(mult))))
res = [x - k * period for x, k in zip(iv, ks)]
print("INTERVAL-RESIDUAL-US min=%.1f max=%.1f (each clear-to-clear interval against a multiple of the period)" % (min(res), max(res)))
grid = [(c - ct[0]) / 1e3 for c in ct]
gres = [d - round(d / period) * period for d in grid]
print("GRID-RESIDUAL-US min=%.1f max=%.1f (every clear against one grid from the first clear)" % (min(gres), max(gres)))
