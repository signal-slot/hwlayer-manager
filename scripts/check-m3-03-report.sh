#!/bin/sh
# Check the dated M3-03 board report. Usage: scripts/check-m3-03-report.sh FILE
# Prints "REPORT <check>: ok|MISSING" per check, then "REPORT PASS|FAIL".
# Exit 0 on PASS, 1 on FAIL, 2 on usage errors. POSIX sh. See
# check-m3-03-report-README.md.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
[ $# -eq 1 ] && [ -f "$1" ] || { echo "usage: $0 FILE" >&2; exit 2; }
f=$1
fail=0
chk() { # name, status of the test just run
    if [ "$2" = 0 ]; then s=ok; else s=MISSING; fail=1; fi
    printf 'REPORT %s: %s\n' "$1" "$s"
}
g() { grep -Eq -- "$1" "$f"; }

d='[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
# value_or_reason NAME REGEX: some line matching REGEX also holds either a
# number or "not measured" followed by a reason (text after ':' ',' ';' '-').
value_or_reason() {
    grep -Ei -- "$2" "$f" |
        grep -Eiq '[0-9]+(\.[0-9]+)? *(ns|us|µs|ms|s|cycles?|%)([^a-z]|$)|not measured *[:,;(—–-] *[^ ]{3,}'
    chk "$1" $?
}

basename "$f" | grep -Eq "^m3-03-am62p-report-$d\\.md\$"
chk name-date $?
grep -Eq "^#+ .*$d" "$f"
chk heading-date $?
for n in 9 10 11 12; do
    g "^SCENE $n( |:)"
    chk "scene-$n" $?
done
g '^RESULT'
chk result-line $?
g 'scripts/am62p-r5f-run\.sh'
chk r5f-run-script $?
g 'TORIZON UP'
chk torizon-up $?
value_or_reason go-bit 'GO[ -]?bit'
value_or_reason commit-to-latch 'commit[ -]to[ -]latch'
g 'M3_BURST_N[^0-9A-Za-z_]{0,12}[0-9]+'
chk m3-params $?
grep -Ei '__aeabi_memclr4' "$f" |
    grep -Eiq '[A-Za-z0-9_.+-]+\.(o|obj|a)([^A-Za-z0-9]|$)|not measured *[:,;(—–-] *[^ ]{3,}'
chk memclr4 $?
grep -Ei 'host time' "$f" | grep -Eq '[0-9]+(\.[0-9]+)? *(s|sec|seconds|min|ms)([^a-z]|$)'
chk host-time $?
grep -Eiq '(^|[^a-z])observed([^a-z]|$)' "$f" &&
    grep -Eiq 'read from source' "$f" && grep -Eiq 'inferred' "$f"
chk tags-present $?
sh "$here/check-doc-tags.sh" "$f" >/dev/null 2>&1
chk doc-tags $?

if [ "$fail" = 0 ]; then echo "REPORT PASS"; exit 0; fi
echo "REPORT FAIL"
exit 1
