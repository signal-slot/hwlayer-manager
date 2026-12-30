#!/bin/sh
# Self-test for compose-latch-metrics.py. All test data is synthetic. The
# field order of the sample lines is compared with the real formatters' sources.
set -u
cd "$(dirname "$0")" || exit 2
D=testdata/compose-latch-metrics/composed.log
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/clm.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
run() { python3 -I compose-latch-metrics.py "$@"; }
has() { if grep -qxF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }
grepq() { if grep -qF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }

# A good log.
run --refresh-us 16667 "$D" >"$tmp/good" || bad "good log exit"
has "$tmp/good" "FRAME n=1 run=1 sub=1 pixels=518400 blend_us=12000 commit_us=12400 commit_minus_blend_us=400 latched_us=16000 periods=1 outcome=latched" "frame 1"
has "$tmp/good" "FRAME n=2 run=1 sub=2 pixels=518400 blend_us=20000 commit_us=20300 commit_minus_blend_us=300 latched_us=33000 periods=2 outcome=latched" "frame 2, two periods"
has "$tmp/good" "STAT metric=blend_us n=5 of=5 median=14000 p95=20000 max=20000" "blend stats"
has "$tmp/good" "STAT metric=commit_us n=3 of=5 median=13500 p95=20300 max=20300" "commit stats"
has "$tmp/good" "STAT metric=commit_minus_blend_us n=3 of=5 median=400 p95=500 max=500" "commit without blend"
has "$tmp/good" "STAT metric=latched_us n=3 of=5 median=16700 p95=33000 max=33000" "latched stats"
has "$tmp/good" "STAT metric=periods n=3 of=5 median=2 p95=2 max=2" "period stats"
grepq "$tmp/good" "never counts toward M1, M2 or M3" "note"

# Frames without composition are counted and excluded.
has "$tmp/good" "COUNT composed=5" "composed"
has "$tmp/good" "COUNT not_composed=1" "not composed counted"
has "$tmp/good" "COUNT compose_failed=1" "failed compose counted"
if grep -q "^FRAME.* sub=4 " "$tmp/good"; then bad "not composed excluded"; else ok "not composed excluded"; fi

# A dropped frame and a timeout.
has "$tmp/good" "COUNT latched=3" "latched"
has "$tmp/good" "COUNT dropped=1" "dropped"
has "$tmp/good" "COUNT timed_out=1" "timed out"
grepq "$tmp/good" "sub=6 pixels=518400 blend_us=15000 commit_us=n/a commit_minus_blend_us=n/a latched_us=n/a periods=n/a outcome=latch_timeout" "timeout frame"

# Missing fields give n/a with a reason.
run "$D" >"$tmp/norefresh" || bad "no --refresh-us exit"
has "$tmp/norefresh" 'NA metric=periods frames=3 reason="no --refresh-us"' "periods without refresh"
grep -v '^CETRACE' "$D" | grep -v '^commit' >"$tmp/rotate.log"
run --refresh-us 16667 "$tmp/rotate.log" >"$tmp/rotate" || bad "rotate-shaped exit"
has "$tmp/rotate" "STAT metric=commit_us n=0 of=5 median=n/a p95=n/a max=n/a" "no commit records"
grepq "$tmp/rotate" 'NA metric=latched_us frames=5 reason="no `commit` record with latency_us' "latched reason"
for c in latched dropped timed_out not_composed; do
	has "$tmp/rotate" "COUNT $c=n/a" "no trace: $c n/a"
	grepq "$tmp/rotate" "NA metric=$c " "no trace: $c reason"
done
grep '^CETRACE' "$D" >"$tmp/trace.log"
run --refresh-us 16667 "$tmp/trace.log" >"$tmp/trace" || bad "trace-only exit"
has "$tmp/trace" "STAT metric=blend_us n=0 of=5 median=n/a p95=n/a max=n/a" "trace blend_dur is not used"
grepq "$tmp/trace" "blend_dur is not a blend time" "blend reason"
has "$tmp/trace" "COUNT latched=3" "trace-only latched"
sed 's/ blend_us=12000/ blend_us=-/; s/ latency_us=33000//' "$D" >"$tmp/dash.log"
run "$tmp/dash.log" >"$tmp/dash" || bad "dash exit"
grepq "$tmp/dash" "the engine did not blend (a retry)" "blend_us=-"
grepq "$tmp/dash" "sub=2 pixels=518400 blend_us=20000 commit_us=20300 commit_minus_blend_us=300 latched_us=n/a" "no latency_us"

# Submission ids restart when the harness reopens the engine.
cat >"$tmp/reopen.log" <<'X'
compose submission=1 destination=0 destination_buffer=1 blended=1 pixels=4 blend_us=10 result=ok
commit step=modeset-before submission=1 validate_us=1 commit_us=20 latency_us=30
compose submission=1 destination=0 destination_buffer=3 blended=1 pixels=4 blend_us=11 result=ok
commit step=modeset-after submission=1 validate_us=1 commit_us=21 latency_us=31
X
run "$tmp/reopen.log" >"$tmp/reopen" || bad "reopen exit"
has "$tmp/reopen" "FRAME n=2 run=2 sub=1 pixels=4 blend_us=11 commit_us=21 commit_minus_blend_us=10 latched_us=31 periods=n/a outcome=latched" "second run"
has "$tmp/reopen" "COUNT latched=2" "all latched without a trace"

# Malformed input: exit 1, a reason on stderr, nothing on stdout.
malformed() {
	run "$tmp/bad.log" >"$tmp/out" 2>"$tmp/err"
	rc=$?
	if [ "$rc" = 1 ] && [ ! -s "$tmp/out" ] && [ -s "$tmp/err" ]; then ok "$1"; else bad "$1 (rc=$rc)"; fi
}
for e in 's/blend_us=12000/blend_us=abc/' 's/submission=2 destination/destination/' \
	's/commit_us=12400/commit_us=100/' 's/^compose submission=3 /compose submission=3 junk /' \
	's/seq=4 /seq=40 /' 's/ev=latched/ev=frob/' 's/ sub=1 dst=0/ dst=0/' \
	's/pixels=518400 blend_dur=0/pixels=1 blend_dur=0/' '/ev=hdr/d' '/ev=compose seq=15/d' \
	'$s/$/ trailing/'; do
	sed "$e" "$D" >"$tmp/bad.log"
	malformed "malformed: $e"
done
: >"$tmp/bad.log"
malformed "empty log"

# Usage errors and an unreadable file: exit 2.
usage() {
	name=$1
	shift
	run "$@" >"$tmp/out" 2>/dev/null
	rc=$?
	if [ "$rc" = 2 ] && [ ! -s "$tmp/out" ]; then ok "$name"; else bad "$name (rc=$rc)"; fi
}
usage "no argument"
usage "two logs" "$D" "$D"
usage "unknown option" --frob "$D"
usage "refresh 0" --refresh-us 0 "$D"
usage "refresh text" --refresh-us x "$D"
usage "refresh without value" "$D" --refresh-us
usage "missing file" "$tmp/none"

# The sample lines against the real formatters. Harness records: the keys, in
# order, of the `.field(` calls in the source. Trace lines: the keys of the
# golden lines in the composition-trace tests (the harness writes no tev/dur).
if python3 -I - "$D" <<'EOF_PY'
import re
import sys

def read(p):
    return open(p, encoding="utf-8").read()

def rust_keys(path, start):
    body = read(path)
    body = body[body.index(start):]
    return re.findall(r'\.field\(\s*"([a-z_]+)"', body[:body.index(".emit()")])

def keys(line):
    return re.findall(r'(?:^| )([a-z][a-z0-9_]*)=', line)

log = read(sys.argv[1]).splitlines()
bad = []
def first(prefix):
    return keys(next(l for l in log if l.startswith(prefix)))

h = "../tools/drm-harness/src/"
for what, got, want in (
    ("compose record", first("compose "),
     rust_keys(h + "precompose.rs", 'Record::new("compose")')),
    ("commit record", first("commit "),
     rust_keys(h + "precompose_rows.rs", 'Record::new("commit")')),
):
    if got != want:
        bad.append("%s: %s != %s" % (what, got, want))
golden = read("../crates/composition-trace/tests/golden_lines.rs")
golden = [keys(l.replace("\\n", "")) for l in
          re.findall(r'"(CETRACE [^\n]*?)\\n"', golden.replace('\\"', "'"))]
for ev in ("compose", "commit", "latched", "dropped", "latch_timeout"):
    line = next(l for l in log if l.startswith("CETRACE v=1 ev=%s " % ev))
    got = keys(line)
    want = [[k for k in g if k not in ("tev", "dur")] for g in golden]
    if got not in want:
        bad.append("trace %s: no golden line with the keys %s" % (ev, got))
for b in bad:
    print(b)
sys.exit(1 if bad else 0)
EOF_PY
then ok "sample lines match the formatters"; else bad "sample lines match the formatters"; fi

exit "$fail"
