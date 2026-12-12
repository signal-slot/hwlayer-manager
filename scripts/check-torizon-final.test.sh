#!/bin/sh
# Test for check-torizon-final.sh using scripts/testdata/check-torizon-final.
here=$(cd "$(dirname "$0")" && pwd)
c="$here/check-torizon-final.sh"
d="$here/testdata/check-torizon-final"
fails=0
t() { # name expected-rc expected-output-substring args...
    name=$1; erc=$2; sub=$3; shift 3
    out=$(sh "$c" "$@" 2>&1); rc=$?
    case "$out" in *"$sub"*) m=1 ;; *) m=0 ;; esac
    if [ "$rc" -eq "$erc" ] && [ "$m" -eq 1 ]; then echo "pass $name"
    else echo "FAIL $name: rc=$rc out=$out"; fails=$((fails+1)); fi
}
t good 0 "ok $d/good.md" "$d/good.md"
t omitted 0 "ok $d/good-omitted.md" "$d/good-omitted.md"
t no-up 1 "fail $d/no-up.md: no TORIZON UP" "$d/no-up.md"
t not-up-after 1 "NOT-UP at line 5" "$d/not-up-after.md"
t not-up-before 0 "ok " "$d/not-up-before.md"
t boot-id 1 "BOOT_ID line at line 3" "$d/boot-id.md"
t prose 1 "no TORIZON UP" "$d/prose-only.md"
t missing 1 "cannot read" "$d/nonexistent.md"
t mixed 1 "ok $d/good.md" "$d/good.md" "$d/no-up.md"
t usage 2 "usage" 
exit $((fails > 0))
