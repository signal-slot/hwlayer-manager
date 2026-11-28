#!/bin/sh
# Tests for display-state.sh (compare on fixtures; snapshot format only).
here=$(cd "$(dirname "$0")" && pwd)
S="$here/display-state.sh"
t=$(mktemp -d) || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

cat >"$t/a" <<'X'
# date: 2026-11-28T10:00:00Z
# sampler_pid: 100
# skipped_unreadable: 3
holder: count=1 card0 weston
unit: weston active
X
sed 's/10:00:00/11:00:00/; s/pid: 100/pid: 200/; s/unreadable: 3/unreadable: 5/' "$t/a" >"$t/same"
sed 's/weston active/weston inactive/' "$t/a" >"$t/diff1"
sed 's/card0 weston/card0 kmscube/' "$t/a" >"$t/diff2"

sh "$S" compare "$t/a" "$t/same" >/dev/null && ok "same ignoring date/pid" || bad "same"
sh "$S" compare "$t/a" "$t/diff1" >"$t/out"; [ $? -eq 1 ] && [ -s "$t/out" ] && ok "unit diff" || bad "unit diff"
sh "$S" compare "$t/a" "$t/diff2" >/dev/null; [ $? -eq 1 ] && ok "holder diff" || bad "holder diff"
sh "$S" compare "$t/a" "$t/none" >/dev/null 2>&1; [ $? -eq 2 ] && ok "missing file" || bad "missing file"

sh "$S" snapshot >"$t/snap" || bad "snapshot exit"
head -n 1 "$t/snap" | grep -Eq '^# date: [0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$' && ok "date first" || bad "date first"
grep -q '^# skipped_unreadable: [0-9][0-9]*$' "$t/snap" && ok "skipped count" || bad "skipped count"
grep -q '^unit: weston ' "$t/snap" && ok "unit lines" || bad "unit lines"
if grep -Ev '^(# [a-z_]+: .*|holder: count=[0-9]+ (card|renderD)[0-9]+ .+|unit: [A-Za-z-]+ [a-z]+)$' "$t/snap"; then
    bad "unexpected line format"
else ok "line format"; fi
hn=$(cat /proc/sys/kernel/hostname 2>/dev/null)
if [ -n "$hn" ] && grep -Fq "$hn" "$t/snap"; then bad "host name in snapshot"; else ok "no host name"; fi
sh "$S" snapshot >"$t/snap2"
sh "$S" compare "$t/snap" "$t/snap2" >/dev/null && ok "two snapshots match" || bad "two snapshots match"
exit $fail
