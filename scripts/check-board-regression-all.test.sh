#!/bin/sh
# Self-test of check-board-regression-all.sh (synthetic trees under $TMPDIR).
# Run: sh scripts/check-board-regression-all.test.sh   (needs python3)
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-board-regression-all.sh
work=$(mktemp -d "${TMPDIR:-.}/cbra-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0
n=0
ok_cell='PASS observed 2026-11-29'

mkpage() { # file [row-with-untagged-picture]
    {
        echo '# Board regression, test board'
        echo
        echo 'Tested commit: 07beeffbe1be. Kernel: 6.12.34.'
        echo 'These runs never count toward M1, M2 or M3.'
        echo
        echo '| Row | Log | Picture | Trace |'
        echo '|---|---|---|---|'
        for r in A1 A2 A3 A4 A5 A6; do
            if [ "$r" = "$2" ]; then
                echo "| $r | $ok_cell | PASS | $ok_cell |"
            else
                echo "| $r | $ok_cell | $ok_cell | not measured |"
            fi
        done
    } >"$1"
}
mksummary() { # file [verdict of A1 log]
    {
        echo '# board-regression summary v1'
        echo 'DATE 2026-11-29'
        echo 'COMMIT 07beeff'
        echo 'BOARD nanopc-t6'
        echo 'CAPTURE none'
        echo 'SOURCE board'
        for r in A1 A2 A3 A4 A5 A6; do
            v=PASS
            [ "$r" = A1 ] && v=${2:-PASS}
            echo "ROW $r log=$v picture=NOT-RUN trace=PASS row=NOT-RUN"
        done
    } >"$1"
}
# A dashed, digit-bearing board name checks the file-name split as well.
newtree() {
    t=$work/$1
    mkdir -p "$t/docs/board-regression/nanopc-t6-2026-11-29"
    mkpage "$t/docs/board-regression-nanopc-t6-2026-11-29.md"
    mksummary "$t/docs/board-regression/nanopc-t6-2026-11-29.baseline"
    mksummary "$t/docs/board-regression/nanopc-t6-2026-11-29/summary.txt"
    printf 'restore exit 0\n' >"$t/docs/board-regression/nanopc-t6-2026-11-29/display-restore.txt"
}
run() {
    out=$(sh "$chk" "$@" 2>&1)
    rc=$?
}
check() { # name want-rc want-pattern
    n=$((n + 1))
    if [ "$rc" -ne "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "ok   $1"
    fi
}

newtree good
echo 'method page' >"$t/docs/board-regression.md"
run --root "$t"; check "good tree" 0 '^ok$'

newtree untag
mkpage "$t/docs/board-regression-nanopc-t6-2026-11-29.md" A3
run --root "$t"; check "untagged cell" 1 'fail .*board-regression-nanopc-t6-2026-11-29.md:.*row A3 picture cell has no tag'

newtree differs
mksummary "$t/docs/board-regression/nanopc-t6-2026-11-29/summary.txt" FAIL
run --root "$t"; check "summary differs" 1 'fail docs/board-regression/nanopc-t6-2026-11-29.baseline: summary differs'

newtree restore
printf 'restore-failed\n' >"$t/docs/board-regression/nanopc-t6-2026-11-29/display-restore.txt"
run --root "$t"; check "restore-failed" 1 'fail docs/board-regression/nanopc-t6-2026-11-29/display-restore.txt: contains restore-failed'

newtree nosummary
rm "$t/docs/board-regression/nanopc-t6-2026-11-29/summary.txt"
run --root "$t"; check "missing summary" 1 'no stored'

newtree nopage
rm "$t/docs/board-regression-nanopc-t6-2026-11-29.md"
mkdir -p "$t/docs/board-regression/x-2026-11-30"
run --root "$t"; check "no pages, extra empty dir" 0 '^ok$'

run --root; check "usage: --root without dir" 2 'usage'
run --bogus; check "usage: bad option" 2 'usage'
run --root "$work/none"; check "usage: no such dir" 2 'no directory'

if [ "$fails" -eq 0 ]; then
    echo "all $n checks passed"
    exit 0
fi
echo "$fails of $n checks failed"
exit 1
