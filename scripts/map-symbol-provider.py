#!/usr/bin/env python3
"""Report which object supplies a symbol in a GNU ld map file (M3-05, C3).

Usage: map-symbol-provider.py [--basename|--full] MAPFILE SYMBOL...
Exit: 0 all found, 1 some symbol not in map, 2 usage/read error.
"""
import re
import sys

ADDR = re.compile(r'^\s+(0x[0-9a-fA-F]+)\s+([A-Za-z_.$][^\s]*)\s*$')
SECT = re.compile(r'^ (\S+)\s*(?:(0x[0-9a-fA-F]+)\s+(0x[0-9a-fA-F]+)\s+(.*\S))?\s*$')
SECT_ADDR_ONLY = re.compile(r'^\s+(0x[0-9a-fA-F]+)\s+(0x[0-9a-fA-F]+)\s+(.*\S)\s*$')
INCL = re.compile(r'^\s+(\S.*?)\s+\((\S+)\)\s*$')


def shorten(path, mode):
    """Print a path as a basename (default) or unchanged; keep archive(member)."""
    if mode == 'full':
        return path
    m = re.match(r'^(.*?)(\([^()]*\))?$', path)
    base = m.group(1).replace('\\', '/').rsplit('/', 1)[-1]
    return base + (m.group(2) or '')


def parse(lines):
    pulled = {}      # member text -> (requirer, symbol)
    defs = {}        # symbol -> list of (obj, section, addr)
    state = None
    member = None
    sect = obj = None
    for raw in lines:
        line = raw.rstrip('\n')
        if line.startswith('Archive member included'):
            state = 'incl'
            continue
        if line.startswith('Memory Configuration') or line.startswith('Discarded input sections'):
            state = None
            continue
        if line.startswith('Linker script and memory map'):
            state = 'map'
            continue
        if state == 'incl':
            if not line.strip():
                member = None
                continue
            if not line.startswith(' ') and not line.startswith('\t'):
                member = line.strip()
                continue
            m = INCL.match(line)
            if m and member:
                pulled[member] = (m.group(1), m.group(2))
                member = None
            continue
        if state == 'map':
            # section header with name on the same line: " .text  0xADDR 0xSIZE obj"
            m = SECT.match(line)
            if m and m.group(2):
                sect, obj = m.group(1), m.group(4)
                continue
            if m and not m.group(2) and not line.startswith('  '):
                sect, obj = m.group(1), None   # long name; data on next line
                continue
            m = SECT_ADDR_ONLY.match(line)
            if m and sect and obj is None:
                obj = m.group(3)
                continue
            m = ADDR.match(line)
            if m and obj and m.group(2) not in ('=', 'PROVIDE'):
                defs.setdefault(m.group(2), []).append((obj, sect, m.group(1)))
    return pulled, defs


def main(argv):
    mode = 'basename'
    args = []
    for a in argv:
        if a == '--basename':
            mode = 'basename'
        elif a == '--full':
            mode = 'full'
        else:
            args.append(a)
    if len(args) < 2:
        sys.stderr.write(__doc__)
        return 2
    try:
        with open(args[0], encoding='utf-8', errors='replace') as f:
            pulled, defs = parse(f)
    except OSError as e:
        sys.stderr.write('map-symbol-provider: %s\n' % e.strerror)
        return 2
    rc = 0
    for sym in args[1:]:
        hits = defs.get(sym)
        if not hits:
            print('SYMBOL %s: not in map' % sym)
            rc = 1
            continue
        obj, sect, addr = hits[0]
        print('SYMBOL %s: %s section %s addr %s' % (sym, shorten(obj, mode), sect, addr))
        if obj in pulled:
            req, rsym = pulled[obj]
            print('  pulled in by %s (%s)' % (shorten(req, mode), rsym))
        for o, s, a in hits[1:]:
            print('  DUPLICATE %s section %s addr %s (first definition wins)' % (shorten(o, mode), s, a))
    return rc


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
