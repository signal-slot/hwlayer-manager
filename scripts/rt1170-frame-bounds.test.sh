#!/bin/sh
# Self-test for rt1170-frame-bounds.py.
# Run: sh scripts/rt1170-frame-bounds.test.sh
# SYNTHETIC: every log below is made up from the page's own bounds, or is the
# committed log of an emulated app with its board and clock lines rewritten.
# None is a board run and no figure in them is a measurement.
#
# Reads the real docs/rt1170-blend-expectation.md, so it fails when a table the
# script needs is gone or a figure it keeps from the prose is no longer there.
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-frame-bounds-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

python3 -I - "$here" "$work" <<'EOF'
import glob
import importlib.util
import os
import re
import subprocess
import sys

here, work = sys.argv[1:]
script = os.path.join(here, "rt1170-frame-bounds.py")
page = os.path.join(here, os.pardir, "docs", "rt1170-blend-expectation.md")
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("bounds", script)
bounds = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bounds)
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


def check(name, text, *args):
    return run(*(list(args) + [write(name, text)]))


def show(r):
    return "rc %d\n%s%s" % r


real = open(page).read()
secs = bounds.sections(real)
for key, (section, words) in bounds.PROSE.items():
    expect("prose '%s' still in section '%s'" % (key, section),
           bounds.plain(words) in bounds.plain("\n".join(secs.get(section, []))))
expect("the prose figures are the ones in the words",
       "%g ms" % bounds.LINES_NOT_READ_MS in bounds.PROSE["lines-not-read"][1]
       and str(bounds.PAGE_HZ) in bounds.PROSE["clock"][1])

BOARD = "mimxrt1170_evk@B/mimxrt1176/cm7"
CLOCK = "CLOCK ns_from=m7_root hz=996000000"


def stats(ns):
    return ("cycles_min=%d cycles_median=%d cycles_max=%d ns_min=%d ns_median=%d ns_max=%d"
            % ((ns,) * 6))


def log(lines):
    return "\r\n".join(["SYNTHETIC console log, not a board run"] + lines) + "\r\n"


def producer(cases, board=BOARD, clock=CLOCK):
    """cases: (name, median ns)."""
    lines = ["PRODUCER-BENCH v1 board=%s iterations=20" % board] + ([clock] if clock else [])
    for name, ns in cases:
        op = name.split("-")[0]
        path = name[name.index("-draw") + 1:]
        lines += ["PRODUCER-CASE case=%s op=%s path=%s size=1x1 bytes=4 dst=SDRAM src=none"
                  % (name, op, path),
                  "PRODUCER-CHECK case=%s ok sum=0x1 want=0x1" % name,
                  "PRODUCER-RESULT case=%s %s ns_per_px_median=1.000" % (name, stats(ns))]
    return log(lines + ["PRODUCER-DONE status=ok cases=%d errors=0" % len(cases)])


def engine(cases):
    """cases: (name, median ns, [(span, median ns)])."""
    lines = ["ENGINE-INFO app=rt1170_engine_bench board=%s iterations=200 warmup=2" % BOARD, CLOCK,
             "ENGINE-BENCH v1 soc=synthetic output=720x1280 overlay=360x640 iterations=200"]
    for name, ns, spans in cases:
        lines.append("ENGINE-CASE case=%s %s" % (name, stats(ns)))
        lines += ["ENGINE-SPAN case=%s span=%s %s" % (name, s, stats(v)) for s, v in spans]
    return log(lines + ["ENGINE-INFO at=end uptime_ms=1 main_stack_size=2 main_stack_unused=1",
                        "ENGINE-DONE status=ok cases=%d errors=0" % len(cases)])


def frame(cases):
    """cases: {name: {span or -: median ns}}."""
    lines = ["FRAME-INFO app=rt1170_frame_bench board=%s iterations=50 warmup=2" % BOARD, CLOCK,
             "FRAME-BENCH v1 soc=synthetic output=720x1280 iterations=50"]
    for name, spans in cases.items():
        lines += ["FRAME-CHECK case=%s ok inside=0 inside_bad=0 outside=1 outside_bad=0" % name,
                  "FRAME-CASE case=%s %s" % (name, stats(spans["-"]))]
        lines += ["FRAME-SPAN case=%s span=%s %s" % (name, s, stats(v))
                  for s, v in spans.items() if s != "-"]
    return log(lines + ["FRAME-DONE status=ok cases=%d errors=0" % len(cases)])


def rows(out, spans):
    """{case or (case, span): cells}"""
    found = {}
    for line in out.split("\n"):
        if line.startswith("| ") and not line.startswith("| case "):
            cells = line.strip("| ").split(" | ")
            found[tuple(cells[:2]) if spans else cells[0]] = cells
    return found


def verdicts(out, spans):
    return {k: c[-2] for k, c in rows(out, spans).items()}


# Producer: figures of the page, written out so that a misread table shows.
GF = "gradient-720x1280-sdram-draw"
good = [("fill-720x1280-sdram-draw", 10000000), (GF, 10500000),
        ("memcpy-720x1280-sdram-draw+clean-all", 20000000),
        ("fill-1920x1080-sdram-draw+clean", 40000000),
        ("gradient-256x256-ocram-draw", 198000)]
r = check("p.log", producer(good))
got = rows(r[1], False)
expect("producer within: exit 0", r[0] == 0 and "5 rows: 5 within." in r[1], show(r))
expect("producer figures", got.get(GF, [])[1:5] == ["10.5000", "4.612", "42.4", "within"]
       and got["gradient-256x256-ocram-draw"][2:5] == ["0.198", "1.9", "within"], show(r))
expect("producer: timing evidence only", "never M1 to M3" in r[1]
       and "not a failure of the board" in r[1], r[1])

words = bounds.PROSE["lines-not-read"][1]
expect("producer: no lines-not-read above 9.225 ms", words not in r[1], r[1])
r = check("p.log", producer([(GF, 9224999)]))
expect("gradient below 9.225 ms: within, with the page's words",
       r[0] == 0 and rows(r[1], False)[GF][4] == "within" and words in rows(r[1], False)[GF][5],
       show(r))
r = check("p.log", producer([("fill-720x1280-sdram-draw", 10000000), (GF, 4000000)]))
got = rows(r[1], False)[GF]
expect("producer below a floor: exit 1", r[0] == 1 and got[4] == "below the floor", show(r))
expect("producer below a floor: meaning",
       "the SDRAM is faster than 792 MB/s" in got[5] and words in got[5]
       and "should be no faster than `fill`" in got[5], got[5])
r = check("p.log", producer([("fill-720x1280-sdram-draw", 39000000)]))
expect("producer above the question figure", r[0] == 1
       and rows(r[1], False)["fill-720x1280-sdram-draw"][4] == "above the question figure"
       and "stores reach SDRAM one by one" in r[1], show(r))
r = check("p.log", producer([("fill-7x7-sdram-draw", 1)]))
expect("producer case the page does not have", r[0] == 1
       and verdicts(r[1], False) == {"fill-7x7-sdram-draw": "no bound given"}, show(r))
for what, kwargs, message in (
        ("other clock", {"clock": CLOCK.replace("996", "700")}, "700000000 Hz, not the page's"),
        ("other board", {"board": "mps2/an500"}, "is not one")):
    r = check("p.log", producer(good, **kwargs))
    expect("%s: nothing compared" % what, r[0] == 1 and message in r[1]
           and set(verdicts(r[1], False).values()) == {"no bound given"}, show(r))
r = check("p.log", producer(good, clock=None))
expect("no clock line: said, compared", r[0] == 0 and "states no core clock" in r[1], show(r))

# Engine.
spans = [("before_blend", 20000), ("blender", 10), ("blend_to_commit", 2000), ("rest", 2000)]
cold = [("before_blend", 200000), ("blender", 10), ("blend_to_commit", 2000), ("rest", 2000)]
good = [("one-plane-validate", 10000, []), ("composed-present", 30000, spans),
        ("composed-present-cold", 300000, cold)]
r = check("e.log", engine(good))
got = rows(r[1], True)
expect("engine within: exit 0, blender has no bound", r[0] == 0
       and "11 rows: 9 within, 2 no bound given." in r[1], show(r))
expect("engine figures",
       got["composed-present", "-"][2:6] == ["30.00", "5.89", "144.2", "within"]
       and got["composed-present-cold", "before_blend"][3:6] == ["156.3", "522.2", "within"],
       show(r))
expect("engine blender: the page's words",
       "read_overhead_cycles" in got["composed-present", "blender"][6], r[1])
expect("engine cold twin shown", "cold twin 300.00 us" in got["composed-present", "-"][6], r[1])
r = check("e.log", engine([("one-plane-validate", 2000, []),
                           ("composed-present-cold", 100000, cold)]))
got = rows(r[1], True)
expect("engine below a floor: exit 1", r[0] == 1
       and got["one-plane-validate", "-"][5] == "below the floor"
       and "the counter or the clock" in got["one-plane-validate", "-"][6]
       and got["composed-present-cold", "-"][5] == "below the floor"
       and "66.5 MB/s" in got["composed-present-cold", "-"][6], show(r))

# Frame: every case of the app, each span inside its bound.
text = bounds.read_page(real)
full = {}
for (name, span), (floor, above) in text["frame"].items():
    full.setdefault(name, {})[span] = int(floor + (above - floor) / 20) + 1
r = check("f.log", frame(full))
got = rows(r[1], True)
expect("frame within: every case and span bounded, exit 0",
       r[0] == 0 and len(full) == 10 and len(got) == len(text["frame"])
       and set(verdicts(r[1], True).values()) == {"within"}, show(r))
expect("frame figures",
       got["360x640-premul", "clean"][3:5] == ["1.578", "7.23"]
       and got["360x640-opaque", "-"][3:5] == ["12.51", "86.3"]
       and got["360x640-opaque+draw_clean", "-"][3:5] == ["12.74", "88.7"]
       and got["360x640-opaque+draw_clean", "draw"][3:5] == ["4.612", "42.4"], show(r))
expect("frame: clean of premul next to opaque",
       "was not built from the map" in got["360x640-premul", "clean"][6], r[1])

# The redraw of every frame case is the producer's 720x1280 SDRAM gradient.
for ns, there in ((9224999, True), (9225000, False)):
    r = check("f.log", frame({n: dict(s, draw=ns) for n, s in full.items()}))
    got = rows(r[1], True)
    expect("frame draw of %d ns: lines-not-read %s in all cases"
           % (ns, "noted" if there else "absent"),
           r[0] == 0 and all((words in got[n, "draw"][6]) == there
                             and got[n, "draw"][5] == "within" for n in full)
           and r[1].count(words) == (len(full) if there else 0), show(r))

limits = {n: dict(s) for n, s in full.items()}
case = "360x640-opaque+draw_clean"
limits[case].update(draw=8000000, blend=int(50.0 * 230400), **{"-": 17000000})
r = check("f.log", frame(limits))
got = rows(r[1], True)
expect("12.6 limits: noted, no finding", r[0] == 0
       and "16.035 ms period: redraw at most 7.91 ms" in got[case, "draw"][6]
       and "17.041 ms period: redraw" not in got[case, "draw"][6]
       and "16.035 ms period: blend at most 48 ns" in got[case, "blend"][6]
       and "17.041 ms period: blend" not in got[case, "blend"][6]
       and "16.035 ms (median over, max over), 17.041 ms (median not over" in got[case, "-"][6],
       show(r))

low = {n: dict(s) for n, s in full.items()}
low["64x64-opaque"]["blend"] = 100000
low["no-overlay"]["draw"] = 4000000
r = check("f.log", frame(low))
got = rows(r[1], True)
expect("frame below a floor: exit 1", r[0] == 1
       and got["64x64-opaque", "blend"][5] == "below the floor"
       and got["no-overlay", "draw"][5] == "below the floor"
       and "the SDRAM is faster" in got["no-overlay", "draw"][6], show(r))

# The emulated apps' logs, relabelled: every row the apps really print has a
# bound, except the span blender.
for app, count in (("producer", 24), ("engine", 21), ("frame", None)):
    [path] = glob.glob(os.path.join(here, os.pardir, "tests", "board",
                                    "mps2_an500_%s_bench" % app, "qemu-run-*.txt"))
    emulated = open(path, "rb").read().decode("utf-8", "replace")
    r = run(path)
    expect("%s emulated log: not compared" % app,
           r[0] == 1 and set(verdicts(r[1], app != "producer").values()) == {"no bound given"},
           show(r))
    relabelled = re.sub(r"board=mps2\S*", "board=" + BOARD, emulated)
    relabelled = re.sub(r"CLOCK ns_from=[^\r\n]*", CLOCK, relabelled)
    r = check("q.log", relabelled)
    found = verdicts(r[1], app != "producer")
    unbounded = [k for k, v in found.items() if v == "no bound given"]
    expect("%s: every row of the app has a bound" % app,
           r[0] in (0, 1) and len(found) == (count or len(text["frame"]))
           and all(app == "engine" and k[1] == "blender" for k in unbounded),
           show(r))


def refused(what, args, message):
    r = run(*args)
    expect("%s: exit 2" % what, r[0] == 2 and not r[1] and message in r[2], show(r))


logs = {"producer": producer([(GF, 10500000)]), "engine": engine(good), "frame": frame(full)}
for app, text_ in logs.items():
    APP = app.upper()
    for what, bad, message in (
            ("cut log", re.sub(r"%s-DONE[^\r\n]*" % APP, "", text_), "DONE line"),
            ("failed run", text_.replace("status=ok", "status=fail"), "status=fail"),
            ("error line", text_ + "%s-ERROR synthetic\r\n" % APP, "ERROR")):
        refused("%s, %s" % (app, what), [write("bad.log", bad)], message)
refused("lost frame span", [write("bad.log", re.sub(
    r"FRAME-SPAN case=no-overlay span=rest[^\r\n]*", "", logs["frame"]))], "lost from the log")
refused("two apps", [write("bad.log", logs["frame"] + logs["engine"])], "and of another app")
refused("a blend log", [write("bad.log", "PRECOMPOSE-BENCH v1 x\nBENCH-END cases=1\n")],
        "not a log of")
ok = write("ok.log", logs["producer"])
refused("no argument", [], "usage")
refused("missing log", [os.path.join(work, "missing")], "missing")

for what, old, new in (
        ("heading gone", "### 12.4 Engine bench", "### 12.4 Engine"),
        ("a column renamed", "floor, ms", "floor in ms"),
        ("a bound that is no number", "| 2.13 | 34.1 |", "| about 2 | 34.1 |"),
        ("a figure row renamed", "a cold case **below** its floor", "a cold case too fast"),
        ("a frame row gone", "| `rest` | 0.0004 / 0.04 | 0.0004 / 0.04 |", "| `x` | 1 | 1 |")):
    assert old in real, old
    refused(what, ["--page", write("page.md", real.replace(old, new)), ok], "")

if failed:
    print("FAILED: %d" % len(failed))
    sys.exit(1)
print("all passed (synthetic logs, not a board run)")
EOF
