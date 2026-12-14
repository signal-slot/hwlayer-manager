#!/bin/sh
# Self-test of check-board-regression-page.sh. Run: sh scripts/check-board-regression-page.test.sh
# Fake secrets are assembled at run time so this file holds no address.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-board-regression-page.sh
work=$(mktemp -d "${TMPDIR:-.}/cbrp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0
n=0

ok_cell='PASS observed 2026-11-29'
mkpage() { # file [row-to-skip] [row-with-untagged-picture]
    skip=$2
    bad=$3
    {
        echo '# Board regression, test board'
        echo
        echo 'Tested commit: 07beeffbe1be. Kernel: 6.12.34.'
        echo 'These runs never count toward M1, M2 or M3.'
        echo
        echo '| Row | Log | Picture | Trace |'
        echo '|---|---|---|---|'
        for r in A1 A2 A3 A4 A5 A6; do
            [ "$r" = "$skip" ] && continue
            if [ "$r" = "$bad" ]; then
                echo "| $r | $ok_cell | PASS | $ok_cell |"
            else
                echo "| $r | $ok_cell | $ok_cell | not measured |"
            fi
        done
    } >"$1"
}
newdir() {
    d=$work/$1
    mkdir -p "$d/board-regression"
    : >"$d/board-regression/b1-2026-11-29.baseline"
    page=$d/board-regression-b1-2026-11-29.md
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

newdir good; mkpage "$page"
run "$page"; check "good page" 0 '^ok$'

newdir nobase; mkpage "$page"; rm "$d/board-regression/b1-2026-11-29.baseline"
run "$page"; check "missing baseline" 1 'baseline .* not found'

# every leg not run: no baseline needed, tags/commit/never-count still are
mknr() { # file [never-line-yes|no] [row-with-bare-not-run]
    {
        echo '# Board regression, test board, nothing run'
        echo
        echo 'Tested commit: 07beeffbe1be. Kernel: 6.12.34.'
        [ "$2" = no ] || echo 'These runs never count toward M1, M2 or M3.'
        echo
        echo '| Row | Log | Picture | Trace |'
        echo '|---|---|---|---|'
        for r in A1 A2 A3 A4 A5 A6; do
            if [ "$r" = "$3" ]; then echo "| $r | not run | not run | not run |"
            else echo "| $r | not run (not measured) | not run (not measured) | not run (not measured) |"; fi
        done
    } >"$1"
}
newdir nr; rm "$d/board-regression/b1-2026-11-29.baseline"; mknr "$page"
run "$page"; check "nothing run needs no baseline" 0 '^ok$'
newdir nrnever; rm "$d/board-regression/b1-2026-11-29.baseline"; mknr "$page" no
run "$page"; check "nothing run still needs never-count" 1 'never count'
newdir nrtag; rm "$d/board-regression/b1-2026-11-29.baseline"; mknr "$page" yes A3
run "$page"; check "nothing run still needs tags" 1 'row A3 log cell has no tag'
newdir nrmixed; rm "$d/board-regression/b1-2026-11-29.baseline"; mkpage "$page"
run "$page"; check "ran pages still need baseline" 1 'baseline .* not found'

newdir norow; mkpage "$page" A4
run "$page"; check "missing row" 1 'no table row for A4'

newdir untag; mkpage "$page" "" A3
run "$page"; check "untagged cell" 1 'row A3 picture cell has no tag'

newdir addr; mkpage "$page"
printf 'Board at %s.%s\n' "10.20.30" "40" >>"$page"
run "$page"; check "IPv4 address" 1 'IPv4 address found'

newdir mac; mkpage "$page"
printf 'MAC %s\n' "aa:bb:cc:dd:ee:""ff" >>"$page"
run "$page"; check "MAC address" 1 'MAC address found'

newdir uh; mkpage "$page"
printf 'ssh %s\n' "root""@verdinhost" >>"$page"
run "$page"; check "user@host" 1 'user@host found'

newdir unit; mkpage "$page"
printf '%s\n%s\n' "getty""@tty1 active" "serial-getty""@ttyS0 active" >>"$page"
run "$page"; check "systemd getty unit instance" 0 'ok'

newdir unitlogin; mkpage "$page"
printf 'ssh %s\n' "root""@board" >>"$page"
run "$page"; check "login not exempted" 1 'user@host found'

newdir unitfake; mkpage "$page"
printf 'ssh %s\n' "root""@tty1" >>"$page"
run "$page"; check "login on tty-like host not exempted" 1 'user@host found'

newdir tty; mkpage "$page"
printf 'UART %s\n' "/dev/tty""USB0" >>"$page"
run "$page"; check "tty path" 1 'serial/tty path found'

newdir nocommit; mkpage "$page"; grep -v 'Tested commit' "$page" >"$page.t"; mv "$page.t" "$page"
run "$page"; check "no commit/kernel" 1 'tested commit'

newdir nocount; mkpage "$page"; grep -v 'never count' "$page" >"$page.t"; mv "$page.t" "$page"
run "$page"; check "no never-count" 1 'never count'

newdir badname; mkpage "$d/notes.md"
run "$d/notes.md"; check "bad file name" 1 'file name does not match'

# Dashed, digit-bearing board names: the date is the last ten characters.
newboard() { # board date [baseline-stem]
    d=$work/nb-$1-$2-${3:-main}
    mkdir -p "$d/board-regression"
    : >"$d/board-regression/${3:-$1-$2}.baseline"
    page=$d/board-regression-$1-$2.md
}
for b in nanopc-t6 stm32mp257f-dk armadillo-x2; do
    newboard "$b" 2026-12-05; mkpage "$page"
    run "$page"; check "dashed name $b" 0 '^ok$'
done

newboard nanopc-t6 2026-12-05 nanopc-2026-12-05; mkpage "$page"
run "$page"; check "split baseline nanopc" 1 'baseline .*nanopc-t6-2026-12-05.baseline not found'
newboard nanopc-t6 2026-12-05 t6-2026-12-05; mkpage "$page"
run "$page"; check "split baseline t6" 1 'baseline .*nanopc-t6-2026-12-05.baseline not found'
newboard nanopc-t6 2026-12-05 nanopc-baseline; mkpage "$page"
run "$page"; check "split baseline nanopc-baseline" 1 'baseline .* not found'

d=$work/baddate; mkdir -p "$d/board-regression"
: >"$d/board-regression/nanopc-t6-2026-1-05.baseline"
page=$d/board-regression-nanopc-t6-2026-1-05.md; mkpage "$page"
run "$page"; check "invalid date part" 1 'file name does not match'

run; check "usage: no args" 2 'usage'
run a b; check "usage: two args" 2 'usage'
run "$work/nonexistent.md"; check "usage: unreadable" 2 'cannot read'

if [ "$fails" -eq 0 ]; then
    echo "all $n checks passed"
    exit 0
fi
echo "$fails of $n checks failed"
exit 1
