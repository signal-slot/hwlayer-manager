#!/bin/sh
# Test for am62p-observed-fill.py on the synthetic session in
# scripts/testdata/am62p-observed-fill/. Fake values that must be dropped are
# built here at run time, so no file in the repository holds them.
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-.}/am62p-fill.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail=0
no() { echo "FAIL: $1"; fail=1; }
run() { python3 -I "$here/am62p-observed-fill.py" "$@" --template "$here/testdata/am62p-observed-fill/template.md"; }
DATE=2099-01-02

cp -R "$here/testdata/am62p-observed-fill/session" "$T/s"
run "$T/s" $DATE > "$T/out" 2> "$T/err" || no "exit"
for s in "## Session" "## 1. Linux DRM side" "## 2. MCU / Zephyr side (R5F)" \
         '### `backends/twoplane` on the AM62P' "## 3. Lease and Weston coexistence" \
         "## Rows added by the board run"; do
  grep -F -q -- "$s" "$T/out" || no "section missing: $s"
done
grep -q '<value>\|<observed\|<report\|<row>' "$T/out" && no "placeholder left"
grep -F -q 'Synthetic Board Model' "$T/out" || no "board missing"
grep -F -q 'Scene 6 refused-no-safety' "$T/out" || no "scene row missing"
grep -F -q 'RESULT PASS (8 scenes, vsyncs 61)' "$T/out" || no "result missing"
grep -F -q 'latched equals commits at the end of 8 of 8' "$T/out" || no "latched missing"
# every row tagged observed has a value other than "not recorded"
awk -F'|' '/^\| .*observed \(/ { v=$3; gsub(/^ +| +$/,"",v); if (v=="" || v=="not recorded") bad=1 } END { exit bad }' "$T/out" \
  || no "observed tag without data"
grep -F -q "observed ($DATE)" "$T/out" || no "date tag missing"
grep -F -q 'not recorded' "$T/out" || no "no 'not recorded' field"

# empty session: all sections, only the date is observed
mkdir "$T/e"
run "$T/e" $DATE > "$T/eout" 2>/dev/null || no "empty exit"
grep -F -q "## Rows added by the board run" "$T/eout" || no "empty: section missing"
[ "$(grep -c '^| .*observed (' "$T/eout")" = 1 ] || no "empty: only the date may be observed"

# risky lines are dropped and reported without their text
oct=$(printf '%s.%s.%s.%s' 10 20 30 40)
host=$(printf 'node%s.%s' 7 lan)
ser=$(printf 'serial number: %s' ZX9Q1234)
tty=$(printf '/dev/%s%s' ttyUSB 0)
for f in console.txt board-info.md state-before.txt; do
  printf '%s %s %s %s\n' "$oct" "$host" "$ser" "$tty" >> "$T/s/$f"
  printf 'x %s\n' "$oct" >> "$T/s/$f"
  printf 'x %s\n' "$host" >> "$T/s/$f"
  printf 'x %s\n' "$ser" >> "$T/s/$f"
  printf 'x %s\n' "$tty" >> "$T/s/$f"
done
printf '| device-tree serial | %s |\n' "$ser" >> "$T/s/board-info.md"
run "$T/s" $DATE > "$T/out2" 2> "$T/err2" || no "exit (risky)"
for v in "$oct" "$host" ZX9Q1234 "$tty"; do
  grep -F -q -- "$v" "$T/out2" && no "leaked $v"
  grep -F -q -- "$v" "$T/err2" && no "stderr names $v"
done
for k in ipv4 hostname serial tty; do
  grep -q "dropped .* $k" "$T/err2" || no "stderr lacks $k"
done
cmp -s "$T/out" "$T/out2" || no "output changed by dropped lines"

# usage errors
run "$T/s" 2099-1-2 >/dev/null 2>&1 && no "bad date accepted"
run "$T/nonexistent" $DATE >/dev/null 2>&1 && no "bad dir accepted"
[ $fail = 0 ] && echo "am62p-observed-fill.test.sh: ok"
exit $fail
