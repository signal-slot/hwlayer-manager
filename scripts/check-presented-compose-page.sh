#!/bin/sh
# Check a dated page about presented composed frames and its raw directory:
#   docs/observed/presented-compose-<board>-YYYY-MM-DD.md (and the same name without .md)
# Usage: sh scripts/check-presented-compose-page.sh <page.md>
# Output: 'ok' or one 'fail <file>:<line>: <reason>' line per problem.
# Exit 0 ok, 1 fail, 2 usage error. See check-presented-compose-page-README.md.

usage() {
    echo "usage: check-presented-compose-page.sh <page.md>" >&2
    exit 2
}
[ $# -eq 1 ] || usage
f=$1
case $f in -*) usage ;; esac
[ -f "$f" ] && [ -r "$f" ] || { echo "check-presented-compose-page.sh: cannot read $f" >&2; exit 2; }
command -v python3 >/dev/null 2>&1 || { echo "check-presented-compose-page.sh: python3 not found" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd) || exit 2

exec python3 -I - "$f" "$here" <<'EOF'
import os
import re
import subprocess
import sys

page, here = sys.argv[1], sys.argv[2]
HEADER = ["log", "metric", "n", "of", "median", "p95", "max"]
REQUIRED = ("blend_us", "commit_minus_blend_us", "commit_to_flip_us",
            "flip_seq_diff")
FLIP = ("commit_to_flip_us", "flip_seq_diff")
DATE = r"[0-9]{4}-[0-9]{2}-[0-9]{2}"
problems = []


def fail(path, line, reason):
    problems.append("fail %s:%d: %s" % (path, line, reason))


def read(path):
    with open(path, "rb") as fh:
        return fh.read().decode("utf-8", errors="replace").split("\n")


lines = read(page)
text = " ".join(" ".join(lines).split())

# (10) an outcome without the data some rules need
outcome = None
for line in lines:
    m = re.match(r"Outcome: (not composed|lease refused|no flip timestamp)\b",
                 line)
    if m:
        outcome = m.group(1)
        break
no_frames = outcome in ("not composed", "lease refused")

# (1) file name and title date
base = os.path.basename(page)
m = re.fullmatch(r"presented-compose-[a-z0-9-]+-(%s)\.md" % DATE, base)
fdate = m.group(1) if m else None
if not m:
    fail(page, 1, "file name does not match "
         "presented-compose-<board>-<YYYY-MM-DD>.md")
title = next(((n, l) for n, l in enumerate(lines, 1) if l.startswith("# ")),
             None)
if title is None:
    fail(page, 1, "no title line ('# ...')")
elif fdate:
    dates = re.findall(DATE, title[1])
    if fdate not in dates:
        fail(page, title[0], "title has no date equal to the file name date "
             + fdate)
    for other in sorted(set(dates) - {fdate}):
        fail(page, title[0], "title carries a second date %s that differs "
             "from the file name date" % other)

# (2) raw directory, runs, metrics files
raw = page[:-3] if page.endswith(".md") else page + ".raw"
logs, runs, sets = [], [], {}
if not os.path.isdir(raw):
    fail(page, 1, "no raw directory " + raw)
else:
    for name in sorted(os.listdir(raw)):
        m = re.fullmatch(r"([a-z0-9]+)-run([0-9]+)\.log", name)
        if not m or not os.path.isfile(os.path.join(raw, name)):
            continue
        if m.group(1) == "bench":
            # A reference log of precompose-bench: no metrics, no rows, no run.
            path = os.path.join(raw, name)
            for n, line in enumerate(read(path), 1):
                if line.startswith(("compose ", "frame_times ")):
                    fail(path, n, "bench-run<N>.log is for a bench reference, "
                         "but this has presented-frame records; give the run "
                         "another set name")
                    break
            continue
        logs.append(name[:-4])
        if m.group(1) != "control":
            runs.append(name[:-4])
            sets[m.group(1)] = sets.get(m.group(1), 0) + 1
    if outcome:
        if not logs:
            fail(page, 1, "no raw log (<set>-run<N>.log) in " + raw)
    elif not any(count >= 5 for count in sets.values()):
        fail(page, 1, "no set has 5 runs in %s (found: %s)" % (
            raw, ", ".join("%s=%d" % s for s in sorted(sets.items()))
            or "none"))


# (3) the metrics files are what the script prints
def refresh_us(path):
    for n, line in enumerate(read(path), 1):
        if line.startswith("output ") and " selected=yes" in line:
            m = re.search(r" refresh_mhz[=]([0-9]+)( |\r?$)", line)
            if not m or int(m.group(1)) == 0:
                return None, n, "selected output record has no refresh_mhz"
            return 1000000000 // int(m.group(1)), n, None
    return None, 1, "no selected `output` record"


stats = {}
for log in logs:
    path = os.path.join(raw, log + ".log")
    metrics = os.path.join(raw, log + "-metrics.txt")
    committed = None
    if os.path.isfile(metrics):
        with open(metrics, "rb") as fh:
            committed = fh.read()
        stats[log] = {}
        for n, line in enumerate(read(metrics), 1):
            if line.startswith("STAT "):
                fields = dict(t.split("=", 1) for t in line.split()[1:]
                              if "=" in t)
                stats[log][fields.get("metric")] = fields
    elif log not in runs:
        continue
    r, n, why = refresh_us(path)
    out = None
    if r is not None:
        out = subprocess.run(
            [sys.executable, "-I",
             os.path.join(here, "compose-latch-metrics.py"),
             "--refresh-us", str(r), path], capture_output=True)
    if committed is None:
        # A page with an Outcome line may have a log the script refuses.
        if not (no_frames or (outcome and (out is None or out.returncode))):
            fail(path, 1, "run has no metrics file %s-metrics.txt" % log)
    elif out is None:
        fail(path, n, why + ", so the metrics file cannot be recomputed")
    elif out.returncode:
        fail(path, 1, "compose-latch-metrics.py exits %d: %s" % (
            out.returncode,
            " ".join(out.stderr.decode("utf-8", "replace").split())))
    elif out.stdout != committed:
        old, new = committed.split(b"\n"), out.stdout.split(b"\n")
        first = next((i for i, (a, b) in enumerate(zip(old, new)) if a != b),
                     min(len(old), len(new)))
        fail(metrics, first + 1, "differs from compose-latch-metrics.py "
             "--refresh-us %d on %s.log" % (r, log))


# (4) the STAT table
def cells(line):
    line = line.strip()
    if not line.startswith("|"):
        return None
    return [c.strip().strip("`").strip() for c in line.strip("|").split("|")]


rows = set()
in_table = False
for n, line in enumerate(lines, 1):
    row = cells(line)
    if row is None:
        in_table = False
    elif row == HEADER:
        in_table = True
    elif in_table and not all(re.fullmatch(r":?-+:?", c) for c in row):
        if len(row) != len(HEADER):
            fail(page, n, "STAT table row has %d cells, not %d"
                 % (len(row), len(HEADER)))
            continue
        log, metric = row[0], row[1]
        rows.add((log, metric))
        stat = stats.get(log, {}).get(metric)
        if stat is None:
            fail(page, n, "no STAT line metric=%s in %s-metrics.txt"
                 % (metric, log))
            continue
        for key, value in zip(HEADER[2:], row[2:]):
            if stat.get(key) != value:
                fail(page, n, "%s %s: table says %s=%s, the STAT line %s=%s"
                     % (log, metric, key, value, key, stat.get(key)))
if not no_frames:
    head = next((n for n, l in enumerate(lines, 1) if cells(l) == HEADER), None)
    # With an Outcome line, a run the script refused has no rows to give.
    have = [log for log in runs if log in stats or not outcome]
    if head is None and have:
        fail(page, 1, "no table with the header '| %s |'" % " | ".join(HEADER))
    else:
        for log in have:
            for metric in REQUIRED:
                if outcome == "no flip timestamp" and metric in FLIP:
                    continue
                if (log, metric) not in rows:
                    fail(page, head or 1, "no table row for %s %s"
                         % (log, metric))

# (5) statements
if "never counts toward M1, M2 or M3" not in text:
    fail(page, 1, "page lacks the sentence 'never counts toward M1, M2 or M3'")
if not any(re.search(r"cpu blend", s, re.I)
           and "not hardware composition" in s.replace("*", "")
           for s in re.split(r"(?<=\.) ", text)):
    fail(page, 1, "no sentence saying a CPU blend is 'not hardware composition'")

# (6) tags
for tag, regex in (("observed <YYYY-MM-DD>", "observed " + DATE),
                   ("inferred", "inferred"), ("not measured", "not measured")):
    if not re.search(regex, text):
        fail(page, 1, "page never uses the tag '%s'" % tag)


# (7) run conditions
def has(name_re, value_re=None):
    return any(re.search(name_re, l, re.I)
               and (value_re is None or re.search(value_re, l, re.I))
               for l in lines)


if not has("governor", r"not measured|performance|ondemand|schedutil|powersave"
           r"|userspace|conservative|`[^`]+`"):
    fail(page, 1, "no line recording the cpufreq governor "
         "(a value or 'not measured')")
if not has("temperature", r"not measured|[0-9]\s*(°|deg|m?c([^a-z]|$)"
           r"|millidegree)|`[^`]+`"):
    fail(page, 1, "no line recording the temperature "
         "(a value or 'not measured')")
if not has(r"display[ -]client"):
    fail(page, 1, "no line recording the display clients")
if not has(r"end[ -]state"):
    fail(page, 1, "no line recording the end state")

# (8) control
if "control" not in [log.rsplit("-run", 1)[0] for log in logs] and not has(
        r"\bcontrol\b", r"not measured|not possible"):
    fail(page, 1, "no control-run<N>.log and no 'control' line saying "
         "'not measured' or 'not possible'")

# (9) privacy; the matched text is not repeated
scan = subprocess.run(
    ["sh", os.path.join(here, "check-no-board-secrets.sh"), "--", page],
    stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
if scan.returncode:
    hits = re.findall(r"^([^:\n]+): .*?:([0-9]+): ",
                      scan.stdout.decode("utf-8", "replace"), re.M)
    for kind, n in hits:
        fail(page, int(n), "privacy: %s found" % kind)
    if not hits:
        fail(page, 1, "privacy: check-no-board-secrets.sh exits %d"
             % scan.returncode)

if problems:
    print("\n".join(dict.fromkeys(problems)))
    sys.exit(1)
print("ok")
EOF
