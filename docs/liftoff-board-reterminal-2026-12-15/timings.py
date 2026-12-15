#!/usr/bin/env python3
"""Timing table of docs/liftoff-board-reterminal-2026-12-15.md: the 2026-12-14 run and this
session's plain and comp runs, side by side, from the three result.txt files (host script)."""
import os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
docs = os.path.dirname(here)
files = {'12-14': os.path.join(docs, 'liftoff-board-reterminal-2026-12-14', 'result.txt'),
         'plain': os.path.join(here, 'run-plain', 'result.txt'),
         'comp': os.path.join(here, 'run-comp', 'result.txt')}
def load(p):
    d = {}
    for l in open(p):
        m = re.match(r'frame (\d+) (\S+) ', l)
        if m:
            kv = dict(x.split('=', 1) for x in l.split()[3:] if '=' in x)
            d[int(m.group(1))] = (m.group(2), kv)
    return d
D = {k: load(v) for k, v in files.items()}
def us(kv, key):
    v = kv.get(key)
    return '-' if v in (None, '-') else '%.1f' % (int(v) / 1000)
print('Times in us. Single runner run per column, observed (reterminal): `12-14` = 2026-12-14, `plain` / `comp` = 2026-12-15.')
print('advise and engine are medians over 100 iterations; libliftoff apply and test are single samples per frame.\n')
print('| frame | name | advise 12-14 | advise plain | advise comp | engine 12-14 | engine plain | engine comp | apply 12-14 | apply plain | apply comp | test 12-14 | test plain | test comp |')
print('|---|---|' + '---|' * 12)
for i in sorted(D['plain']):
    name = D['plain'][i][0]
    row = []
    for key in ('advise_median_ns', 'engine_median_ns', 'liftoff_apply_ns', 'liftoff_test_ns'):
        for k in ('12-14', 'plain', 'comp'):
            row.append(us(D[k][i][1], key) if i in D[k] else '-')
    print('| %d | `%s` | %s |' % (i, name, ' | '.join(row)))
