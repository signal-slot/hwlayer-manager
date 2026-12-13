#!/usr/bin/env python3
"""Reduce a `drm-harness --producers external` log to one release-fence verdict.

Reads a captured log (file argument or stdin). Prints one
`release_producer_summary` line and one `RELEASE_PRODUCER_VERDICT` line.
Exit: 0 PASS, 1 FAIL, 3 BLOCKED, 2 unreadable input / not a harness log.
Counts only; it claims nothing about M1..M3. See
release-producer-summary-README.md.
"""
import shlex
import sys

KINDS = ("producers", "producer_exit", "release_fence", "release_fence_wait",
         "release_fence_error", "producer_spawned")


def fields(line):
    try:
        toks = shlex.split(line)
    except ValueError:
        return None, {}
    kv = {}
    for t in toks[1:]:
        if "=" in t:
            k, v = t.split("=", 1)
            kv[k] = v
    return toks[0] if toks else "", kv


def num(kv, key):
    try:
        return int(kv[key])
    except (KeyError, ValueError):
        return None


def summarize(text):
    s = dict(sent=None, passed_on=None, problems=None, received=0, on_receipt=0,
             waits=0, wait_yes=0, wait_no=0, waits_us=[], errors=0, double_fence=0,
             double_release=0, unwaited=0, orphan_wait=0, refused=0, exits=0,
             verdicts=[], seen=False, pending_on_receipt=0, was_pending_seen=0,
             pending_waits=0, pending_us=[], early_release=None, early_releases=None)
    pending = set()  # buffers holding a fence no wait has consumed yet
    for raw in text.splitlines():
        line = raw.strip()
        if line.startswith("VERDICT "):
            parts = line.split(None, 3)
            if len(parts) >= 3 and parts[2] in ("PASS", "FAIL", "BLOCKED"):
                s["verdicts"].append((parts[1], parts[2], line))
                s["seen"] = True
            continue
        if "released twice" in line:
            s["double_release"] += 1
            s["seen"] = True
        kind, kv = fields(line)
        if kind not in KINDS:
            continue
        s["seen"] = True
        if kind == "producers":
            s["passed_on"] = num(kv, "releases_passed_on")
            s["sent"] = num(kv, "release_fences_passed_on")
            s["problems"] = num(kv, "problems")
            s["early_releases"] = num(kv, "early_releases")
            if kv.get("early_release") in ("on", "off"):
                s["early_release"] = kv["early_release"]
        elif kind == "producer_exit":
            s["exits"] += 1
            s["refused"] += num(kv, "refused") or 0
        elif kind == "release_fence":
            s["received"] += 1
            if kv.get("signalled_on_receipt") == "yes":
                s["on_receipt"] += 1
            elif kv.get("signalled_on_receipt") == "no":
                s["pending_on_receipt"] += 1
            b = kv.get("buffer")
            if b in pending:
                s["double_fence"] += 1
            pending.add(b)
        elif kind == "release_fence_wait":
            s["waits"] += 1
            if kv.get("signalled") == "yes":
                s["wait_yes"] += 1
            else:
                s["wait_no"] += 1
            us = num(kv, "wait_us")
            if us is not None:
                s["waits_us"].append(us)
            wp = kv.get("was_pending")
            if wp in ("yes", "no"):
                s["was_pending_seen"] += 1
            if wp == "yes":
                s["pending_waits"] += 1
                if us is not None:
                    s["pending_us"].append(us)
            b = kv.get("buffer")
            if b in pending:
                pending.discard(b)
            else:
                s["orphan_wait"] += 1
        elif kind == "release_fence_error":
            s["errors"] += 1
    s["unwaited"] = len(pending)
    return s


def verdict(s):
    if s["sent"] is None:
        return "FAIL", "no `producers` line (run cut short, or not --producers external)"
    if s["sent"] == 0 or any(v[1] == "BLOCKED" for v in s["verdicts"]):
        why = [v[2] for v in s["verdicts"] if v[1] == "BLOCKED"]
        return "BLOCKED", why[0] if why else "no release fence was passed on (fences sent 0)"
    bad = []
    if s["sent"] != s["received"]:
        bad.append(f"fences sent {s['sent']} != received {s['received']}")
    if s["wait_no"]:
        bad.append(f"{s['wait_no']} wait(s) unsignalled")
    if s["orphan_wait"]:
        bad.append(f"{s['orphan_wait']} wait(s) without a fence")
    if s["double_fence"]:
        bad.append(f"{s['double_fence']} double fence(s)")
    if s["double_release"]:
        bad.append(f"{s['double_release']} double release(s)")
    if s["errors"]:
        bad.append(f"{s['errors']} release_fence_error")
    if s["problems"]:
        bad.append(f"problems={s['problems']}")
    if not s["verdicts"]:
        bad.append("no scenario VERDICT line")
    for name, word, _ in s["verdicts"]:
        if word != "PASS":
            bad.append(f"scenario {name} {word}")
    if bad:
        return "FAIL", "; ".join(bad)
    why = (f"{s['sent']} fences sent and received, {s['wait_yes']} waited "
           f"signalled, {s['unwaited']} unwaited")
    if s["early_release"] == "on" and s["pending_on_receipt"] == 0:
        why += "; no fence pending on receipt"  # reporting, not judging
    return "PASS", why


def main(argv):
    if len(argv) > 2 or (len(argv) == 2 and argv[1].startswith("-")):
        print("usage: release-producer-summary.py [LOG]", file=sys.stderr)
        return 2
    try:
        if len(argv) == 2:
            with open(argv[1], encoding="utf-8", errors="replace") as f:
                text = f.read()
        else:
            text = sys.stdin.read()
    except OSError as e:
        print(f"release-producer-summary: {e}", file=sys.stderr)
        return 2
    s = summarize(text)
    if not s["seen"]:
        print("release-producer-summary: not a drm-harness log", file=sys.stderr)
        return 2
    w = sorted(s["waits_us"])
    mx = w[-1] if w else "none"
    med = w[len(w) // 2] if w else "none"
    pw = sorted(s["pending_us"])
    pmx = pw[-1] if pw else "none"
    pmed = pw[len(pw) // 2] if pw else "none"
    wop = s["pending_waits"] if s["was_pending_seen"] else "unknown"
    vs = ",".join(f"{n}:{wd}" for n, wd, _ in s["verdicts"]) or "none"
    f = lambda v: "unknown" if v is None else v
    print("release_producer_summary"
          f" releases_passed_on={f(s['passed_on'])}"
          f" release_fences_passed_on={f(s['sent'])}"
          f" fences_received={s['received']}"
          f" received_signalled_on_receipt={s['on_receipt']}"
          f" waits={s['waits']} waits_signalled={s['wait_yes']}"
          f" waits_unsignalled={s['wait_no']}"
          f" wait_us_max={mx} wait_us_median={med}"
          f" unwaited={s['unwaited']} orphan_waits={s['orphan_wait']}"
          f" release_fence_error={s['errors']}"
          f" double_fence={s['double_fence']} double_release={s['double_release']}"
          f" producer_refused={s['refused']} problems={f(s['problems'])}"
          f" scenario_verdicts={vs}"
          f" received_pending_on_receipt={s['pending_on_receipt']}"
          f" waits_on_pending={wop}"
          f" pending_wait_us_max={pmx} pending_wait_us_median={pmed}"
          f" early_release={s['early_release'] or 'unknown'}"
          f" early_releases={f(s['early_releases'])}")
    word, why = verdict(s)
    print(f"RELEASE_PRODUCER_VERDICT {word} {why}")
    return {"PASS": 0, "FAIL": 1, "BLOCKED": 3}[word]


if __name__ == "__main__":
    sys.exit(main(sys.argv))
