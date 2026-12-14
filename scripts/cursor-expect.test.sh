#!/bin/sh
# Host test for cursor-expect.py: identity, downscaled still, clipping, a
# scaled cursor (src != dst), tolerance and bad input.
# Run: sh scripts/cursor-expect.test.sh

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/cursor-expect.py
root=$(mktemp -d "${TMPDIR:-.}/ce-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
py() { python3 -I "$tool" "$@"; }
# expect NAME 'EXPECT-BOX line' args...
expect() {
    name=$1; want=$2; shift 2
    got=$(py "$@" 2>&1 | grep '^EXPECT-BOX')
    [ "$got" = "$want" ] && ok "$name" || bad "$name: got '$got' want '$want'"
}

S='plane=40,format=AR24,src=64x64,dst=100,50,64x64'
expect identity 'EXPECT-BOX 100 50 164 114 1 1' --layer "$S" --mode 1920x1080 --still 1920x1080
expect downscaled 'EXPECT-BOX 50 25 82 57 0.5 0.5' --layer "$S" --mode 1920x1080 --still 960x540
expect tolerance 'EXPECT-BOX 95 45 169 119 1 1' --layer "$S" --mode 1920x1080 --still 1920x1080 --tolerance 5
expect line 'EXPECT-BOX 100 50 164 114 1 1' --line "LAYER plane=40 format=AR24 src=64x64 dst=100,50,64x64 zpos=2 rotation=0x1 alpha=none kind=cursor" --mode 1920x1080 --still 1920x1080

out=$(py --layer 'plane=40,format=AR24,src=64x64,dst=1900,-10,64x64' --mode 1920x1080 --still 1920x1080)
echo "$out" | grep -q '^EXPECT-BOX 1900 0 1920 54 1 1$' && ok "clipped box" || bad "clipped box: $out"
echo "$out" | grep -q '^CLIPPED' && ok "CLIPPED note" || bad "CLIPPED note"
echo "$out" | grep -q '^SCALED' && bad "no SCALED when src==dst" || ok "no SCALED when src==dst"

out=$(py --layer 'plane=40,format=AR24,src=64x64,dst=10,10,128x128' --mode 1920x1080 --still 1920x1080)
echo "$out" | grep -q '^EXPECT-BOX 10 10 138 138 1 1$' && ok "scaled cursor box" || bad "scaled cursor box: $out"
echo "$out" | grep -q '^SCALED src=64x64 dst=128x128' && ok "SCALED note" || bad "SCALED note"

for args in \
    "--layer plane=40,format=AR24,src=64x64 --mode 1920x1080 --still 1920x1080" \
    "--layer plane=40,format=ZZ,src=64x64,dst=0,0,64x64 --mode 1920x1080 --still 1920x1080" \
    "--layer plane=40,format=AR24,src=64x64,dst=0,0,64x64 --mode 1920x1080 --still 1000x1000" \
    "--layer plane=40,format=AR24,src=64x64,dst=2000,0,64x64 --mode 1920x1080 --still 1920x1080" \
    "--layer plane=40,format=AR24,src=64x64,dst=0,0,64x64 --mode 0x1080 --still 1920x1080" \
    "--layer plane=40,format=AR24,src=64x64,dst=0,0,64x64 --mode 1920x1080" \
    "--bogus 1"; do
    # shellcheck disable=SC2086
    python3 -I "$tool" $args > /dev/null 2>&1
    [ $? -eq 2 ] && ok "bad input exit 2: $args" || bad "bad input: $args"
done

exit $fail
