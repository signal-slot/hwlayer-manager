#!/bin/sh
# Check one dated STM32MP257F-DK session-E or A1-A6 board page:
#   docs/stm32mp257-ltdc-session-e-q01-q02-YYYY-MM-DD.md
#   docs/stm32mp257-ltdc-session-e-q03-q05-YYYY-MM-DD.md
#   docs/stm32mp257-board-scenarios-YYYY-MM-DD.md
# Usage: sh scripts/check-session-e-page.sh PAGE
# Output: one 'file:line: reason' line per finding, then PAGE OK or PAGE FAIL.
# Exit 0 PAGE OK, 1 PAGE FAIL, 2 usage error.  See check-session-e-page-README.md.
# Needs POSIX sh and python3 (standard library only).

here=$(cd "$(dirname "$0")" && pwd) || exit 2
if [ $# -ne 1 ] || [ ! -f "$1" ]; then
    echo "usage: check-session-e-page.sh PAGE" >&2
    exit 2
fi
command -v python3 >/dev/null 2>&1 || { echo "check-session-e-page.sh: python3 not found" >&2; exit 2; }
exec python3 -I -c '
import os, re, subprocess, sys
here, page = sys.argv[1], sys.argv[2]
findings = []
def bad(line, msg):
    findings.append("%s:%s: %s" % (page, line, msg))
with open(page, encoding="utf-8", errors="replace") as fh:
    lines = fh.read().split("\n")
base = os.path.basename(page)
m = re.match(r"^(stm32mp257-ltdc-session-e-q01-q02|stm32mp257-ltdc-session-e-q03-q05|stm32mp257-board-scenarios)-(\d{4}-\d\d-\d\d)\.md$", base)
if not m:
    bad(0, "file name is not one of the three session-E page names with a date")
    kind = None
else:
    kind = m.group(1)
artdir = os.path.join(os.path.dirname(os.path.abspath(page)), base[:-3])
if not os.path.isdir(artdir):
    bad(0, "artefact directory %s does not exist" % base[:-3])
TIME = r"\d{2}:\d{2}(?::\d{2})?Z?"
# lines inside fenced code blocks are not headings
infence = []
_f = False
for l in lines:
    if re.match(r"^\s*(```|~~~)", l):
        _f = not _f
        infence.append(True)
    else:
        infence.append(_f)
text = "\n".join(lines)
if not re.search(r"(?i)\bcommit\b[^\n]*?\b[0-9a-f]{7,40}\b", text):
    bad(0, "no commit hash recorded (a line with the word commit and 7-40 hex digits)")
times = set()
utctab = False
for l in lines:
    if l.startswith("|"):
        if re.search(r"(?i)host\s+utc", l):
            utctab = True
        if utctab:
            times.update(re.findall(r"(?<![\d:])" + TIME + r"(?![\d:])", l))
    else:
        utctab = False
    if re.search(r"(?i)host\s+utc|^host\b", l) or re.search(r"(?i)\bhost\b[^\n]*\d{2}:\d{2}", l):
        times.update(re.findall(r"(?<![\d:])" + TIME + r"(?![\d:])", l))
if len(times) < 2:
    bad(0, "fewer than two host UTC times recorded (a line with host UTC and HH:MMZ times)")

# case sections: a heading whose text starts with a case id
heads = [(i, len(h.group(1)), h.group(2)) for i, l in enumerate(lines) if not infence[i] for h in [re.match(r"^(#+)\s+(.*)$", l)] if h]
def section(i0):
    lvl = [h for h in heads if h[0] == i0][0][1]
    end = len(lines)
    for i, lv, _ in heads:
        if i > i0 and lv <= lvl:
            end = i; break
    return i0 + 1, end
def case_id(t):
    c = re.match(r"^\W*(Q-0[1-5]|A[1-6])\b", t)
    return c.group(1) if c else None
secs = {}
for i, lv, t in heads:
    c = case_id(t)
    if c and c not in secs:
        secs[c] = i
if kind == "stm32mp257-ltdc-session-e-q01-q02":
    want = ["Q-01", "Q-02"]
elif kind == "stm32mp257-ltdc-session-e-q03-q05":
    want = ["Q-03", "Q-04", "Q-05"]
elif kind == "stm32mp257-board-scenarios":
    want = ["A1", "A2", "A3", "A4", "A5", "A6"]
else:
    want = sorted(secs)
stills = []
def linked(s, e):
    out = []
    for n in range(s, e):
        for t in re.findall(r"\]\(([^)\s]+)\)", lines[n]):
            out.append((n + 1, t))
        # a still named in backticks with a directory part (stills/x.jpg)
        for t in re.findall(r"`([^`\s]*/[^`\s]+\.(?:jpe?g|png))`", lines[n]):
            out.append((n + 1, "./" + os.path.basename(artdir) + "/" + t))
    return out
def check_link(n, t, what):
    p = t.split("#")[0]
    full = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(page)), p))
    if os.path.commonpath([full, artdir]) != artdir or full == artdir:
        bad(n, "%s link %s is outside the artefact directory" % (what, t)); return None
    if not os.path.isfile(full):
        bad(n, "%s link %s does not exist" % (what, t)); return None
    return full
for c in want:
    if c not in secs:
        bad(0, "case %s has no heading section" % c); continue
    s, e = section(secs[c])
    hl = secs[c] + 1
    body = lines[s:e]
    imgs = [(n, t) for n, t in linked(s, e) if re.search(r"(?i)\.(jpe?g|png)$", t.split("#")[0])]
    if not imgs:
        bad(hl, "%s: no linked still (.jpg/.jpeg/.png)" % c)
    for n, t in imgs:
        f = check_link(n, t, c + " still")
        if f and f not in stills:
            stills.append(f)
    if not (any(re.search(r"VERDICT:?\s*(PASS|FAIL)\b", l) for l in body) and any(re.search(r"camera-check", l) for l in body)):
        bad(hl, "%s: no camera-check verdict line (camera-check ... VERDICT: PASS|FAIL)" % c)
    if not re.search(r"\bobserved \d{4}-\d\d-\d\d\b", "\n".join(body)):
        bad(hl, "%s: no observed YYYY-MM-DD tag" % c)
    if c == "Q-04":
        for k in ("COLOR_ENCODING", "COLOR_RANGE"):
            if not any(k in l and re.search(r"%s\W+[^\s|]+" % k, l) for l in body):
                bad(hl, "Q-04: %s value not recorded" % k)
    if c == "A5":
        for w in ("before", "after"):
            hit = [(n, t) for n, t in linked(s, e) if re.search(r"(?i)dmesg", lines[n - 1]) and re.search(r"(?i)\b%s\b" % w, lines[n - 1]) and not re.search(r"(?i)\.(jpe?g|png)$", t)]
            ok = [x for x in hit if check_link(x[0], x[1], "A5 dmesg " + w)]
            if not hit:
                bad(hl, "A5: no dmesg %s read (a line with dmesg, %s and a link to a file)" % (w, w))
# end state
es = [h for h in heads if re.match(r"(?i)(end state|state after)", h[2])]
if not es:
    bad(0, "no End state section")
else:
    s, e = section(es[0][0])
    if not any(re.search(r"(?i)\bweston\b[^\n]*\bactive\b", l) and not re.search(r"(?i)\b(in|not)[- ]?\s*active\b", l) for l in lines[s:e]):
        bad(es[0][0] + 1, "End state does not say weston active")
here_dir = here
if stills:
    r = subprocess.run([sys.executable, "-I", os.path.join(here_dir, "strip-photo-meta.py"), "--check"] + stills, capture_output=True, text=True)
    if r.returncode != 0:
        for l in (r.stdout + r.stderr).splitlines():
            if not l.startswith("CLEAN"):
                bad(0, "strip-photo-meta --check: " + l)
r = subprocess.run(["sh", os.path.join(here_dir, "check-no-board-secrets.sh"), page], capture_output=True, text=True)
if r.returncode != 0:
    for l in (r.stdout + r.stderr).splitlines():
        if l.strip():
            bad(0, "check-no-board-secrets: " + l)
for f in findings:
    print(f)
print("PAGE FAIL" if findings else "PAGE OK")
sys.exit(1 if findings else 0)
' "$here" "$1"
