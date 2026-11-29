#!/bin/sh
# Self-test for check-non-milestone.sh.  Run: sh scripts/check-non-milestone.test.sh
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-non-milestone.sh
base=${TMPDIR:-/tmp}
t=$(mktemp -d "$base/nonms.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT HUP INT TERM
fail=0

# chk NAME WANT-RC  (uses $got)
chk() {
    if [ "$got" = "$2" ]; then
        echo "ok   $1"
    else
        echo "FAIL $1 (rc $got, want $2)"
        fail=1
    fi
}
# same NAME WANT ACTUAL
same() {
    if [ "$2" != "$3" ]; then
        echo "FAIL $1 output: $3"
        fail=1
    fi
}

printf '# Page\nThese figures are non-milestone and say nothing about M1, M2 or M3.\n' >"$t/good.md"
printf '# Page\nM1 and M2 and M3 are mentioned.\n\nThis is non-milestone.\n' >"$t/split.md"
printf '# Page\nThese figures are non-milestone and\nsay nothing about M1,\n  M2 or\nM3.\n\nMore.\n' >"$t/wrap.md"
printf '# Page\nThese figures are non-milestone and\nsay nothing about M1\nor M2.\n\nM3 is not mentioned until here.\n' >"$t/para2.md"
printf '# Page\nOutside the Milestones: says nothing about M1, M2 or M3\n' >"$t/case.md"
printf '# Page\nNothing here.\n' >"$t/bad.md"

out=$(sh "$s" "$t/good.md")
got=$?
chk pass 0
same pass "ok $t/good.md" "$out"
out=$(sh "$s" "$t/bad.md")
got=$?
chk fail 1
same fail "missing $t/bad.md: no non-milestone statement" "$out"
sh "$s" "$t/split.md" >/dev/null
got=$?
chk split-paragraphs 1
sh "$s" "$t/wrap.md" >/dev/null
got=$?
chk wrapped-paragraph 0
sh "$s" "$t/para2.md" >/dev/null
got=$?
chk no-statement-in-any-paragraph 1
sh "$s" "$t/case.md" >/dev/null
got=$?
chk case-insensitive-wording 0
sh "$s" "$t/good.md" "$t/bad.md" >/dev/null
got=$?
chk mixed 1
sh "$s" "$t/nonexistent.md" >/dev/null
got=$?
chk missing-file 1

# empty default set: copy the script into a fake repo with no pages
mkdir -p "$t/r/scripts" "$t/r/docs/observed/raw-metrics-x"
cp "$s" "$t/r/scripts/"
out=$(sh "$t/r/scripts/check-non-milestone.sh")
got=$?
chk empty-set 0
same empty-set "ok: no metrics pages" "$out"
# default set: observed page found, raw-log directory ignored
cp "$t/bad.md" "$t/r/docs/observed/x-metrics-2026-01-01.md"
sh "$t/r/scripts/check-non-milestone.sh" >/dev/null
got=$?
chk default-glob-bad 1
cp "$t/good.md" "$t/r/docs/observed/x-metrics-2026-01-01.md"
sh "$t/r/scripts/check-non-milestone.sh" >/dev/null
got=$?
chk default-glob-good 0

if [ "$fail" = 0 ]; then
    echo "all passed"
fi
exit $fail
