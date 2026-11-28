#!/bin/sh
# Self-test of check-timing-claims.sh; fixtures are written under $TMPDIR.
set -u
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-timing-claims.sh
tmp=$(mktemp -d "${TMPDIR:-.}/tclt.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
rc=0
bad() { echo "FAIL: $*" >&2; rc=1; }

# t NAME EXPECTED-EXIT OPTION ; fixture on stdin (OPTION may be "-" for none)
t() {
    cat >"$tmp/$1.md"
    if [ "$3" = "-" ]; then
        out=$(sh "$chk" "$tmp/$1.md" 2>&1)
    else
        out=$(sh "$chk" "$3" "$tmp/$1.md" 2>&1)
    fi
    got=$?
    [ "$got" -eq "$2" ] || bad "$1: exit $got, want $2: $out"
}

t dated_line 0 - <<'F'
The frame took 16 ms (2026-11-01).
F
t dated_heading 0 - <<'F'
## Run 2026-11-02

The frame took 16 ms.
F
t dated_row 0 - <<'F'
## Table

| what | value | date |
|------|-------|------|
| vsync | 60 Hz | 2026-11-03 |
F
t m_notmeasured 0 - <<'F'
Latency is 5 ms, not measured.
F
t m_source 0 - <<'F'
Clock is 148 MHz (read from source).
F
t m_inferred 0 - <<'F'
About 3 vsyncs, inferred.
F
t m_observed 0 - <<'F'
We saw 60fps, observed (2026-11-04).
F
t undated 1 - <<'F'
## Notes

The frame took 16 ms.
F
t heading_after 1 - <<'F'
## Run 2026-11-02

## Other

It ran at 30 fps.
F
t fenced 0 - <<'F'
## Log

```
tick 12 ms
```
F
t fenced_incl 1 --include-code <<'F'
## Log

```
tick 12 ms
```
F
t ignored 0 - <<'F'
## Scenes

There are 8 scenes on RK3588 at 1080p with 3 planes and 10 bytes.
F

out=$(sh "$chk" "$tmp/undated.md" 2>&1)
case $out in
*"FAIL $tmp/undated.md:3:"*) ;;
*) bad "undated: no FAIL file:line: $out" ;;
esac
case $out in
*PASS*) bad "undated: PASS printed" ;;
esac
out=$(sh "$chk" "$tmp/dated_line.md" 2>&1)
[ "$out" = PASS ] || bad "clean output is not PASS: $out"

sh "$chk" "$tmp/nope.md" >/dev/null 2>&1
[ $? -eq 2 ] || bad "missing file must exit 2"
sh "$chk" >/dev/null 2>&1
[ $? -eq 2 ] || bad "no args must exit 2"
sh "$chk" --bogus "$tmp/dated_line.md" >/dev/null 2>&1
[ $? -eq 2 ] || bad "bad option must exit 2"

[ $rc -eq 0 ] && echo "check-timing-claims.test: PASS"
exit $rc
