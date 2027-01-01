#!/bin/sh
# Self-test for rt1170-blend-page.py.
# Run: sh scripts/rt1170-blend-page.test.sh
# SYNTHETIC: every console log below is made up (invented numbers, written in
# the app's format) and says so in its first line. None is a board run and no
# figure in them is a measurement. Addresses and device paths are put together
# at run time, so that none is in this file.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/rt1170-blend-page.py
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-page-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# CR LF line ends as on a console.
printf '%s\r\n' \
    'SYNTHETIC console log: invented numbers, not a board run' \
    '*** Booting Zephyr OS build v4.5.0 ***' \
    'BENCH-INFO app=rt1170_blend_bench board=mimxrt1170_evk@B/mimxrt1176/cm7 output=1920x1080 iterations=20' \
    'CLOCK m7_root_hz=1000000000 sys_clock_hw_cycles_per_sec=999000000 SystemCoreClock=528000000 (unused)' \
    'CLOCK ns_from=m7_root hz=1000000000' \
    'CACHE dcache=on icache=on ccr=0x00070200 (board default, not changed by the app)' \
    'DWT lsr=0x00000000 unlocked=0 ctrl=0x40000001 count_check_cycles=4012 read_overhead_cycles=1' \
    'PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=1920x1080 format=XR24 iterations=20' \
    'CASE-MEM case=64x64-opaque-blend dst=SDRAM src=SDRAM map=none dst_surface=1920x1080 at=928,508' \
    'CASE-CHECK case=64x64-opaque-blend ok opaque copy first=0xffff0000 last_row=0xffff0000' \
    'CASE-CYCLES case=64x64-opaque-blend covered=4096 min=8192 median=10240 max=12288' \
    'BENCH case=64x64-opaque-blend dst=64x64 src=64x64 covered=4096 path=blend ns_min=8192 ns_median=10240 ns_max=12288' \
    'CASE-MEM case=64x64-premul25-blend.ocram dst=OCRAM src=OCRAM map=OCRAM dst_surface=64x64 at=0,0' \
    'CASE-CHECK case=64x64-premul25-blend.ocram ok top quarter blended' \
    'CASE-CYCLES case=64x64-premul25-blend.ocram covered=1024 min=2048 median=3072 max=4096' \
    'BENCH case=64x64-premul25-blend.ocram dst=64x64 src=64x64 covered=1024 path=blend ns_min=2048 ns_median=3072 ns_max=4096' \
    'BENCH-END cases=2' \
    'BENCH-DONE status=ok errors=0' \
    > "$work/good.log"

run() { python3 -I "$tool" "$@" > "$work/out" 2> "$work/err"; rc=$?; }
page() { run --date 2027-01-05 --revision B --commit 0123abc "$1"; }
has() { grep -F -q -- "$1" "$work/out" && ok "$2" || bad "$2: missing: $1"; }
# expect RC NAME: exit code, and for a refusal nothing on stdout.
expect() {
    [ "$rc" -eq "$1" ] && ok "$2: exit $1" || bad "$2: exit $rc, not $1: $(cat "$work/err")"
    [ "$1" -eq 0 ] && return
    [ -s "$work/out" ] && bad "$2: printed on stdout" || ok "$2: nothing on stdout"
}
why() { grep -F -q -- "$1" "$work/err" && ok "$2" || bad "$2: stderr lacks '$1': $(cat "$work/err")"; }

page "$work/good.log"
expect 0 "complete log"
has '# RT1170 blend-bench run, 2027-01-05' "title with the given date"
has 'PRECOMPOSE-BENCH v1' "PRECOMPOSE-BENCH v1"
has '| core clock used for ns | 1000000000 Hz, from m7_root |' "core clock"
has '| 64x64-opaque-blend | 64x64 | SDRAM | SDRAM | none |' "memory of case 1"
has '| 64x64-premul25-blend.ocram | 64x64 | OCRAM | OCRAM | OCRAM |' "memory of case 2"
has '| 64x64-opaque-blend | 64x64 | 64x64 | 4096 | blend | 10240 | 8192-12288 | 2.50 |' "summary row"
has 'precompose-bench v1, observed 2027-01-05, soc' "caption has the date only"
has 'never counts toward M1 to M3' "M1 to M3 statement"
has 'does not choose the M3-06 third target' "M3-06 statement"
has 'TO FILL: panel' "panel left to fill"
has 'TO FILL: what the camera saw' "camera left to fill"
has 'SYNTHETIC console log' "raw log"
grep -q 'T00:00:00' "$work/out" && bad "invented time of day" || ok "no invented time of day"
sh "$here/check-no-board-secrets.sh" -- "$work/out" >/dev/null 2>&1 &&
    ok "page passes the secrets check" || bad "page fails the secrets check"

grep -a -v -e '^BENCH-END' -e '^BENCH-DONE' "$work/good.log" > "$work/cut.log"
page "$work/cut.log"
expect 1 "cut-off log"
why 'extract.sh refused the log' "cut-off log: names extract.sh"
why 'BENCH-DONE' "cut-off log: gives its reason"

sed 's/status=ok errors=0/status=fail errors=1/' "$work/good.log" > "$work/failed.log"
page "$work/failed.log"
expect 1 "failed log"
why 'extract.sh refused the log' "failed log: gives the reason"

# Passes extract.sh and the summary; only the report refuses it.
grep -a -v '^CASE-MEM case=64x64-opaque' "$work/good.log" > "$work/nomem.log"
page "$work/nomem.log"
expect 1 "log without a CASE-MEM line"
why 'rt1170-blend-bench-report.py refused the log' "names the report tool"
why 'no CASE-MEM line' "gives its reason"

run --revision B --commit 0123abc "$work/good.log"
expect 2 "missing --date"
why '--date' "missing --date: named"

run --date 2027-02-30 --revision B --commit 0123abc "$work/good.log"
expect 2 "impossible date"

run --date 2027-01-05 --revision A --commit 0123abc "$work/good.log"
expect 1 "revision against the log"

page "$work/absent.log"
expect 2 "unreadable log"

# planted NAME TEXT SECRET: the good log with TEXT as line 3.
planted() {
    { sed -n '1,2p' "$work/good.log"; printf '%s\r\n' "$2"; sed -n '3,$p' "$work/good.log"; } \
        > "$work/planted.log"
    page "$work/planted.log"
    expect 1 "planted $1"
    why 'on line 3' "planted $1: line number"
    grep -F -q -- "$3" "$work/err" && bad "planted $1: text on stderr" ||
        ok "planted $1: text not shown"
}
dot=.
addr=10${dot}20${dot}30${dot}40
planted address "net: $addr up" "$addr"
planted "address with an opt-out" "net: $addr secrets-ok" "$addr"
dev=/dev
node=$dev/ttyACM0
planted "device path" "console on $node" "$node"
byid=$dev/serial/by-id/usb-synthetic
planted "by-id path" "console on $byid" "$byid"
number=1234
number=${number}5678
planted "serial number" "probe serial=$number" "$number"
sep=:
six=fd00${sep}${sep}1
planted "IPv6 address" "net: $six up" "$six"

[ $fail -eq 0 ] && echo "rt1170-blend-page: all tests passed"
exit $fail
