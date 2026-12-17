#!/usr/bin/env python3
"""Record of the per-frame join of section 6 of docs/liftoff-board-sweep-rpi5-2026-12-16.md.
Not a repository tool. Usage: python3 -I fake-join.py PRED_DIR RAW_DIR
PRED_DIR: stdout of `liftoff-crosscheck run <chunk> --driver <fake driver> --frame-budget-ms 1000`,
one bcm2712.*.txt per chunk (kept outside the repository: they name host paths).
Board frames with liftoff_apply_ns >= 50000000 are counted as liftoff-timeout."""
import sys, pathlib, re, collections
pred = {}
for f in pathlib.Path(sys.argv[1]).glob('bcm2712.*.txt'):
    sec = None
    for l in f.read_text().splitlines():
        if l.startswith('== '):
            sec = l
        elif sec == '== all frames ==':
            m = re.search(r'model=(\w+) frame=(\S+) class=(\S+)', l)
            if m:
                pred[(m.group(1), m.group(2))] = m.group(3)
raw = pathlib.Path(sys.argv[2])
cols = ['both-accept', 'both-reject', 'liftoff-only', 'not-compared(timeout:liftoff)']
for m in ('structural', 'full'):
    print(f'fake {m} totals: ' + ', '.join(f'{k} {v}' for k, v in sorted(collections.Counter(v for (mm, _), v in pred.items() if mm == m).items())))
for p in ('plain', 'comp'):
    for m in ('structural', 'full'):
        x = collections.defaultdict(collections.Counter)
        for r in sorted(raw.glob(f'run-{p}/*/result.txt')):
            for l in r.read_text().splitlines():
                if not l.startswith('frame '):
                    continue
                n = l.split()[2]
                d = dict(kv.split('=', 1) for kv in l.split()[3:] if '=' in kv)
                a = d.get('liftoff_apply_ns', '-')
                c = 'liftoff-timeout' if a.isdigit() and int(a) >= 50_000_000 else d['class']
                x[c][pred.get((m, n), 'no-prediction')] += 1
        print(f'\n### {p} against fake {m}\n\n| board ({p}) \\ fake {m} | ' + ' | '.join(f'`{c}`' for c in cols) + ' | total |')
        print('|---|' + '---|' * (len(cols) + 1))
        ct = collections.Counter()
        for c in sorted(x):
            ct.update(x[c])
            print(f'| `{c}` | ' + ' | '.join(str(x[c].get(k, '')) for k in cols) + f' | {sum(x[c].values())} |')
        print('| total | ' + ' | '.join(str(ct.get(k, 0)) for k in cols) + f' | {sum(ct.values())} |')
