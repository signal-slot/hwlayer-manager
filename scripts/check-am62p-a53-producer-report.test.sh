#!/bin/sh
# Test for check-am62p-a53-producer-report.sh with synthetic reports written
# into the test's own temp dir.
# Usage: sh scripts/check-am62p-a53-producer-report.test.sh
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-am62p-a53-producer-report.sh"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/a53rep.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT
fails=0

good() {
    cat <<'EOT'
# A53 producer run report

This is not a display result and not an M3 pass. The probe touches no display register.

## Kernel config
CONFIG_DEVMEM=y
CONFIG_STRICT_DEVMEM=y
# CONFIG_IO_STRICT_DEVMEM is not set

DEVMEM: allowed (observed 2026-12-14)
MAPPING: device-nGnRnE (inferred)

## Latency
A53 write to R5F read: 12 us (observed 2026-12-14)
R5F event to A53: not measured, expected about 5 us
Pixels intact: 0 mismatches.

TORIZON UP 2026-12-14
EOT
}
# mk NAME SED-EXPRESSION: write good report with the edit applied
mk() { good | sed -e "$2" >"$tmp/$1.md"; }
# want NAME EXPECTED-RC PATTERN
want() {
    out=$(sh "$chk" "$tmp/$1.md" 2>&1); rc=$?
    ok=1
    [ "$rc" = "$2" ] || ok=0
    if [ -z "$3" ]; then
        case $out in "ok "*) ;; *) ok=0 ;; esac
    else printf '%s\n' "$out" | grep -Fq -- ": $3" || ok=0; fi
    if [ $ok = 1 ]; then echo "ok $1"; else echo "FAIL $1 (rc $rc)"; printf '%s\n' "$out"; fails=1; fi
}

mk good 's/^$//'
want good 0 ''
mk no-display 's/ and not an M3 pass//;s/This is not a display result/This is a result/'
want no-display 1 'missing "not a display result"'
mk no-m3 's/ and not an M3 pass//'
want no-m3 1 'missing "not an M3 pass"'
mk no-touch 's/touches no display register/is quiet/'
want no-touch 1 'missing "touches no display register"'
mk no-torizon 's/^TORIZON UP.*//'
want no-torizon 1 'no TORIZON UP line with a date (YYYY-MM-DD)'
mk undated-torizon 's/^TORIZON UP.*/TORIZON UP/'
want undated-torizon 1 'no TORIZON UP line with a date (YYYY-MM-DD)'
mk no-io 's/^# CONFIG_IO_STRICT_DEVMEM is not set//'
want no-io 1 'no value for CONFIG_IO_STRICT_DEVMEM (and no "config.gz absent")'
mk no-strict 's/^CONFIG_STRICT_DEVMEM=y//'
want no-strict 1 'no value for CONFIG_STRICT_DEVMEM (and no "config.gz absent")'
mk absent 's/^CONFIG_.*//;s/^# CONFIG_.*/config.gz absent/'
want absent 0 ''
mk no-devmem 's/^DEVMEM:.*//'
want no-devmem 1 'no DEVMEM verdict line'
mk no-mapping 's/^MAPPING:.*//'
want no-mapping 1 'no MAPPING verdict line'
mk no-latency 's/^## Latency/## Timing/'
want no-latency 1 'no latency section heading'
mk untagged 's/^R5F event to A53:.*/R5F event to A53: 5 us/'
want untagged 1 'line 15: figure with a unit lacks "observed 2026-", "not measured" or "inferred"'
mk untagged-cycles 's/^Pixels intact:.*/Loop took 480 cycles/'
want untagged-cycles 1 'line 16: figure with a unit lacks'
mk has-ip 's/^Pixels intact:.*/Board at 192.0.2.7/'
want has-ip 1 'contains an IPv4 address'
mk has-tty 's/^Pixels intact:.*/Console on \/dev\/ttyUSB3/'
want has-tty 1 'contains a /dev/tty* path'
mk has-host 's/^Pixels intact:.*/ssh root@example.invalid/'
want has-host 1 'contains a hostname-like "@host"'

# No argument scans docs/ next to the script. Run a copy of the script in a
# temp tree so the result does not depend on the real docs/ of the checkout.
mkdir -p "$tmp/tree/scripts" "$tmp/tree/docs"
cp "$chk" "$tmp/tree/scripts/"
sh "$tmp/tree/scripts/check-am62p-a53-producer-report.sh" >/dev/null 2>&1
[ $? = 0 ] && echo "ok no-argument" || { echo "FAIL no-argument"; fails=1; }
good >"$tmp/tree/docs/am62p-r5f-a53-producer-run-report-2026-12-14.md"
sh "$tmp/tree/scripts/check-am62p-a53-producer-report.sh" >/dev/null 2>&1
[ $? = 0 ] && echo "ok no-argument-good" || { echo "FAIL no-argument-good"; fails=1; }
sed 's/not an M3 pass/x/' "$tmp/tree/docs/am62p-r5f-a53-producer-run-report-2026-12-14.md" >"$tmp/tree/docs/am62p-r5f-a53-producer-run-report-2026-12-15.md"
sh "$tmp/tree/scripts/check-am62p-a53-producer-report.sh" >/dev/null 2>&1
[ $? = 1 ] && echo "ok no-argument-bad" || { echo "FAIL no-argument-bad"; fails=1; }
sh "$chk" -h >/dev/null 2>&1; [ $? = 2 ] && echo "ok usage-flag" || { echo "FAIL usage-flag"; fails=1; }
sh "$chk" /nonexistent.md >/dev/null 2>&1; [ $? = 1 ] && echo "ok unreadable" || { echo "FAIL unreadable"; fails=1; }
exit $fails
