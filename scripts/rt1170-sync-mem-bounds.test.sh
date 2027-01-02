#!/bin/sh
# Self-test for rt1170-sync-mem-bounds.py.
# Run: sh scripts/rt1170-sync-mem-bounds.test.sh
# SYNTHETIC: the logs with figures to judge are made up from the page's own
# bounds. None is a board run and no figure in them is a measurement. The
# committed emulator logs are used only to see that they parse and that their
# case names have rows on the page.
#
# Reads the real docs/rt1170-sync-mem-expectation.md, so it fails when a table
# the script needs is renamed or loses a column.
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-sync-mem-bounds-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

python3 -I - "$here" "$work" <<'EOF'
import os
import re
import subprocess
import sys

here, work = sys.argv[1:]
script = os.path.join(here, "rt1170-sync-mem-bounds.py")
root = os.path.join(here, os.pardir)
page = os.path.join(root, "docs", "rt1170-sync-mem-expectation.md")
BOARD = "mimxrt1170_evk@B/mimxrt1176/cm7"
OPS = ("blend", "rect", "ranges-list", "ranges-flush", "ranges-total", "all")
failed = []


def expect(name, cond, detail=""):
    print("%s: %s" % ("ok" if cond else "FAIL", name))
    if not cond:
        failed.append(name)
        if detail:
            print(detail)


def write(name, text):
    path = os.path.join(work, name)
    with open(path, "w", newline="") as f:
        f.write(text)
    return path


def run(*args):
    p = subprocess.run([sys.executable, "-I", script] + list(args),
                       capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


# The page's rows, read here on their own: {(case, op): (floor, above, set by)}.
real = open(page).read()


def page_rows(heading, sync):
    part = real.split(heading, 1)[1].split("\n## ")[0].split("\n### ")[0]
    rows, case = {}, None
    for line in part.split("\n"):
        c = [x.strip().strip("`") for x in line.strip().strip("|").split("|")]
        if not line.startswith("|") or c[0] == "case" or set(line) <= set("|-"):
            continue
        case = c[0] or case
        i = 2 if sync else 1
        rows[case, c[1] if sync else None] = (int(c[i]), int(c[i + 1]), c[-1])
    return rows


MEM = page_rows("## 6. Memory bench: bounds", False)
SYNC = page_rows("## 3. Sync bench: bounds", True)
expect("page has 40 memory rows and 48 sync rows", len(MEM) == 40 and len(SYNC) == 48,
       "%d %d" % (len(MEM), len(SYNC)))


def header(kind, hz, size, board, extra):
    return ("%s v1 board=%s core_hz=%d clock_from=m7_root dcache=on icache=on "
            "dcache_bytes=%d iterations=20%s" % (kind, board, hz, size, extra))


def log(rows, values=None, hz=996000000, size=32768, board=BOARD, extra=""):
    """A console log of the app that rows belong to; every figure is midway
    between its bounds unless values says otherwise."""
    values = values or {}
    figure = {k: values.get(k, (f + a) // 2) for k, (f, a, _) in rows.items()}
    times = {k: "cycles_min=%d cycles_median=%d cycles_max=%d%s" % (v, v, v, extra)
             for k, v in figure.items()}
    if all(op is None for _, op in rows):
        lines = [header("MEM-BENCH", hz, size, board, extra),
                 "MEM-INFO buffers synthetic"]
        for name, _ in rows:
            region, op, n = re.match(
                r"(dtcm|ocram|sdram-ocram|sdram)-(.*)-([0-9]+)$", name).groups()
            lines.append("[00:00:01.000,000] <inf> app: MEM case=%s region=%s op=%s bytes=%s %s"
                         % (name, region, op, n, times[name, None]))
        lines.append("MEM-DONE status=ok cases=%d errors=0%s" % (len(rows), extra))
    else:
        names = list(dict.fromkeys(n for n, _ in rows))
        lines = [header("SYNC-BENCH", hz, size, board, extra),
                 "SYNC-BENCH info clock m7_root_hz=%d sys_clock_hw_cycles_per_sec=1 "
                 "SystemCoreClock=1 (unused)" % hz,
                 "SYNC-BENCH info dwt lsr=0x0 unlocked=0 ctrl=0x1 count_check_cycles=50 "
                 "read_overhead_cycles=8" + extra]
        for name in names:
            lines.append("SYNC-BENCH case=%s dst=SDRAM covered=0%s" % (name, extra))
            lines += ["SYNC-BENCH time case=%s op=%s %s" % (name, op, times[name, op])
                      for op in OPS]
            lines.append("SYNC-BENCH check case=%s rect=ok ranges=ok all=ok control=differs "
                         "crc=00000000%s" % (name, extra))
        lines.append("SYNC-DONE status=ok cases=%d errors=0%s" % (len(names), extra))
    return "\r\n".join(lines) + "\r\n"


def rows_of(out, sync):
    found = {}
    for line in out.split("\n"):
        if line.startswith("| ") and not line.startswith("| case "):
            c = line[2:-2].split(" | ")
            found[c[0], c[1] if sync else None] = c[-2]
    return found


WITHIN = "within"
BELOW = "below the floor (wrong)"
ABOVE = "above the question figure (needs an explanation)"

for app, rows in (("mem", MEM), ("sync", SYNC)):
    sync = app == "sync"
    n = len(rows)

    rc, out, err = run(write("in.log", log(rows)))
    expect("%s within: exit 0" % app,
           rc == 0 and "%d rows: %d within." % (n, n) in out, "rc %d\n%s%s" % (rc, out, err))
    # Both ends of a bound are within it.
    for end in (0, 1):
        rc, out, err = run(write("end.log", log(rows, {k: v[end] for k, v in rows.items()})))
        expect("%s at bound %d: exit 0" % (app, end), rc == 0, out + err)

    key = ("960x540-full", "blend") if sync else ("dtcm-read-16384", None)
    for what, value, verdict in (("below a floor", rows[key][0] - 1, BELOW),
                                 ("above a question figure", rows[key][1] + 1, ABOVE)):
        rc, out, err = run(write("out.log", log(rows, {key: value})))
        got = rows_of(out, sync)
        expect("%s %s: that row only" % (app, what),
               rc == 1 and got.get(key) == verdict
               and [k for k, v in got.items() if v != WITHIN] == [key],
               "rc %d\n%s%s" % (rc, out, err))

    # Another cache size: no 'all' figure and no memory floor is judged, even
    # one that would be outside.
    low = {k: 1 for k, v in rows.items() if v[2] == "memory" or k[1] == "all"}
    rc, out, err = run(write("size.log", log(rows, low, size=16384)))
    got = rows_of(out, sync)
    expect("%s dcache_bytes=16384: says why" % app,
           rc == 1 and "dcache_bytes is 16384, not 32768" in out
           and "memory floors are not judged" in out, out + err)
    expect("%s dcache_bytes=16384: all and memory floors not judged" % app, low and all(
        got[k] == ("not judged" if k[1] == "all" else
                   "not above the question figure; floor not judged"
                   if rows[k][2] == "memory" else WITHIN) for k in rows), out)
    core = next(k for k, v in rows.items() if v[2] == "core" and k[1] != "all")
    rc, out, err = run(write("size.log", log(rows, {core: rows[core][0] - 1}, size=16384)))
    expect("%s dcache_bytes=16384: core floor still judged" % app,
           rows_of(out, sync)[core] == BELOW, out + err)

    rc, out, err = run(write("clock.log", log(rows, hz=600000000)))
    got = rows_of(out, sync)
    expect("%s other clock: nothing within" % app,
           rc == 1 and WITHIN not in got.values()
           and got[key] == "not below the floor; question figure not compared", out + err)
    rc, out, err = run(write("off.log", log(rows).replace("icache=on", "icache=off")))
    expect("%s I-cache off: nothing within" % app,
           rc == 1 and WITHIN not in rows_of(out, sync).values(), out + err)

    rc, out, err = run(write("extra.log", log(rows, extra=" ns_median=12 later=x")))
    expect("%s unknown fields ignored" % app, rc == 0, out + err)

    good = log(rows)
    lines = good.split("\r\n")
    done = "MEM-DONE" if app == "mem" else "SYNC-DONE"
    figure = "MEM case=" if app == "mem" else "SYNC-BENCH time "
    first = next(l for l in lines if figure in l)
    for what, text in (
            ("cut log", good[:len(good) // 2]),
            ("cut inside a number", good[:good.rindex("cycles_median=") + 16]),
            ("no done line", good.split(done)[0]),
            ("lost figure line", good.replace(first + "\r\n", "")),
            ("line cut short", good.replace(first, first[:first.index(" cycles_max")])),
            ("glued lines", good.replace(first + "\r\n", first[:-3])),
            ("repeated figure line", good.replace(first, first + "\r\n" + first)),
            ("failed run", good.replace("status=ok", "status=fail")),
            ("error line", good.replace(first, done.split("-")[0]
                                        + ("-ERROR" if app == "mem" else "-BENCH error")
                                        + " synthetic\r\n" + first)),
            ("two runs", good + good),
            ("zero figure", good.replace("cycles_min=", "cycles_min=0 x=", 1))):
        rc, out, err = run(write("bad.log", text))
        expect("%s %s: exit 2" % (app, what), rc == 2 and not out and err,
               "rc %d\n%s%s" % (rc, out, err))

    # The committed emulator log parses; its board is not judged.
    emu = os.path.join(root, "tests", "board", "mps2_an500_%s_bench" % app,
                       "qemu-run-2027-01-02.txt")
    rc, out, err = run(emu)
    expect("%s emulator log parses, no row judged" % app,
           rc == 1 and not err and set(rows_of(out, sync).values()) == {"not judged"}
           and len(rows_of(out, sync)) == n, "rc %d\n%s%s" % (rc, out, err))
    expect("%s emulator log: every case has a row" % app,
           "no bound given" not in out and "no figure for" not in out, out)

# 'ranges-flush' of an empty case is compared through read_overhead_cycles (8).
key = ("960x540-empty", "ranges-flush")
above = SYNC[key][1]
for value, verdict in ((above + 8, WITHIN), (above + 9, ABOVE), (2, BELOW)):
    rc, out, err = run(write("empty.log", log(SYNC, {key: value})))
    expect("empty ranges-flush %d: %s" % (value, verdict),
           rows_of(out, True).get(key) == verdict and "read_overhead_cycles=8" in out, out + err)
rc, out, err = run(write("bad.log", log(SYNC).replace("read_overhead_cycles=", "x=")))
expect("no read_overhead_cycles: exit 2", rc == 2, out + err)

logfile = write("ok.log", log(MEM))
rc, out, err = run(write("none.log", log({("dtcm-read-64", None): (1, 3, "core")})))
expect("unknown case: no bound", rc == 1 and "no bound given" in out
       and "no figure for" in out, out + err)

# A table that is renamed or has lost a column is refused, whichever app the log is of.
for heading in ("## 3. Sync bench: bounds", "## 6. Memory bench: bounds"):
    head = next(l for l in real.split(heading, 1)[1].split("\n") if l.startswith("| case |"))
    before, after = real.split(heading, 1)
    names = head.strip("|").split("|")
    changes = [("heading renamed", real.replace(heading, heading.replace("bounds", "limits")))]
    for i, name in enumerate(names):
        renamed = head.replace("|%s|" % name, "| other |")
        changes.append(("column%srenamed" % name,
                        before + heading + after.replace(head, renamed, 1)))
        # Drop the column from every row of the table.
        block = after[after.index(head):].split("\n\n")[0]
        cut = "\n".join("|".join(x for j, x in enumerate(l.split("|")) if j != i + 1)
                        for l in block.split("\n"))
        changes.append(("column%slost" % name, before + heading + after.replace(block, cut, 1)))
    for what, text in changes:
        assert text != real, what
        rc, out, err = run("--page", write("page.md", text), logfile)
        expect("%s, %s: exit 2" % (heading, what), rc == 2 and "page.md" in err, out + err)

# Found by heading and columns, not by number or place.
moved = real.replace("## 3. Sync", "## 13. Sync").replace("## 1. Check", "## 0. New\n\n## 1. Check")
rc, out, err = run("--page", write("page.md", moved), logfile)
expect("renumbered and added sections", rc == 0, out + err)

rc, out, err = run()
expect("no argument: exit 2", rc == 2 and "usage" in err, err)
rc, out, err = run(os.path.join(work, "missing"))
expect("missing log: exit 2", rc == 2 and "missing" in err, err)
rc, out, err = run(write("bad.log", "nothing here\n"))
expect("not a log of these apps: exit 2", rc == 2, err)

if failed:
    print("FAILED: %d" % len(failed))
    sys.exit(1)
print("all passed (synthetic logs, not a board run)")
EOF
