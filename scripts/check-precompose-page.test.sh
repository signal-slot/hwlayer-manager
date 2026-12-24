#!/bin/sh
# Self-test of check-precompose-page.sh. Run: sh scripts/check-precompose-page.test.sh
# Privacy-rule bad cases are built at run time from the good fixture so no file holds an address.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-precompose-page.sh
fx=$here/check-precompose-page-fixtures
name=board-regression-armadillo-x2-precompose-2026-12-30.md
good=$fx/good/$name
work=$(mktemp -d "${TMPDIR:-.}/cpp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0
n=0
run() { out=$(sh "$chk" "$@" 2>&1); rc=$?; }
check() { # name want-rc want-pattern
    n=$((n + 1))
    if [ "$rc" -ne "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "ok   $1"
    fi
}
# gen <case> <sed-script>: edit the good page into $work/<case>/$name
gen() { mkdir -p "$work/$1"; sed "$2" "$good" >"$work/$1/$name"; page=$work/$1/$name; }

run "$good"; check "good page" 0 '^ok$'
run "$fx/bad-title-date/$name"; check "title date differs" 1 'title has no date'
run "$fx/bad-missing-row/$name"; check "missing ROW A4" 1 'ROW A4'
gen dup '/^ROW A2 /p'; run "$page"; check "duplicate ROW A2" 1 'ROW A2.*found 2'
gen malf 's/ trace=PASS row=PASS$/ trace=PASS/;/^ROW A5/!b;'; run "$page"; check "ROW without row=" 1 'ROW A'
gen nonever 's/never counts toward/counts toward/'; run "$page"; check "no never-count sentence" 1 'never counts'
gen nohw 's/is not hardware composition/is fine/'; run "$page"; check "no not-hardware statement" 1 'not hardware composition'
gen nocap 's/, observed 2026-12-30\././'; run "$page"; check "caption without tag" 1 'caption has neither'
gen nm 's/, observed 2026-12-30\./: not measured./'; run "$page"; check "caption not measured ok" 0 '^ok$'
gen nocap2 '/^Table 1/d'; run "$page"; check "no caption" 1 'no blend-time table caption'
gen notab '/^|/d'; run "$page"; check "no table" 1 'no table with a blend'
gen badname 's/x/x/'; mv "$page" "$work/badname/page.md"; run "$work/badname/page.md"; check "bad file name" 1 'file name does not match'
ip=$(printf '%s.%s.%s.%s' 192 168 1 20)
gen ip "s/^A composed/Board at $ip. A composed/"; run "$page"; check "IPv4" 1 'IPv4 address found'
gen loc "s/^A composed/Host x2$(printf .local) up. A composed/"; run "$page"; check "*.local" 1 '\.local found'
gen ts "s/^A composed/Host x2$(printf .ts.net) up. A composed/"; run "$page"; check "*.ts.net" 1 'ts.net found'
gen tty "s#^A composed#Console /dev/$(printf tty)USB0. A composed#"; run "$page"; check "/dev/tty" 1 'tty path found'
run; check "no argument" 2 'usage'
run "$work/none.md"; check "unreadable" 2 'cannot read'

echo "$n checks, $fails failed"
[ "$fails" -eq 0 ]
