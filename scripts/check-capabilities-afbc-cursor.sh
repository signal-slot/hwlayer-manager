#!/bin/bash
# Check the AFBC / cursor / 5-plane rows of the RK3588 and RK3572 sections of
# a platform-capabilities file. See check-capabilities-afbc-cursor-README.md.
# Usage: check-capabilities-afbc-cursor.sh [platform-capabilities.md]
set -u
here=$(cd "$(dirname "$0")" && pwd)
file=${1:-$here/../docs/platform-capabilities.md}
[ -f "$file" ] || { echo "FAIL file not found: $file"; exit 2; }
exec python3 -I - "$file" <<'PY'
import os, re, sys
path = sys.argv[1]
docdir = os.path.dirname(os.path.abspath(path))
lines = open(path, encoding="utf-8").read().split("\n")

def section(pat):
    out, on = [], False
    for l in lines:
        if l.startswith("## "):
            on = re.search(pat, l) is not None
            continue
        if on:
            out.append(l)
    return on or out, out

def found(pat):
    return any(l.startswith("## ") and re.search(pat, l) for l in lines)

TAG_OBS = re.compile(r"observed\s*\([^)]*\d{4}-\d{2}-\d{2}[^)]*\)|observed\s+(?:on\s+)?[^|;]*\d{4}-\d{2}-\d{2}", re.I)
TAG_SRC = re.compile(r"read from source", re.I)
TAG_INF = re.compile(r"\binferred\b", re.I)
TAG_NM = re.compile(r"not measured\s*(?:[:,;(\-–—]|because|since|\()\s*[^|\s)][^|]{2,}", re.I)

def check_row(row, plat, quirk):
    errs = []
    m = re.findall(r"%s-vop2-afbc-cursor-\d{4}-\d{2}-\d{2}\.md" % plat, row)
    if not m:
        errs.append("no citation of docs/%s-vop2-afbc-cursor-<date>.md" % plat)
    else:
        missing = [c for c in m if not os.path.isfile(os.path.join(docdir, c))]
        if len(missing) == len(m):
            errs.append("cited page does not exist: " + missing[0])
    if not (TAG_OBS.search(row) or TAG_SRC.search(row) or TAG_INF.search(row) or TAG_NM.search(row)):
        errs.append("no tag (observed (board, date) / read from source / inferred / not measured <reason>)")
    elif re.search(r"not measured", row, re.I) and not (TAG_OBS.search(row) or TAG_SRC.search(row) or TAG_INF.search(row)) and not TAG_NM.search(row):
        errs.append("'not measured' without a reason")
    if quirk and not re.search(r"quirk warning[^|]{0,40}\b(present|absent)\b|\b(present|absent)\b[^|]{0,40}quirk warning", row, re.I):
        errs.append("does not say whether the quirk warning was present or absent")
    return errs

ITEMS = {
    "real AFBC scanout": (r"real AFBC scanout", False),
    "two Clusters with AFBC in one request": (r"two Clusters", False),
    "5-plane request": (r"5-plane", False),
    "cursor position": (r"cursor position", False),
    "cursor scaling": (r"cursor scaling", False),
}
fails = 0
for name, head, plat, items in (
    ("RK3588", r"RK3588", "rk3588", ["real AFBC scanout", "two Clusters with AFBC in one request", "5-plane request"]),
    ("RK3572", r"RK3572", "rk3572", ["real AFBC scanout", "two Clusters with AFBC in one request", "5-plane request", "cursor position", "cursor scaling"]),
):
    if not found(head):
        print("FAIL %s: no section heading for %s" % (name, name)); fails += 1; continue
    _, sec = section(head)
    rows = [l for l in sec if l.lstrip().startswith("|")]
    for it in items:
        pat, _ = ITEMS[it]
        cands = [r for r in rows if re.search(pat, r, re.I)]
        if not cands:
            print("FAIL %s: no row for %s" % (name, it)); fails += 1; continue
        quirk = plat == "rk3572" and it.startswith("two Clusters")
        best = None
        for r in cands:
            e = check_row(r, plat, quirk)
            if not e: best = []; break
            if best is None or len(e) < len(best): best = e
        for e in best:
            print("FAIL %s: row for %s: %s" % (name, it, e)); fails += 1
if fails:
    sys.exit(1)
print("PASS")
PY
