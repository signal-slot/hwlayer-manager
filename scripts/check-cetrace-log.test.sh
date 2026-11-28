#!/bin/sh
# Test for check-cetrace-log.sh with inline fixtures.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-cetrace-log.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/cetrace-check.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

gen() { # gen N -> N commits with their latched events
    awk -v n="$1" 'BEGIN { for (i = 1; i <= n; i++) {
        printf "CETRACE v=1 ev=commit seq=%d t=%d at=%d out=0 result=ok sub=%d\n", 2*i, i*1000, i*1000, i
        printf "CETRACE v=1 ev=latched seq=%d t=%d at=%d out=0 sub=%d tev=%d\n", 2*i+1, i*1000+500, i*1000, i, i*1000+400 } }'
}
res='RESULT frames=300 committed=300 latched=300 dropped=0 timeouts=0'
hdr='CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1 at_unit=same build="x" board="x"'
d='# date: 2026-11-28'

{ echo "$d"; echo "$hdr"; gen 300; echo "$res"; } >"$tmp/good.log"
{ echo "$hdr"; gen 300; echo "$res"; } >"$tmp/nodate.log"
{ echo "$d"; echo "$hdr"; gen 10; echo "$res"; } >"$tmp/few.log"
{ echo "$d"; echo "$hdr"; gen 300; } >"$tmp/nores.log"
{ echo "$d"; echo "$hdr"; gen 300; echo "$res"; echo "$res"; } >"$tmp/tworesult.log"
{ echo "$d"; echo "$hdr"; gen 300; echo 'RESULT frames=300 committed=300 latched=300'; } >"$tmp/partial.log"
{ echo "$d"; echo "$hdr" | sed 's/v=1/v=2/'; gen 300; echo "$res"; } >"$tmp/v2.log"
{ echo "$d"; echo "$hdr"; gen 300; echo "$res"; } | sed 's/$/\r/' >"$tmp/crlf.log"

expect() { # name want-rc pattern [min]
    if [ -n "$4" ]; then out=$(sh "$chk" "$tmp/$1" "$4"); else out=$(sh "$chk" "$tmp/$1"); fi
    rc=$?
    if [ "$rc" -ne "$2" ] || ! printf '%s\n' "$out" | grep -q -- "$3"; then
        echo "not ok $1 (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "ok $1"
    fi
}
expect good.log 0 "^OK .*good.log frames=300$"
expect good.log 1 "only 300 latched" 301
expect good.log 0 "frames=300" 100
expect crlf.log 0 "frames=300"
expect nodate.log 1 "^FAIL .*no \"# date"
expect few.log 1 "only 10 latched"
expect nores.log 1 "no RESULT line"
expect tworesult.log 1 "2 RESULT lines"
expect partial.log 1 "lacks dropped timeouts"
expect v2.log 1 "not with \"CETRACE v=1 \""
expect missing.log 1 "cannot read"

[ "$fails" -eq 0 ] && echo "all passed"
exit "$fails"
