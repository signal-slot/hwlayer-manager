#!/bin/sh
# HOST ONLY. This is not a board result and claims nothing about hardware.
# Records what scripts/am62p-trace-extract.py returns today for partial dumps
# built from the host console fixture:
#   A:  an older complete run, then a newer run with a banner and some SCENE
#       lines but no RESULT.
#   B1: a wrap that cut the newest run's banner and first scenes, and no older
#       banner survives.
#   B2: the same cut, but an older run's banner survives before it.
# For each case it prints what the extractor returned. It never fixes the
# extractor. A case that returns a stale run or mixed runs prints
# KNOWN-LIMITATION and does not fail.
# Run: sh scripts/am62p-trace-extract-partial.test.sh
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-trace-extract.py
ref=$here/testdata/am62p-console/host-run.txt
command -v python3 >/dev/null 2>&1 || { echo "SKIP: python3 missing"; exit 0; }
[ -f "$tool" ] && [ -f "$ref" ] || { echo "FAIL: tool or reference missing"; exit 2; }
root=$(mktemp -d "${TMPDIR:-.}/am62p-partial.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
banner='BEGIN hwlayer-manager board test am62p_r5f'

grep -E '^(SCENE|RESULT) ' "$ref" > "$root/expect"
[ "$(grep -c '^SCENE ' "$root/expect")" -eq 8 ] || { echo "FAIL: reference lacks 8 SCENE lines"; exit 1; }
# Older run: RESULT tagged OLD. Newer run: every line tagged so a mix shows.
sed 's/^RESULT PASS.*/RESULT PASS (8 scenes, OLD)/' "$root/expect" > "$root/old-lines"
sed 's/^SCENE \([0-9]\) \([^:]*\):\(.*\)$/SCENE \1 \2:\3 NEWRUN/; s/^RESULT PASS.*/RESULT PASS (8 scenes, NEW)/' "$root/expect" > "$root/new-lines"
{ echo "$banner"; cat "$root/old-lines"; } > "$root/old-run"

# A: the newer run stops after scene 3
{ cat "$root/old-run"; echo "$banner"; head -n 3 "$root/new-lines"; } > "$root/A.dump"
# B1: the older run lost its banner and SCENE 1..2; then the newest run, also
# without its banner and SCENE 1..2
{ sed -n '3,$p' "$root/old-lines"; sed -n '3,$p' "$root/new-lines"; } > "$root/B1.dump"
# B2: older run complete with banner, then the newest run without banner and
# SCENE 1..2
{ cat "$root/old-run"; sed -n '3,$p' "$root/new-lines"; } > "$root/B2.dump"

run() { # name; sets rc, nscene, nnew, nold
    python3 -I "$tool" "$root/$1.dump" > "$root/$1.out" 2> "$root/$1.err"
    rc=$?
    nscene=$(grep -c '^SCENE [0-9] [^:]*:' "$root/$1.out")
    nnew=$(grep -c 'NEWRUN\|NEW)' "$root/$1.out")
    nold=$(grep -c 'OLD)' "$root/$1.out")
    # a SCENE status line without the NEWRUN tag in an output that has newer lines
    nplain=$(grep '^SCENE [0-9] [^:]*:' "$root/$1.out" | grep -vc 'NEWRUN')
    echo "$1: extractor exit $rc, SCENE lines $nscene, newer-run lines $nnew, older-run RESULT lines $nold"
    echo "$1: stderr: $(tr '\n' ' ' < "$root/$1.err")"
}
# mixed: output holds lines of the older run and of the newer run together
mixed() { [ "$nnew" -gt 0 ] && [ "$nplain" -gt 0 ]; }

run A
if [ "$rc" -eq 1 ] && [ -s "$root/A.err" ] && [ "$nold" -eq 0 ] && ! mixed; then
    echo "ok: A newest (incomplete) run selected, exit 1, reason on stderr, no older-run lines"
else
    echo "FAIL: A did not report the incomplete newest run"; fail=1
fi

run B1
if mixed; then
    echo "KNOWN-LIMITATION: B1 (older and newer run lines mixed)"
elif [ "$rc" -eq 0 ]; then
    echo "KNOWN-LIMITATION: B1 (a run returned with exit 0 although the newest banner is cut)"
elif [ -s "$root/B1.err" ]; then
    echo "ok: B1 exit $rc with a reason on stderr, nothing mixed"
else
    echo "FAIL: B1 exit $rc without a reason"; fail=1
fi

run B2
if mixed; then
    echo "KNOWN-LIMITATION: B2 (older and newer run lines mixed)"
elif [ "$rc" -eq 0 ] && [ "$nold" -gt 0 ]; then
    echo "KNOWN-LIMITATION: B2 (older run returned as the newest, exit 0, no warning)"
elif [ "$rc" -ne 0 ] && [ -s "$root/B2.err" ]; then
    echo "ok: B2 exit $rc with a reason on stderr, nothing mixed"
else
    echo "FAIL: B2 unexpected result (exit $rc)"; fail=1
fi

[ $fail -eq 0 ] && echo PASS
exit $fail
