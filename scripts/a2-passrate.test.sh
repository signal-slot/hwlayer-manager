#!/bin/sh
# Host test for a2-passrate.sh: the three committed Pi 5 A2 pictures judged
# under the old (mean) and new (median) judge, an EXPECT given by --expect
# with and without the stat key, a picture that cannot be judged, and the
# usage errors.  POSIX sh, python3 -I, scratch under $TMPDIR.
# Run: sh scripts/a2-passrate.test.sh

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/.." && pwd)
tool=$here/a2-passrate.sh
if ! command -v python3 >/dev/null 2>&1; then
    echo "FAIL: python3 not found"; exit 1
fi
root=$(mktemp -d "${TMPDIR:-.}/a2-passrate-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
# run NAME WANT_CODE ARGS...: a2-passrate.sh into $root/out, $root/err
run() {
    name=$1 want=$2; shift 2
    sh "$tool" "$@" >"$root/out" 2>"$root/err"
    got=$?
    if [ "$got" = "$want" ]; then ok "$name (exit $want)"; else
        bad "$name: exit $got, want $want"; cat "$root/out" "$root/err"; fi
}
has() {   # has NAME LINE: $root/out has the exact line
    if grep -qxF "$2" "$root/out"; then ok "$1"; else bad "$1: no line '$2'"; cat "$root/out"; fi
}

pi5=$repo/docs/board-regression/rpi5-2026-12-21
mkdir "$root/shots"
cp "$pi5/pictures/A2-hold-start-1.jpg" "$root/shots/1-record.jpg"
cp "$pi5/rerun-A2/pictures/A2-hold-start-1.jpg" "$root/shots/2-rerun-1.jpg"
cp "$pi5/rerun-A2/pictures/A2-hold-start-2.jpg" "$root/shots/3-rerun-2.jpg"
echo "not a picture" >"$root/shots/notes.txt"

# Generated EXPECT (the wrapper's, kvm 1920x1080, harness palette).
run "Pi 5 shots, generated EXPECT" 0 "$root/shots" --width 1920 --height 1080 --capture kvm
has "record: old FAIL, new PASS" "1-record.jpg old 58.1,32.1 FAIL new 21.1,32.2 PASS"
has "rerun 1: old FAIL, new PASS" "2-rerun-1.jpg old 58.6,36.7 FAIL new 21.1,32.2 PASS"
has "rerun 2: old PASS, new PASS" "3-rerun-2.jpg old 39.3,36.7 PASS new 21.1,32.2 PASS"
has "old summary" "OLD PASS 1/3"
has "new summary" "NEW PASS 3/3"
if [ "$(wc -l <"$root/out")" -eq 5 ]; then ok "three shot lines and two summaries (notes.txt skipped)"
else bad "unexpected output lines"; cat "$root/out"; fi
cp "$root/out" "$root/generated.out"

# --expect with the wrapper's file: the same output.
sh "$here/board-regression.sh" expect "$root/exp" --capture kvm >/dev/null 2>&1 || bad "board-regression.sh expect"
run "--expect A2.json" 0 "$root/shots" --expect "$root/exp/A2.json"
if cmp -s "$root/out" "$root/generated.out"; then ok "--expect gives the generated result"
else bad "--expect differs from the generated EXPECT"; diff "$root/generated.out" "$root/out"; fi

# --expect without any stat key: the new judge adds the median, with a note.
python3 -I -c '
import json, sys
e = json.load(open(sys.argv[1]))
for r in e["regions"]:
    r.pop("stat")
json.dump(e, open(sys.argv[2], "w"))
' "$root/exp/A2.json" "$root/nostat.json"
run "--expect without stat" 0 "$root/shots" --expect "$root/nostat.json"
has "note about the added stat" 'note: the EXPECT has no stat key; the new judge adds "stat": "median" to every region'
has "no-stat summary" "NEW PASS 3/3"

# A picture that cannot be judged: ERROR line, counted, exit 1.
printf 'P6\n4 4\n255\n' >"$root/shots/4-broken.ppm"
run "broken shot" 1 "$root/shots" --expect "$root/exp/A2.json"
has "broken shot line" "4-broken.ppm old - ERROR new - ERROR"
has "broken shot counted" "NEW PASS 3/4"
rm "$root/shots/4-broken.ppm"

# Usage errors.
mkdir "$root/empty"
run "no directory" 2
run "missing directory" 2 "$root/nowhere"
run "empty directory" 2 "$root/empty"
run "unknown option" 2 "$root/shots" --bogus 1
run "missing EXPECT file" 2 "$root/shots" --expect "$root/none.json"
run "camera capture without corners" 2 "$root/shots" --capture camera
run "two directories" 2 "$root/shots" "$root/empty"
run "--help" 0 --help

if [ "$fail" -ne 0 ]; then echo "a2-passrate.test: FAIL"; exit 1; fi
echo "a2-passrate.test: PASS"
exit 0
