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
sh "$chk" --bogus >/dev/null 2>&1
[ $? -eq 2 ] || bad "bad option alone must exit 2"

# default set: copy of the script in a temporary tree, docs/fences under it
tree=$tmp/tree
mkdir -p "$tree/scripts" "$tree/docs/fences"
cp "$chk" "$tree/scripts/"
printf 'The frame took 16 ms (2026-11-01).\n' >"$tree/docs/fences/out-fence-x-2026-11-01.md"
printf 'The frame took 16 ms.\n' >"$tree/docs/fences/notdated.md"
for opt in "" --include-code; do
    out=$(cd "$tree" && sh scripts/check-timing-claims.sh $opt 2>&1)
    [ $? -eq 0 ] && [ "$out" = PASS ] || bad "default pass ($opt): $out"
done
printf 'It ran at 30 fps.\n' >"$tree/docs/fences/release-producer-y-2026-11-02.md"
out=$(cd "$tree" && sh scripts/check-timing-claims.sh 2>&1)
[ $? -eq 1 ] || bad "default fail must exit 1: $out"
case $out in
*"release-producer-y-2026-11-02.md:1:"*) ;;
*) bad "default fail names no page: $out" ;;
esac
rm -f "$tree"/docs/fences/*
out=$(cd "$tree" && sh scripts/check-timing-claims.sh 2>&1)
[ $? -eq 0 ] || bad "default with no pages must exit 0: $out"
rm -rf "$tree/docs"
out=$(cd "$tree" && sh scripts/check-timing-claims.sh 2>&1)
[ $? -eq 0 ] || bad "default with no docs dir must exit 0: $out"
sh "$chk" --bogus "$tmp/dated_line.md" >/dev/null 2>&1
[ $? -eq 2 ] || bad "bad option must exit 2"

[ $rc -eq 0 ] && echo "check-timing-claims.test: PASS"
exit $rc
