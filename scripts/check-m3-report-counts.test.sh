#!/bin/sh
# Self-test of check-m3-report-counts.sh on small fixtures built in $TMPDIR.
set -u
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-m3-report-counts.sh
tmp=$(mktemp -d "${TMPDIR:-.}/m3cnt.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
rc=0
bad() {
    echo "FAIL: $*" >&2
    rc=1
}

# mk FILE [SCENE-TO-LEAVE-OUT]: a good report
mk() {
    skip=${2:-0}
    {
        echo '# Report'
        echo
        echo '```'
        i=1
        while [ "$i" -le 8 ]; do
            if [ "$i" != "$skip" ]; then
                case $i in
                6 | 7 | 8) echo "SCENE $i refused-x: status -3 (expected -3), commits 5 latched 5 (+0, expected +0), presented -, released 0 (expected 0): ok" ;;
                *) echo "SCENE $i name$i: status 0 (expected 0), commits $i latched $i (+1, expected +1), presented yes, released 1 (expected 1): ok" ;;
                esac
            fi
            i=$((i + 1))
        done
        echo 'RESULT PASS (8 scenes, vsyncs 123)'
        echo '```'
        echo
        echo '## Commits vs latched (GO bit)'
        echo
        echo '| Scene | Commits | Latched | Releases |'
        echo '|---|---|---|---|'
        echo '| 1 | 2 | 2 | 1 |'
        echo '| 2 | 3 | 2 | 1 |'
        echo '| Total | 5 | 4 | 2 |'
        echo
        echo '## Refused scenes'
        echo
        echo 'Scenes 6, 7 and 8 were refused, as expected.'
    } >"$1"
}
# t NAME FILE EXPECTED-EXIT PATTERN
t() {
    o=$(sh "$chk" "$2" 2>&1)
    e=$?
    [ "$e" = "$3" ] || bad "$1: exit $e, want $3: $o"
    case $o in
    *"$4"*) ;;
    *) bad "$1: no '$4' in: $o" ;;
    esac
}

mk "$tmp/good.md"
t good "$tmp/good.md" 0 "COUNTS scenes PASS"
t good-result "$tmp/good.md" 0 "COUNTS result PASS"
t good-bounds "$tmp/good.md" 0 "COUNTS bounds PASS"
t good-refused "$tmp/good.md" 0 "COUNTS refused PASS"
t good-totals "$tmp/good.md" 0 "COUNTS totals PASS"
t good-vsync "$tmp/good.md" 0 "COUNTS vsyncs 123"

mk "$tmp/miss.md" 4
t missing "$tmp/miss.md" 1 "COUNTS scenes FAIL: missing 4"

grep '^SCENE 2 ' "$tmp/good.md" >"$tmp/l2"
awk -v l="$(cat "$tmp/l2")" '{ print } /^SCENE 2 / { print l }' "$tmp/good.md" >"$tmp/dup.md"
t duplicate "$tmp/dup.md" 1 "duplicate 2"

sed 's/^SCENE 3 name3: status 0 (expected 0), commits 3 latched 3/SCENE 3 name3: status 0 (expected 0), commits 3 latched 4/' "$tmp/good.md" >"$tmp/lat.md"
t latched "$tmp/lat.md" 1 "COUNTS bounds FAIL"

sed 's/^| Total | 5 | 4 | 2 |/| Total | 5 | 5 | 2 |/' "$tmp/good.md" >"$tmp/tot.md"
t total "$tmp/tot.md" 1 "COUNTS totals FAIL"

sed 's/^Scenes 6, 7 and 8/Scenes 6 and 7/' "$tmp/good.md" >"$tmp/ref.md"
t refused-mismatch "$tmp/ref.md" 1 "COUNTS refused FAIL"

sed 's/^RESULT PASS.*/&\nRESULT PASS/' "$tmp/good.md" >"$tmp/two.md"
t two-result "$tmp/two.md" 1 "COUNTS result FAIL"

sh "$chk" "$here/../docs/m3-am62p-report-template.md" >"$tmp/tpl.out" 2>&1
[ $? -le 1 ] || bad "template: crashed"
grep -q '^COUNTS ' "$tmp/tpl.out" || bad "template: no output"
if grep -q 'awk:\|syntax error' "$tmp/tpl.out"; then bad "template: shell error"; fi

[ "$rc" = 0 ] && echo "check-m3-report-counts.test.sh: PASS"
exit $rc
