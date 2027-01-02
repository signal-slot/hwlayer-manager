#!/bin/sh
# Self-test for rt1170-blend-bounds.py.
# Run: sh scripts/rt1170-blend-bounds.test.sh
# SYNTHETIC: every log below is made up from the page's own bounds. None is a
# board run and no figure in them is a measurement.
#
# Reads the real docs/rt1170-blend-expectation.md and the case list of
# tests/board/rt1170_blend_bench/src/main.c, so it fails when a table the
# script needs is gone or the bench builds a case that has no bound.
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-bounds-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

python3 -I - "$here" "$work" <<'EOF'
import os
import re
import subprocess
import sys

here, work = sys.argv[1:]
script = os.path.join(here, "rt1170-blend-bounds.py")
page = os.path.join(here, os.pardir, "docs", "rt1170-blend-expectation.md")
app = os.path.join(here, os.pardir, "tests", "board", "rt1170_blend_bench")
bench = os.path.join(app, "src", "main.c")
overlay = os.path.join(app, "ram.overlay")
extract = os.path.join(app, "host", "extract.sh")
failed = []


def expect(name, cond, detail=""):
    print("%s: %s" % ("ok" if cond else "FAIL", name))
    if not cond:
        failed.append(name)
        if detail:
            print(detail)


def write(name, text):
    path = os.path.join(work, name)
    with open(path, "w") as f:
        f.write(text)
    return path


def run(*args):
    p = subprocess.run([sys.executable, "-I", script] + list(args),
                       capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


def bench_cases(out_w, out_h, ram=False):
    """(name, path) of every case main.c builds for one output size.

    ram: for the RAM image, which has no SDRAM cases and a suffix of its own.
    """
    src = open(bench).read()
    code = ""
    if ram:
        code = re.search(r'#define CODE_SUFFIX "([^"]+)"', src).group(1)
        src, cut = re.subn(r"^#if HAS_SDRAM\n.*?^#endif\n", "", src, flags=re.S | re.M)
        assert cut, "the SDRAM cases of main.c not found"
    body = re.search(r"static const struct bench_case cases\[\] = \{(.*?)\n\};", src, re.S)
    body = re.sub(r"/\*.*?\*/", "", body.group(1), flags=re.S)
    size = {"OUT_W": out_w, "OUT_H": out_h, "OUT_W / 2": out_w // 2, "OUT_H / 2": out_h // 2}
    entries = re.findall(r"\{([^,{}]+), ([^,{}]+), MEM_(\w+)(?:, \w+)?\}", body)
    assert len(entries) == body.count("{"), "cases[] of main.c not understood"
    suffix = {"SDRAM": "", "DTCM": ".dtcm", "OCRAM": ".ocram"}
    found = []
    for path in ("blend", "blend+sync"):
        for w, h, mem in entries:
            if path == "blend+sync" and mem == "DTCM":  # not cacheable, not built
                continue
            w, h = (size[v] if v in size else int(v) for v in (w, h))
            for kind in ("opaque", "premul100", "premul25"):
                found.append(("%dx%d-%s-blend%s%s%s" % (
                    w, h, kind, "+sync" if path == "blend+sync" else "", suffix[mem], code),
                    path))
    return found


def log(output, cases):
    """An extracted log. cases: (name, path, ns per pixel) with 1000000 pixels."""
    lines = ["PRECOMPOSE-BENCH v1 date=2030-01-01T00:00:00Z soc=synthetic output=%s "
             "format=XR24 iterations=20" % output]
    for name, path, ns in cases:
        t = round(ns * 1000000)
        lines.append("BENCH case=%s dst=1x1 src=1x1 covered=1000000 path=%s "
                     "ns_min=%d ns_median=%d ns_max=%d" % (name, path, t, t, t))
    lines.append("BENCH-END cases=%d" % len(cases))
    return "\n".join(lines) + "\n"


def console(output, hz, cases):
    """A console log. cases: (name, path, ns per pixel, cycles per pixel)."""
    body = log(output, [c[:3] for c in cases]).split("\n")
    lines = ["SYNTHETIC console log, not a board run",
             "CLOCK m7_root_hz=%d sys_clock_hw_cycles_per_sec=%d SystemCoreClock=1 (unused)"
             % (hz, hz), "CLOCK ns_from=m7_root hz=%d" % hz,
             body[0].replace("2030-01-01T00:00:00Z", "@DATE@")]
    for (name, _, _, cyc), bench_line in zip(cases, body[1:]):
        c = round(cyc * 1000000)
        lines += ["CASE-CHECK case=%s ok synthetic" % name,
                  "CASE-CYCLES case=%s covered=1000000 min=%d median=%d max=%d" % (name, c, c, c),
                  "[00:00:01.000,000] <inf> app: " + bench_line]
    lines += ["BENCH-END cases=%d" % len(cases), "BENCH-DONE status=ok errors=0"]
    return "\r\n".join(lines) + "\r\n"


def rows(out):
    return {line.split(" | ")[0][2:]: line for line in out.split("\n")
            if line.startswith("| ") and not line.startswith("| case ")}


# Every case the bench builds, at both sizes, has a bound in the real page.
# 100 ns per pixel is inside every row of the page.
unbounded = []
for w, h in ((1920, 1080), (720, 1280)):
    output = "%dx%d" % (w, h)
    cases = bench_cases(w, h)
    rc, out, err = run(write("all.log", log(output, [c + (100,) for c in cases])))
    missing = [n for n, line in rows(out).items() if line.endswith("| no bound |")]
    unbounded += ["%s %s" % (output, n) for n in missing]
    expect("%s: %d bench cases, all reported" % (output, len(cases)),
           len(cases) == 45 and len(rows(out)) == 45, out + err)
    expect("%s: all inside, exit 0" % output,
           rc == 0 and "45 cases: 45 inside." in out, "rc %d\n%s%s" % (rc, out, err))
expect("every bench case has a bound", not unbounded, "\n".join(unbounded))

# The RAM image (RAM-IMAGE.md): code in ITCM, no SDRAM, the same cases at both
# output settings. The page's tables have a row for each and no other row.
settings = re.sub(r"/\*.*?\*/", "", open(overlay).read(), flags=re.S)
expect("ram.overlay: code in ITCM, no SDRAM", "zephyr,flash = &itcm;" in settings
       and re.search(r'&sdram0 \{\s*status = "disabled";', settings), settings)
ram = bench_cases(1920, 1080, ram=True)
expect("RAM image: 15 cases, the same at both outputs",
       len(ram) == 15 and ram == bench_cases(720, 1280, ram=True), str(ram))
expect("RAM image: names end in .code-itcm", all(n.endswith(".code-itcm") for n, _ in ram), str(ram))
listed = re.findall(r"^\| `([^`*]+\.code-itcm)` \|", open(page).read(), flags=re.M)
expect("RAM image: one row in the page per case", sorted(listed) == sorted(n for n, _ in ram),
       str(listed))
for output in ("1920x1080", "720x1280"):
    rc, out, err = run(write("ram.log", log(output, [c + (100,) for c in ram])))
    expect("RAM image, %s: all inside, exit 0" % output,
           rc == 0 and "15 cases: 15 inside." in out and "D-cache that is off may stay" in out,
           "rc %d\n%s%s" % (rc, out, err))

# The table is chosen by output size: same name, different figures.
for output, floor, above in (("1920x1080", "33.6", "182"), ("720x1280", "33.6", "182"),
                             ("720x1280", "34.8", "205"), ("1920x1080", "34.7", "205")):
    kind = "opaque" if floor == "33.6" else "premul100"
    name = "1920x120-%s-blend" % kind
    rc, out, err = run(write("size.log", log(output, [(name, "blend", 100)])))
    expect("%s %s: floor %s" % (output, name, floor),
           "| %s | blend | 100.00 | %s | %s | inside" % (name, floor, above) in out, out + err)

name = "64x64-opaque-blend"  # floor 34.0 ns, question above 184 ns
for ns, verdict, code in ((34.0, "inside (plausible, not confirmed)", 0),
                          (184, "inside (plausible, not confirmed)", 0),
                          (33.99, "below floor (wrong until explained)", 1),
                          (184.01, "above (explain first)", 1)):
    rc, out, err = run(write("v.log", log("1920x1080", [(name, "blend", ns)])))
    expect("%s ns: %s" % (ns, verdict),
           rc == code and rows(out).get(name, "").endswith("| %s |" % verdict),
           "rc %d\n%s%s" % (rc, out, err))
    expect("%s ns: says the log has no clock" % ns, "states no core clock" in out, out)

# RAM image: both ends of the bounds, for each buffer memory and for blend+sync.
for name, path, floor, above in (
        ("64x64-opaque-blend.dtcm.code-itcm", "blend", 34.0, 127),
        ("256x256-premul25-blend.ocram.code-itcm", "blend", 44.0, 245),
        ("256x256-opaque-blend+sync.ocram.code-itcm", "blend+sync", 33.9, 160)):
    for ns, verdict, code in ((floor, "inside (plausible, not confirmed)", 0),
                              (above, "inside (plausible, not confirmed)", 0),
                              (floor - 0.01, "below floor (wrong until explained)", 1),
                              (above + 0.01, "above (explain first)", 1)):
        rc, out, err = run(write("v.log", log("1920x1080", [(name, path, ns)])))
        expect("%s, %.2f ns: %s" % (name, ns, verdict), rc == code and rows(out).get(name)
               == "| %s | %s | %.2f | %.1f | %d | %s |" % (name, path, ns, floor, above, verdict),
               "rc %d\n%s%s" % (rc, out, err))

# The suffix has to fit: a flash case the RAM image lacks, and a path mix-up.
rc, out, err = run(write("ram.log", log("1920x1080", [
    ("64x64-opaque-blend.code-itcm", "blend", 100),
    ("64x64-opaque-blend.ocram.code-itcm", "blend+sync", 100)])))
expect("RAM suffix on other cases: no bound", rc == 1 and "2 cases: 2 no bound." in out, out + err)
name = "64x64-opaque-blend"
rc, out, err = run(write("flash.log", log("1920x1080", [(name + ".ocram", "blend", 100)])))
expect("flash image: no word about the RAM image", rc == 0 and "RAM image" not in out, out + err)

# Cases the page does not have are listed, tcm-bench names among them.
tcm = "360x640-opaque-blend.code-flash.stack-sdram.src-sdram"
rc, out, err = run(write("none.log", log("720x1280", [
    (name, "blend", 100), (tcm, "blend", 100), ("7x7-opaque-blend", "blend", 100),
    ("64x64-opaque-blend.dtcm+x", "blend", 100),
    ("64x64-premul100-blend", "blend+sync", 100)])))
expect("no bound: exit 1", rc == 1, "rc %d %s" % (rc, err))
expect("no bound: every one listed",
       [n for n, line in rows(out).items() if line.endswith("| no bound |")]
       == [tcm, "7x7-opaque-blend", "64x64-opaque-blend.dtcm+x", "64x64-premul100-blend"], out)
expect("no bound: summary", "5 cases: 1 inside, 4 no bound." in out, out)
rc, out, err = run(write("size.log", log("800x600", [(name, "blend", 100)])))
expect("unknown output size: no bound", rc == 1 and "no bounds for a 800x600" in out
       and rows(out)[name].endswith("| no bound |"), out + err)

# Console log at the page's clock, then extract.sh on it.
good = console("1920x1080", 996000000, [(name, "blend", 100, 99.6)])
rc, out, err = run(write("console.log", good))
expect("console log at 996 MHz: inside", rc == 0 and "996 MHz, as the page" in out, out + err)
p = subprocess.run(["sh", extract, os.path.join(work, "console.log"), "2030-01-01T00:00:00Z"],
                   capture_output=True, text=True)
rc, out, err = run(write("extracted.log", p.stdout))
expect("extract.sh output: inside", p.returncode == 0 and rc == 0, p.stderr + out + err)

# Another core clock: floor in cycles (33.9), question above not compared.
# 30 cycles at 700 MHz is 42.9 ns, above the 34.0 ns floor: cycles decide.
rc, out, err = run(write("clock.log", console("1920x1080", 700000000, [
    (name, "blend", 42.9, 30.0), ("64x64-premul100-blend", "blend", 500, 350),
    ("7x7-opaque-blend", "blend", 100, 70)])))
r = rows(out)
expect("other clock: exit 1", rc == 1, "rc %d %s" % (rc, err))
expect("other clock: said", "700000000 Hz, not the page's 996 MHz" in out
       and "not compared" in out, out)
expect("other clock: below floor in cycles", r[name] ==
       "| %s | blend | 42.90 | 30.00 | 33.9 | 184 | below floor (wrong until explained) |" % name,
       out)
expect("other clock: the rest is not called inside", r["64x64-premul100-blend"].endswith(
    "| not below floor; question above not compared |"), out)
expect("other clock: no bound", r["7x7-opaque-blend"].endswith("| no bound |"), out)
itcm = name + ".dtcm.code-itcm"  # floor 33.9 cycles
rc, out, err = run(write("clock.log", console("1920x1080", 700000000, [(itcm, "blend", 42.9, 30)])))
expect("other clock: RAM image below floor in cycles", rc == 1 and rows(out).get(itcm) ==
       "| %s | blend | 42.90 | 30.00 | 33.9 | 127 | below floor (wrong until explained) |" % itcm,
       out + err)


def refused(what, args, text):
    rc, out, err = run(*args)
    expect("%s: exit 2" % what, rc == 2 and not out and text in err,
           "rc %d\n%s%s" % (rc, out, err))


ok = log("1920x1080", [(name, "blend", 100)])
for what, text, message in (
        ("garbled BENCH line", ok.replace("ns_median=", "ns_median=x"), "malformed line"),
        ("no header", ok.split("\n", 1)[1], "no PRECOMPOSE-BENCH v1 header"),
        ("no BENCH-END", ok.replace("BENCH-END cases=1\n", ""), "no BENCH-END"),
        ("wrong count", ok.replace("cases=1", "cases=2"), "BENCH-END cases=2"),
        ("two runs", ok + ok, "second"),
        ("zero time", ok.replace("ns_min=100000000", "ns_min=0"), "needs 0 < ns_min"),
        ("empty", "", "no PRECOMPOSE-BENCH"),
        ("failed run", good.replace("status=ok", "status=fail"), "BENCH-DONE"),
        ("cut console log", good.replace("BENCH-DONE status=ok errors=0", ""), "BENCH-DONE"),
        ("failed check", good.replace("ok synthetic", "fail synthetic"), "CASE-CHECK failed"),
        ("console without clock", good.replace("CLOCK ns_from=", "CLOCK x="), "CLOCK ns_from"),
        ("console without cycles", good.replace("CASE-CYCLES", "CASE-GONE"), "CASE-CYCLES")):
    refused(what, [write("bad.log", text)], message)
logfile = write("ok.log", ok)
refused("no argument", [], "usage")
refused("missing log", [os.path.join(work, "missing")], "missing")

# The script needs all eight tables; a page that lost or renamed one is refused.
real = open(page).read()
head6 = "## 6. Bounds, `path=blend`"
for what, old, new in (
        ("heading of section 6 gone", head6, "## 6. Limits"),
        ("heading of section 7 gone", "## 7. Bounds, `path=blend+sync`", "## 7. Limits"),
        ("heading of a RAM image table gone", "### 13.4 Bounds, `path=blend+sync`", "### 13.4 Limits"),
        ("a RAM image case without its suffix", "`64x64-opaque-blend.dtcm.code-itcm` | 33.9",
         "`65x65-opaque-blend.dtcm` | 33.9"),
        ("a RAM image case in another table", "`64x64-opaque-blend.dtcm` | 33.9",
         "`65x65-opaque-blend.dtcm.code-itcm` | 33.9"),
        ("a build label gone", "**720x1280 build**\n\n| case | floor", "\n| case | floor"),
        ("a column renamed", "floor ns/px", "floor ns per px"),
        ("a bound that is no number", "| 33.9 | 34.0 |", "| 33.9 | about 34 |")):
    assert old in real, old
    refused(what, ["--page", write("page.md", real.replace(old, new)), logfile], "")

# Found by heading and columns, not by place: more text and sections change nothing.
moved = real.replace("## 1. Check table", "## 0. More\n\n**both builds**\n\n| case | floor |\n"
                     "|---|---|\n| `x` | 1 |\n\n## 1. Check table")
moved = moved.replace(head6, "## 12. Bounds, `path=blend`\n\nNew prose.\n")
rc, out, err = run("--page", write("page.md", moved), logfile)
expect("page with added and renumbered sections", rc == 0, out + err)

if failed:
    print("FAILED: %d" % len(failed))
    sys.exit(1)
print("all passed (synthetic logs, not a board run)")
EOF
