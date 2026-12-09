#!/bin/sh
# Test for check-m3-03-report.sh: one passing and several failing fixtures,
# written into $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chkr="$here/check-m3-03-report.sh"
t=$(mktemp -d "${TMPDIR:-/tmp}/m3-03-report-test.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT HUP INT TERM
fails=0
good="$t/m3-03-am62p-report-2026-12-10.md"
cat > "$good" <<'EOT'
# M3-03 board report 2026-12-10

observed 2026-12-10: run through scripts/am62p-r5f-run.sh.
read from source: scenes in m3_03_scenes.c.
inferred: the latch follows the next vsync.

observed 2026-12-10: GO bit stayed set 1.2 ms after a commit.
observed 2026-12-10: commit-to-latch latency 9 ms.
M3_BURST_N = 5, M3_POLL_MS = 20.
__aeabi_memclr4 comes from libc_nano.a(memset.o) per the map file.
host time per run: 41 s.
SCENE 9 producer-stop: PASS
SCENE 10 flip-sweep: PASS
SCENE 11 burst: PASS
SCENE 12 cache: PASS
RESULT PASS
TORIZON UP
EOT
# expect NAME FILE EXPECTED-EXIT [MISSING-CHECK]
expect() {
    out=$(sh "$chkr" "$2" 2>&1); rc=$?
    ok=1
    [ "$rc" = "$3" ] || ok=0
    [ -z "$4" ] || printf '%s\n' "$out" | grep -q "^REPORT $4: MISSING" || ok=0
    if [ "$ok" = 1 ]; then echo "ok $1"; else echo "FAIL $1 (rc $rc)"; printf '%s\n' "$out"; fails=1; fi
}
expect pass "$good" 0
# variant NAME CHECK SED-EXPR [FILENAME]
variant() {
    fx="$t/${4:-m3-03-am62p-report-2026-12-10.md}"
    [ -z "$4" ] && fx="$t/v-$1/m3-03-am62p-report-2026-12-10.md"
    mkdir -p "$(dirname "$fx")"
    sed -e "$3" "$good" > "$fx"
    expect "$1" "$fx" 1 "$2"
}
variant no-scene-11 scene-11 '/^SCENE 11/d'
variant no-result result-line '/^RESULT/d'
variant no-torizon torizon-up '/TORIZON UP/d'
variant no-script r5f-run-script 's#scripts/am62p-r5f-run.sh#the run script#'
variant no-burst m3-params 's/M3_BURST_N = 5/burst count five/'
variant no-gobit go-bit 's/^observed.*GO bit.*$/GO bit: not measured/'
variant no-latency commit-to-latch '/commit-to-latch/d'
variant no-memclr memclr4 '/__aeabi_memclr4/d'
variant no-hosttime host-time '/host time/d'
variant no-heading heading-date '1s/ 2026-12-10//'
variant undated-observed doc-tags '1s/ 2026-12-10//;s/observed 2026-12-10/observed/'
mkdir -p "$t/n"; cp "$good" "$t/n/report.md"
expect bad-name "$t/n/report.md" 1 name-date
# not measured with a reason is accepted
mkdir -p "$t/nm"
sed -e 's/^observed.*GO bit.*$/GO bit: not measured: sampler was not run on this board/' \
    "$good" > "$t/nm/m3-03-am62p-report-2026-12-10.md"
expect not-measured-ok "$t/nm/m3-03-am62p-report-2026-12-10.md" 0
expect usage "$t/missing.md" 2
[ "$fails" = 0 ] && echo "ALL PASS"
exit "$fails"
