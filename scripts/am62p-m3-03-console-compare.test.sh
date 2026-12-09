#!/bin/sh
# Self-test for am62p-m3-03-console-compare.py.
# Run: sh scripts/am62p-m3-03-console-compare.test.sh
# Fixtures are written under $TMPDIR. The host reference is also taken from
# scripts/check-am62p-m3-03-c.sh when cargo works here; set
# M3_03_COMPARE_NO_C=1 to skip that.

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-m3-03-console-compare.py
root=$(mktemp -d "${TMPDIR:-.}/m3-03-compare.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
has() { grep -qF -- "$2" "$1" && ok "$3" || bad "$3"; }

gen() { # $1 commits, $2 colour of hold 9, $3 vsyncs, $4 panel
	cat <<EOT
BEGIN hwlayer-manager board test am62p_r5f_m3_03 (scenes 9-12, draft)
SETUP: panel $4, safety stride 384, commits 0 latched 0
SCENE 9 producer-stop-a: status -33 (expected -33), commits $1 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for $3 vsyncs, commits $1 latched $1 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
HOLD 9 producer-stop-a: expect app $2, safety rect left; the magenta half-drawn frame must not appear
SWEEP 10 offset 0 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 100 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SCENE 10 flip-sweep: period 16000 us, offsets 2 x 1, before 1 mid-write 0 dropped 1, busy retries 0, commits $1 latched $1, failed runs 0: ok
HOLD 10 flip-sweep: expect app blue, safety rect right
BURST 11 rep 0: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
SCENE 11 burst: 1 bursts of 3, 0 crossed a frame start: ok
HOLD 11 burst: expect app blue, safety rect right; the other application colour must not stay on
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits $1 latched $1: ok
FLUSH 12 cache-flush: 9216 bytes, start aligned yes, length aligned yes (line 32 bytes), returned 0: ok
SCENE 12 cache-flush: status 0 (expected 0), commits $1 latched $1 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 12 cache-flush: expect app green, safety rect left
RESULT PASS (scenes 9-12, flush errors 0, vsyncs $3)
EOT
}
run() { python3 -I "$tool" "$1" "$2" > "$root/out" 2>&1; echo $? > "$root/rc"; }
rc() { [ "$(cat "$root/rc")" = "$1" ]; }
chk() { # $1 rc, $2 file, $3 text, $4 name
	if rc "$1" && grep -qF -- "$3" "$2"; then ok "$4"; else bad "$4"; fi
}

gen 2 blue 10 96x48 > "$root/host"

run "$root/host" "$root/host"
chk 0 "$root/out" "COMPARE PASS" "identical input passes"
has "$root/out" "SCENE 10: MATCH" "scene 10 matches"
has "$root/out" "HOLD 9 producer-stop-a: MATCH" "hold matches"

gen 57 blue 63 1024x600 > "$root/soft"
run "$root/soft" "$root/host"
chk 0 "$root/out" "DIFF soft (not a failure)" "soft diff is reported and passes"
has "$root/out" "COMPARE PASS" "soft diff: COMPARE PASS"

gen 2 yellow 10 96x48 > "$root/hard"
run "$root/hard" "$root/host"
chk 1 "$root/out" "HOLD 9 producer-stop-a: DIFF colour board=yellow host=blue" "hold colour is hard"
has "$root/out" "COMPARE FAIL" "hard diff: COMPARE FAIL"

sed 's/failed runs 0: ok/failed runs 1: FAIL/' "$root/host" > "$root/verdict"
run "$root/verdict" "$root/host"
chk 1 "$root/out" "failed_runs board=1 host=0" "failed runs is hard"

grep -v '^SCENE 11 \|^BURST 11\|^HOLD 11' "$root/host" > "$root/missing"
run "$root/missing" "$root/host"
chk 1 "$root/out" "SCENE 11: MISSING" "missing scene 11"
has "$root/out" "HOLD 11 burst: MISSING" "missing hold"
grep -v '^HOLD 12' "$root/host" > "$root/nohold"
run "$root/nohold" "$root/host"
chk 1 "$root/out" "HOLD 12 cache-flush: MISSING missing on board" "missing hold names the side"

sed 's/^/[trace] /' "$root/host" > "$root/trace"
run "$root/trace" "$root/host"
chk 0 "$root/out" "COMPARE PASS" "[trace] prefix is dropped"

cat "$root/hard" "$root/host" > "$root/twice"
run "$root/twice" "$root/host"
chk 0 "$root/out" "COMPARE PASS" "last repeat wins"

sed 's/^HOLD 12/SCENE 12 skipped (host): cache-no-flush: the fake panel reads the buffers\nHOLD 12/' "$root/host" > "$root/host12"
sed 's/^HOLD 12 cache-flush.*/&\nHOLD 12 cache-no-flush: expect app white, safety rect left\nFLUSH 12 cache-no-flush: cleaned after the photograph, returned 0/' "$root/host" > "$root/board12"
run "$root/board12" "$root/host12"
chk 0 "$root/out" "skipped on host" "12b skipped on the host is not a failure"

: > "$root/empty"
run "$root/empty" "$root/host"
chk 1 "$root/out" "no M3-03 lines in the board console" "empty console fails"
run "$root/nofile" "$root/host"
rc 2 && ok "unreadable input exits 2" || bad "unreadable input exits 2"

if [ -z "${M3_03_COMPARE_NO_C:-}" ] && command -v cargo >/dev/null 2>&1; then
	sh "$here/check-am62p-m3-03-c.sh" "$root/c" > "$root/ref" 2>/dev/null
	if grep -q '^RESULT PASS' "$root/ref"; then
		run "$root/ref" "$root/ref"
		chk 0 "$root/out" "COMPARE PASS" "check-am62p-m3-03-c.sh output against itself"
	else
		echo "skipped: no host reference from check-am62p-m3-03-c.sh"
	fi
fi

[ "$fail" = 0 ] && echo "all passed"
exit $fail
