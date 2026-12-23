#!/bin/sh
# a2-passrate.sh: judge a directory of A2 (rotate) shots under the old judge
# (camera-check.py's mean, the EXPECT with every "stat" key removed) and the
# new one (the EXPECT as written by scenario-expect.py for rotate, "stat":
# "median"), and print the pass rate of each.  POSIX sh, python3 -I.
#
# Usage: sh scripts/a2-passrate.sh DIR [--expect FILE]
#            [--width W] [--height H] [--capture kvm|camera]
#            [--corners x,y,x,y,x,y,x,y] [--palette harness|camera]
#        sh scripts/a2-passrate.sh --help
#
#   DIR        the shots: every *.jpg, *.jpeg, *.png and *.ppm directly in
#              it, in LC_ALL=C name order
#   --expect   the A2 EXPECT to judge with; without it one is generated the
#              way the wrapper does (board-regression.sh expect --capture
#              CAPTURE --width W --height H [--corners] [--palette], A2.json).
#              An EXPECT with no "stat" key at all gets "stat": "median" on
#              every region for the new judge (a note says so).
#   --width/--height  the mode of the run (default 1920x1080)
#   --capture  kvm (default) or camera; camera needs --corners
#   --palette  the scene palette of the run (default harness)
#
# Output, one line per shot, then two summary lines:
#   FILE old DISTS VERDICT new DISTS VERDICT
#   OLD PASS n/N
#   NEW PASS n/N
# DISTS are the regions' RGB distances in EXPECT order, one decimal, joined
# by commas (for A2: blue bottom plane,red top plane).  A shot that cannot be judged prints
# "- ERROR" for both judges, is counted in N and not as a pass, and its
# error goes to stderr.
#
# Exit status: 0 every shot judged (whatever the verdicts), 1 a shot could
# not be judged, 2 usage error, no shot in DIR, or no EXPECT.
# Scratch under ${TMPDIR:-.}.  See scripts/a2-passrate-README.md.

set -u

usage() {
    printf 'usage: sh scripts/a2-passrate.sh DIR [--expect FILE] [--width W] [--height H]\n'
    printf '           [--capture kvm|camera] [--corners x,y,...] [--palette harness|camera]\n'
}
die() { printf 'a2-passrate: %s\n' "$1" >&2; usage >&2; exit 2; }

here=$(cd "$(dirname "$0")" && pwd) || exit 2
dir= expect= width=1920 height=1080 capture=kvm corners= palette=
while [ $# -gt 0 ]; do
    case $1 in
        --help | -h) usage; exit 0 ;;
        --expect | --width | --height | --capture | --corners | --palette)
            [ $# -ge 2 ] || die "$1 needs a value"
            case $1 in
                --expect) expect=$2 ;; --width) width=$2 ;; --height) height=$2 ;;
                --capture) capture=$2 ;; --corners) corners=$2 ;; --palette) palette=$2 ;;
            esac
            shift ;;
        -*) die "unknown option: $1" ;;
        *) [ -z "$dir" ] || die "only one directory is accepted: $1"
           dir=$1 ;;
    esac
    shift
done
[ -n "$dir" ] || die "no shot directory given"
[ -d "$dir" ] || die "not a directory: $dir"
command -v python3 >/dev/null 2>&1 || die "python3 not found"

scratch=$(mktemp -d "${TMPDIR:-.}/a2-passrate.XXXXXX") || die "cannot create a scratch directory"
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

if [ -z "$expect" ]; then
    set -- --capture "$capture" --width "$width" --height "$height"
    [ -z "$corners" ] || set -- "$@" --corners "$corners"
    [ -z "$palette" ] || set -- "$@" --palette "$palette"
    sh "$here/board-regression.sh" expect "$scratch/expect" "$@" >"$scratch/expect.log" 2>&1 || {
        cat "$scratch/expect.log" >&2
        die "board-regression.sh expect failed"
    }
    expect=$scratch/expect/A2.json
fi
[ -f "$expect" ] || die "no EXPECT file: $expect"

ls "$dir" | LC_ALL=C sort | while IFS= read -r f; do
    case $f in *.jpg | *.jpeg | *.png | *.ppm | *.JPG | *.JPEG | *.PNG | *.PPM)
        [ -f "$dir/$f" ] && printf '%s\n' "$f" ;;
    esac
done >"$scratch/shots"
[ -s "$scratch/shots" ] || die "no shot (*.jpg, *.jpeg, *.png, *.ppm) in $dir"

python3 -I - "$here/camera-check.py" "$expect" "$dir" "$scratch/shots" <<'PYEOF'
import copy
import importlib.util
import json
import os
import sys

spec = importlib.util.spec_from_file_location("camera_check", sys.argv[1])
cc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cc)
try:
    with open(sys.argv[2]) as f:
        new = json.load(f)
except (OSError, ValueError) as e:
    print("a2-passrate: cannot read EXPECT %s: %s" % (sys.argv[2], e), file=sys.stderr)
    sys.exit(2)
if (new.get("match") or {}).get("rule", "distance") != "distance":
    print("a2-passrate: the EXPECT has a match block other than distance; "
          "only camera-check.py's distance rule is judged here", file=sys.stderr)
    sys.exit(2)
regs = new.get("regions", []) + new.get("regions_after", [])
old = copy.deepcopy(new)
old.pop("stat", None)
for r in old.get("regions", []) + old.get("regions_after", []):
    r.pop("stat", None)
if "stat" not in new and not any("stat" in r for r in regs):
    print("note: the EXPECT has no stat key; the new judge adds \"stat\": "
          "\"median\" to every region")
    for r in regs:
        r["stat"] = "median"


def judge(exp, img):
    res = cc.run(exp, img)
    rows = res["regions"] + res.get("regions_after", [])
    d = ",".join("%.1f" % r["distance"] for r in rows) or "-"
    return d, "PASS" if res["pass"] else "FAIL"


with open(sys.argv[4]) as f:
    shots = [ln.rstrip("\n") for ln in f if ln.strip()]
n_old = n_new = errors = 0
for s in shots:
    try:
        img = cc.load_image(os.path.join(sys.argv[3], s))
        od, ov = judge(old, img)
        nd, nv = judge(new, img)
    except (cc.CheckError, KeyError, TypeError, ValueError, IndexError, OSError) as e:
        print("a2-passrate: %s: %s" % (s, e), file=sys.stderr)
        od = nd = "-"
        ov = nv = "ERROR"
        errors += 1
    n_old += ov == "PASS"
    n_new += nv == "PASS"
    print("%s old %s %s new %s %s" % (s, od, ov, nd, nv))
print("OLD PASS %d/%d" % (n_old, len(shots)))
print("NEW PASS %d/%d" % (n_new, len(shots)))
sys.exit(1 if errors else 0)
PYEOF
