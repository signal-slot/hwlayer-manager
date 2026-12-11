#!/bin/sh
# Self-test for check-fence-order.sh. Run: sh scripts/check-fence-order.test.sh
# Fixtures are synthetic, built under a mktemp directory in $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-fence-order.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/fence-order.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
t() { # name expected-rc expected-stdout-regex args...
    name=$1; erc=$2; re=$3; shift 3
    out=$(sh "$s" "$@" 2>/dev/null); rc=$?
    if [ "$rc" != "$erc" ] || ! printf '%s\n' "$out" | grep -Eq "$re"; then
        echo "FAIL $name: rc=$rc out=$out"; fail=1
    fi
}
H='CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=0 at_unit=same'
sig() { printf 'FENCE-SIGNAL scenario=f2 rep=%s submission=%s t_ns=%s\n' "$1" "$2" "$3"; }
lat() { printf 'CETRACE v=1 ev=latched seq=%s t=%s at=%s out=0 sub=%s tev=%s\n' "$1" "$2" "$2" "$3" "$4"; }
rel() { printf 'CETRACE v=1 ev=released seq=%s t=%s at=%s buf=%s sub=%s\n' "$1" "$2" "$2" "$3" "$4"; }

# good: sub 1 first (releases nothing), sub 2 releases sub 1's buffer
{ echo "$H"; sig 1 1 1000; lat 1 1900 1 1800; sig 2 2 3000; lat 2 3900 2 3800; rel 3 3900 7 1; } >"$tmp/good.log"
t good 0 'rep=1 ok' "$tmp/good.log"
t good-total 0 'total=2 violations=0' "$tmp/good.log"
# same data split: LOG and TRACE
grep -v '^CETRACE' "$tmp/good.log" >"$tmp/g-log"; grep '^CETRACE' "$tmp/good.log" >"$tmp/g-trace"
t split 0 'total=2 violations=0' "$tmp/g-log" "$tmp/g-trace"
# latched without tev: presented time falls back to t
{ echo "$H"; sig 1 1 1000; printf 'CETRACE v=1 ev=latched seq=1 t=1500 at=1500 out=0 sub=1\n'; } >"$tmp/notev.log"
t no-tev 0 'total=1 violations=0' "$tmp/notev.log"
# latched before the signal (time), same file
{ echo "$H"; lat 1 900 1 800; sig 1 1 1000; } >"$tmp/early.log"
t early 1 'rep=1 violation .*latched' "$tmp/early.log"
t early-total 1 'total=1 violations=[1-9]' "$tmp/early.log"
# latched record earlier in the log but t late: line order violation
{ echo "$H"; lat 1 2000 1 1900; sig 1 1 1000; } >"$tmp/early2.log"
t early-line 1 'precedes FENCE-SIGNAL' "$tmp/early2.log"
# presented (tev) before signal
{ echo "$H"; sig 1 1 1000; lat 1 1900 1 500; } >"$tmp/tev.log"
t tev-early 1 'presented time 500 before signal' "$tmp/tev.log"
# presented after its latched record
{ echo "$H"; sig 1 1 1000; lat 1 1900 1 2500; } >"$tmp/tev2.log"
t tev-late 1 'presented time 2500 after its latched' "$tmp/tev2.log"
# no latched record
{ echo "$H"; sig 1 1 1000; } >"$tmp/nolat.log"
t no-latched 1 'no latched record' "$tmp/nolat.log"
# two latched records
{ echo "$H"; sig 1 1 1000; lat 1 1900 1 1800; lat 2 2900 1 2800; } >"$tmp/two.log"
t two-latched 1 '2 latched records' "$tmp/two.log"
# release before latched (time), and before presented
{ echo "$H"; sig 1 1 1000; lat 1 1900 1 1800; rel 2 1950 7 1; sig 2 2 3000; lat 3 3900 2 3800; rel 4 3000 7 1; } >"$tmp/rel.log"
t release-early 1 'rep=2 violation .*release of previous submission 1 at t=3000 before presented' "$tmp/rel.log"
# release logged before latched in the same log
{ echo "$H"; sig 1 1 1000; lat 1 1900 1 1800; sig 2 2 3000; rel 3 4000 7 1; lat 4 3900 2 3800; } >"$tmp/rel2.log"
t release-line 1 'logged before latched' "$tmp/rel2.log"
# release of an older submission, device-loss release (sub=-) are ignored
{ echo "$H"; sig 1 1 1000; lat 1 1900 1 1800; rel 2 100 7 -; } >"$tmp/loss.log"
t release-loss 0 'violations=0' "$tmp/loss.log"
# malformed
printf '%s\nFENCE-SIGNAL scenario=f2 rep=1 submission=1\n' "$H" >"$tmp/m1.log"
t malformed-missing 1 'malformed .*m1.log:2' "$tmp/m1.log"
printf '%s\nFENCE-SIGNAL scenario=f2 rep=x submission=1 t_ns=5\n' "$H" >"$tmp/m2.log"
t malformed-uint 1 'malformed .*unsigned' "$tmp/m2.log"
{ echo "$H"; sig 1 1 1000; sig 2 1 2000; } >"$tmp/m3.log"
t malformed-dup 1 'second FENCE-SIGNAL' "$tmp/m3.log"
{ echo "$H"; sig 1 1 1000; printf 'CETRACE v=1 ev=latched seq=1 t=zz out=0 sub=1\n'; } >"$tmp/m4.log"
t malformed-trace 1 'malformed .*numeric t=' "$tmp/m4.log"
printf 'CETRACE v=1 ev=hdr seq=0 clock=cyc32\nFENCE-SIGNAL scenario=f2 rep=1 submission=1 t_ns=5\n' >"$tmp/m5.log"
t clock 1 'need monotonic_ns' "$tmp/m5.log"
printf '%s\n' "$H" >"$tmp/m6.log"
t no-signal 1 'no FENCE-SIGNAL' "$tmp/m6.log"
{ printf '%s\r\n' "$H"; printf 'FENCE-SIGNAL scenario=f2 rep=1 submission=1 t_ns=1000\r\n'; lat 1 1900 1 1800 | sed 's/$/\r/'; } >"$tmp/crlf.log"
t crlf 0 'violations=0' "$tmp/crlf.log"
# usage
sh "$s" >/dev/null 2>&1; [ $? = 2 ] || { echo "FAIL usage"; fail=1; }
sh "$s" a b c >/dev/null 2>&1; [ $? = 2 ] || { echo "FAIL usage3"; fail=1; }
sh "$s" -x >/dev/null 2>&1; [ $? = 2 ] || { echo "FAIL usage-dash"; fail=1; }
sh "$s" "$tmp/nope" >/dev/null 2>&1; [ $? = 2 ] || { echo "FAIL missing"; fail=1; }
sh "$s" "$tmp/good.log" "$tmp/nope" >/dev/null 2>&1; [ $? = 2 ] || { echo "FAIL missing-trace"; fail=1; }
[ $fail = 0 ] && echo "check-fence-order: all tests passed"
exit $fail
