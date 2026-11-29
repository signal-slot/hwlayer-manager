#!/bin/sh
# Host test: am62p-console-compare.py on edge cases of board versus host console.
# Records CURRENT behaviour; it does not assert what the tool should do.
# Cases marked FINDING show behaviour that may be a defect.
# Run: sh scripts/am62p-console-compare-edge.test.sh   (needs sh and python3)
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-console-compare.py
root=$(mktemp -d "${TMPDIR:-.}/am62p-cmp-edge.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

python3 -I - "$root" <<'PY' || exit 2
import sys
r = sys.argv[1]
names = ["safety-only", "app-under-safety", "app-replaced", "safety-flipped",
         "app-off", "refused-no-safety", "refused-blank", "refused-foreign-safety"]
def sc(i, commits=None):
    c = i if commits is None else commits
    return "SCENE %d %s: status 0 (expected 0), commits %d latched %d (+1, expected +1), presented yes, released 0 (expected 0): ok\n" % (i, names[i-1], c, c)
S = [sc(i) for i in range(1, 9)]
RES = "RESULT PASS (8 scenes, vsyncs 480)\n"
def w(name, text):
    with open(r + "/" + name, "w", newline="") as f:
        f.write(text)
w("host", "".join(S) + RES)
w("same", "".join(S) + RES)
w("noscene3", "".join(S[:2] + S[3:]) + RES)
w("order", "".join(S[::-1]) + RES)
w("count", "".join(S[:3] + [sc(4, 9)] + S[4:]) + RES)
w("delta", "".join(S[:3] + [S[3].replace("(+1, expected +1)", "(+2, expected +1)")] + S[4:]) + RES)
w("nores", "".join(S))
w("resfail", "".join(S) + "RESULT FAIL (8 scenes, vsyncs 480)\n")
w("crlf", "".join(s[:-1] + "\r\n" for s in S) + RES[:-1] + "\r\n")
w("trail", "".join(s[:-1] + "   \n" for s in S) + RES[:-1] + "  \n")
w("noise", "BEGIN hwlayer-manager board test am62p_r5f\nlog: dss up\n" + "".join(S[:4]) + "board test: backlight 0\n" + "".join(S[4:]) + RES + "END\n")
w("empty", "")
PY

# run NAME BOARD-FILE EXPECTED-EXIT PATTERN...   (the host file is always "host")
run() {
    name=$1; board=$2; want=$3; shift 3
    python3 -I "$tool" "$root/$board" "$root/host" > "$root/out.$name" 2>&1
    rc=$?
    if [ "$rc" = "$want" ]; then ok "$name exit $rc"; else bad "$name exit $rc (want $want)"; fi
    for p in "$@"; do
        if grep -qF -- "$p" "$root/out.$name"; then ok "$name has: $p"
        else bad "$name lacks: $p"; fi
    done
}
absent() {
    if grep -qF -- "$2" "$root/out.$1"; then bad "$1 has unexpected: $2"; else ok "$1 lacks: $2"; fi
}

run identical same 0 "SCENE 1: MATCH" "SCENE 8: MATCH" "RESULT: MATCH" "COMPARE PASS"
absent identical DIFF; absent identical MISSING

run missing-scene noscene3 1 "SCENE 3: MISSING missing on board" "COMPARE FAIL"

# FINDING: scene order is not checked; lines are keyed by scene number.
run out-of-order order 0 "SCENE 1: MATCH" "SCENE 8: MATCH" "COMPARE PASS"

# commits/latched are SOFT: a differing count is reported but the run passes.
run count-soft count 0 "SCENE 4: DIFF soft (not a failure): commits board=9 host=4; latched board=9 host=4" "COMPARE PASS"
# the delta field is HARD.
run delta-hard delta 1 "SCENE 4: DIFF delta board=2 host=1" "COMPARE FAIL"

run missing-result nores 1 "RESULT: MISSING missing on board" "COMPARE FAIL"
run result-fail resfail 1 "RESULT: DIFF verdict board=FAIL host=PASS" "COMPARE FAIL"

run crlf crlf 0 "SCENE 1: MATCH" "RESULT: MATCH" "COMPARE PASS"
run trailing-space trail 0 "SCENE 8: MATCH" "RESULT: MATCH" "COMPARE PASS"
run noise noise 0 "SCENE 5: MATCH" "COMPARE PASS"
absent noise UNPARSED

run empty empty 1 "no SCENE or RESULT lines in the board console" "COMPARE FAIL"

if [ "$fail" = 0 ]; then echo "ALL OK"; else echo "SOME FAILED"; fi
exit "$fail"
