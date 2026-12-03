#!/usr/bin/env python3
"""Judge a saved pending_probe log: flip/latch counts and replace-before-flip.

  pending-probe-expect.py [LOG|-] [--expect-replace accepted|ebusy]
                          [--expect-flips N] [--expect-cursor accepted|ebusy]

Reads pending_probe stdout (file or stdin) and prints, for what the log holds:

  PENDING commits=<n> flips=<n> latched=<n> missed=<n>     (--flips run)
  PENDING replace result=<accepted|ebusy|other errno|unknown>   (--replace run)
  PENDING truncated=yes ...                                (log ends early)
  PENDING cursor result=<accepted|ebusy|errno|skipped|unknown> ...  (--cursor-move run)
  EXPECT ok|fail ...                                       (with an --expect-*)

commits = commits the kernel accepted, flips = page-flip events that came
(both from the SUMMARY line), latched = FLIP lines whose commit was accepted
and carried an event, missed = commits without an event. A log without the
SUMMARY (flips) or the VERDICT (replace) line is truncated: the counts come
from the FLIP / A,B lines and the verdict is "fail" when an expectation is
given. The replace result follows the real commit B ("EBUSY" prints `ebusy`,
any other errno prints as read, "A was refused" prints `unknown`).
The cursor-move run prints one `PENDING cursor` line: the result of the
cursor-plane-only commit C (from the VERDICT cursor_move_pending line, else
the C line), then `expected=` per DRIVER family: vc4 `ebusy` (atomic NONBLOCK
commit while A is pending, docs/kms-async-update-source.md); rockchip `skipped`
(VOP2 has no cursor plane, same doc); any other driver, or no DRIVER line,
`observed, no expectation`. A mismatch is reported (`match=no`), it does not
change the exit status; a log with no VERDICT cursor line counts as truncated.
--expect-flips N needs commits=N, flips=N and missed=0.
--expect-cursor judges a --cursor-move log strictly and prints
  CURSOR result=<accepted|ebusy|other errno|skipped> a_events=<n> c_events=<n|n/a>
  CURSOR PASS | CURSOR FAIL <reason>
PASS needs the VERDICT cursor_move_pending line to give the expected result,
the C commit line and the COUNTS line to agree with it (accepted: C commit=ok,
c_events=1; refused: c_events=n/a), a_events=1 and extra_events=0.
Exit status: 0 = ok (or no expectation), 1 = EXPECT fail or truncated,
2 = input error (no pending_probe lines, bad arguments).
Python 3, standard library only.
"""
import re
import sys

FLIP = re.compile(r'^FLIP n=(\d+)\s.*?\bcommit=(\S+)\s.*?\bseq=(\S+)')
SUMMARY = re.compile(
    r'^SUMMARY flips: submitted=(\d+) events=(\d+) missed=(\d+)')
CHECK = re.compile(r'^(A|B) commit=(\S+)')
COUNTS = re.compile(r'^COUNTS a_events=(\S+) b_events=(\S+) c_events=(\S+) '
                    r'extra_events=(\S+)')
VERDICT = re.compile(r'^VERDICT replace_pending: (.*)$')
CURSOR_VERDICT = re.compile(r'^VERDICT cursor_move_pending: (.*)$')
CURSOR_C = re.compile(r'^C commit=(\S+)')
DRIVER = re.compile(r'^DRIVER (\S+)')
KNOWN = re.compile(r'^(CURSOR|C |DATE|KERNEL|DEVICE|DRIVER|SETUP|FLIP|SUMMARY|VERDICT|'
                   r'EVENT|COUNTS|A |B |B_TEST_ONLY|PLANE_FB|RESTORE)')


class InputError(Exception):
    pass


def parse(text):
    r = {"flips": [], "summary": None, "ab": {}, "verdict": None,
         "seen": False, "cursor": None, "cursor_c": None, "driver": None,
         "counts": None}
    for line in text.splitlines():
        line = line.strip()
        if KNOWN.match(line):
            r["seen"] = True
        m = FLIP.match(line)
        if m:
            r["flips"].append((m.group(2), m.group(3)))
            continue
        m = SUMMARY.match(line)
        if m:
            r["summary"] = tuple(int(g) for g in m.groups())
            continue
        m = CHECK.match(line)
        if m:
            r["ab"][m.group(1)] = m.group(2)
            continue
        m = VERDICT.match(line)
        if m:
            r["verdict"] = m.group(1).strip()
            continue
        m = CURSOR_VERDICT.match(line)
        if m:
            r["cursor"] = m.group(1).strip()
            continue
        m = CURSOR_C.match(line)
        if m:
            r["cursor_c"] = m.group(1)
            continue
        m = COUNTS.match(line)
        if m:
            r["counts"] = m.groups()
            continue
        m = DRIVER.match(line)
        if m:
            r["driver"] = m.group(1)
    return r


CURSOR_EXPECT = {
    "vc4": ("ebusy", "docs/kms-async-update-source.md"),
    "rockchip": ("skipped", "docs/kms-async-update-source.md"),
}


def cursor_lines(r):
    """Return (lines, truncated) for a --cursor-move run, or ([], False)."""
    v, c = r["cursor"], r["cursor_c"]
    if v is None and c is None:
        return [], False
    if v is not None:
        if v == "accepted":
            res = "accepted"
        elif v.startswith("skipped"):
            res = "skipped"
        else:
            m = re.match(r'refused errno=(\S+)', v)
            res = errno_result(m.group(1)) if m else "unknown"
    else:
        res = "unknown" if c is None else (
            "accepted" if c == "ok" else errno_result(c))
    drv = r["driver"] or ""
    fam = "rockchip" if drv.startswith(("rockchip", "panthor")) else drv
    exp = CURSOR_EXPECT.get(fam)
    if exp is None:
        line = "PENDING cursor result=%s observed, no expectation" % res
    else:
        line = "PENDING cursor result=%s expected=%s (%s, %s) match=%s" % (
            res, exp[0], fam, exp[1], "yes" if res == exp[0] else "no")
    out = [line]
    if v is None:
        out.append("PENDING truncated=yes (no VERDICT cursor_move_pending line)")
    return out, v is None


def judge_cursor(r, want):
    """Strict --expect-cursor check: (output lines, reasons it failed)."""
    v = r["cursor"]
    if v is None:
        return (["CURSOR FAIL no VERDICT cursor_move_pending line (truncated)"],
                ["cursor: no verdict"])
    if v == "accepted":
        res = "accepted"
    elif v.startswith("skipped"):
        res = "skipped"
    else:
        m = re.match(r'refused errno=(\S+)', v)
        res = errno_result(m.group(1)) if m else "unknown"
    cnt = r["counts"]
    a_ev, c_ev = (cnt[0], cnt[2]) if cnt else ("?", "?")
    out = ["CURSOR result=%s a_events=%s c_events=%s" % (res, a_ev, c_ev)]
    bad = []
    if res != want:
        bad.append("result: want %s, got %s" % (want, res))
    if cnt is None:
        bad.append("no COUNTS line")
    else:
        if a_ev != "1":
            bad.append("a_events=%s, want 1" % a_ev)
        if c_ev != ("1" if res == "accepted" else "n/a"):
            bad.append("c_events=%s does not fit result %s" % (c_ev, res))
        if cnt[3] != "0":
            bad.append("extra_events=%s, want 0" % cnt[3])
    c = r["cursor_c"]
    if c is None:
        bad.append("no C commit line")
    elif (c == "ok") != (res == "accepted"):
        bad.append("C commit=%s does not fit result %s" % (c, res))
    out.append("CURSOR FAIL " + "; ".join(bad) if bad else "CURSOR PASS")
    return out, bad


def errno_result(e):
    return "ebusy" if e == "EBUSY" else e


def replace_result(r):
    """Return (result, truncated)."""
    v = r["verdict"]
    if v is not None:
        if v == "accepted":
            return "accepted", False
        m = re.match(r'refused errno=(\S+)', v)
        if m:
            return errno_result(m.group(1)), False
        return "unknown", False
    a, b = r["ab"].get("A"), r["ab"].get("B")
    if a is None or b is None:
        return None, True
    if a != "ok":
        return "unknown", True
    return ("accepted" if b == "ok" else errno_result(b)), True


def judge(r, expect_replace, expect_flips, expect_cursor=None):
    out, bad = [], []
    if r["summary"] or r["flips"]:
        ok_flips = [f for f in r["flips"] if f[0] == "ok"]
        latched = sum(1 for _, s in ok_flips if s != "n/a")
        trunc = r["summary"] is None
        if trunc:
            commits, flips = len(ok_flips), latched
            missed = commits - flips
        else:
            commits, flips, missed = r["summary"]
        out.append("PENDING commits=%d flips=%d latched=%d missed=%d"
                   % (commits, flips, latched, missed))
        if trunc:
            out.append("PENDING truncated=yes (no SUMMARY line)")
            bad.append("log truncated")
        if expect_flips is not None and not (
                commits == flips == expect_flips and missed == 0):
            bad.append("flips: want %d, got commits=%d flips=%d missed=%d"
                       % (expect_flips, commits, flips, missed))
    elif expect_flips is not None:
        bad.append("no flips data")
    res, trunc = replace_result(r)
    if res is not None:
        out.append("PENDING replace result=" + res)
    if res is not None and trunc:
        out.append("PENDING truncated=yes (no VERDICT line)")
        bad.append("log truncated")
    if expect_replace is not None:
        if res is None:
            bad.append("no replace data")
        elif res != expect_replace:
            bad.append("replace: want %s, got %s" % (expect_replace, res))
    cl, ctrunc = cursor_lines(r)
    out += cl
    if ctrunc:
        bad.append("log truncated")
    if expect_cursor is not None:
        cout, cbad = judge_cursor(r, expect_cursor)
        out += cout
        bad += cbad
    if expect_replace is not None or expect_flips is not None:
        out.append("EXPECT fail " + "; ".join(bad) if bad else "EXPECT ok")
    return out, bad


def main(argv):
    path, er, ef, ec = "-", None, None, None
    args = list(argv)
    try:
        while args:
            a = args.pop(0)
            if a == "--expect-replace":
                er = args.pop(0)
                if er not in ("accepted", "ebusy"):
                    raise InputError("--expect-replace: accepted or ebusy")
            elif a == "--expect-cursor":
                ec = args.pop(0)
                if ec not in ("accepted", "ebusy"):
                    raise InputError("--expect-cursor: accepted or ebusy")
            elif a == "--expect-flips":
                ef = int(args.pop(0))
            elif a.startswith("--"):
                raise InputError("unknown option " + a)
            else:
                path = a
    except (IndexError, ValueError):
        sys.stderr.write("bad arguments\n")
        return 2
    except InputError as e:
        sys.stderr.write(str(e) + "\n")
        return 2
    try:
        if path == "-":
            text = sys.stdin.read()
        else:
            with open(path) as f:
                text = f.read()
    except OSError as e:
        sys.stderr.write("cannot read input: %s\n" % e)
        return 2
    r = parse(text)
    if not r["seen"]:
        sys.stderr.write("no pending_probe lines in input\n")
        return 2
    out, bad = judge(r, er, ef, ec)
    print("\n".join(out))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
