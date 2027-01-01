#!/bin/sh
# Self-test for rt1170-tcm-compare.py.
# Run: sh scripts/rt1170-tcm-compare.test.sh
# SYNTHETIC: every log below is made up by this test. None is a board run and no
# figure in them is a measurement.
#
# Reads the real docs/rt1170-blend-expectation.md, so it fails when table 11.1
# is gone or no longer understood.
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-tcm-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

python3 -I - "$here" "$work" <<'EOF'
import os
import subprocess
import sys

here, work = sys.argv[1:]
script = os.path.join(here, "rt1170-tcm-compare.py")
page = os.path.join(here, os.pardir, "docs", "rt1170-blend-expectation.md")
failed = []

REV = "0123456789abcdef0123456789abcdef01234567"
BASE = 10000000  # ns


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


def log(code, times=None, hz=996000000, size="360x640", covered=230400, copy=16):
    """A console log of one image. times: {(kind, stack, src): (min, median,
    max)} in ns; other cases take BASE with no spread."""
    region = code.upper()
    out = ["SYNTHETIC console log, not a board run",
           "BENCH-INFO app=rt1170_tcm_bench board=mimxrt1170_evk@B/mimxrt1176/cm7 "
           "output=720x1280 iterations=20 band_rows=%d code=%s" % (copy, code),
           "CLOCK m7_root_hz=%d sys_clock_hw_cycles_per_sec=%d SystemCoreClock=1 (unused)"
           % (hz, hz),
           "CLOCK ns_from=m7_root hz=%d" % hz,
           "CACHE dcache=on icache=on ccr=0x00070200 (synthetic)",
           "DWT lsr=0x00000000 unlocked=0 ctrl=0x40000001 count_check_cycles=4012 "
           "read_overhead_cycles=1",
           "PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=720x1280 format=XR24 "
           "iterations=20"]
    count = 0
    for kind in ("opaque", "premul100"):
        for stack in ("sdram", "dtcm"):
            for src in ("sdram", "dtcm-copy%d" % copy):
                name = "%s-%s-blend.code-%s.stack-%s.src-%s" % (size, kind, code, stack, src)
                lo, med, hi = (times or {}).get((kind, stack, src), (BASE,) * 3)
                count += 1
                out += ["CASE-MEM case=%s code=%s stack=%s dst=SDRAM src=SDRAM "
                        "blend_reads=%s map=none ce_blend_calls=1 dst_surface=720x1280 "
                        "at=180,320" % (name, region, stack.upper(),
                                        "SDRAM" if src == "sdram" else "DTCM"),
                        "CASE-CHECK case=%s ok synthetic" % name,
                        "CASE-CYCLES case=%s covered=%d min=%d median=%d max=%d"
                        % (name, covered, lo, med, hi),
                        "BENCH case=%s dst=360x640 src=360x640 covered=%d path=blend "
                        "ns_min=%d ns_median=%d ns_max=%d" % (name, covered, lo, med, hi)]
    out += ["BENCH-END cases=%d" % count, "BENCH-DONE status=ok errors=0"]
    return "\r\n".join(out) + "\r\n"


def run(*args):
    p = subprocess.run([sys.executable, "-I", script] + list(args),
                       capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


def compare(flash, itcm, flash_rev=REV, itcm_rev=REV, extra=()):
    return run("--flash-rev", flash_rev, "--itcm-rev", itcm_rev, *extra,
               write("one.log", flash), write("two.log", itcm))


def rows(out):
    """{(comparison, kind, first, second): the other cells}"""
    found = {}
    for line in out.split("\n"):
        if line.startswith("| ") and not line.startswith("| comparison |"):
            c = line[2:-2].split(" | ")
            found[tuple(c[:4])] = c[4:]
    return found


def row(out, comparison, kind, first, second):
    full = "code-%s.stack-%s.src-%s"
    return rows(out).get((comparison, kind, full % first, full % second), [""] * 7)


def stack_row(out, code, kind="opaque", src="sdram"):
    return row(out, "Stack", kind, (code, "sdram", src), (code, "dtcm", src))


# Flash image, page's range for "Stack, opaque, src-sdram": 0 to 0.67 ms.
# ITCM image: the same pair 0.9 ms apart, and the premul100 one 0.005 ms apart
# with a spread of 0.01 ms.
flash = log("flash", {("opaque", "sdram", "sdram"): (BASE + 499000, BASE + 500000,
                                                     BASE + 501000)})
itcm = log("itcm", {("opaque", "sdram", "sdram"): (BASE + 900000,) * 3,
                    ("premul100", "sdram", "sdram"): (BASE, BASE + 5000, BASE + 10000)})
rc, out, err = compare(flash, itcm)
expect("two images: exit 0", rc == 0 and not err, "rc %d\n%s" % (rc, err))
# 4 stack and 4 overlay rows in each image, 2 x 4 code rows, 2 of all three.
expect("one row per pair of table 11.1", len(rows(out)) == 26, out)
expect("resolved, inside the range", stack_row(out, "flash") == [
    str(BASE + 500000), str(BASE), "0.500", "0.002", "0.000", "refills only: 0 to 0.67",
    "inside the expected range"], out)
expect("resolved, outside the range", stack_row(out, "itcm")[2::4] ==
       ["0.900", "outside the expected range (above)"], out)
expect("not resolved", stack_row(out, "itcm", "premul100")[2:] ==
       ["0.005", "0.010", "0.000", "refills only: -0.15 to 1.01", "not resolved"], out)
r = row(out, "Code", "opaque", ("flash", "sdram", "sdram"), ("itcm", "sdram", "sdram"))
expect("pair without a range", r[2] == "-0.400" and r[5:] ==
       ["none (11.5)", "resolved; the page gives no range"], out)
r = row(out, "All three", "premul100", ("flash", "sdram", "sdram"),
        ("itcm", "dtcm", "dtcm-copy16"))
expect("all three: no range, no difference", r[2] == "0.000" and r[5:] == ["none", "not resolved"],
       out)
expect("revisions and clock stated", "source revision `%s`" % REV in out
       and "core clock: 996000000 Hz\n" in out, out)
expect("says timing evidence only", "Timing evidence only" in out, out)

rc2, out2, err = compare(itcm, flash, REV, REV[:12].upper())
expect("logs in either order, abbreviated revision", rc2 == 0 and rows(out2) == rows(out),
       out2 + err)

# The range's ends are inside; 1 ns past them is outside. A difference equal to
# the spread is not resolved.
for what, diff, spread, want in (
        ("upper end", 670000, 0, "inside the expected range"),
        ("above the upper end", 670001, 0, "outside the expected range (above)"),
        ("below the lower end", -1, 0, "outside the expected range (below)"),
        ("equal to the spread", 2000, 2000, "not resolved"),
        ("1 ns over the spread", 2001, 2000, "inside the expected range"),
        ("inside the other side's spread", -2000, 2000, "not resolved")):
    t = BASE + diff
    rc, out, err = compare(log("flash", {
        ("opaque", "sdram", "sdram"): (t, t, t),
        ("opaque", "dtcm", "sdram"): (BASE - spread // 2, BASE, BASE + spread - spread // 2)}),
        log("itcm"))
    expect("%s: %s" % (what, want), rc == 0 and stack_row(out, "flash")[6] == want, out + err)

rc, out, err = compare(log("flash", {("opaque", "sdram", "sdram"): (BASE + 500000,) * 3},
                           hz=700000000), log("itcm", hz=700000000))
expect("another clock: range not compared", rc == 0 and stack_row(out, "flash")[5:] ==
       ["refills only: 0 to 0.67", "resolved; the page gives no range at this clock"]
       and "not the page's 996 MHz" in out, out + err)


def refused(what, result, text, code=1):
    rc, out, err = result
    expect("%s: exit %d" % (what, code), rc == code and not out and text in err,
           "rc %d\n%s%s" % (rc, out, err))


f, i = log("flash"), log("itcm")
refused("same image, flash twice", compare(f, f), "same image (code in flash)")
refused("same image, ITCM twice", compare(i, i), "same image (code in itcm)")
refused("different source revisions", compare(f, i, REV, "f" * 40),
        "different source revisions")
refused("different clocks", compare(f, log("itcm", hz=700000000)), "different clocks")
refused("different case sizes", compare(f, log("itcm", size="180x320")),
        "different case sizes")
refused("different covered pixels", compare(f, log("itcm", covered=57600)),
        "different case sizes")
refused("different band rows", compare(f, log("itcm", copy=7)), "different case sizes")
refused("band rows the page does not name",
        compare(log("flash", copy=7), log("itcm", copy=7)), "which the logs do not have")
refused("unfinished run", compare(f, i.replace("BENCH-DONE status=ok errors=0", "")),
        "BENCH-DONE")
refused("failed check", compare(f.replace("ok synthetic", "fail synthetic"), i),
        "CASE-CHECK failed")
refused("log of blend-bench", compare(f.replace("app=rt1170_tcm_bench",
                                                "app=rt1170_blend_bench"), i), "malformed line")

one, two = write("f.log", f), write("i.log", i)
revs = ["--flash-rev", REV, "--itcm-rev", REV]
refused("no revision given", run(one, two), "--flash-rev", 2)
refused("revision that is no hash", run("--flash-rev", "main", "--itcm-rev", REV, one, two),
        "not a commit hash", 2)
refused("one log", run(*revs, one), "usage", 2)
refused("missing log", run(*revs, one, os.path.join(work, "missing")), "missing", 2)

# The ranges come from the page: another figure there, another reading.
real = open(page).read()
old = "| refills only: 0 to 0.67 |"
assert old in real
rc, out, err = compare(flash, itcm, extra=["--page", write("page.md", real.replace(
    old, "| refills only: 0.6 to 0.95 |"))])
expect("range read from the page", rc == 0
       and stack_row(out, "flash")[6] == "outside the expected range (below)"
       and stack_row(out, "itcm")[6] == "inside the expected range", out + err)
for what, before, after in (
        ("table gone", "| comparison (README", "| pairs (README"),
        ("column renamed", "| the rest |", "| rest |"),
        ("bounds that are no range", old, "| about 0.6 |"),
        ("comparison not understood", "`stack-sdram` minus `stack-dtcm`", "stack")):
    assert before in real, before
    refused(what, compare(f, i, extra=["--page", write("page.md", real.replace(before, after))]),
            "page.md", 2)

if failed:
    print("FAILED: %d" % len(failed))
    sys.exit(1)
print("all passed (synthetic logs, not a board run)")
EOF
