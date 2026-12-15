#!/usr/bin/env python3
# Host script of docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md §5: tallies libliftoff's
# per-plane trial lines in verbose-afbc/driver.err by the set of planes already allocated in the
# same branch of the search. libliftoff c4226a7 indents a "Layer X -> plane P: ..." line by
# 2 * (k + 1) spaces after "libliftoff:" when k layers are already allocated in that branch
# (read from the log's shape, alloc.c step->log_prefix). "has composited layer on top" lines
# (refused before any request) are counted separately.
# Usage: python3 -I tally.py driver.err
import collections
import re
import sys

lines = open(sys.argv[1]).read().split('\n')
starts = [i for i, l in enumerate(lines) if l.startswith('libliftoff: Computing plane allocation')]
names = ['frame 14 combo-5-layers', 'frame 24 combo-rotate-90', 'frame 34 combo-8-layers-beyond-planes']
pat = re.compile(r'^libliftoff:( +)Layer (0x[0-9a-f]+) -> plane (\d+): (.*)$')
for n, a in enumerate(starts):
    b = starts[n + 1] if n + 1 < len(starts) else len(lines)
    stack, c, over = [], collections.Counter(), collections.Counter()
    for l in lines[a:b]:
        m = pat.match(l)
        if not m:
            continue
        k = len(m.group(1)) // 2 - 1
        stack = stack[:k]
        p, res = int(m.group(3)), m.group(4)
        if res.startswith('has composited'):
            over[p] += 1
            continue
        c[(p, tuple(sorted(stack)), res)] += 1
        if res == 'success':
            stack.append(p)
    print('==', names[n] if n < len(names) else 'search %d' % n)
    for (p, ctx, res), cnt in sorted(c.items()):
        print('  plane %d with planes already allocated %s: %s x%d' % (p, list(ctx), res, cnt))
    print('  has composited layer on top: ' + ', '.join('plane %d x%d' % kv for kv in sorted(over.items())))
