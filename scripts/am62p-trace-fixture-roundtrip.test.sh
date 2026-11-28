#!/bin/sh
# HOST ONLY. This is not a board result and claims nothing about hardware.
# Round-trips the host-run console fixture (SCENE/RESULT lines) through
# am62p-trace-extract.py using synthetic trace0 dumps built here, and checks
# that the extracted SCENE/RESULT lines equal the reference exactly.
# Run: sh scripts/am62p-trace-fixture-roundtrip.test.sh
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-trace-extract.py
ref=$here/testdata/am62p-console/host-run.txt
command -v python3 >/dev/null 2>&1 || { echo "SKIP: python3 missing"; exit 0; }
[ -f "$tool" ] && [ -f "$ref" ] || { echo "FAIL: tool or reference missing"; exit 2; }
root=$(mktemp -d "${TMPDIR:-.}/am62p-roundtrip.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0

# 1. SCENE/RESULT lines of the reference, without the header line
grep -E '^(SCENE|RESULT) ' "$ref" > "$root/expect"
[ "$(grep -c '^SCENE ' "$root/expect")" -eq 8 ] || { echo "FAIL: reference lacks 8 SCENE lines"; exit 1; }
banner='BEGIN hwlayer-manager board test am62p_r5f'

# the newest run as the board prints it: a pre-banner line, the banner, the lines
{
    echo 'board test: output enable 0'
    echo "$banner"
    cat "$root/expect"
} > "$root/run"
# an older run that never finished past scene 6 and ended in a FAIL
{
    echo "$banner"
    head -n 6 "$root/expect"
    echo 'RESULT FAIL (1 checks failed, vsyncs 47)'
} > "$root/old"
# the tail of an even older run, left after the newest RESULT by a ring wrap
{
    sed -n '7,8p' "$root/expect"
    echo 'RESULT PASS (8 scenes, vsyncs 47)'
} > "$root/oldtail"

# 2. the synthetic trace0 dumps
cp "$root/run" "$root/clean.dump"
{ cat "$root/run"; python3 -I -c 'import sys; sys.stdout.buffer.write(bytes(256))'; } > "$root/nul.dump"
python3 -I -c '
import sys
d = open(sys.argv[1], "rb").read().replace(b"\n", b"\n\0\0\0", 3)
sys.stdout.buffer.write(bytes(64) + d + bytes(64))' "$root/run" > "$root/nul-inside.dump"
cat "$root/old" "$root/run" > "$root/older-run.dump"
{
    echo 'ene 1 safety-only: status 0 (expected 0), commits 1 latched 1'
    cat "$root/run" "$root/oldtail"
} > "$root/wrapped.dump"

# 3. and 4. extract, compare
for c in clean nul nul-inside older-run wrapped; do
    python3 -I "$tool" "$root/$c.dump" > "$root/$c.out" 2> "$root/$c.err"; rc=$?
    if [ $rc -ne 0 ]; then
        echo "FAIL: $c (extractor exit $rc)"; cat "$root/$c.err"; fail=1; continue
    fi
    grep -E '^(SCENE|RESULT) ' "$root/$c.out" > "$root/$c.lines"
    if diff -u "$root/expect" "$root/$c.lines" > "$root/$c.diff"; then
        echo "ok: $c"
    else
        echo "FAIL: $c (output differs from the reference)"; cat "$root/$c.diff"; fail=1
    fi
done
[ $fail -eq 0 ] && echo PASS
exit $fail
