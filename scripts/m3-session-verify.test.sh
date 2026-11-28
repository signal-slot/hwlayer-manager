#!/bin/sh
# Test of m3-session-verify.sh with synthetic session directories.
here=$(cd "$(dirname "$0")" && pwd)
ref=$here/testdata/am62p-console/host-run.txt
t=$(mktemp -d "${TMPDIR:-/tmp}/m3verify-test.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
mk() { # name
    s=$t/$1
    mkdir -p "$s/photos" "$s/verdicts"
    grep -E '^(SCENE|RESULT)' "$ref" | sed 's/^/[trace] /' > "$s/trace.txt"
    i=1
    while [ $i -le 8 ]; do
        printf 'placeholder %s\n' "$i" > "$s/photos/scene$i.jpg"
        echo "VERDICT: PASS" > "$s/verdicts/scene$i.txt"
        i=$((i + 1))
    done
    echo "| fake | board |" > "$s/board-info.md"
    echo "fake=1" > "$s/state-before.txt"
}
expect() { # label status text cmd...
    l=$1; w=$2; x=$3; shift 3
    out=$("$@" 2>&1); st=$?
    if [ "$st" -ne "$w" ] || ! printf '%s\n' "$out" | grep -qF "$x"; then
        echo "FAIL $l: status $st, want $w and '$x'"
        printf '%s\n' "$out"
        fail=1
    fi
}
v() { sh "$here/m3-session-verify.sh" "$@"; }
mk ok
expect complete-ref 0 "PASS console compare" v "$t/ok" "$ref"
expect complete-ref-final 0 "VERIFY PASS" v "$t/ok" "$ref"
expect complete-noref 0 "SKIP console compare" v "$t/ok"
expect noref-pass 0 "PASS session directory complete" v "$t/ok"
mk bad
rm "$t/bad/photos/scene3.jpg"
expect incomplete 1 "FAIL session directory incomplete" v "$t/bad" "$ref"
mk mismatch
sed 's/ok$/FAIL/' "$t/mismatch/trace.txt" > "$t/x" && mv "$t/x" "$t/mismatch/trace.txt"
expect mismatch 1 "FAIL console compare" v "$t/mismatch" "$ref"
expect badref 1 "FAIL console compare: HOST_REF" v "$t/ok" "$t/none"
expect usage 2 usage v
[ $fail -eq 0 ] && echo "m3-session-verify.test: PASS"
exit $fail
