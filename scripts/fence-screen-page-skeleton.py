#!/usr/bin/env python3
"""Print the Markdown page of an in-fence screen run built from its raw directory.

See fence-screen-page-skeleton-README.md.  Python 3 standard library only;
run it as `python3 -I scripts/fence-screen-page-skeleton.py ...`.
"""
import argparse
import datetime
import os
import re
import sys

SLUG = re.compile(r"^[a-z0-9][a-z0-9-]*$")
SCENARIOS = ("hold", "signal", "error", "badfd", "timeout")
VERDICT = re.compile(r"^\s*VERDICT\s+fence-(hold|signal|error|badfd|timeout)"
                     r"\s+(PASS|FAIL|BLOCKED)\s+\S")
STEP = re.compile(r'^step\s+label=(\S+)\s+expect="([^"]*)"\s+t_ns=(\d+)\s*$')
SOURCE = re.compile(r"^FENCE-SOURCE\s+[A-Za-z0-9_=. ,:()-]+$")
PROBE_CHECKS = ("hold", "gpu-release", "cpu-release", "destroy-status", "timeout-hold")
PROBE = re.compile(r"^\s*PANTHOR-PROBE\s+(hold|gpu-release|cpu-release|destroy-status|timeout-hold)"
                   r"\s+(PASS|FAIL|BLOCKED)\s+\S")
JPG = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*\.jpg$", re.I)
FRAMES = ("frame-a", "frame-b", "no-picture", "unknown")
# Anything that looks like an address, login or host name is never copied.
RISKY = re.compile(r"(\d{1,3}\.){3}\d{1,3}|@|://|/dev/tty|\b[\w-]+\.(local|lan|home|corp)\b",
                   re.I)


def die(msg):
    print("fence-screen-page-skeleton: " + msg, file=sys.stderr)
    sys.exit(2)


def check_date(s):
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", s):
        die("--date must be YYYY-MM-DD: %r" % s)
    try:
        datetime.date.fromisoformat(s)
    except ValueError:
        die("--date is not a calendar date: %r" % s)


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            return fh.read()
    except OSError:
        return None


def safe(line):
    return None if RISKY.search(line) else line.strip()


def cell(s):
    return s.replace("|", "\\|").replace("`", "'")


def parse_run(text):
    verdicts = {s: [] for s in SCENARIOS}
    source = None
    steps = []  # (label, expect, t_ns) in file order
    probes = {c: [] for c in PROBE_CHECKS}
    for line in text.splitlines():
        line = line.rstrip("\r")
        m = PROBE.match(line)
        if m:
            probes[m.group(1)].append(line.strip())
            continue
        m = VERDICT.match(line)
        if m:
            verdicts[m.group(1)].append(line.strip())
            continue
        if source is None and SOURCE.match(line.strip()):
            source = line.strip()
            continue
        m = STEP.match(line.strip())
        if m:
            steps.append((m.group(1), m.group(2), int(m.group(3))))
    return verdicts, source, steps, probes


def parse_judge(text):
    out = {}
    if text is None:
        return out
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split()
        if len(parts) < 2:
            continue
        v = parts[1].lower()
        out[os.path.basename(parts[0])] = v if v in FRAMES else "unknown"
    return out


def step_for(name, labels):
    """Longest label that is a prefix of the file stem (after an optional
    leading number), followed by end or one of - _ ."""
    stem = re.sub(r"\.jpg$", "", name, flags=re.I)
    cands = {stem, re.sub(r"^\d+[-_.]", "", stem)}
    best = None
    for lab in labels:
        for c in cands:
            if c == lab or (c.startswith(lab) and c[len(lab)] in "-_."):
                if best is None or len(lab) > len(best):
                    best = lab
    return best


def decide(frames, want, date):
    """frames: judged values of the stills in the window.  Returns
    (VALUE, reason, tag)."""
    other = "FRAME-A" if want == "frame-b" else "FRAME-B"
    want_u = want.upper()
    if not frames:
        return ("NOT-MEASURED", "no still was taken in this window", "not measured")
    tag = "observed " + date
    n = len(frames)
    if want == "frame-a":
        opp = "frame-b"
    else:
        opp = "frame-a"
    if opp in frames:
        return (other, "%d of %d stills judged %s" % (frames.count(opp), n, opp), tag)
    if all(f == want for f in frames):
        return (want_u, "all %d stills judged %s" % (n, want), tag)
    if all(f == "no-picture" for f in frames):
        return ("NO-PICTURE", "all %d stills show no picture" % n, tag)
    return ("UNKNOWN", "%d of %d stills judged %s, the rest not decided"
            % (frames.count(want), n, want), tag)


def source_name(sline):
    """Fence source named by a FENCE-SOURCE line: sw_sync, vgem, none, or None."""
    parts = (sline or "").split()
    if len(parts) < 2:
        return None
    name = parts[1].lower()
    if name == "none" and re.search(r"\breason=panthor-", sline):
        return "panthor-none"
    return name if name in ("sw_sync", "vgem", "panthor", "none") else None


def render(board, date, rawname, rawdir, run, judge_name, judge, stills):
    verdicts, source, steps, probes = run
    present = {f for f in os.listdir(rawdir)}
    labels = [s[0] for s in steps]
    out = []
    w = out.append
    sline = safe(source) if source else None
    src = source_name(sline)
    if src == "vgem":
        held = ("a `vgem` fence (a vgem BO fence exported as a sync_file with "
                "`DMA_BUF_IOCTL_EXPORT_SYNC_FILE`) was held")
    elif src == "panthor":
        held = ("a `panthor` fence (a GPU wait job on a panthor command stream "
                "group, its syncobj exported as a sync_file) was held")
    elif src == "panthor-none":
        held = "no panthor fence source could be opened, so no fence was held"
    elif src == "none":
        held = "no fence source was available, so no fence was held"
    elif src is None:
        held = "a fence was held (the fence source is not in the run output)"
    else:
        held = "a `sw_sync` fence was held"
    w("# In-fence screen run on %s, observed %s" % (board, date))
    w("")
    w("One `drm-harness fences` session with KVM stills taken while "
      "%s and after it was signalled. All figures below "
      "are observed %s unless tagged `not measured`. This is portability "
      "evidence only: it claims nothing about M1, M2 or M3. A picture alone "
      "is not proof: every screen line below is judged together with the "
      "harness log (the `step` records and the VERDICT lines)." % (held, date))
    w("")
    w("Evidence directory: [`%s/`](%s/)." % (rawname, rawname))
    w("")
    w("## Harness verdicts")
    w("")
    w("The five VERDICT lines, copied from `run-output.txt` (observed %s):" % date)
    w("")
    w("```")
    notes = []
    for s in SCENARIOS:
        vs = verdicts[s]
        line = safe(vs[0]) if vs else None
        if line is None:
            line = "VERDICT fence-%s BLOCKED not in run output" % s
        w(line)
        if len(vs) > 1:
            notes.append("`run-output.txt` holds %d VERDICT fence-%s lines; the "
                         "first is shown." % (len(vs), s))
    w("```")
    w("")
    for n in notes:
        w(n)
        w("")
    w("## Fence source")
    w("")
    if sline is None:
        sline = "FENCE-SOURCE unknown reason=not in run output"
    w("```")
    w(sline)
    w("```")
    w("")
    if src == "sw_sync":
        w("The fence source is a software timeline, not a producer: these "
          "results say how this kernel's display driver treats `IN_FENCE_FD`, "
          "nothing about a GPU, decoder or camera.")
        w("")
    elif src == "vgem":
        w("The fence source is a fence on a vgem buffer object, exported as a "
          "sync_file with `DMA_BUF_IOCTL_EXPORT_SYNC_FILE`, not a producer: "
          "these results say how this kernel's display driver treats the "
          "fence, nothing about a GPU, decoder or camera.")
        w("")
    elif src == "panthor":
        w("The fence source is a GPU wait job on a panthor command stream "
          "group, a real producer fence; its release is a GPU job or a CPU "
          "write, and `GROUP_DESTROY` ends it with an error. Holds are limited "
          "to 4000 ms; a longer `--hold-ms` makes the hold scenarios BLOCKED "
          "with that limit as the reason, never a pass.")
        w("")
    elif src == "panthor-none":
        w("No panthor fence source could be opened (the reason is on the "
          "line above), so the fence scenarios are BLOCKED: nothing here "
          "says how the display driver treats a GPU fence.")
        w("")
    elif src == "none":
        w("No fence source was available on this kernel, so the fence "
          "scenarios are BLOCKED: nothing here says how the display driver "
          "treats a fence.")
        w("")
    if any(probes.values()):
        w("## Panthor probe")
        w("")
        w("The `PANTHOR-PROBE` lines, copied from `run-output.txt` (observed %s):" % date)
        w("")
        w("```")
        missing = []
        for c in PROBE_CHECKS:
            line = safe(probes[c][0]) if probes[c] else None
            if line is None:
                missing.append(c)
            else:
                w(line)
        w("```")
        w("")
        if missing:
            w("Not in the run output (not measured, or withheld): %s."
              % ", ".join("`%s`" % c for c in missing))
            w("")
    w("## Harness steps")
    w("")
    tmap = {}
    for lab, exp, t in steps:
        tmap.setdefault(lab, (exp, t))
    w("Step records for the hold, from the harness log (observed %s):" % date)
    w("")
    w("| Step | Expect | t_ns |")
    w("| --- | --- | --- |")
    for lab in ("fence-hold-start", "fence-hold-end", "fence-hold-signalled"):
        if lab in tmap:
            exp, t = tmap[lab]
            e = safe(exp)
            w("| `%s` | %s | %d |" % (lab, cell(e) if e else "-", t))
        else:
            w("| `%s` | - | not measured |" % lab)
    w("")
    if "fence-hold-start" in tmap and "fence-hold-end" in tmap:
        ms = (tmap["fence-hold-end"][1] - tmap["fence-hold-start"][1]) / 1e6
        w("Hold from `fence-hold-start` to `fence-hold-end`: %.1f ms (observed %s)."
          % (ms, date))
    else:
        w("Hold length: not measured (a hold step record is missing from the harness log).")
    w("")
    w("## Stills")
    w("")
    rows = []
    for name in stills:
        lab = step_for(name, labels)
        j = judge.get(name, "unknown")
        rows.append((name, lab, j))
    if rows:
        w("KVM stills, judged by the colour judge (observed %s):" % date)
        w("")
        w("| File | Follows step | Judged frame | Expected frame |")
        w("| --- | --- | --- | --- |")
        for name, lab, j in rows:
            if lab:
                e = safe(tmap[lab][0])
                exp = cell(e) if e else "-"
                step = "`%s`" % lab
            else:
                exp = "-"
                step = "no matching step"
            w("| [`%s`](%s/%s) | %s | %s | %s |" % (name, rawname, name, step, j, exp))
    else:
        w("No KVM still was taken: screen not measured.")
    w("")
    if judge_name is None:
        w("No judge file was found; every still counts as `unknown`.")
        w("")
    held = [j for _, lab, j in rows if lab in ("fence-hold-start", "fence-hold-end")]
    sigd = [j for _, lab, j in rows if lab == "fence-hold-signalled"]
    hv, hr, ht = decide(held, "frame-a", date)
    sv, sr, st = decide(sigd, "frame-b", date)
    w("## Screen verdicts")
    w("")
    w("Held: stills taken at `fence-hold-start` and `fence-hold-end` must all be "
      "judged frame-a. Signalled: stills taken at `fence-hold-signalled` must "
      "be judged frame-b. No still gives NOT-MEASURED, no picture gives "
      "NO-PICTURE; both are the finding.")
    w("")
    w("SCREEN-HELD %s %s (%s)" % (hv, hr, ht))
    w("")
    w("SCREEN-SIGNALLED %s %s (%s)" % (sv, sr, st))
    w("")
    w("## What this does not show")
    w("")
    w("- This is portability evidence only. It claims nothing about M1, M2 or M3.")
    w("- One board, one run; the colour judge tells two test frames apart, it "
      "does not say the picture is correct in any other way.")
    w("- Not measured: scanout timing seen on screen, any output other than "
      "the one captured.")
    w("")
    w("## Raw files")
    w("")
    w("Directory [`%s/`](%s/):" % (rawname, rawname))
    w("")
    w("| File | What |")
    w("| --- | --- |")
    for fn, what in (("run-output.txt", "the `fences` run: harness log with VERDICT and step lines"),
                     ("exit-status.txt", "exit status of the run"),
                     ("fence-caps.txt", "`drm-harness fence-caps` output")):
        if fn in present:
            w("| [`%s`](%s/%s) | %s |" % (fn, rawname, fn, what))
        else:
            w("| `%s` | not present |" % fn)
    if judge_name:
        w("| [`%s`](%s/%s) | frame judge output, one line per still |"
          % (judge_name, rawname, judge_name))
    for name in stills:
        w("| [`%s`](%s/%s) | KVM still |" % (name, rawname, name))
    w("")
    es = read(os.path.join(rawdir, "exit-status.txt"))
    if es is not None:
        m = re.match(r"\s*(?:exit[ =:]+)?(\d+)\s*$", es.splitlines()[0] if es.splitlines() else "")
        if m:
            w("Exit status of the run: %s (observed %s)." % (m.group(1), date))
            w("")
    return "\n".join(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--board", required=True, help="board slug, e.g. ok3572-c")
    ap.add_argument("--date", required=True, help="YYYY-MM-DD")
    ap.add_argument("--raw-dir", required=True,
                    help="raw directory in-fence-screen-<board>-<date>")
    ap.add_argument("--judge", help="judge file (default: frame-judge.txt in the raw directory)")
    ap.add_argument("-o", "--output", help="write the page here instead of stdout")
    a = ap.parse_args()
    if not SLUG.match(a.board):
        die("--board must be a lowercase slug: %r" % a.board)
    check_date(a.date)
    rawdir = a.raw_dir.rstrip("/")
    rawname = os.path.basename(rawdir)
    want = "in-fence-screen-%s-%s" % (a.board, a.date)
    if rawname != want:
        die("raw directory must be named %s" % want)
    if not os.path.isdir(rawdir):
        die("raw directory not found")
    run_text = read(os.path.join(rawdir, "run-output.txt"))
    if run_text is None:
        die("run-output.txt missing in the raw directory")
    judge_name = None
    judge_text = None
    if a.judge:
        judge_text = read(a.judge)
        if judge_text is None:
            die("cannot read --judge")
        judge_name = os.path.basename(a.judge)
        if os.path.dirname(os.path.abspath(a.judge)) != os.path.abspath(rawdir):
            judge_name = None  # not linkable from the page
    else:
        judge_text = read(os.path.join(rawdir, "frame-judge.txt"))
        if judge_text is not None:
            judge_name = "frame-judge.txt"
    stills = sorted(f for f in os.listdir(rawdir) if JPG.match(f))
    page = render(a.board, a.date, rawname, rawdir, parse_run(run_text),
                  judge_name, parse_judge(judge_text), stills)
    if a.output:
        with open(a.output, "w", encoding="utf-8") as fh:
            fh.write(page)
    else:
        sys.stdout.write(page)


if __name__ == "__main__":
    main()
