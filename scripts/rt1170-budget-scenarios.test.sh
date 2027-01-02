#!/bin/sh
# Self-test for rt1170-budget-scenarios.py.
# Run: sh scripts/rt1170-budget-scenarios.test.sh
# The committed logs of the emulated apps (tests/board/mps2_an500_*/qemu-run-*)
# are read through --test-logs. The "RT1170" logs are SYNTHETIC: those same logs
# with the board name replaced and some figures invented. None is a board run and
# no figure in them is a measurement.
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-budget-scenarios-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
cat > "$work/check.py" <<'PY'
import glob
import json
import os
import re
import subprocess
import sys

here, work = sys.argv[1:]
SCRIPT = os.path.join(here, "rt1170-budget-scenarios.py")
BUDGET = os.path.join(here, "precomposition-budget.py")
BOARD = os.path.join(here, "..", "tests", "board")
DIRS = {"blend": "blend_bench", "producer": "producer_bench", "engine": "engine_bench",
        "frame": "frame_bench", "latch": "latch_probe", "vsync": "vsync_probe"}
NM = "not measured"
MARK = "TEST INPUT, NOT AN RT1170 RESULT: "
ZERO = {"value": 0, "unit": "ns", "tag": "inferred"}
failed = 0


def check(good, what):
    global failed
    print(("ok: " if good else "FAIL: ") + what)
    failed += not good


def call(*argv):
    p = subprocess.run([sys.executable, "-I", *argv], capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


def write(name, text):
    path = os.path.join(work, name)
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text)
    return path


def swap(text, old, new, count=1):
    """Replaces, and fails the test if the text is not there that often."""
    if text.count(old) != count:
        sys.exit("FAIL: %r is in the log %d times, not %d" % (old, text.count(old), count))
    return text.replace(old, new)


def setline(text, start, **values):
    """Sets key=value fields of the one line that starts so."""
    lines = text.split("\n")
    at = [i for i, line in enumerate(lines) if line.startswith(start)]
    if len(at) != 1:
        sys.exit("FAIL: %d lines start with %r" % (len(at), start))
    for key, value in values.items():
        lines[at[0]], n = re.subn(r"(?<= )%s=\S+" % key, "%s=%s" % (key, value), lines[at[0]])
        if n != 1:
            sys.exit("FAIL: no single %s= in %r" % (key, lines[at[0]]))
    return "\n".join(lines)


def times(text, start, lo, med, hi):
    return setline(text, start, ns_min=lo, ns_median=med, ns_max=hi)


def refused(what, args, code=1, needle=""):
    rc, out, err = call(SCRIPT, *args)
    check(rc == code and out == "" and needle in err,
          "%s: exit %d, nothing on stdout%s" % (what, code, "" if rc == code and not out
                                                and needle in err else " (%d: %s)" % (rc, err)))


def run(what, args):
    """The scenarios by name; also checks that the budget script takes them."""
    rc, out, err = call(SCRIPT, *args)
    if rc:
        check(False, "%s: exit %d: %s" % (what, rc, err))
        return {}, err
    rc2, table, err2 = call(BUDGET, write("out.json", out))
    data = json.loads(out)["scenarios"]
    check(rc2 == 0 and table.count("\n") == len(data) + 4 and len(data) == 11,
          "%s: 11 scenarios, accepted by precomposition-budget.py %s" % (what, err2))
    return {s["name"]: s["terms"] for s in data}, err


def obs(date, lo, hi=None):
    span = {"value": lo} if hi is None else {"min": lo, "max": hi}
    return dict(span, unit="ns", tag="observed", date=date)


emu = {}
for app, name in DIRS.items():
    found = sorted(glob.glob(os.path.join(BOARD, "mps2_an500_" + name, "qemu-run-*.txt")))
    if not found:
        sys.exit("FAIL: no committed log of " + name)
    emu[app] = found[-1]


def args_of(logs, leave=None):
    out = []
    for i, app in enumerate(DIRS):
        if app != leave and app in logs:
            out += ["--" + app, logs[app], "2027-02-%02d" % (i + 1)]
    return out


DAY = {app: "2027-02-%02d" % (i + 1) for i, app in enumerate(DIRS)}

# --- emulator logs ---
for app in DIRS:
    refused("emulated %s log without --test-logs" % app,
            ["--" + app, emu[app], "2027-01-01"], needle="not an RT1170")
terms, err = run("emulator logs with --test-logs", args_of(emu) + ["--test-logs"])
check(terms and all(n.startswith(MARK) for n in terms), "every scenario name has the marker")
check("1920x1080" in err and all(t["t_blend"] == NM for n, t in terms.items() if "separate" in n),
      "a blend log of the 1920x1080 build gives a note and no t_blend")
for app in DIRS:
    run("emulator logs without " + app, args_of(emu, app) + ["--test-logs"])

# --- synthetic RT1170 logs with invented figures ---
RT = "mimxrt1170_evk@B/mimxrt1176/cm7"
src = {}
for app, path in emu.items():
    with open(path, encoding="utf-8", newline="") as f:
        src[app] = "SYNTHETIC, not a board run\n" + swap(f.read(), "board=mps2/an500", "board=" + RT)
blend = src["blend"].replace("1920x1080", "720x1280").replace("960x540", "360x640")
blend = times(blend, "BENCH case=360x640-opaque-blend ", 700, 800, 900)
blend = times(blend, "BENCH case=360x640-opaque-blend+sync ", 1001, 1002, 1003)
src["blend"] = times(blend, "BENCH case=360x640-premul25-blend+sync ", 401, 402, 403)
p = times(src["producer"], "PRODUCER-RESULT case=memcpy-720x1280-sdram-draw ", 1, 2, 3)
p = times(p, "PRODUCER-RESULT case=memcpy-720x1280-sdram-draw+clean-all ", 4, 5, 6)
src["producer"] = times(p, "PRODUCER-RESULT case=memcpy-720x1280-sdram-draw+clean ", 2001, 2002, 2003)
e = times(src["engine"], "ENGINE-SPAN case=composed-present span=before_blend ", 31, 32, 33)
e = times(e, "ENGINE-SPAN case=composed-present-cold span=before_blend ", 301, 302, 303)
e = times(e, "ENGINE-SPAN case=composed-present span=blend_to_commit ", 41, 42, 43)
src["engine"] = times(e, "ENGINE-SPAN case=composed-present-cold span=blend_to_commit ", 51, 52, 53)
f = src["frame"]
for i, span in enumerate(("draw", "draw_clean", "before_blend", "blend", "clean", "after_blend"), 1):
    f = times(f, "FRAME-SPAN case=360x640-opaque+draw_clean span=%s " % span,
              i * 1000, i * 1000 + 1, i * 1000 + 7)
src["frame"] = f


def vsync(lo, med, hi, even, odd, off=0):
    """A vsync log of a 1 GHz core (cycles are ns) whose lines all agree."""
    text, hz, mean = emu_vsync, 10**9, (even + odd) // 2
    near = min((abs(mean - ns), name, ns) for name, ns in (("a", 16035354), ("b", 17041091)))
    text = setline(text, "VSYNC-INFO core_hz=", core_hz=hz)
    text = setline(text, "VSYNC-STOP", span_us=mean * 608 // 1000)
    text = setline(text, "VSYNC-CYCLES", min=lo, median=med, max=hi, core_hz=hz, off_median_1pct=off)
    text = setline(text, "VSYNC intervals=", us_min=(lo + 500) // 1000,
                   us_median=(med + 500) // 1000, us_max=(hi + 500) // 1000)
    text = setline(text, "VSYNC-PARITY", even_ns=even, odd_ns=odd, mean_ns=mean)
    return setline(text, "VSYNC-NEAREST", candidate=near[1], candidate_ns=near[2], mean_ns=mean,
                   distance_ppm=(near[0] * 10**6 + near[2] // 2) // near[2])


emu_vsync = src["vsync"]
# The median is not the mean, so that T shows which one is taken.
src["vsync"] = vsync(16900000, 17041000, 17100000, 17041091, 17041091)
# The report refuses a line time or write times that do not go with the period.
l = src["latch"]
scale = 17041000 / int(re.search(r" t_ns_median=(\d+)", l).group(1))
l = re.sub(r"\b((?:w_ns|w_ns_min|w_ns_max|last_all_next_w_ns|first_no_next_w_ns)=)(-?\d+)",
           lambda m: m.group(1) + str(round(int(m.group(2)) * scale)), l)
line = 17041000 // int(re.search(r" vtotal=(\d+)", l).group(1))
src["latch"] = setline(l, "LATCH-CAL frames=", t_ns_min=17041000 - line // 2,
                       t_ns_median=17041000, t_ns_max=17041000 + line // 2,
                       off_by_a_line=0, line_ns=line)
logs = {app: write(app + ".log", text) for app, text in src.items()}


def variant(app, text, name="variant"):
    return dict(logs, **{app: write("%s-%s.log" % (app, name), text)})


OPAQUE = "RT1170 cm7, frame bench: 360x640 opaque on 720x1280, gradient redraw; " \
         "c without a real backend"
PARTS = "RT1170 cm7, separate benches: 360x640 %s on 720x1280, %s redraw, t_blend holds the " \
        "clean; c without a real backend"

# The expected g, from the report script's own output: "near to g" of the
# widened window.
rc, out, _ = call(os.path.join(here, "rt1170-latch-report.py"), "--date", "2027-02-05", logs["latch"])
near, g = map(int, re.search(r"\| (-?\d+) to (-?\d+) \| - \|$", out, re.M).groups())
check(0 < near < g, "the latch log has a widened window before the event")

full, err = run("synthetic RT1170 logs", args_of(logs))
check(err == "" and not any("TEST" in n for n in full), "no note and no marker on RT1170 logs")
want = {"T": obs(DAY["vsync"], 17041091), "g": obs(DAY["latch"], near, g), "d": NM,
        "p": obs(DAY["frame"], 3000, 3014), "e": obs(DAY["frame"], 3000, 3007), "m_pre": ZERO,
        "t_blend": obs(DAY["frame"], 4000, 4007), "m_post": obs(DAY["frame"], 5000, 5007),
        "c": obs(DAY["frame"], 6000, 6007)}
check(full.get(OPAQUE) == want, "frame bench scenario: every term")
want = {"T": obs(DAY["vsync"], 17041091), "g": obs(DAY["latch"], near, g), "d": NM,
        "p": obs(DAY["producer"], 2001, 2003), "e": obs(DAY["engine"], 31, 303), "m_pre": ZERO,
        "t_blend": obs(DAY["blend"], 1001, 1003), "m_post": ZERO,
        "c": obs(DAY["engine"], 41, 53)}
check(full.get(PARTS % ("opaque", "memcpy")) == want,
      "separate benches: every term, the clean only inside t_blend")
check(full[PARTS % ("premul25", "fill")]["t_blend"] == obs(DAY["blend"], 401, 403),
      "separate benches: the overlay kind picks the case")

# Each log left out: exactly its terms become "not measured".
GIVES = {"blend": {"separate": {"m_pre", "t_blend", "m_post"}}, "producer": {"separate": {"p"}},
         "engine": {"separate": {"e", "c"}},
         "frame": {"frame bench": {"p", "e", "m_pre", "t_blend", "m_post", "c"}},
         "latch": {"frame bench": {"g"}, "separate": {"g"}},
         "vsync": {"frame bench": {"T"}, "separate": {"T"}}}
for app in DIRS:
    got, _ = run("without the %s log" % app, args_of(logs, app))
    good = set(got) == set(full)
    for name, t in got.items():
        lost = next((v for k, v in GIVES[app].items() if k in name), set())
        good = good and t == {k: NM if k in lost else v for k, v in full[name].items()}
    check(good, "without the %s log: its terms are not measured, the others stay" % app)
got, _ = run("no log at all", [])
check(all(v == NM for t in got.values() for v in t.values()), "no log: every term not measured")

got, _ = run("--period-from latch", args_of(logs, "vsync") + ["--period-from", "latch"])
check(got[OPAQUE]["T"] == obs(DAY["latch"], 17041000), "T from the latch probe when asked")

# Several runs of one day.
two = times(src["frame"], "FRAME-SPAN case=360x640-opaque+draw_clean span=blend ", 3900, 4001, 4100)
two = write("frame2.log", two)
v2 = write("vsync2.log", vsync(16900000, 17041000, 17100000, 17041100, 17041100))
more = ["--frame", two, DAY["frame"], "--vsync", v2, DAY["vsync"]]
got, _ = run("two runs", args_of(logs) + more)
check(got[OPAQUE]["t_blend"] == obs(DAY["frame"], 3900, 4100), "two runs: range over both")
check(got[OPAQUE]["T"] == obs(DAY["vsync"], 17041091, 17041100), "two runs: range of the periods")
refused("two runs of different days", args_of(logs) + ["--frame", two, "2027-03-01"],
        needle="different days")

# A frame interval that alternates: the median is one of the two lengths.
alternating = vsync(16034900, 16035000, 18047100, 16035000, 18047000, off=300)
got, err = run("alternating frame interval", args_of(variant("vsync", alternating)))
check(got[OPAQUE]["T"] == obs(DAY["vsync"], 17041000), "alternating interval: T is the mean")
check("differ by 2012000 ns" in err and "shorter ones have 16035000 ns" in err
      and "move the mean" not in err, "alternating interval: a note names the shorter one")
late = vsync(16034900, 16035000, 32000000, 16035000, 18047000, off=303)
got, err = run("alternating, with three late events", args_of(variant("vsync", late)))
check(got[OPAQUE]["T"] == obs(DAY["vsync"], 17041000) and "3 of 600" in err,
      "alternating interval with three late events: a note")

# The latch window at its edges: a longer interrupt latency moves it past the event.
lat = int(re.search(r"^LATCH-CAL irq_latency_ns=(-?\d+)", src["latch"], re.M).group(1))


def latency(by):
    return re.sub(r"(?m)^(LATCH-CAL irq_latency_ns=)-?\d+", r"\g<1>%d" % (lat + by), src["latch"])


got, _ = run("window over the event", args_of(variant("latch", latency(g - 1))))
check(got[OPAQUE]["g"] == obs(DAY["latch"], 0, 1), "window over the event: lower end 0")
got, err = run("window after the event", args_of(variant("latch", latency(g + 5))))
check(got[OPAQUE]["g"] == ZERO and "note" in err, "window after the event: g 0, inferred, a note")
# Only a log from before the parity lines may lack the poll interval.
text = re.sub(r"(?m)^(LATCH-CAL poll_gap_ns_max=|LATCH-SEQ |LATCH-PARITY ).*\n", "", src["latch"])
got, err = run("no poll gap", args_of(variant("latch", text)))
check(got[OPAQUE]["g"] == obs(DAY["latch"], 0, g) and "poll_gap" in err,
      "no widened window: lower end 0, a note")
text = re.sub(r"(?m)^(LATCH-TRIAL|LATCH-SEQ|LATCH-PARITY|LATCH-(OFFSET|RESULT) pass=2).*\n", "", src["latch"])
text = re.sub(r"(?m)^(LATCH-OFFSET pass=1 .* n=(\d+) )next=\d+ later=\d+", r"\1next=0 later=\2", text)
text = re.sub(r"(?m)^(LATCH-RESULT pass=1 ).*$",
              r"\1none reason=no_offset_all_next monotonic=1", text)
none = variant("latch", text, "none")
got, err = run("no latch figure", args_of(none))
check(got[OPAQUE]["g"] == NM and "no_offset_all_next" in err, "no latch figure: g not measured, a note")
got, _ = run("one of two latch runs has no figure",
             args_of(logs) + ["--latch", none["latch"], DAY["latch"]])
check(got[OPAQUE]["g"] == NM, "one of two latch runs without a figure: g not measured")

# --- refusals ---
for app in DIRS:
    refused("--%s without a date" % app, ["--" + app, logs[app]], 2)
    refused("--%s without a date, another log after it" % app,
            ["--" + app, logs[app]] + args_of(logs, app), 2)
    refused("--%s with a bad date" % app, ["--" + app, logs[app], "2027-02-30"], 2, "not a date")
    refused("cut %s log" % app, args_of(variant(app, src[app][:src[app].rindex("-DONE")], "cut")))
    wrong = "vsync" if app != "vsync" else "latch"
    refused("a %s log as --%s" % (wrong, app), ["--" + app, logs[wrong], "2027-02-01"])
    refused("%s log of the cm4" % app,
            args_of(variant(app, src[app].replace("/cm7", "/cm4"))), needle="not an RT1170")
    refused("%s log of the other revision" % app,
            args_of(variant(app, src[app].replace("@B", "@A"))), needle="different boards")
refused("a missing file", ["--frame", os.path.join(work, "none.log"), "2027-02-01"], 2)
refused("an engine log without a board line", args_of(variant(
    "engine", re.sub(r"(?m)^ENGINE-INFO app=.*\n", "", src["engine"]))), needle="names the board")
refused("an engine log without a needed span", args_of(variant(
    "engine", re.sub(r"(?m)^ENGINE-SPAN case=composed-present-cold span=before_blend .*\n", "",
                     src["engine"]))), needle="before_blend")
v = src["vsync"]
refused("vsync lines that disagree",
        args_of(variant("vsync", setline(v, "VSYNC-NEAREST", mean_ns=17041092))),
        needle="the VSYNC-PARITY line gives")
refused("vsync parities that do not give the mean",
        args_of(variant("vsync", setline(v, "VSYNC-PARITY", odd_ns=17041191))),
        needle="is not the mean of")
bare = re.sub(r"(?m)^VSYNC-PARITY .*\n", "", v)
refused("vsync log without the VSYNC-PARITY line", args_of(variant("vsync", bare)),
        needle="no 'VSYNC-PARITY' line")
refused("vsync log of the app before the VSYNC-PARITY line",
        args_of(variant("vsync", bare.replace(" mean_ns=", " median_ns="))), needle="malformed")
refused("vsync log with many odd intervals",
        args_of(variant("vsync", vsync(15900000, 17041091, 17100000, 17041000, 17041000, 300))),
        needle="far from the median")
refused("alternating vsync log with many odd intervals",
        args_of(variant("vsync", vsync(16034900, 16035000, 32000000, 16035000, 18047000, 310))),
        needle="far from the median")
# The alternation must explain the far intervals: 300 of them are not enough.
# Without the latch log, whose period is another one.
# Even 150 x 16035000 and 150 x 16335000, odd 150 x 16115000 and 150 x 16415000:
# both means are within 1 % of the median.
refused("vsync log with a small alternation and 300 late intervals of both parities",
        args_of(variant("vsync", vsync(16035000, 16115000, 16415000, 16185000, 16265000, 300)), "latch"),
        needle="300 of 600 frame intervals are far from the median")
# Even 150 x 16000000 and 150 x 16300000, odd 150 x 16050000 and 150 x 17000000:
# the odd mean is far, but half of the far intervals are even ones.
refused("vsync log with a far parity and 150 late intervals of the other one",
        args_of(variant("vsync", vsync(16000000, 16050000, 17000000, 16150000, 16525000, 300)), "latch"),
        needle="far from the median")
# The same two with the longer length as the median.
refused("vsync log with a small alternation and 300 early intervals of both parities",
        args_of(variant("vsync", vsync(16035000, 16335000, 16415000, 16265000, 16185000, 300)), "latch"),
        needle="300 of 600 frame intervals are far from the median")
refused("vsync log with a far parity and 150 early intervals of the other one",
        args_of(variant("vsync", vsync(16000000, 16950000, 17000000, 16475000, 16850000, 300)), "latch"),
        needle="far from the median")
refused("vsync log with an error line", args_of(variant("vsync", v + "VSYNC-ERROR x\n")))
refused("vsync log of two runs", args_of(variant("vsync", v + v)), needle="more than one run")
refused("vsync log of another panel", args_of(variant(
    "vsync", setline(v, "VSYNC-PROBE", panel="raydium,rm68200"))), needle="different panels")
refused("frame periods of two displays", args_of(variant(
    "vsync", vsync(16035000, 16035354, 16036000, 16035354, 16035354))), needle="differ by more than")
# --- d from an event-delay log ---
DELAYS = sorted(glob.glob(os.path.join(BOARD, "mps2_an500_event_delay", "qemu-run-*.txt")))
if len(DELAYS) < 2:
    sys.exit("FAIL: no committed logs of event_delay")
with open(DELAYS[0], encoding="utf-8", newline="") as f:
    emu_delay = f.read()
D_DAY = "2027-02-07"
SPAN = "EVENT-DELAY-CASE case=%s span=%s "
FROM = "; d: client woken by the frame-done handler, counted from the "


def delay(wait=(3000, 4000, 9000), poll=(20000, 25000, 40000), before=(500, 600, 2000),
          interval=17041000, **counts):
    """A SYNTHETIC event-delay log of a 1 GHz core (cycles are ns). The times of
    `woken` are wait + poll; the other two cases get far longer ones."""
    text = swap(emu_delay, "board=mps2/an500", "board=" + RT)
    text = setline(text, "CLOCK m7_root_hz=", m7_root_hz=10**9, sys_clock_hw_cycles_per_sec=10**9)
    text = setline(text, "CLOCK ns_from=", hz=10**9)
    for case in ("woken", "poll", "woken-blend"):
        own = case == "woken"
        a = wait if own else (100000, 500000, 900000)
        b = poll if own else (200000, 300000, 400000)
        spans = {"frame_interval": (interval - 100, interval, interval + 100),
                 "handler_to_thread": a, "thread_to_engine": b,
                 "handler_to_engine": [x + y for x, y in zip(a, b)]}
        if case != "woken-blend":
            spans["event_to_handler_at_most"] = before if own else (70000, 80000, 90000)
        for span, (lo, med, hi) in spans.items():
            text = setline(text, SPAN % (case, span), cycles_min=lo, cycles_median=med,
                           cycles_max=hi, ns_min=lo, ns_median=med, ns_max=hi)
    if counts:
        text = setline(text, "EVENT-DELAY-RUN case=woken ", **counts)
    return setline(text, "EVENT-DELAY-INFO at=end", uptime_ms=32000)


def with_d(text, name="delay", day=D_DAY):
    return ["--event-delay", write(name + ".log", text), day]


def no_d(what, args, needle):
    """d not measured with a note, and the scenarios as without the log."""
    got, err = run(what, args)
    check(got and all(t["d"] == NM for t in got.values()) and "d: client" not in str(got)
          and "note: d is not measured: " in err and needle in err,
          what + ": d not measured, never 0, and a note says why")
    return got


D = with_d(delay())
got, err = run("with an event-delay log", args_of(logs) + D)
d = obs(D_DAY, 23000, 51000)  # 49000 after the handler, 2000 before it
check(err == "" and got == {n + FROM + "frame-done flag": dict(t, d=d) for n, t in full.items()},
      "latch before the event: d from the flag, the path in the name, nothing else changed")
rc, table, _ = call(BUDGET, os.path.join(work, "out.json"))
check(rc == 0 and "0.023 to 0.051" in table and "| none |" in table,
      "precomposition-budget.py takes d, and no term is missing")
more = with_d(delay(wait=(1000, 4000, 9000), before=(500, 600, 4000)), "delay2")
got, _ = run("two event-delay runs", args_of(logs) + D + more)
check(got[OPAQUE + FROM + "frame-done flag"]["d"] == obs(D_DAY, 21000, 53000),
      "two event-delay runs: range over both")
refused("event-delay runs of different days", args_of(logs) + D + more[:2] + ["2027-02-08"],
        needle="different days")

# What is missing for d.
base, _ = run("no latch log", args_of(logs, "latch"))
check(no_d("event-delay without a latch log", args_of(logs, "latch") + D, "--latch") == base,
      "event-delay without a latch log: nothing else changed")
no_d("event-delay, latch log without a window", args_of(none) + D, "no_offset_all_next")
no_d("event-delay, one of two latch logs without a window",
     args_of(logs) + ["--latch", none["latch"], DAY["latch"]] + D, "no_offset_all_next")
# Only a log from before the parity lines may lack it.
old = re.sub(r"(?m)^(LATCH-INFO underflow_events=|LATCH-SEQ |LATCH-PARITY ).*\n", "", src["latch"])
no_d("event-delay, latch log without store_ns_max", args_of(variant("latch", old)) + D,
     "no store_ns_max")

# The latch window across and after the event. By the latency: only the flag moves.
got, _ = run("window over the event, with d", args_of(variant("latch", latency(g - 1))) + D)
check(got[OPAQUE + FROM + "frame-done flag"]["d"] == d
      and got[OPAQUE + FROM + "frame-done flag"]["g"] == obs(DAY["latch"], 0, 1),
      "window over the event: d from the flag")
store = int(re.search(r"store_ns_max=(\d+)", src["latch"]).group(1))
last, first = map(int, re.search(r"^LATCH-RESULT pass=2 last_all_next_w_ns=(-?\d+) "
                                 r"first_no_next_w_ns=(-?\d+)", src["latch"], re.M).groups())
got, err = run("window after the event, with d", args_of(variant("latch", latency(g + 5))) + D)
check(got[OPAQUE + FROM + "latch"]["d"] == {
    "min": 23000 - first - store, "max": 49000 - last, "unit": "ns", "tag": "inferred"}
    and got[OPAQUE + FROM + "latch"]["g"] == ZERO,
    "window after the event: g 0 and d from the latch, inferred, without the handler's bound")
text = re.sub(r"(?m)^LATCH-CAL irq_latency_ns=.*$",
              "LATCH-CAL irq_latency_ns=unavailable (test)", src["latch"])
text = re.sub(r"(?m)^LATCH-CAL poll_gap_ns_max=.*\n", "", text)
got, _ = run("no interrupt latency, with d", args_of(variant("latch", text)) + D)
t = got.get(OPAQUE + FROM + "handler", {})
check(t.get("g") == obs(DAY["latch"], 0, -last) and t.get("d") == obs(D_DAY, 23000, 49000),
      "no interrupt latency: g and d from the handler, its bound not added")


def later(lines):
    """The latch log without its trials, the fine pass so many lines later.
    Also gives last_all_next_w_ns and the latest latch of that pass."""
    text = re.sub(r"(?m)^(LATCH-TRIAL|LATCH-SEQ|LATCH-PARITY).*\n", "", src["latch"])

    def move(m):
        row = re.sub(r"(?<=o_lines=)\S+", lambda o: "%.3f" % (float(o[0]) + lines), m[0])
        return re.sub(r"(w_ns(?:_min|_max)?=)(-?\d+)",
                      lambda w: w[1] + str(int(w[2]) + lines * line), row)
    text = re.sub(r"(?m)^LATCH-(OFFSET|RESULT) pass=2.*$", move, text)
    return text, last + lines * line, first + lines * line + store


text, _, latest = later(5)
check(0 < latest < 23000, "the shifted window goes over the event")
got, err = run("latch around the handler", args_of(variant("latch", text)) + D)
check(got.get(OPAQUE + FROM + "frame-done flag", {}).get("d") == d
      and "up to %d ns after the frame-done handler" % latest in err,
      "window over the event and the handler: d from the flag, a note on the backend")
text, near_h, latest = later(6)
check(0 < near_h < latest < 23000, "the shifted window lies after the handler")
got, err = run("latch after the handler", args_of(variant("latch", text)) + D)
t = got.get(OPAQUE + FROM + "latch", {})
check(t.get("g") == ZERO and t.get("d") == {"min": 23000 - latest, "max": 49000 - near_h,
                                             "unit": "ns", "tag": "inferred"}
      and "up to %d ns after the frame-done handler" % latest in err,
      "latch after the handler: d from the latch, a note on the backend")
text, _, latest = later(7)
check(latest > 23000, "the shifted window ends after the engine's report")
no_d("latch after the engine's report", args_of(variant("latch", text)) + D,
     "may be before the latch")

# What the event-delay report warns of.
REPORT = os.path.join(here, "rt1170-event-delay-report.py")
for interval, part in ((17001000, True), (16999000, True), (17002000, False), (17041000, False)):
    args = with_d(delay(interval=interval), "poll")
    got, err = run("poll period against %d ns" % interval, args_of(logs) + args)
    rc, out, _ = call(REPORT, "--date", D_DAY, args[1])
    check(rc == 0 and ("are a part of the possible range" in out) == part == ("no bound" in err)
          and got[OPAQUE + FROM + "frame-done flag"]["d"] == d,
          "poll period against %d ns: %s, as in the report; d is not of that case"
          % (interval, "a note" if part else "no note"))
_, err = run("underflows", args_of(logs) + with_d(delay(underflows=7)))
check("underflows=7" in err, "underflows in the case used: a note")

# The committed emulated logs.
both = [a for path in DELAYS for a in ("--event-delay", path, "2027-01-02")]
refused("emulated event-delay log without --test-logs", both[:3], needle="not an RT1170")
got, err = run("emulated event-delay logs with --test-logs", args_of(emu) + both + ["--test-logs"])
ns = []
for path in DELAYS:
    with open(path, encoding="utf-8") as f:
        text = f.read()
    ns.append([tuple(map(int, re.search("^" + SPAN % ("woken", span) + r".* ns_min=(\d+) .*ns_max=(\d+)",
                                        text, re.M).groups()))
               for span in ("handler_to_engine", "event_to_handler_at_most")])
want = obs("2027-01-02", min(s[0] for s, _ in ns), max(s[1] + b[1] for s, b in ns))
check(got and all(n.startswith(MARK) and n.endswith("flag") and t["d"] == want
                  for n, t in got.items()) and "late=6" in err,
      "emulated event-delay logs: d under the marker, and a note on the late latches")

# Refused event-delay logs, by the same rules as the others.
text = delay()
at = text.rindex("EVENT-DELAY-DONE")
refused("--event-delay without a date", ["--event-delay", D[1]], 2)
refused("--event-delay with a bad date", ["--event-delay", D[1], "2027-02-30"], 2, "not a date")
refused("a missing event-delay log", ["--event-delay", os.path.join(work, "none.log"), D_DAY], 2)
refused("a latch log as --event-delay", ["--event-delay", logs["latch"], D_DAY])
for what, bad, needle in (
        ("cut", text[:at], "no EVENT-DELAY-DONE"),
        ("damaged", swap(text, "cycles_min=23000 ", "cycles_min=23001 "), "ns_min"),
        ("failed", text[:at] + "EVENT-DELAY-ERROR x\n", "the app reported"),
        ("cm4", text.replace("/cm7", "/cm4"), "not an RT1170"),
        ("other revision", text.replace("@B", "@A"), "different boards"),
        ("other output", setline(text, "EVENT-DELAY v1", output="1280x720", overlay="640x360"),
         "output 1280x720"),
        ("other frame period", delay(interval=16035000), "event-delay logs differ by more than")):
    refused("event-delay log: " + what, args_of(logs) + with_d(bad, "bad"), needle=needle)
sys.exit(1 if failed else 0)
PY
python3 -I "$work/check.py" "$here" "$work"
rc=$?
[ $rc -eq 0 ] && echo "PASS" || echo "FAIL"
exit $rc
