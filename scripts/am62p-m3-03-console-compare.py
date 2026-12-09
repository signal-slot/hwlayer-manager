#!/usr/bin/env python3
"""Compare the M3-03 board console (scenes 9-12) with the host reference.

Usage: python3 -I am62p-m3-03-console-compare.py BOARD.txt HOST.txt
See am62p-m3-03-console-compare-README.md. Host tool only.
"""
import re
import sys

FIND = re.compile(
    r"(?<![A-Za-z])((?:SCENE|HOLD|SWEEP|BURST|FLUSH) \d+ .*|"
    r"RESULT (?:PASS|FAIL) \(.*\)|SETUP: .*|DRAW \d+: .*|FLUSH: .*)\s*$")
HEAD = re.compile(r"(SCENE|HOLD|SWEEP|BURST|FLUSH) (\d+) (\S+?):? (.*)$")
SKIPPED = re.compile(r"SCENE (\d+) skipped \(host\): (\S+?):")
HOLD = re.compile(r"expect app (\S+), safety rect (\S+?)(?:; (.*))?$")
RESULT = re.compile(r"RESULT (PASS|FAIL) \((.*)\)$")

# Measured on the board, simulated or timed on the host: reported, not failed.
# Constants the board session chooses (docs/m3-03-board-test-design.md) are soft too.
SOFT = {"commits", "latched", "retries", "vsyncs_stopped", "period", "offsets",
        "reps", "before", "mid", "dropped", "bytes", "presents", "accepted",
        "busy", "full", "bursts", "burst_n", "crossed", "vsyncs", "panel",
        "held_before", "held_after", "line", "skipped", "setup_info",
        "sweep_lines", "burst_lines", "fine"}

PATTERNS = [  # (regex, field names)
    (r"status (-?\d+) \(expected (-?\d+)\)", ["status", "exp_status"]),
    (r"commits (\d+) latched (\d+)", ["commits", "latched"]),
    (r"commits (\d+) \(\+", ["commits"]),
    (r"\(\+(\d+), expected \+(\d+)\)", ["delta", "exp_delta"]),
    (r"presented (yes|NO|-),", ["presented"]),
    (r"released (\d+) \(expected (\d+)\)", ["released", "exp_released"]),
    (r"busy retries (\d+)", ["retries"]),
    (r"stopped for (\d+) vsyncs", ["vsyncs_stopped"]),
    (r"events (\d+) \(expected 0\)", ["events"]),
    (r"buffer (\d+) state (-?\d+) \(expected (-?\d+)\)",
     ["buffer", "state", "exp_state"]),
    (r"period (\d+) us", ["period"]),
    (r"offsets (\d+) x (\d+)", ["offsets", "reps"]),
    (r"before (\d+) mid-write (\d+) dropped (\d+)", ["before", "mid", "dropped"]),
    (r"failed runs (\d+)", ["failed_runs"]),
    (r"presents (\d+), accepted (\d+), busy (\d+), queue full (\d+), other (\d+)",
     ["presents", "accepted", "busy", "full", "other"]),
    (r"(\d+) bursts of (\d+), (\d+) crossed", ["bursts", "burst_n", "crossed"]),
    (r"(\d+) bytes, start aligned (yes|no), length aligned (yes|no) "
     r"\(line (\d+) bytes\), returned (-?\d+)",
     ["bytes", "start_aligned", "length_aligned", "line_bytes", "rc"]),
    (r"cleaned after the photograph, returned (-?\d+)", ["rc"]),
    (r"commits changed while held: (\d+) -> (\d+)", ["held_before", "held_after"]),
    (r"(\d+) stray events", ["stray"]),
]
PATTERNS = [(re.compile(p), f) for p, f in PATTERNS]


def variant(body):
    for word, name in (("stray events", "stray"), ("commits changed while held", "held"),
                       ("stopped for", "stopped"), ("period", "total"),
                       ("bursts of", "bursts"), ("accepted", "long")):
        if word in body:
            return name
    if "status" in body:
        return "step" if "latched" in body else "refused"
    return ""


def fields(body):
    out = {}
    for rx, names in PATTERNS:
        m = rx.search(body)
        if m:
            out.update(zip(names, m.groups()))
    v = re.search(r": (ok|FAIL)\s*$", body)
    if v:
        out["verdict"] = v.group(1)
    return out


def read(path):
    """Return (entries, skipped) of one console. Last repeat wins."""
    out, skipped = {}, set()
    sweep, burst = [], []
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            m = FIND.search(raw.rstrip("\r\n"))
            if not m:
                continue
            line = m.group(1)
            sk = SKIPPED.match(line)
            if sk:
                skipped.add((int(sk.group(1)), sk.group(2)))
                continue
            r = RESULT.match(line)
            if r:
                d = r.group(2)
                fl = re.search(r"flush errors (\d+)", d)
                vs = re.search(r"vsyncs (\d+)", d)
                fc = re.search(r"(\d+) checks failed", d)
                out[("RESULT", 0, "", "")] = {
                    "verdict": r.group(1), "failed": fc.group(1) if fc else "0",
                    "flush_errors": fl.group(1) if fl else "-",
                    "scenes": "9-12" if "scenes 9-12" in d else d.split(",")[0],
                    "skipped": "yes" if "skipped" in d else "no",
                    "vsyncs": vs.group(1) if vs else "-"}
                continue
            h = HEAD.match(line)
            if not h:
                # SETUP and DRAW/FLUSH error lines: any difference is hard.
                key = ("SETUP", 0, "", "info" if line.startswith("SETUP: panel")
                       else line)
                out[key] = {"setup_info": line} if key[3] == "info" else {"line": line}
                continue
            kind, n, name, body = h.group(1), int(h.group(2)), h.group(3), h.group(4)
            if kind == "HOLD":
                hm = HOLD.match(body)
                out[("HOLD", n, name, "")] = (
                    {"colour": hm.group(1), "side": hm.group(2),
                     "note": hm.group(3) or ""} if hm else {"line": body})
                continue
            fl = fields(body)
            if kind == "SWEEP":
                sweep.append(fl)
            elif kind == "BURST":
                burst.append(fl)
            elif kind == "FLUSH":
                out[("FLUSH", n, name, "")] = fl
                continue
            else:
                v = variant(body)
                out[("SCENE", n, name, v)] = fl
                if v == "total" and n == 10:
                    out[("SWEEP", 10, "", "")] = agg(sweep)
                    sweep = []
                if v == "bursts" and n == 11:
                    out[("BURST", 11, "", "")] = agg(burst)
                    burst = []
    if sweep:
        out[("SWEEP", 10, "", "")] = agg(sweep)
    if burst:
        out[("BURST", 11, "", "")] = agg(burst)
    return out, skipped


def agg(lines):
    """SWEEP and BURST lines depend on the chosen constants and on timing:
    only the count of FAIL lines is hard."""
    return {"fail_lines": str(sum(1 for d in lines if d.get("verdict") == "FAIL")),
            "sweep_lines": str(len(lines)),
            "before": str(sum(int(d.get("before", 0)) for d in lines)),
            "mid": str(sum(int(d.get("mid", 0)) for d in lines)),
            "dropped": str(sum(int(d.get("dropped", 0)) for d in lines))}


def label(key):
    kind, n, name, var = key
    if kind in ("SCENE", "FLUSH"):
        return "%s %s%s" % (kind, name, " (%s)" % var if var else "")
    return kind if not name else "%s %s" % (kind, name)


def compare_entry(x, y):
    hard, soft = [], []
    for field in sorted(set(x) | set(y)):
        if x.get(field) != y.get(field):
            d = "%s board=%s host=%s" % (field, x.get(field), y.get(field))
            (soft if field in SOFT else hard).append(d)
    return hard, soft


def compare(board, host):
    """Yield (group, label, state, text); group is a scene number, ('HOLD', n,
    name), or None for RESULT/SETUP. State: MATCH, DIFF, SOFT, MISSING, SKIPPED."""
    (a, askip), (b, bskip) = board, host
    for key in sorted(set(a) | set(b), key=lambda k: (k[1], k[0], k[2], k[3])):
        kind, n, name, _ = key
        x, y = a.get(key), b.get(key)
        group = ("HOLD", n, name) if kind == "HOLD" else (n if n else None)
        if x is None or y is None:
            side_missing, other_skip = ("board", bskip) if x is None else ("host", askip)
            if (n, name) in (askip if x is None else bskip):
                yield group, label(key), "SKIPPED", "skipped on %s" % side_missing
            else:
                yield group, label(key), "MISSING", "missing on %s" % side_missing
            continue
        hard, soft = compare_entry(x, y)
        if hard:
            yield group, label(key), "DIFF", "; ".join(hard + soft)
        elif soft:
            yield group, label(key), "SOFT", "; ".join(soft)
        else:
            yield group, label(key), "MATCH", ""


def main(argv):
    if len(argv) != 3:
        sys.stderr.write(__doc__)
        return 2
    try:
        board, host = read(argv[1]), read(argv[2])
    except OSError as e:
        sys.stderr.write("cannot read input: %s\n" % e)
        return 2
    ok = bool(board[0]) and bool(host[0])
    scenes, holds, other = {}, {}, []
    for group, lab, state, text in compare(board, host):
        item = (lab, state, text)
        if isinstance(group, tuple):
            holds[group] = item
        elif group is None:
            other.append(item)
        else:
            scenes.setdefault(group, []).append(item)
    for n in range(9, 13):  # every scene must be on both sides
        for side, d in (("board", board[0]), ("host", host[0])):
            if not any(k[0] == "SCENE" and k[1] == n for k in d) and \
                    not any(s[0] == n for s in (board[1] if side == "board" else host[1])):
                scenes.setdefault(n, []).append(("", "MISSING", "no line on %s" % side))
    for n in sorted(scenes):
        items = scenes[n]
        states = {s for _, s, _ in items}
        detail = ["%s: %s" % (lab, t) if lab else t
                  for lab, s, t in items if s not in ("MATCH",) and t]
        if "MISSING" in states:
            st = "MISSING"
        elif "DIFF" in states:
            st = "DIFF"
        elif "SOFT" in states or "SKIPPED" in states:
            st = "DIFF soft (not a failure):"
        else:
            st = "MATCH"
        print(("SCENE %d: %s %s" % (n, st, "; ".join(detail))).rstrip())
        ok = ok and st in ("MATCH", "DIFF soft (not a failure):")
    for (_, n, name) in sorted(holds):
        lab, state, text = holds[("HOLD", n, name)]
        st = {"SOFT": "DIFF soft (not a failure):"}.get(state, state)
        print(("HOLD %d %s: %s %s" % (n, name, st, text)).rstrip())
        ok = ok and state in ("MATCH", "SOFT", "SKIPPED")
    for lab, state, text in other:
        st = {"SOFT": "DIFF soft (not a failure):"}.get(state, state)
        print(("%s: %s %s" % (lab, st, text)).rstrip())
        ok = ok and state in ("MATCH", "SOFT", "SKIPPED")
    for name, d in (("board", board[0]), ("host", host[0])):
        if not d:
            print("no M3-03 lines in the %s console" % name)
    print("COMPARE PASS" if ok else "COMPARE FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
