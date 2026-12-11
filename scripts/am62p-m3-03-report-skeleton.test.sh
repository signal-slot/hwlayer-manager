#!/bin/sh
# Test for am62p-m3-03-report-skeleton.py: with every fixture input the draft
# must pass scripts/check-m3-03-report.sh, and with no input it must fail for
# the expected reasons only.  Every fixture and every draft is written into
# $TMPDIR; nothing is written into docs/ and no dated report is left behind.
#
# Run: sh scripts/am62p-m3-03-report-skeleton.test.sh
# Tools: python3 (the generator); SKIP exits 0, as the sibling tests do.
# Exit: 0 every case behaved, 1 a case did not, 2 no work tree.
command -v python3 >/dev/null 2>&1 || { echo "SKIP: python3 missing"; exit 0; }
here=$(cd "$(dirname "$0")" && pwd) || exit 2
top=$(cd "$here/.." && pwd) || exit 2
gen="$here/am62p-m3-03-report-skeleton.py"
chkr="$here/check-m3-03-report.sh"
tags="$here/check-doc-tags.sh"
secrets="$here/check-no-board-secrets.sh"
farmids="$here/check-no-farm-ids.sh"
date=2026-12-09
t=$(mktemp -d "${TMPDIR:-/tmp}/m3-03-skeleton-test.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT HUP INT TERM
fails=0

ok() { echo "ok $1"; }
bad() { echo "FAIL $1"; shift; printf '%s\n' "$@"; fails=1; }

# ---------------------------------------------------------------- fixtures
sha=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef

cat > "$t/console.txt" <<'EOT'
BEGIN hwlayer-manager board test am62p_r5f_m3_03 (scenes 9-12, draft)
SETUP: panel 96x48, safety stride 384, commits 0 latched 0
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes: ok
HOLD 9 producer-stop-a: expect app blue, safety rect left
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0: ok
SWEEP 10 offset 15950 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, mid-write hits 3: ok
BURST 11 rep 0: frames 8, dropped 0: ok
SCENE 11 burst: reps 30, flips 1, dropped 0: ok
SCENE 12 skipped (host): the cache line test needs the host harness
FLUSH 12 cache-flush: flushed 4 lines, errors 0: ok
RESULT PASS (scenes 9-12, 12 skipped on the host, flush errors 0, vsyncs 277)
EOT

cat > "$t/gobit.txt" <<'EOT'
GOSAMPLE STATS samples=240 window=4000us
GOSAMPLE INTERVAL min=15000us median=16000us max=17000us
GOSAMPLE SETUS min=1200us median=1500us max=2000us
GOSAMPLE BOUND: a sampled set time is shorter than the real one by at most one sampling interval
GOSAMPLE COMMITS
GOSAMPLE COMMIT image-b: set at +1200 us, clear at +9200 us, commit-to-latch <= 9200 us
GOSAMPLE COMMITSUMMARY matched=3 min=8800us median=9200us max=9600us (upper bounds, sampling interval 1500us)
EOT

cat > "$t/params.txt" <<'EOT'
-DEXTRA_CFLAGS='-DM3_BURST_N=3u -DM3_BURST_REPS=30u -DM3_POLL_MS=16u -DM3_SWEEP_FINE_STEP_US=20u'
EOT

cat > "$t/map.txt" <<'EOT'
SYMBOL __aeabi_memclr4: libc_nano.a(memset.o) section .text addr 0x00000000
  pulled in by am62p_r5f_m3_03.axf (main)
  DUPLICATE libc.a(memclr.o) section .text addr 0x00000100 (first definition wins)
EOT

cat > "$t/manifest.txt" <<EOT
## Photographs and camera-check
- Scene 9 (hold producer-stop-a): camera-check PASS - [scene9-producer-stop-a.jpg](photos/scene9-producer-stop-a.jpg) sha256 $sha
- Scene 10 (hold flip-sweep): camera-check PASS - [scene10-flip-sweep.jpg](photos/scene10-flip-sweep.jpg) sha256 $sha
- Scene 11 (hold burst-long): camera-check FAIL - [scene11-burst-long.jpg](photos/scene11-burst-long.jpg) sha256 $sha
EOT

cat > "$t/camera-check.txt" <<'EOT'
12 checks
FAIL: region left half is not the expected blue
VERDICT: FAIL
EOT

# One fixture line carries a fake documentation address, so the scrubbing of
# the generator is tested; the marker keeps the line out of the secret scans.
cat > "$t/torizon.txt" <<'EOT'
DATE 2026-12-09T09:00:00Z
OS_ID torizon
OS_NAME Torizon Core
OS_VERSION_ID 6.8.0
OS_PRETTY_NAME Torizon Core 6.8
KERNEL 6.6.138-7.6.1
UPTIME 09:01:02 up 4 min
SYSTEMD running
REMOTEPROC 1000000.r5f name am62p-r5f-m3_03 state online firmware am62p_r5f_m3_03.bin
BOARD 192.0.2.44 secrets-ok
HOSTLINE verdin-test.example.local
SERIALX abc
END
TORIZON UP
EOT

cat > "$t/run.txt" <<'EOT'
before: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=/lib/firmware
stop: foo.service
start: firmware=am62p_r5f_m3_03.elf dir=/var/tmp/fw
running
state-after-run: running
dmesg: remoteproc remoteproc1: host-a.example.com
note: connect to 192.0.2.77 failed
restored: firmware=restored firmware_class.path=restored
after: state=offline firmware=am62p-mcu-r5f0_0-fw firmware_class.path=/lib/firmware
log: /home/user/run.log
state: /home/user/state (restore units)
result: RESULT line seen after 3 trace copies
EOT

# ------------------------------------------------------------------ case 1
full="$t/m3-03-am62p-report-$date.md"
python3 -I "$gen" --date "$date" \
	--console "$t/console.txt" \
	--gobit-stats "$t/gobit.txt" \
	--params-file "$t/params.txt" \
	--map-symbols "$t/map.txt" \
	--photo-manifest "$t/manifest.txt" \
	--camera-check "$t/camera-check.txt" \
	--torizon-check "$t/torizon.txt" --r5f-run "$t/run.txt" \
	--host-time "image B=103" \
	--host-time "repeat=2 min 10 s" \
	>"$full" 2>"$t/full.err"
rc=$?
if [ "$rc" = 0 ]; then ok "all-inputs exit 0"; else bad "all-inputs exit 0" "rc=$rc" "$(cat "$t/full.err")"; fi

out=$(sh "$chkr" "$full" 2>&1); rc=$?
if [ "$rc" = 0 ] && printf '%s\n' "$out" | grep -q '^REPORT PASS'; then
	ok "all-inputs check-m3-03-report PASS"
else
	bad "all-inputs check-m3-03-report PASS" "rc=$rc" "$out"
fi

# The sections the checker does not name are still there, and filled.
for want in 'GO bit set for at most 2000 us' \
	    'commit-to-latch is at most 9600 us over 3 matched commits' \
	    'M3_BURST_N = 3' '__aeabi_memclr4 is supplied by libc_nano.a(memset.o)' \
	    'host time per run: image B, 103 s' 'host time per run: repeat, 2 min 10 s' \
	    'TORIZON UP' 'SCENE 12 cache: not run on the board' \
	    'RESULT PASS (scenes 9-12' 'scripts/am62p-r5f-run.sh'; do
	if grep -q "$want" "$full"; then ok "all-inputs has: $want"
	else bad "all-inputs has: $want" "$(grep -c . "$full") lines"; fi
done

# Lines with an address, host name or serial in an input do not reach the
# report; the drop is noted, not silent.
if grep -q -e '192\.0\.2\.' -e 'example\.' -e 'verdin-test' -e 'SERIALX' -e 'host-a' -e '/home/user' -e '/var/tmp/fw' -e '/lib/firmware' "$full"; then
	bad "all-inputs drops unsafe input lines" "$(grep -n -e '192\.0\.2\.' -e 'example\.' -e 'verdin-test' -e 'SERIALX' -e 'host-a' -e '/home/user' -e '/var/tmp/fw' -e '/lib/firmware' "$full")"
elif grep -q 'was dropped from an input' "$full"; then
	ok "all-inputs drops unsafe input lines"
else
	bad "all-inputs drops unsafe input lines" "no address and no drop note"
fi
for want in 'observed 2026-12-09: BSP' 'observed 2026-12-09: kernel, uname -r: 6.6.138-7.6.1' \
	    'firmware run, restored: firmware=restored' 'firmware run, start: firmware=am62p_r5f_m3_03.elf' \
	    'firmware run, result: RESULT line seen' 'Board, BSP, kernel and firmware'; do
	if grep -q "$want" "$full"; then ok "all-inputs has: $want"
	else bad "all-inputs has: $want" "$(grep -n 'observed' "$full" | head -20)"; fi
done
if grep -q -e 'dmesg' -e 'log: ' "$full"; then
	bad "run summary paths and dmesg stay out" "$(grep -n -e dmesg "$full")"
else ok "run summary paths and dmesg stay out"; fi

# Host name and IP only in the run summary: --r5f-run alone.
python3 -I "$gen" --date "$date" --r5f-run "$t/run.txt" >"$t/runonly.md" 2>/dev/null
if grep -q -e 'example' -e '192\.0' "$t/runonly.md"; then bad "r5f-run alone drops host/IP lines" "$(grep -n -e example -e 192 "$t/runonly.md")"
else ok "r5f-run alone drops host/IP lines"; fi

# ------------------------------------------------------------------ case 2
bare="$t/empty/m3-03-am62p-report-$date.md"
mkdir -p "$t/empty"
python3 -I "$gen" --date "$date" >"$bare" 2>"$t/bare.err"
rc=$?
if [ "$rc" = 0 ]; then ok "no-inputs exit 0"
else bad "no-inputs exit 0" "rc=$rc" "$(cat "$t/bare.err")"; fi

out=$(sh "$chkr" "$bare" 2>&1); rc=$?
got=$(printf '%s\n' "$out" | sed -n 's/^REPORT \(.*\): MISSING$/\1/p' | tr '\n' ' ')
if [ "$rc" = 1 ] && [ "$got" = "torizon-up m3-params host-time " ]; then
	ok "no-inputs fails for the expected reasons only"
else
	bad "no-inputs fails for the expected reasons only" "rc=$rc missing: $got" "$out"
fi

# Every other line the checker wants is still in the draft, as a placeholder.
for want in 'SCENE 9 producer-stop: not measured: the console file was not supplied' \
	    'SCENE 12 cache: not measured' 'RESULT: not measured' \
	    'GO bit: not measured' 'commit-to-latch: not measured' \
	    '__aeabi_memclr4: not measured' 'host time per run: not measured' \
	    'M3_BURST_N: not measured' 'scripts/am62p-r5f-run.sh'; do
	if grep -q "$want" "$bare"; then ok "no-inputs has: $want"
	else bad "no-inputs has: $want" "$(grep -c . "$bare") lines"; fi
done

# The draft with no input must not claim a Torizon verdict at all.
if grep -q 'TORIZON' "$bare"; then
	bad "no-inputs claims no Torizon verdict" "$(grep -n 'TORIZON' "$bare")"
else
	ok "no-inputs claims no Torizon verdict"
fi

# ------------------------------------------------------- both drafts, hygiene
for f in "$full" "$bare" "$t/runonly.md"; do
	name=$(basename "$f")
	if sh "$tags" "$f" >/dev/null 2>&1; then ok "check-doc-tags $name"
	else bad "check-doc-tags $name" "$(sh "$tags" "$f" 2>&1)"; fi
	if sh "$secrets" -- "$f" >/dev/null 2>&1; then ok "check-no-board-secrets $name"
	else bad "check-no-board-secrets $name" "$(sh "$secrets" -- "$f" 2>&1)"; fi
	if sh "$farmids" "$f" >/dev/null 2>&1; then ok "check-no-farm-ids $name"
	else bad "check-no-farm-ids $name" "$(sh "$farmids" "$f" 2>&1)"; fi
done

# ---------------------------------------------------------------- case 3, exit
python3 -I "$gen" --date 2026-13-45 >/dev/null 2>&1
if [ "$?" = 2 ]; then ok "a bad date is a usage error"
else bad "a bad date is a usage error" "rc=$?"; fi

python3 -I "$gen" --date "$date" --console "$t/no-such-file.txt" >/dev/null 2>&1
if [ "$?" = 2 ]; then ok "a missing input file is a usage error"
else bad "a missing input file is a usage error" "rc=$?"; fi

python3 -I "$gen" >/dev/null 2>&1
if [ "$?" = 2 ]; then ok "a missing --date is a usage error"
else bad "a missing --date is a usage error" "rc=$?"; fi

# ------------------------------------------------------------- nothing in docs
left=$(ls "$top"/docs/m3-03-am62p-report-$date.md 2>/dev/null)
if [ -z "$left" ]; then ok "no dated report was written"
else bad "no dated report was written" "$left"; fi

if [ "$fails" = 0 ]; then echo "PASS"; else echo "FAIL"; fi
exit "$fails"