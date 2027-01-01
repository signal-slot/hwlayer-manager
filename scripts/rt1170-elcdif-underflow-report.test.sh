#!/bin/sh
# Self-test of rt1170-elcdif-underflow-report.py with SYNTHETIC logs. No board
# figure here: every number below is made up.
set -u

here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-elcdif-underflow-report.py
source_c=$here/../tests/board/rt1170_elcdif_underflow_probe/src/main.c
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

fails=0
fail() {
    echo "FAIL: $*" >&2
    fails=$((fails + 1))
}

# The generator takes the printk format strings from the app's source, checks
# that they are the ones the report was written for, and writes the synthetic
# logs through them.
cat >"$dir/gen.py" <<'EOF'
import re
import sys

d, source = sys.argv[1], sys.argv[2]
with open(source, encoding="utf-8") as f:
    text = re.sub(r"/\*.*?\*/", "", f.read(), flags=re.S)

# Every printk format but the ELCDIF-UF-ERROR ones, which the report only detects.
found = []
for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRI[du]64)\s*)+)', text):
    parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI([du])64', m.group(1))
    fmt = "".join(s if not macro else macro for s, macro in parts).replace("\\n", "\n")
    if "ELCDIF-UF-ERROR" not in fmt:
        found.append(fmt)

EXPECTED = [
    "ELCDIF-UF-BOOT v1 app=rt1170_elcdif_underflow_probe starting display drivers\n",
    "ELCDIF-UF-INFO dwt lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u\n",
    " %s_min=none %s_max=none",
    " %s_min=%d %s_max=%d",
    " fd=%d fd_en=%d vs=%d vs_en=%d uf=%d uf_en=%d",
    " buf=%c dur_ns=%d cur_in=%c next_in=%c cur_out=%c next_out=%c "
    "ctrl1_in=0x%08x ctrl1_out=0x%08x",
    " inj=%s inj_before=0x%08x inj_after=0x%08x inj_ns=%d",
    "ELCDIF-UF-INJECTION part=%s n=%u ran=%u no_effect=%u not_armed=%u: %s\n",
    "ELCDIF-UF-CAL clean_ns_min=%d clean_ns_median=%d clean_ns_max=%d\n",
    "ELCDIF-UF-CAL buffers=%s calls=%u ns_min=%d ns_median=%d ns_max=%d irregular=%u\n",
    "ELCDIF-UF-INFO settled calls=%u ctrl1=0x%08x cur_buf=0x%08x next_buf=0x%08x\n",
    "ELCDIF-UF-CAL period_ns=%d latch_frames=%u\n",
    "ELCDIF-UF-FLAG rep=%u locked=%d wait_ns=%d ctrl1_out=0x%08x ctrl1=0x%08x",
    "\n",
    "ELCDIF-UF-SUMMARY part=flag n=%u unlocked=%u uf_seen=%u fd_set_en_clear=%u "
    "fd_clear_en_clear=%u fd_en_set=%u\n",
    "ELCDIF-UF-DELAY part=%s delay8=%u rep=%u locked=%d entry_ns=%d to_boundary_ns=%d",
    " uf_seen=%d",
    "\n",
    "ELCDIF-UF-SUMMARY part=%s n=%u unlocked=%u uf_seen=",
    "na",
    "%u",
    " used=%u latched=%u not_latched=%u before_boundary=%u fd1=%u fd1_not_latched=%u "
    "fd0=%u fd0_not_latched=%u",
    "\n",
    "ELCDIF-UF-FOLLOW gap=%s rep=%u seq=%u locked=%d gap_ns=%d to_boundary_ns=%d",
    "\n",
    "ELCDIF-UF-SUMMARY part=%s n=%u first_not_latched=%u not_latched_by_seq=",
    "%s%u",
    "\n",
    "ELCDIF-UF-NATURAL n=%u",
    " ctrl1_after=0x%08x uf_call=%d uf_wait=%d cb_call=%u cb_wait=%u\n",
    "ELCDIF-UF-SUMMARY part=natural n=%u locked=%d ms=%d underflow_writes=%u uf_call=%u "
    "uf_wait=%u not_latched=%u",
    " cb_writes=%u cb_call=%u cb_wait=%u\n",
    "ELCDIF-UF-DONE status=%s cases=%u errors=%d\n",
    "ELCDIF-UF-PROBE v1 board=%s panel=%s output=%ux%u fb_num=%d flag=%ux%u_frames "
    "delay=%ux%u follow=2x%ux%u natural=%u\n",
    "ELCDIF-UF-INFO display=%s ready=%d panel=%s ready=%d\n",
    "ELCDIF-UF-INFO core_hz=%u lcdif_root_hz=%u period_ns_from_root=%u (computed, not measured)\n",
    "ELCDIF-UF-INFO buffers a=0x%08x b=0x%08x bytes=%u\n",
    "ELCDIF-UF-INFO display_blanking_off returned %d\n",
    "ELCDIF-UF-INFO at=start uptime_ms=%d\n",
    "ELCDIF-UF-INFO at=end uptime_ms=%d calls=%u\n",
]
if found != EXPECTED:
    for fmt in EXPECTED:
        if fmt not in found:
            print("not in src/main.c any more: %r" % fmt, file=sys.stderr)
    for fmt in found:
        if fmt not in EXPECTED:
            print("new in src/main.c: %r" % fmt, file=sys.stderr)
    sys.exit("the printk formats of src/main.c are not those the report reads")
# What the report takes from the source besides the formats.
squeezed = " ".join(text.split())
for needed in ("delay_eighths[] = {2, 6, 10, 14, 18, 22, 28, 36};",
               "#define FOLLOW_CALLS 5 ",
               'injection_name[] = {"ran", "no_effect", "not_armed"};',
               '"injection was never tried"', '"injection had no effect"', '"the handler ran"',
               '"injection had no effect in some trials"',
               "return c->cur_out == address(c->buf);",
               "return (ctrl1 & UF) != 0 || (ctrl1 & UF_EN) == 0;",
               "(uint64_t)dur + period / 16u < left",
               "any += in_call_uf || in_wait_uf;",
               "handler_underflows++;",
               "display_register_event_cb(display, count_underflow, NULL, "
               "DISPLAY_EVENT_FIFO_UNDERFLOW, true, &handle);",
               "uint32_t cb_call = rec[i].cb_ret - cb_before;",
               "uint32_t cb_wait = rec[i].cb_after - rec[i].cb_ret;",
               "cb_writes += cb_call + cb_wait > 0;"):
    if needed not in squeezed:
        sys.exit("src/main.c no longer has: " + needed)

(BOOT, DWT, NONE_R, RANGE, BITS, CALL, INJ, INJLINE, CLEAN, CAL, SETTLED, PERIOD, FLAG, NL, SFLAG,
 DELAY, UFSEEN, _, SDELAY, NA, NUMBER, SDELAY2, _, FOLLOW, _, SFOLLOW, SEQ, _, NATURAL,
 NATURAL2, SNATURAL, SNATURAL2, DONE, PROBE, DISPLAY, CORE, BUFFERS, BLANKING, START, END) = found

T, C = 16000000, 800000          # synthetic period and clean time, ns
FD, UF, FD_EN, UF_EN = 1 << 9, 1 << 10, 1 << 13, 1 << 14
EIGHTHS = (2, 6, 10, 14, 18, 22, 28, 36)
A, B = 0x80000000, 0x80200000


def call(n, latched, left, ctrl_in=UF_EN):
    """One write: latched, it waits past the next event; if not, only the clean."""
    buf = "ab"[n % 2]
    old = "ab"[(n + 1) % 2]
    return dict(buf=buf, dur=left + T if latched else C + 20, cur_in=old, next_in=old,
                cur_out=buf if latched else old, next_out=buf, ctrl_in=ctrl_in, ctrl_out=UF_EN)


def text_of(c):
    return CALL % (c["buf"], c["dur"], c["cur_in"], c["next_in"], c["cur_out"], c["next_out"],
                   c["ctrl_in"], c["ctrl_out"])


def range_of(name, v):
    return RANGE % (name, min(v), name, max(v)) if v else NONE_R % (name, name)


def make(flag="set", control="waits", inj="ran", path="exists", follow="stays",
         natural="none", locked=1, nat_locked=1, nofd=False, injfd=False):
    """A whole synthetic run of one way the hardware might behave."""
    reps = dict(flag=3, delay=2, follow=2, natural=6)
    out = ["SYNTHETIC LOG made by rt1170-elcdif-underflow-report.test.sh: no board, no "
           "measurement",
           BOOT,
           PROBE % ("SYNTHETIC-not-a-board", "synthetic,panel", 720, 1280, 0, reps["flag"], 5,
                    len(EIGHTHS), reps["delay"], reps["follow"], 5, reps["natural"]),
           DISPLAY % ("synthetic-display", 1, "synthetic-panel", 1),
           CORE % (996000000, 62000000, T),
           DWT % (1, 1, 1, 100),
           BUFFERS % (A, B, 1843200),
           START % 45001,
           SETTLED % (8, UF_EN, B, B),
           CLEAN % (C - 10, C, C + 10),
           CAL % ("same", 120, T - 100, T, T + 100, 0),
           CAL % ("other", 120, T - 100, T, T + 100, 0),
           PERIOD % (T, 1)]

    # Part 1
    seen = []
    for rep in range(reps["flag"]):
        v = UF_EN | (FD if flag == "set" or (flag == "both" and rep) else 0)
        if flag == "uf":
            v = FD
        if flag == "enabled":
            v = UF_EN | FD | FD_EN
        seen.append(v)
        out.append((FLAG % (rep, locked, 5 * T + T // 2, UF_EN, v)) +
                   BITS % tuple(bool(v & bit) for bit in (FD, FD_EN, 1 << 8, 1 << 12, UF, UF_EN)) +
                   NL)
    rest = [v for v in seen if locked and not v & UF and v & UF_EN]
    out.append(SFLAG % (reps["flag"], 0 if locked else len(seen),
                        sum(bool(locked and (v & UF or not v & UF_EN)) for v in seen),
                        sum(not v & FD_EN and bool(v & FD) for v in rest),
                        sum(not v & FD_EN and not v & FD for v in rest),
                        sum(bool(v & FD_EN) for v in rest)))

    injections = {}

    def injection(i, before):
        kind = {"ran": "ran", "none": "no_effect", "never": "not_armed",
                "mixed": "ran" if i % 2 else "no_effect"}[inj]
        after = {"ran": before & ~UF_EN, "no_effect": before | UF,
                 "not_armed": before}[kind]
        if kind == "not_armed":
            before = after = before | UF
        return kind, before, after

    def delay(part):
        trials = []
        for rep in range(reps["delay"]):
            for i, q in enumerate(EIGHTHS):
                left = T - q * T // 8 % T
                pending = q > 8 and (flag != "clear" or injfd) and not nofd
                before = UF_EN | (FD if pending else 0)
                kind = None
                if part == "control":
                    ok = not (control == "early" and q == 10)
                else:
                    kind, ib, ia = injection(i, before)
                    early = {"exists": pending, "absent": False, "contradict": False,
                             "fd0": q == 2, "partial": pending and rep == 0}[path]
                    ok = not (kind == "ran" and early)
                c = call(rep + i, ok, left, UF_EN if kind == "ran" else before)
                line = DELAY % (part, q, rep, locked, q * T // 8, left) + text_of(c)
                if part == "control":
                    line += UFSEEN % 0
                else:
                    line += INJ % (kind, ib, ia, 500)
                out.append(line + NL)
                trials.append((c, ok, left, pending, kind))
        used = [t for t in trials if locked and (part == "control" or t[4] == "ran")]
        if part == "injected":
            injections[part] = [t[4] for t in trials]
            out.append(injection_line(part))
        line = SDELAY % (part, len(trials), 0 if locked else len(trials))
        line += NA if part == "injected" else NUMBER % 0
        line += SDELAY2 % (len(used), sum(t[1] for t in used), sum(not t[1] for t in used),
                           sum(t[0]["dur"] + T // 16 < t[2] for t in used),
                           sum(t[3] for t in used), sum(t[3] and not t[1] for t in used),
                           sum(not t[3] for t in used),
                           sum(not t[3] and not t[1] for t in used))
        line += range_of("latched_dur_ns", [t[0]["dur"] for t in used if t[1]])
        line += range_of("not_latched_dur_ns", [t[0]["dur"] for t in used if not t[1]])
        out.append(line + NL)
        return len(trials)

    def injection_line(part):
        kinds = injections[part]
        ran, none = kinds.count("ran"), kinds.count("no_effect")
        note = ("injection was never tried" if not ran + none else
                "injection had no effect" if not ran else
                "the handler ran" if not none else "injection had no effect in some trials")
        return INJLINE % (part, len(kinds), ran, none, kinds.count("not_armed"), note)

    cases = reps["flag"] + delay("control")

    # Part 5
    records = []
    for n in range(reps["natural"]):
        uf_wait = int(natural in ("underflow", "path") and n == 2)
        ok = not (natural == "path" and n == 3 or natural in ("early", "unexplained") and n == 3)
        if natural == "unexplained":
            uf_wait = int(n == 4)
        # In the clean the handler sees it and CTRL1 keeps no trace.
        cb_call = {"clean": (0, 1, 2, 0, 0, 0), "clean-early": (0, 0, 1, 0, 0, 0)}.get(
            natural, (0,) * 6)[n]
        if natural == "clean-early":
            ok = n != 3
        cb_wait = 0 if natural == "trace-only" else uf_wait
        if natural == "trace-only":
            uf_wait = int(n == 2)
        records.append((call(n, ok, 3 * T // 4), ok, 0, uf_wait, cb_call, cb_wait))
        c = records[-1][0]
        out.append(NATURAL % n + text_of(c) +
                   NATURAL2 % (UF_EN | (UF if uf_wait else 0), 0, uf_wait, cb_call, cb_wait))
    durs = [r[0]["dur"] for r in records]
    out.append(SNATURAL % (len(records), nat_locked, 400,
                           sum(r[2] or r[3] for r in records), sum(r[2] for r in records),
                           sum(r[3] for r in records), sum(not r[1] for r in records)) +
               range_of("dur_ns", durs) +
               SNATURAL2 % (sum(bool(r[4] or r[5]) for r in records), sum(r[4] for r in records),
                            sum(r[5] for r in records)))
    cases += len(records) + delay("injected")

    # Part 4
    for gap in ("long", "short"):
        part = "follow-" + gap
        kinds, early, by_seq = [], 0, [0] * 5
        for rep in range(reps["follow"]):
            kind, ib, ia = injection(1, UF_EN | (FD if flag != "clear" else 0))
            kinds.append(kind)
            lost = kind == "ran" and follow != "nothing"
            oks = [True] * 5
            if lost:
                oks[0] = False
                if gap == "long" and follow == "stays":
                    oks = [False] * 5
                if gap == "long" and follow == "falls":
                    oks[1] = False
                if gap == "long" and follow == "partial" and rep == 0:
                    oks = [False] * 5
                if gap == "long" and follow == "partial" and rep == 1:
                    oks[1] = True
            counted = locked and kind == "ran" and not oks[0]
            early += counted
            entry, prev = 18 * T // 8, 0  # after the anchor, and the return before
            for seq in range(5):
                by_seq[seq] += bool(counted and not oks[seq])
                if seq:
                    entry = entry + 2 * T if gap == "long" else prev + T // 8
                left = T - entry % T
                c = call(seq, oks[seq], left)
                if gap == "short" and seq == 1 and oks[seq]:
                    # CUR_BUF already holds the queued buffer.
                    c.update(cur_in=c["buf"])
                    if follow == "short-early":
                        c["dur"] = C + 20
                line = FOLLOW % (gap, rep, seq, locked, entry - prev, left) + text_of(c)
                prev = entry + c["dur"]
                if seq == 0:
                    line += INJ % (kind, ib, ia, 500)
                out.append(line + NL)
        injections[part] = kinds
        out.append(injection_line(part))
        line = SFOLLOW % (part, reps["follow"], early)
        for i in range(5):
            line += SEQ % ("," if i else "", by_seq[i])
        out.append(line + NL)
        cases += reps["follow"]

    out += [END % (90000, 999), DONE % ("ok", cases, 0)]
    return [s.rstrip("\n") for s in out]


def write(name, lines, end="\r\n"):
    with open("%s/synthetic-%s.log" % (d, name), "wb") as f:
        f.write((end.join(lines) + end).encode("latin-1"))


good = make()
write("good", good)
write("lf", good, "\n")
write("stamped", ["%d.%06d %s\x00\x80" % (i, i, s) for i, s in enumerate(good)])
write("noboot", [s for s in good if "UF-BOOT" not in s])
write("blanking", good[:7] + [BLANKING.rstrip("\n") % -88] + good[7:])

# The readings.
write("absent", make(flag="clear", path="absent", follow="nothing"))
write("absent-natpath", make(flag="clear", path="absent", follow="nothing", natural="path"))
write("absent-follow", make(flag="clear", path="absent", follow="stays"))
write("clear-exists", make(flag="clear", injfd=True, follow="nothing"))
write("clear-pending", make(flag="clear", injfd=True, path="contradict", follow="nothing"))
write("noeffect", make(inj="none"))
write("never", make(inj="never"))
write("somenoeffect", make(inj="mixed"))
write("nonatural", make(natural="none"))
write("underflows", make(natural="underflow"))
write("natpath", make(natural="path"))
write("natclean", make(natural="clean"))
write("natclean-early", make(natural="clean-early"))
write("nattrace", make(natural="trace-only"))
write("noeffect-natclean", make(inj="none", natural="clean"))
write("natearly", make(natural="early"))
write("natunexplained", make(natural="unexplained"))
write("natstale", make(natural="path", nat_locked=0))
write("control-early", make(control="early"))
write("contradict", make(path="contradict", follow="nothing"))
write("fd0early", make(path="fd0"))
write("partialpath", make(path="partial"))
write("nofd", make(nofd=True, follow="nothing"))
write("noeffect-natpath", make(inj="none", natural="path"))
write("absent-noeffect", make(flag="clear", inj="none", follow="nothing"))
write("control-natpath", make(control="early", natural="path"))
write("flagboth", make(flag="both"))
write("flaguf", make(flag="uf"))
write("flagenabled", make(flag="enabled"))
write("unlocked", make(locked=0))
write("falls", make(follow="falls"))
write("followpartial", make(follow="partial"))
write("short-early", make(follow="short-early"))


def index(prefix, lines=good, nth=0):
    return [i for i, s in enumerate(lines) if s.startswith(prefix)][nth]


def edit(name, prefix, old, new, lines=good, nth=0):
    i = index(prefix, lines, nth)
    assert old in lines[i], (name, lines[i])
    write(name, lines[:i] + [lines[i].replace(old, new, 1)] + lines[i + 1:])


def drop(name, prefix, lines=good, nth=0):
    i = index(prefix, lines, nth)
    write(name, lines[:i] + lines[i + 1:])


def double(name, prefix, lines=good, nth=0):
    i = index(prefix, lines, nth)
    write(name, lines[:i + 1] + lines[i:])


def cut(name, prefix, keep, nth=0):
    i = index(prefix, good, nth)
    write(name, good[:i] + [good[i][:keep]] + good[i + 1:])


drop("noheader", "ELCDIF-UF-PROBE")
drop("nodone", "ELCDIF-UF-DONE")
def put(name, *changes):
    """good with fields replaced: (prefix of the line, field, value) each."""
    lines = list(good)
    for prefix, field, value in changes:
        i = index(prefix, lines)
        lines[i], n = re.subn(r"(?<= %s=)[^ ]+" % field, str(value), lines[i])
        assert n == 1, (name, field, lines[i])
    write(name, lines)


# One figure each that cannot be what the app printed.
SAME, CONTROL1 = "ELCDIF-UF-CAL buffers=same", "ELCDIF-UF-DELAY part=control"
put("bad-ready", ("ELCDIF-UF-INFO display=", "display", "synthetic-display"))
edit("bad-ready", "ELCDIF-UF-INFO display=", "ready=1", "ready=0")
put("bad-bytes", ("ELCDIF-UF-INFO buffers", "bytes", 184320))
put("bad-pixels", ("ELCDIF-UF-INFO core_hz=", "period_ns_from_root", 1600000))
put("bad-settled", ("ELCDIF-UF-INFO settled", "calls", 7))
put("bad-clean", ("ELCDIF-UF-CAL clean", "clean_ns_min", 900000))
put("bad-calcalls", (SAME, "calls", 12))
put("bad-order", (SAME, "ns_max", 1600010), (SAME, "irregular", 1))
put("bad-irregular", (SAME, "irregular", 2))
put("bad-extreme", (SAME, "ns_min", 1599990))
put("bad-many", (SAME, "irregular", 13), (SAME, "ns_max", 32000000))
put("bad-median", ("ELCDIF-UF-CAL period_ns=", "period_ns", 16000001))
put("bad-latch", ("ELCDIF-UF-CAL period_ns=", "latch_frames", 2))
put("bad-period", ("ELCDIF-UF-CAL period_ns=", "period_ns", 0))
put("bad-wait", ("ELCDIF-UF-FLAG", "wait_ns", 8800000))
put("bad-dur", ("ELCDIF-UF-NATURAL", "dur_ns", 2000), ("ELCDIF-UF-SUMMARY part=natural", "dur_ns_min", 2000))
put("bad-entry", (CONTROL1, "entry_ns", 3000000), (CONTROL1, "to_boundary_ns", 13000000))
put("bad-boundary", (CONTROL1, "to_boundary_ns", 1400000))
put("bad-gap", ("ELCDIF-UF-FOLLOW", "gap_ns", 3600000))
put("bad-ms", ("ELCDIF-UF-SUMMARY part=natural", "ms", 40))
put("bad-uptime", ("ELCDIF-UF-INFO at=end", "uptime_ms", 46000))
put("bad-calls", ("ELCDIF-UF-INFO at=end", "calls", 9))

edit("fail", "ELCDIF-UF-DONE", "status=ok", "status=fail")
edit("errors", "ELCDIF-UF-DONE", "errors=0", "errors=1")
write("error", good[:-1] + ["ELCDIF-UF-ERROR synthetic", good[-1]])
write("boot-before", [BOOT.rstrip("\n")] + good)
write("boot-after", good[:8] + [BOOT.rstrip("\n")] + good[8:])
lateboot = [s for s in good if "UF-BOOT" not in s]
write("boot-only-after", lateboot[:8] + [BOOT.rstrip("\n")] + lateboot[8:])
write("two", good + good)
write("two-noboot", lateboot + lateboot)
write("two-partial", good[:20] + good)
cut("cut-flag", "ELCDIF-UF-FLAG", 60)
cut("cut-control", "ELCDIF-UF-DELAY part=control", 90)
cut("cut-injected", "ELCDIF-UF-DELAY part=injected", 150)
cut("cut-follow", "ELCDIF-UF-FOLLOW", 100)
cut("cut-natural", "ELCDIF-UF-NATURAL", -1)
for i, part in enumerate(("flag", "control", "natural", "injected", "follow-long",
                          "follow-short")):
    cut("cut-sum-" + part, "ELCDIF-UF-SUMMARY part=" + part, -2)
cut("cut-injline", "ELCDIF-UF-INJECTION", -4)
i = index("ELCDIF-UF-DELAY")
write("cut-merged", good[:i] + [good[i][:90] + good[i + 1]] + good[i + 2:])
write("cut-keyword", good[:i] + ["ELCDIF-UF-DEL"] + good[i:])
for short, prefix in (("flag", "ELCDIF-UF-FLAG"), ("control", "ELCDIF-UF-DELAY part=control"),
                      ("injected", "ELCDIF-UF-DELAY part=injected"),
                      ("natural", "ELCDIF-UF-NATURAL"), ("follow", "ELCDIF-UF-FOLLOW")):
    drop("lost-" + short, prefix, nth=1)
    double("twice-" + short, prefix, nth=1)
i = index("ELCDIF-UF-DELAY")
write("order", good[:i] + [good[i + 1], good[i]] + good[i + 2:])
drop("no-summary", "ELCDIF-UF-SUMMARY part=natural")
double("twice-summary", "ELCDIF-UF-SUMMARY part=flag")
drop("no-injline", "ELCDIF-UF-INJECTION part=follow-short")
edit("cases", "ELCDIF-UF-DONE", "cases=", "cases=1")
edit("sum-n", "ELCDIF-UF-SUMMARY part=natural", "n=6", "n=5")
edit("sum-flag", "ELCDIF-UF-SUMMARY part=flag", "fd_set_en_clear=3", "fd_set_en_clear=2")
edit("sum-control", "ELCDIF-UF-SUMMARY part=control", "used=16", "used=15")
edit("sum-before", "ELCDIF-UF-SUMMARY part=injected", "before_boundary=12",
     "before_boundary=11")
edit("sum-range", "ELCDIF-UF-SUMMARY part=injected", "not_latched_dur_ns_max=800020",
     "not_latched_dur_ns_max=800021")
edit("sum-follow", "ELCDIF-UF-SUMMARY part=follow-long", "by_seq=2,2,2,2,2", "by_seq=2,2,2,2,1")
edit("sum-natural", "ELCDIF-UF-SUMMARY part=natural", "underflow_writes=0",
     "underflow_writes=1")
for field in ("cb_writes", "cb_call", "cb_wait"):
    edit("sum-" + field, "ELCDIF-UF-SUMMARY part=natural", field + "=0", field + "=1")
edit("old-trial", "ELCDIF-UF-NATURAL", " cb_call=0 cb_wait=0", "")
edit("old-summary", "ELCDIF-UF-SUMMARY part=natural", " cb_writes=0 cb_call=0 cb_wait=0", "")
edit("sum-injline", "ELCDIF-UF-INJECTION", "ran=16", "ran=15")
edit("sum-text", "ELCDIF-UF-INJECTION", "the handler ran", "injection had no effect")
drop("no-period", "ELCDIF-UF-CAL period_ns=")
drop("no-end", "ELCDIF-UF-INFO at=end")
EOF
python3 -I "$dir/gen.py" "$dir" "$source_c" || exit 1

# run NAME: the report of synthetic-NAME.log into $dir/out and $dir/err.
run() {
    (cd "$dir" && timeout 60 python3 -I "$report" --date 2026-12-31 "synthetic-$1.log" >out 2>err)
}
# ok NAME: exit 0, output in $dir/out.
ok() {
    run "$1"
    rc=$?
    [ "$rc" -eq 0 ] || fail "$1: exit $rc: $(cat "$dir/err")"
    case_name=$1
}
has() {
    grep -qF -- "$1" "$dir/out" || fail "$case_name: output lacks: $1"
}
lacks() {
    ! grep -qF -- "$1" "$dir/out" || fail "$case_name: output has: $1"
}
# refused NAME REASON: exit 1, the reason on stderr, nothing on stdout.
refused() {
    run "$1"
    rc=$?
    [ "$rc" -eq 1 ] || fail "$1: exit $rc, not 1"
    [ ! -s "$dir/out" ] || fail "$1: output on stdout"
    grep -qF -- "$2" "$dir/err" || fail "$1: stderr: $(cat "$dir/err")"
}

ok good
has '# RT1170 eLCDIF underflow probe, 2026-12-31'
has 'never counts toward M1 to M3, and does not choose the M3-06 third target'.
has 'SYNTHETIC-not-a-board'
has '| D-cache clean of one buffer ns | 800000 | 799990 | 800010 |  |  |'
has 'Period T = 16000000 ns (measured); latch_frames = 1.'
has '## Part 1: flag'
has '## Part 2: control'
has '## Part 3: injected'
has '## Part 4: follow-on'
has '## Part 5: natural'
has '| all | 16 | 16 | 4 | 12 | 12 | 12 | 4 | 0 | 12 |'
lacks '0x80000000'
cp "$dir/out" "$dir/good.out"
for same in lf stamped noboot; do
    ok "$same"
    sed "s/synthetic-$same\.log/synthetic-good.log/" "$dir/out" | cmp -s - "$dir/good.out" ||
        fail "$same: the report changes"
done
ok blanking
has '| display_blanking_off | returned -88 |'

# The readings.
exists='**The path exists:**'
absent_text='**The path does not exist:**'
natexists='**The path exists on real hardware events:**'
# No yes and no "no" from part 3 or 5.
no_verdict() {
    lacks "$exists"
    lacks "$absent_text"
    lacks "$natexists"
}
ok good
has 'and are inferred from the driver source'
has '**(a) holds:**'
has 'This is what makes part 3 readable.'
has "$exists"
has 'in all 12 such trials'
has 'follow-long: not_latched_by_seq=2,2,2,2,2, all equal'
has 'follow-short: not_latched_by_seq=2,0,0,0,0: the second write waited'
has 'Whether real underflows trigger the path by themselves: **Not settled.** No underflow was seen in 400 ms (6 writes): the driver'"'"'s handler reported none, during the D-cache cleans either. That is a result'
lacks "$natexists"
lacks '## Both routes'

ok absent
has '**(a) does not hold:**'
has 'So the path does not exist on this hardware.'
has "$absent_text"
has 'follow-long: **Not settled.** first_not_latched=0'
lacks "$exists"

# Part 1 says (a) does not hold, but parts 3 to 5 speak against "no path".
no_absent() {
    lacks 'The path does not exist'
    lacks 'So the path does not exist on this hardware'
    has '**(a) does not hold:**'
    has 'about the path, **Not settled.**'
}
ok absent-natpath
no_absent
has 'part 5 has 1 early return(s)'
ok absent-follow
no_absent
has 'part 4 has 12 early return(s)'
ok clear-exists
no_absent
has 'Part 3 contradicts part 1'
lacks "$exists"
ok clear-pending
no_absent
has 'Part 3 contradicts part 1'
lacks "$exists"

ok noeffect
has '**Not settled.** **The injection had no effect:**'
has 'Bit 10 of inj_after was set in 16 of 16 such trials.'
has 'follow-long: **Not settled.** The injection had no effect'
has 'follow-short: **Not settled.** The injection had no effect'
has 'No injection effect and no natural underflow leaves the question open'
has 'No underflow was seen'
no_verdict
ok absent-noeffect
has '**(a) does not hold:**'
has 'this script leaves the path open.'
lacks 'path does not exist on this hardware'
no_verdict
ok never
has 'The injection was never tried: real underflows came first every time.'
has 'follow-short: **Not settled.** The injection was never tried'
no_verdict
ok somenoeffect
has 'The injection had no effect in 8 trials; they are not counted.'

ok nonatural
has 'Whether real underflows trigger the path by themselves: **Not settled.**'
lacks "$natexists"
ok underflows
has 'handler reported 1, in 1 of 6 writes, in 400 ms.'
has '**Not settled.** No write returned before its latch.'
lacks "$natexists"
ok natpath
has "$natexists"
has 'the first at n=3, after an underflow in the wait of n=2.'
# Underflows during the clean: only the handler's count shows them.
ok natclean
has '| 6 | 1 | 400 | 2 | 3 | 0 | 0 | 0 | 0 | 0 |'
has 'handler reported 3, in 2 of 6 writes, in 400 ms.'
has 'CTRL1 alone shows them in 0 writes'
has '**Not settled.** No write returned before its latch.'
lacks 'No underflow was seen'
lacks 'That is a result'
lacks "$natexists"
ok natclean-early
has 'no line with cb_wait above 0 comes before the first early return (n=3)'
lacks 'That is a result'
lacks "$natexists"
ok nattrace
has 'CTRL1 shows an underflow in 1 of 6 writes'
has 'the two contradict each other.'
lacks 'That is a result'
ok noeffect-natclean
lacks '## Both routes'
ok noeffect-natpath
has "$natexists"
lacks "$exists"
lacks '## Both routes'
ok natearly
has 'not_latched=1 without an underflow reported'
lacks "$natexists"
ok natunexplained
has 'no line with cb_wait above 0 comes before the first early return (n=3)'
lacks "$natexists"
ok natstale
has 'the part started with locked=0'
lacks "$natexists"

ok control-early
has 'another cause exists'
has 'follow-long: **Not settled.** Part 2'
no_verdict
ok control-natpath
has 'part 2 does not give a control without early returns.'
no_verdict
ok contradict
has "This contradicts the page's reading."
has 'it was still set in 12 of those trials.'
no_verdict
ok fd0early
has 'which is not the page'
no_verdict
ok partialpath
has '6 of 12 writes with frame-done pending returned early'
no_verdict
ok nofd
has 'but part 1 does not show fd_clear_en_clear'
no_verdict
ok flagboth
has '**(a) holds sometimes** (2 set, 1 clear)'
ok flaguf
has '**Not settled.** uf_seen or unlocked in most trials (3 of 3)'
ok flagenabled
has 'fd_en_set in 3 trials'
has '**Not settled.** No counted trial.'
lacks '**(a) holds'
ok unlocked
has '**Not settled.** No trial was locked and without an underflow'
has '**Not settled.** No trial was both locked and with inj=ran.'
no_verdict
ok falls
has 'not_latched_by_seq=2,2,0,0,0 falls to 0'
has 'the caller got back in step by itself.'
ok followpartial
has 'follow-long: **Not settled.** not_latched_by_seq=2,1,1,1,1: some sequences got back in step'
ok short-early
has '2 of 2 second writes returned more than T/16 before the boundary'

refused noheader 'before the ELCDIF-UF-PROBE v1 header'
refused nodone 'no ELCDIF-UF-DONE line'
refused fail 'status=fail, not ok'
refused errors 'errors=1, not 0'
refused error 'ELCDIF-UF-ERROR synthetic'
refused boot-before 'second ELCDIF-UF-BOOT line'
refused boot-after 'second ELCDIF-UF-BOOT line'
refused boot-only-after 'ELCDIF-UF-BOOT after the header'
refused two 'second ELCDIF-UF-BOOT line'
refused two-noboot 'more than one run'
refused two-partial 'second ELCDIF-UF-BOOT line'
for name in cut-flag cut-control cut-injected cut-follow cut-natural cut-sum-flag \
    cut-sum-control cut-sum-natural cut-sum-injected cut-sum-follow-long \
    cut-sum-follow-short cut-injline cut-merged cut-keyword; do
    # A SUMMARY line cut inside its last number is still a line: the recomputed
    # value catches it.
    case $name in
    cut-sum-injected) refused "$name" 'lines give not_latched_dur_ns_max=' ;;
    *) refused "$name" 'malformed or cut line' ;;
    esac
    grep -q 'line [0-9]' "$dir/err" || fail "$name: no line number"
done
for part in flag control injected natural follow; do
    refused "lost-$part" 'lines are missing or doubled'
    refused "twice-$part" 'lines are missing or doubled'
done
refused order 'missing, doubled or out of order'
refused no-summary 'no ELCDIF-UF-SUMMARY line of part natural'
refused twice-summary 'second ELCDIF-UF-SUMMARY line of part flag'
refused no-injline 'no ELCDIF-UF-INJECTION line of part follow-short'
refused cases 'ELCDIF-UF-DONE cases='
refused sum-n 'the SUMMARY line says n=5'
refused sum-flag 'the ELCDIF-UF-FLAG lines give fd_set_en_clear=3'
refused sum-control 'the ELCDIF-UF-DELAY lines give used=16'
refused sum-before 'the ELCDIF-UF-DELAY lines give before_boundary=12 to 12'
refused sum-range 'the ELCDIF-UF-DELAY lines give not_latched_dur_ns_max=800020'
refused sum-follow 'the ELCDIF-UF-FOLLOW lines give by_seq=2,2,2,2,2'
refused sum-natural 'the ELCDIF-UF-NATURAL lines give underflow_writes=0'
refused sum-cb_writes 'the ELCDIF-UF-NATURAL lines give cb_writes=0'
refused sum-cb_call 'the ELCDIF-UF-NATURAL lines give cb_call=0'
refused sum-cb_wait 'the ELCDIF-UF-NATURAL lines give cb_wait=0'
# A log of the app before it had the callback cannot show such an underflow.
refused old-trial 'malformed or cut line'
refused old-summary 'malformed or cut line'
refused sum-injline 'give ran=16'
refused sum-text 'give text=the handler ran'
refused no-period "no 'ELCDIF-UF-CAL period_ns=' line"
refused no-end "no 'ELCDIF-UF-INFO at=end' line"

refused bad-ready 'not ready, but status=ok'
refused bad-bytes 'is not two per pixel'
refused bad-pixels 'do not go together'
refused bad-settled 'settled calls=7'
refused bad-clean 'clean_ns min, median, max'
refused bad-calcalls 'calls is not 120'
refused bad-order 'min, median, max'
refused bad-irregular 'irregular=2 does not go'
refused bad-extreme 'irregular=0 does not go'
refused bad-many 'more irregular intervals than the app accepts'
refused bad-median 'period_ns is not the ns_median'
refused bad-latch 'latch_frames=2 does not go'
refused bad-period 'period_ns is 0'
refused bad-wait 'wait_ns is shorter'
refused bad-dur 'dur_ns is below half'
refused bad-entry 'entry_ns is before delay8'
refused bad-boundary 'entry_ns and to_boundary_ns'
refused bad-gap 'gap_ns, dur_ns before it'
refused bad-ms 'part natural: ms=40 is shorter'
refused bad-uptime 'too soon after'
refused bad-calls 'calls=9 is below'

# Usage and read errors: exit 2.
for args in "synthetic-good.log" "--date 2026-13-01 synthetic-good.log" "--date 2026-12-31" \
    "--date 2026-12-31 missing.log" "--date 2026-12-31 synthetic-good.log synthetic-lf.log"; do
    # shellcheck disable=SC2086
    (cd "$dir" && timeout 60 python3 -I "$report" $args >out 2>err)
    rc=$?
    [ "$rc" -eq 2 ] || fail "usage '$args': exit $rc, not 2"
done

if [ "$fails" -ne 0 ]; then
    echo "rt1170-elcdif-underflow-report.test: $fails failures" >&2
    exit 1
fi
echo "rt1170-elcdif-underflow-report.test: all tests passed"
