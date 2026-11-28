#!/bin/sh
# Test for check-notice-coverage.sh against scripts/testdata/check-notice-coverage/.
# Run: sh scripts/check-notice-coverage.test.sh
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-notice-coverage.sh
t=$here/testdata/check-notice-coverage
fail=0
chk() { # name want-rc want-output -- args
    name=$1 rc=$2 want=$3
    shift 3
    out=$(sh "$s" "$@" 2>/dev/null)
    got=$?
    if [ "$got" != "$rc" ] || [ "$out" != "$want" ]; then
        echo "FAIL: $name (rc $got, output: $out)"
        fail=1
    else
        echo "ok: $name"
    fi
}
chk pass 0 "" "$t/licences.md" "$t/notice-pass.txt"
chk missing 1 "missing in NOTICE: libfoo
missing in NOTICE: Zephyr SDK" "$t/licences.md" "$t/notice-missing.txt"
chk missing-notice 2 "" "$t/licences.md" "$t/nonexistent"
chk missing-doc 2 "" "$t/nonexistent" "$t/notice-pass.txt"
exit $fail
