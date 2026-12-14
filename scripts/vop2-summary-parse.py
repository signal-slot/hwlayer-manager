#!/usr/bin/env python3
"""vop2-summary-parse.py - parse the VOP2 debugfs window summary text.

Reads the text of the VOP2 debugfs `summary` file (mainline
dri/N/vop2/summary, Rockchip vendor kernel dri/N/summary; formats in
vop2-summary-parse-README.md) from a file or stdin and prints one line per
window. With --expect WIN=afbc|linear it also prints
`VOP2-SUMMARY: PASS|FAIL ...`.

Pure text parser: never opens a device, debugfs, DRM, udev or seat.
Python 3 standard library only.

Exit: 0 ok / PASS, 1 FAIL, 2 usage error or input without window summary.
"""
import argparse
import re
import sys

VP_RE = re.compile(r'^Video Port(\d+): (ACTIVE|DISABLED)\s*$')
WIN_RE = re.compile(r'^ {4}(\S+): (ACTIVE|DISABLED)\s*$')
KV_RE = re.compile(r'^\t(win_id|zpos): (-?\d+)\s*$')
FMT_RE = re.compile(r'^\tformat: (.{4}) (little|big)-endian \(0x([0-9a-fA-F]+)\)(\S*)(.*)$')
RECT_RE = re.compile(r'^\t(src|dst): pos\[(-?\d+), (-?\d+)\] rect\[(\d+) x (\d+)\]\s*$')
REG_RE = re.compile(r'^[0-9a-f]{8}:  [0-9a-f]{8} [0-9a-f]{8} [0-9a-f]{8} [0-9a-f]{8}\s*$')
ALPHA_RE = re.compile(r'glb_alpha\[(0x[0-9a-fA-F]+)\]')


def parse(text):
    """Return (windows, saw_regs). A window is a dict."""
    wins = []
    vp = None
    cur = None
    saw_regs = False
    for raw in text.splitlines():
        line = raw.rstrip('\r')
        if line.startswith('#'):
            continue
        if REG_RE.match(line):
            saw_regs = True
            continue
        m = VP_RE.match(line)
        if m:
            vp = int(m.group(1))
            cur = None
            continue
        m = WIN_RE.match(line)
        if m:
            cur = {'vp': vp, 'name': m.group(1),
                   'enabled': m.group(2) == 'ACTIVE', 'win_id': None,
                   'fourcc': None, 'endian': None, 'afbc': False,
                   'mod': '', 'alpha': None, 'src': None, 'dst': None,
                   'zpos': None}
            wins.append(cur)
            continue
        if cur is None:
            continue
        m = KV_RE.match(line)
        if m:
            cur[m.group(1)] = int(m.group(2))
            continue
        m = FMT_RE.match(line)
        if m:
            cur['fourcc'] = m.group(1)
            cur['endian'] = m.group(2)
            suffix = m.group(4)
            if 'AFBC' in suffix:
                cur['afbc'] = True
                sz = re.search(r'AFBC-(\d+x\d+)', suffix)
                cur['mod'] = sz.group(1) if sz else ''
            elif suffix:
                cur['mod'] = suffix.lstrip('_')
            a = ALPHA_RE.search(m.group(5))
            cur['alpha'] = a.group(1) if a else None
            continue
        m = RECT_RE.match(line)
        if m:
            cur[m.group(1)] = tuple(int(m.group(i)) for i in range(2, 6))
    return wins, saw_regs


def rect(r):
    return '-' if r is None else '%d,%d+%dx%d' % r


def fmt_line(w):
    if w['fourcc'] is None:
        afbc = '-'
    elif w['afbc']:
        afbc = 'on' + ('(%s)' % w['mod'] if w['mod'] else '')
    else:
        afbc = 'off' + ('(%s)' % w['mod'] if w['mod'] else '')
    return ('WINDOW %s vp=%s enabled=%s format=%s afbc=%s src=%s dst=%s zpos=%s'
            % (w['name'], '-' if w['vp'] is None else w['vp'],
               'yes' if w['enabled'] else 'no',
               (w['fourcc'] or '-').replace(' ', '_'), afbc,
               rect(w['src']), rect(w['dst']),
               '-' if w['zpos'] is None else w['zpos']))


def main(argv=None):
    ap = argparse.ArgumentParser(
        description='Parse the VOP2 debugfs window summary (file or stdin).')
    ap.add_argument('file', nargs='?', default='-',
                    help='summary text file, or - for stdin (default)')
    ap.add_argument('--expect', action='append', default=[],
                    metavar='WIN=afbc|linear',
                    help='expected framebuffer kind of window WIN (repeatable)')
    a = ap.parse_args(argv)

    exp = []
    for e in a.expect:
        name, sep, kind = e.partition('=')
        if not sep or not name or kind not in ('afbc', 'linear'):
            print('vop2-summary-parse: bad --expect %r (want WIN=afbc|linear)' % e,
                  file=sys.stderr)
            return 2
        exp.append((name, kind))

    try:
        if a.file == '-':
            text = sys.stdin.read()
        else:
            with open(a.file, encoding='utf-8', errors='replace') as f:
                text = f.read()
    except OSError as e:
        print('vop2-summary-parse: cannot read input: %s' % e.strerror,
              file=sys.stderr)
        return 2

    wins, saw_regs = parse(text)
    if not wins:
        if saw_regs:
            print('vop2-summary-parse: input is a raw register dump (regs / '
                  'active_regs); window state is not derivable without the '
                  'SoC register map. Use the `summary` file.', file=sys.stderr)
        else:
            print('vop2-summary-parse: no "Video PortN" / window lines found; '
                  'the kernel may provide no summary file (see README).',
                  file=sys.stderr)
        return 2

    for w in wins:
        print(fmt_line(w))
    n_en = sum(1 for w in wins if w['enabled'])

    if not exp:
        print('VOP2-SUMMARY: INFO %d windows, %d enabled' % (len(wins), n_en))
        return 0

    by = {}
    for w in wins:
        by.setdefault(w['name'], w)
    bad = []
    for name, kind in exp:
        w = by.get(name)
        if w is None:
            bad.append('%s expected %s but absent from summary' % (name, kind))
        elif not w['enabled'] or w['fourcc'] is None:
            bad.append('%s expected %s but not enabled' % (name, kind))
        elif (kind == 'afbc') != w['afbc']:
            bad.append('%s expected %s got %s' %
                       (name, kind, 'afbc' if w['afbc'] else 'linear'))
    if bad:
        print('VOP2-SUMMARY: FAIL ' + '; '.join(bad))
        return 1
    print('VOP2-SUMMARY: PASS %d expectation(s): %s' %
          (len(exp), ', '.join('%s=%s' % e for e in exp)))
    return 0


if __name__ == '__main__':
    sys.exit(main())
