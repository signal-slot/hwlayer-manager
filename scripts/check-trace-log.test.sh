#!/bin/sh
# Self-test for check-trace-log.sh. Run: sh scripts/check-trace-log.test.sh
# Fixtures are synthetic and live in scripts/testdata/check-trace-log/.
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-trace-log.sh
d=$here/testdata/check-trace-log
fail=0
t() { # name expected-rc expected-stdout-regex args...
    name=$1; erc=$2; re=$3; shift 3
    out=$(sh "$s" "$@" 2>/dev/null); rc=$?
    if [ "$rc" != "$erc" ] || ! printf '%s\n' "$out" | grep -Eq "$re"; then
        echo "FAIL $name: rc=$rc out=$out"; fail=1
    fi
}
t host-ok 0 '^ok$' "$d/host-ok.log"
t board-ok 0 '^ok$' "$d/board-ok.log"
t unmarked 0 '^ok$' "$d/unmarked-warn.log"
t nomark 1 'host-nomark.log:2: .*not a hardware result' "$d/host-nomark.log"
t nodate 1 'nodate.log:1: .*date' "$d/nodate.log"
t conflict 1 'date-conflict.log:3: .*differs' "$d/date-conflict.log"
t version 1 'bad-version.log:2: .*version' "$d/bad-version.log"
t shape 1 'bad-date-shape.log:1: .*date' "$d/bad-date-shape.log"
t empty 1 'empty.log:1: .*CETRACE' "$d/empty.log"
t mixed 1 '^ok$' "$d/host-ok.log" "$d/nodate.log"
for f in "$here"/testdata/trace-to-metrics/*ok*.log; do t "m:$f" 0 '^ok$' "$f"; done
sh "$s" >/dev/null 2>&1; [ $? = 2 ] || { echo "FAIL usage"; fail=1; }
sh "$s" "$d/missing.log" >/dev/null 2>&1; [ $? = 2 ] || { echo "FAIL missing"; fail=1; }
sh "$s" "$d/unmarked-warn.log" 2>&1 >/dev/null | grep -q '^warn' || { echo "FAIL warn"; fail=1; }
# event types (docs/trace-format.md 3.4)
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
hdr='# date: 2026-01-01
# host run, not a hardware result'
mk() { printf '%s\nCETRACE v=1 ev=%s seq=1 t=1 at=1\n' "$hdr" "$1" >"$tmp/$1.log"; }
for e in hdr check validate commit latched released dropped latch_timeout device_lost caps_changed; do
    mk $e; t "ev-$e" 0 '^ok$' "$tmp/$e.log"
done
# compose lines (3.4): fields are checked
C='CETRACE v=1 ev=compose seq=4 t=1 at=1 out=0 sub=1 dst=2'
mc() { printf '%s\n%s\n' "$hdr" "$2" >"$tmp/c-$1.log"; }
mc ok "$C blended=0;3 pixels=2304000 blend_dur=41000"; t compose-ok 0 '^ok$' "$tmp/c-ok.log"
mc none "$C blended=- pixels=0"; t compose-none 0 '^ok$' "$tmp/c-none.log"
mc top "$C blended=1;15 pixels=1"; t compose-15 0 '^ok$' "$tmp/c-top.log"
mc sixteen "$C blended=0;16 pixels=1"; t compose-16 1 'c-sixteen.log:3: .*blended' "$tmp/c-sixteen.log"
mc unsorted "$C blended=4;1 pixels=1"; t compose-unsorted 1 'c-unsorted.log:3: .*ascending' "$tmp/c-unsorted.log"
mc repeat "$C blended=1;1 pixels=1"; t compose-repeat 1 'c-repeat.log:3: .*ascending' "$tmp/c-repeat.log"
mc empty "$C blended= pixels=1"; t compose-emptylist 1 'c-empty.log:3: ' "$tmp/c-empty.log"
mc nopix "$C blended=-"; t compose-nopixels 1 'c-nopix.log:3: .*lacks' "$tmp/c-nopix.log"
mc nodst "CETRACE v=1 ev=compose seq=4 t=1 at=1 out=0 sub=1 blended=- pixels=1"; t compose-nodst 1 'c-nodst.log:3: .*lacks' "$tmp/c-nodst.log"
mc badpix "$C blended=- pixels=x"; t compose-badpixels 1 'c-badpix.log:3: .*pixels' "$tmp/c-badpix.log"
mc lead0 "$C blended=- pixels=01"; t compose-leadzero 1 'c-lead0.log:3: .*pixels' "$tmp/c-lead0.log"
mc dur "$C blended=- pixels=1 dur=5"; t compose-dur 1 'c-dur.log:3: .*unexpected field dur' "$tmp/c-dur.log"
mc tev "$C blended=- pixels=1 tev=5"; t compose-tev 1 'c-tev.log:3: .*unexpected field tev' "$tmp/c-tev.log"
mc dup "$C blended=- pixels=1 pixels=2"; t compose-dup 1 'c-dup.log:3: .*repeats' "$tmp/c-dup.log"
mc bd "$C blended=- pixels=1 blend_dur=-1"; t compose-baddur 1 'c-bd.log:3: .*blend_dur' "$tmp/c-bd.log"
mk frobnicate; t ev-unknown 1 'frobnicate.log:3: .*"frobnicate"' "$tmp/frobnicate.log"
mk latchd; t ev-misspelled 1 'latchd.log:3: .*"latchd"' "$tmp/latchd.log"
printf '%s\nCETRACE v=1 seq=1\n' "$hdr" >"$tmp/noev.log"
t ev-missing 1 'noev.log:3: .*unknown event type ""' "$tmp/noev.log"
printf '%s\r\nCETRACE v=1 ev=commit seq=1\r\n' "$hdr" >"$tmp/crlf.log"
t ev-crlf 0 '^ok$' "$tmp/crlf.log"
# committed samples: with a header they pass, except the deliberate bad ones
for f in "$here"/testdata/trace-samples/*.log; do
    b=$(basename "$f" .log)
    { printf '%s\n' "$hdr"; cat "$f"; } >"$tmp/s-$b.log"
    case $b in
    bad-unknown-event) t "sample-$b" 1 ':[0-9]+: unknown event type "frobnicate"' "$tmp/s-$b.log" ;;
    bad-unknown-version) t "sample-$b" 1 'version' "$tmp/s-$b.log" ;;
    *) t "sample-$b" 0 '^ok$' "$tmp/s-$b.log" ;;
    esac
done
[ $fail = 0 ] && echo "check-trace-log.test.sh: all passed"
exit $fail
