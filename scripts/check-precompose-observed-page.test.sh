#!/bin/sh
# Self-test for check-precompose-observed-page.sh. Synthetic pages in $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-precompose-observed-page.sh
d=$(mktemp -d "${TMPDIR:-.}/cpop-test.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT HUP INT TERM
fails=0

good() {
    cat <<'EOP'
# Board precompose fill/multi
observed 2026-12-26

Composed frames are non-milestone CPU blends, not hardware composition.
M1, M2 and M3 are not claimed.

| Row | Result |
|---|---|
| A1 | VERDICT pass |
| A2 | VERDICT pass |
| A3 | VERDICT pass |
| A4 | not run |
| A5 | VERDICT pass |
| A6 | VERDICT pass |
| fill | VERDICT pass |
EOP
}
name=board-precompose-fill-multi-2026-12-26.md

run() { # case expected-rc grep-substring file
    out=$(sh "$chk" "$4"); rc=$?
    case $out in *"$3"*) [ "$rc" -eq "$2" ] && { echo "pass $1"; return; } ;; esac
    echo "FAIL $1: rc=$rc out=$out"; fails=$((fails + 1))
}

good >"$d/$name"
run good 0 "CHECK no-secrets ok" "$d/$name"

good >"$d/board-precompose-fill-multi.md"
run nodate 1 "CHECK name-date FAIL" "$d/board-precompose-fill-multi.md"

mkdir "$d/a"; good | grep -v -i 'non-milestone' >"$d/a/$name"
run nostatement 1 "CHECK cpu-blend-statement FAIL" "$d/a/$name"

mkdir "$d/b"; good | grep -v '^observed' >"$d/b/$name"
run notag 1 "CHECK observed-tag FAIL" "$d/b/$name"

mkdir "$d/c"; good | grep -v '^| A3' >"$d/c/$name"
run missingrow 1 "A3(absent)" "$d/c/$name"

mkdir "$d/e"; good | sed 's/^| fill | VERDICT pass/| fill | ran/' >"$d/e/$name"
run noverdict 1 "fill(no VERDICT or not run)" "$d/e/$name"

mkdir "$d/f"; { good; echo "M2 is met on this board."; } >"$d/f/$name"
run m2met 1 "CHECK no-milestone-claim FAIL" "$d/f/$name"

mkdir "$d/g"; { good; echo "Serial console on /dev/ttyUSB0 password: hunter2"; } >"$d/g/$name"
run secrets 1 "CHECK no-secrets FAIL" "$d/g/$name"

sh "$chk" >/dev/null 2>&1; [ $? -eq 2 ] && echo "pass usage" || { echo "FAIL usage"; fails=$((fails + 1)); }

[ "$fails" -eq 0 ] && echo "all passed" || { echo "$fails failed"; exit 1; }
