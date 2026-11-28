#!/bin/sh
# Host test for scripts/sm-cfg-owners.py: synthetic cfg, expected output, and
# the exit codes (0 ok, 1 unreadable or unrecognised, 2 usage).
here=$(cd "$(dirname "$0")" && pwd)
py="$here/sm-cfg-owners.py"
fx="$here/testdata/sm-cfg-owners"
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
check() { echo "FAIL: $*" >&2; fail=1; }

python3 -I "$py" "$fx/synthetic.cfg" >"$tmp/out" || check "fixture exit code"
diff -u "$fx/expected.txt" "$tmp/out" || check "output differs from expected.txt"

grep -q '^dpu  *DC  *LM2  *AP-NS  *OWNER' "$tmp/out" || check "DC not owned by LM2 AP-NS"
grep -q '^m7  *CPU_M7P  *LM1 .*start=2 stop=1' "$tmp/out" || check "CPU_M7P start/stop row"
grep -q '^dpu  *DC1  *-  *-  *no entry' "$tmp/out" || check "absent resource row"

python3 -I "$py" "$fx/not-a-cfg.txt" >/dev/null 2>&1
[ $? -eq 1 ] || check "unrecognised file should exit 1"
python3 -I "$py" "$tmp/missing" >/dev/null 2>&1
[ $? -eq 1 ] || check "missing file should exit 1"
python3 -I "$py" >/dev/null 2>&1
[ $? -eq 2 ] || check "no argument should exit 2"
python3 -I "$py" --bogus >/dev/null 2>&1
[ $? -eq 2 ] || check "bad option should exit 2"
python3 -I "$py" a b >/dev/null 2>&1
[ $? -eq 2 ] || check "two arguments should exit 2"

[ $fail -eq 0 ] && echo "sm-cfg-owners.test.sh: ok"
exit $fail
