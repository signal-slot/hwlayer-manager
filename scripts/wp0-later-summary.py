#!/usr/bin/env python3
"""wp0-later-summary: raw drm-harness logs -> verdict table of the WP0 'Later' page.

Reads one or more raw drm-harness logs (the `kind key=value ...` lines of
tools/drm-harness/src/record.rs, ending in `VERDICT <scenario> PASS|FAIL|BLOCKED
<reason>`) of the scenarios video-ui, priority-hold and producer-crash, and
optionally camera-check.py output per scenario, and prints a Markdown table:
scenario | harness verdict | camera verdict | notes. Anything no log carries is
`not measured`. Host names, addresses and device paths a log might carry are
redacted.

  wp0-later-summary.py [--camera SCENARIO=FILE]... LOG...
  wp0-later-summary.py --self-test

Exit status: 0 = table printed (a FAIL inside a log is data), 2 = usage or
input error. Python 3 standard library only. See scripts/wp0-later-summary-README.md.
"""
import re
import sys

NOT_MEASURED = "not measured"
SCENARIOS = ("video-ui", "priority-hold", "producer-crash")
VERDICT_RE = re.compile(r"^VERDICT\s+(\S+)\s+(PASS|FAIL|BLOCKED)\b\s*(.*)$")
CAM_RE = re.compile(r"^VERDICT:\s*(PASS|FAIL)\s*$")
YES = ("1", "yes", "true", "y")

REDACTIONS = (
    (re.compile(r"\b\w+://\S+"), "<redacted>"),
    (re.compile(r"\b[\w.+-]+@[A-Za-z][\w.-]*"), "<redacted>"),
    (re.compile(r"\b(?:[0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}\b"), "<redacted>"),
    (re.compile(r"\b\d{1,3}(?:\.\d{1,3}){3}\b"), "<redacted>"),
    (re.compile(r"/dev/(?:tty|serial)\S*"), "<redacted>"),
    (re.compile(r"(?i)\b(?:verdin|colibri|apalis|aquila|smarc)-[a-z0-9]+-\d{6,}\b"), "<redacted>"),
    (re.compile(r"(?i)\bserial(?:[ _]?(?:number|no))?\s*[:=]?\s*\S*\d{6,}\S*"), "<redacted>"),
    (re.compile(r"\b(?:[A-Za-z0-9-]+\.)+(?!(?:log|txt|json|md|png|ppm|jpg|jpeg|rs|py|sh)\b)[A-Za-z][A-Za-z0-9-]+\b"),
     "<redacted>"),
)


class SummaryError(Exception):
    pass


def redact(text):
    for rx, rep in REDACTIONS:
        text = rx.sub(rep, text)
    return text.replace("|", "/")


def tokens(line):
    """Split on white space, keeping double-quoted values whole (record.rs quoting)."""
    out, cur, i, n, inq = [], [], 0, len(line), False
    while i < n:
        c = line[i]
        if inq:
            if c == "\\" and i + 1 < n:
                cur.append({"n": "\n", "t": "\t"}.get(line[i + 1], line[i + 1]))
                i += 2
                continue
            if c == '"':
                inq = False
            else:
                cur.append(c)
        elif c == '"':
            inq = True
        elif c in " \t\r":
            if cur:
                out.append("".join(cur))
                cur = []
        else:
            cur.append(c)
        i += 1
    if cur:
        out.append("".join(cur))
    return out


def parse_record(line):
    """(kind, {key: value}) for a `kind key=value ...` line, else None."""
    toks = tokens(line.strip())
    if not toks or "=" in toks[0]:
        return None
    fields = {}
    for t in toks[1:]:
        k, eq, v = t.partition("=")
        if eq and k:
            fields[k] = v
    return toks[0], fields


def parse_logs(texts):
    """{scenario: {"verdict": (word, reason) | None, "records": [(kind, fields)]}}.
    A later log's run of a scenario replaces an earlier one."""
    runs = {}
    for text in texts:
        fresh = {}
        cur, pending = None, []

        def bucket(name):
            return fresh.setdefault(name, {"verdict": None, "records": []})

        for line in text.splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            m = VERDICT_RE.match(line)
            if m:
                b = bucket(m.group(1))
                b["records"] = pending + b["records"]
                pending = []
                b["verdict"] = (m.group(2), m.group(3).strip())
                cur = None
                continue
            rec = parse_record(line)
            if rec is None:
                continue
            kind, f = rec
            if kind == "session" and "scenario" in f:
                cur = f["scenario"]
                b = bucket(cur)
                b["records"] = pending + b["records"]
                pending = []
            elif cur is None:
                pending.append(rec)
            else:
                bucket(cur)["records"].append(rec)
        runs.update(fresh)
    return runs


def first(recs, *keys, kinds=None):
    for kind, f in recs:
        if kinds and kind not in kinds:
            continue
        for k in keys:
            if k in f:
                return f[k]
    return None


def count(recs, pred):
    return sum(1 for kind, f in recs if pred(kind, f))


def is_yes(v):
    return v is not None and v.lower() in YES


def note_video(recs):
    parts = []
    fmt = first(recs, "format", "fourcc", "yuv_format") or ""
    fb = first(recs, "fallback", "fallback_format", "fallback_reason")
    placed = first(recs, "placed", "nv12_placed", "yuv_placed")
    plane = first(recs, "yuv_plane", "overlay_plane")
    if fb is not None and fb.lower() not in ("none", "no", "0", "false", ""):
        parts.append("fallback" if is_yes(fb) else "fallback (%s)" % fb)
    elif any("fallback" in k for k, _ in recs):
        parts.append("fallback")
    elif placed is not None and not is_yes(placed):
        parts.append("%s not placed" % (fmt or "YUV"))
    elif placed is not None or fmt:
        parts.append("%s placed%s" % (fmt or "YUV", " on plane %s" % plane if plane else ""))
    to = first(recs, "test_only")
    if to is not None:
        parts.append("TEST_ONLY=%s" % to)
    commit = first(recs, "committed")
    if commit is not None:
        parts.append("committed for real" if is_yes(commit) else "not committed for real")
    return parts


def note_priority(recs):
    parts = []
    held = first(recs, "held_frames", "priority_held_frames")
    if held is None:
        n = count(recs, lambda k, f: is_yes(f.get("priority_held")))
        held = str(n) if n else None
    if held is not None:
        parts.append("priority held for %s frames" % held)
    ref = first(recs, "refused_frames")
    if ref is None:
        n = count(recs, lambda k, f: "refus" in k or f.get("result") == "refused"
                  or is_yes(f.get("refused")))
        ref = str(n) if n else None
    if ref is not None:
        if ref.isdigit() and int(ref) == 0:
            parts.append("no refused frame seen")
        else:
            parts.append("refused frame seen (%s)" % ref)
    deg = first(recs, "degraded")
    if deg is not None:
        parts.append("priority layer degraded" if is_yes(deg) else "not degraded")
    return parts


def note_crash(recs):
    parts = []
    killed = first(recs, "killed", "signal")
    if killed is not None or any("kill" in k for k, _ in recs):
        parts.append("producer killed (%s)" % killed if killed and not is_yes(killed)
                     else "producer killed")
    stale = first(recs, "stale_handling", "stale_action", "stale_buffer", "stale")
    if stale is not None:
        parts.append("stale buffer: %s" % stale)
    unsafe = first(recs, "unsafe_release")
    if unsafe is not None:
        bad = is_yes(unsafe) or (unsafe.isdigit() and int(unsafe) > 0)
        parts.append("unsafe release: %s" % ("yes" if bad else "no"))
    rec = first(recs, "recovered_after", "recovered_frames", "recovery_frames")
    if rec is not None:
        parts.append("recovered after %s frames" % rec)
    else:
        r = first(recs, "recovered")
        if r is not None:
            parts.append("recovered" if is_yes(r) else "not recovered")
    return parts


NOTE_FNS = {"video-ui": note_video, "priority-hold": note_priority, "producer-crash": note_crash}


def camera_verdict(text):
    verdict = None
    for line in text.splitlines():
        m = CAM_RE.match(line.strip())
        if m:
            verdict = m.group(1)
    return verdict


def build_table(runs, cameras):
    rows = ["| scenario | harness verdict | camera verdict | notes |", "|---|---|---|---|"]
    for name in SCENARIOS:
        run = runs.get(name)
        notes = []
        hv = NOT_MEASURED
        if run is not None:
            notes = NOTE_FNS[name](run["records"])
            if run["verdict"] is None:
                notes.append("log has no VERDICT line")
            else:
                hv = run["verdict"][0]
                if run["verdict"][1]:
                    notes.append("harness: " + run["verdict"][1])
        cv = cameras.get(name) or NOT_MEASURED
        rows.append("| %s | %s | %s | %s |" % (
            name, hv, cv, redact("; ".join(notes)) if notes else NOT_MEASURED))
    return "\n".join(rows)


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            return fh.read()
    except OSError as e:
        raise SummaryError("cannot read %s: %s" % (path, e.strerror))


def run(argv):
    cams, logs, i = {}, [], 0
    while i < len(argv):
        a = argv[i]
        if a == "--camera":
            i += 1
            if i >= len(argv) or "=" not in argv[i]:
                raise SummaryError("--camera needs SCENARIO=FILE")
            name, _, path = argv[i].partition("=")
            if name not in SCENARIOS:
                raise SummaryError("unknown scenario %r (want %s)" % (name, ", ".join(SCENARIOS)))
            cams[name] = camera_verdict(read(path))
        elif a.startswith("-"):
            raise SummaryError("unknown option " + a)
        else:
            logs.append(a)
        i += 1
    if not logs:
        raise SummaryError("no log given")
    return build_table(parse_logs([read(p) for p in logs]), cams)


def self_test():
    log = ("session scenario=video-ui source=master\n"
           "placement format=NV12 yuv_plane=7 placed=yes committed=yes\n"
           "VERDICT video-ui PASS NV12 on plane 7 ssh " + "root" + "@board " + "10.1.2" + ".3\n")
    t = build_table(parse_logs([log]), {"video-ui": "PASS"})
    assert "| video-ui | PASS | PASS |" in t and "NV12 placed on plane 7" in t, t
    assert "root" + "@board" not in t and "10.1.2" + ".3" not in t and "<redacted>" in t, t
    assert "| priority-hold | not measured | not measured | not measured |" in t, t
    print("PASS")


def main(argv):
    if argv == ["--self-test"]:
        self_test()
        return 0
    try:
        print(run(argv))
    except SummaryError as e:
        print("wp0-later-summary: %s" % e, file=sys.stderr)
        print("usage: wp0-later-summary.py [--camera SCENARIO=FILE]... LOG...", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
