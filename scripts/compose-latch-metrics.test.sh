#!/bin/sh
# Self-test for compose-latch-metrics.py. The test data is synthetic, except the
# excerpt of a live vkms log (a virtual device: no timing claim). The field
# order of the synthetic lines is compared with the real formatters' sources.
set -u
cd "$(dirname "$0")" || exit 2
D=testdata/compose-latch-metrics/composed.log
N=testdata/compose-latch-metrics/no-precompose.log
M=testdata/compose-latch-metrics/mixed-trace.log
LIVE=../docs/observed/vkms-precompose-frame-2026-12-30/rotate-with-records.log
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/clm.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
run() { python3 -I compose-latch-metrics.py "$@"; }
has() { if grep -qxF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }
grepq() { if grep -qF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }

# --blend-mode fields, added to the synthetic log: NOT BOARD RESULTS.
mode() { sed "/^compose /s/\$/ mode=$1 path=$2/" "$D"; }
mode direct direct | sed '/^compose submission=2 /s/path=direct/path=-/' >"$tmp/mode.log"
run --refresh-us 16667 "$D" >"$tmp/nomode" || bad "no mode exit"
run --refresh-us 16667 "$tmp/mode.log" >"$tmp/mode" || bad "mode exit"
has "$tmp/mode" "MODE mode=direct path=- frames=1" "mode: a frame without blend"
has "$tmp/mode" "MODE mode=direct path=direct frames=4" "mode: the others"
grep -v '^MODE ' "$tmp/mode" >"$tmp/rest"
if cmp -s "$tmp/rest" "$tmp/nomode"; then ok "mode adds only MODE lines"; else bad "mode adds only MODE lines"; fi
if awk '/^STAT /{if (m) exit 1} /^MODE /{m = 1; if (c) exit 1} /^COUNT /{c = 1}' "$tmp/mode"; then ok "MODE after STAT"; else bad "MODE after STAT"; fi
mode shadow-s1 direct+shadow-s1 >"$tmp/both.log"
run "$tmp/both.log" >"$tmp/both" || bad "joined path exit"
has "$tmp/both" "MODE mode=shadow-s1 path=direct+shadow-s1 frames=5" "joined path"
refuses() {
	run "$tmp/x.log" >"$tmp/out" 2>"$tmp/err"
	rc=$?
	if [ "$rc" = 1 ] && [ ! -s "$tmp/out" ] && grep -qF -- "$2" "$tmp/err"; then ok "$1"; else bad "$1 (rc=$rc)"; fi
}
sed '/^compose submission=3 /s/=direct/=in-place/g' "$tmp/mode.log" >"$tmp/x.log"
refuses "two modes" "two blend modes"
sed '/^compose submission=3 /s/ mode=.*//' "$tmp/mode.log" >"$tmp/x.log"
refuses "fields on some records" "only some compose records"
sed '/^compose submission=1 /s/ mode=.*//' "$tmp/mode.log" >"$tmp/x.log"
refuses "fields missing on the first record" "only some compose records"
sed '/^compose /s/ path=[^ ]*//' "$tmp/mode.log" >"$tmp/x.log"
refuses "mode without path" "only one of"
mode fast direct >"$tmp/x.log"
refuses "unknown mode" "mode= is not one of"
mode direct direct+x >"$tmp/x.log"
refuses "unknown path" "is not"

# A good log.
run --refresh-us 16667 "$D" >"$tmp/good" || bad "good log exit"
has "$tmp/good" "FRAME n=1 run=1 sub=1 pixels=518400 blend_us=12000 commit_us=12400 commit_minus_blend_us=400 latched_us=16000 periods=1 commit_to_flip_us=n/a flip_seq_diff=n/a outcome=latched" "frame 1"
has "$tmp/good" "FRAME n=2 run=1 sub=2 pixels=518400 blend_us=20000 commit_us=20300 commit_minus_blend_us=300 latched_us=33000 periods=2 commit_to_flip_us=n/a flip_seq_diff=n/a outcome=latched" "frame 2, two periods"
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
grepq "$tmp/good" "sub=6 pixels=518400 blend_us=15000 commit_us=n/a commit_minus_blend_us=n/a latched_us=n/a periods=n/a commit_to_flip_us=n/a flip_seq_diff=n/a outcome=latch_timeout" "timeout frame"

# An older log has no frame_times record: n/a and a reason for the flip values.
for m in commit_to_flip_us flip_seq_diff; do
	has "$tmp/good" "STAT metric=$m n=0 of=5 median=n/a p95=n/a max=n/a" "old log: $m n/a"
	has "$tmp/good" "NA metric=$m frames=5 reason=\"no \`frame_times\` record for this submission (only \`rotate --frame-records\` prints them)\"" "old log: $m reason"
done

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
has "$tmp/reopen" "FRAME n=2 run=2 sub=1 pixels=4 blend_us=11 commit_us=21 commit_minus_blend_us=10 latched_us=31 periods=n/a commit_to_flip_us=n/a flip_seq_diff=n/a outcome=latched" "second run"
has "$tmp/reopen" "COUNT latched=2" "all latched without a trace"

# `rotate --frame-records`. SYNTHETIC records, every number invented; no
# measurement. The sequence number wraps after submission 2; submission 4 is
# not composed; submission 5 was not latched.
cat >"$tmp/times.log" <<'X'
compose submission=1 destination=0 destination_buffer=1 blended=1 pixels=4 blend_us=9000 result=ok
frame_times step=rotate submission=1 commit_start_ns=1000000000 commit_us=9400 flip_clock=monotonic flip_ns=1016000000 flip_sequence=4294967294 latency_us=16200
compose submission=2 destination=0 destination_buffer=2 blended=1 pixels=4 blend_us=9100 result=ok
frame_times step=rotate submission=2 commit_start_ns=1020000500 commit_us=9500 flip_clock=monotonic flip_ns=1032667000 flip_sequence=4294967295 latency_us=12900
compose submission=3 destination=0 destination_buffer=3 blended=1 pixels=4 blend_us=20000 result=ok
frame_times step=rotate submission=3 commit_start_ns=1036000000 commit_us=20400 flip_clock=monotonic flip_ns=1066000000 flip_sequence=1 latency_us=30100
frame_times step=rotate submission=4 commit_start_ns=1070000000 commit_us=200 flip_clock=monotonic flip_ns=1082667000 flip_sequence=2 latency_us=12700
compose submission=5 destination=0 destination_buffer=2 blended=1 pixels=4 blend_us=9000 result=ok
frame_times step=rotate submission=5 commit_start_ns=1090000000 commit_us=9300 flip_clock=monotonic flip_ns=- flip_sequence=- latency_us=-
X
run --refresh-us 16667 "$tmp/times.log" >"$tmp/times" || bad "frame_times exit"
has "$tmp/times" "FRAME n=1 run=1 sub=1 pixels=4 blend_us=9000 commit_us=9400 commit_minus_blend_us=400 latched_us=16200 periods=1 commit_to_flip_us=16000 flip_seq_diff=n/a outcome=latched" "times: frame 1"
has "$tmp/times" "FRAME n=2 run=1 sub=2 pixels=4 blend_us=9100 commit_us=9500 commit_minus_blend_us=400 latched_us=12900 periods=1 commit_to_flip_us=12666 flip_seq_diff=1 outcome=latched" "times: frame 2, rounded down"
has "$tmp/times" "FRAME n=3 run=1 sub=3 pixels=4 blend_us=20000 commit_us=20400 commit_minus_blend_us=400 latched_us=30100 periods=2 commit_to_flip_us=30000 flip_seq_diff=2 outcome=latched" "times: sequence wraps"
has "$tmp/times" "FRAME n=4 run=1 sub=5 pixels=4 blend_us=9000 commit_us=9300 commit_minus_blend_us=300 latched_us=n/a periods=n/a commit_to_flip_us=n/a flip_seq_diff=n/a outcome=n/a" "times: not latched"
has "$tmp/times" "STAT metric=commit_to_flip_us n=3 of=4 median=16000 p95=30000 max=30000" "times: commit-to-flip stats"
has "$tmp/times" "STAT metric=flip_seq_diff n=2 of=4 median=1.5 p95=2 max=2" "times: sequence stats"
has "$tmp/times" 'NA metric=commit_to_flip_us frames=1 reason="flip_ns=-: no page-flip event of this submission"' "times: no flip reason"
has "$tmp/times" 'NA metric=latched_us frames=1 reason="latency_us=-: the harness saw no latch of this submission"' "times: no latch reason"
has "$tmp/times" 'NA metric=flip_seq_diff frames=1 reason="no flip_sequence of the previous submission in this run"' "times: first frame reason"

# New records without flip times: another clock, or no page-flip data at all.
sed 's/flip_clock=monotonic flip_ns=[0-9][0-9]*/flip_clock=other flip_ns=-/' "$tmp/times.log" >"$tmp/other.log"
run "$tmp/other.log" >"$tmp/other" || bad "other clock exit"
has "$tmp/other" "STAT metric=commit_to_flip_us n=0 of=4 median=n/a p95=n/a max=n/a" "other clock: no commit-to-flip"
grepq "$tmp/other" 'NA metric=commit_to_flip_us frames=3 reason="flip_ns=-, flip_clock=other:' "other clock: reason"
has "$tmp/other" "STAT metric=flip_seq_diff n=2 of=4 median=1.5 p95=2 max=2" "other clock: sequence still used"
sed 's/flip_ns=[0-9][0-9]*/flip_ns=-/; s/flip_sequence=[0-9][0-9]*/flip_sequence=-/' "$tmp/times.log" >"$tmp/noflip.log"
run "$tmp/noflip.log" >"$tmp/noflip" || bad "no flip exit"
has "$tmp/noflip" "STAT metric=commit_us n=4 of=4 median=9450 p95=20400 max=20400" "no flip: commit stats stay"
has "$tmp/noflip" "STAT metric=latched_us n=3 of=4 median=16200 p95=30100 max=30100" "no flip: latched stats stay"
has "$tmp/noflip" 'NA metric=commit_to_flip_us frames=4 reason="flip_ns=-: no page-flip event of this submission"' "no flip: reason"
has "$tmp/noflip" 'NA metric=flip_seq_diff frames=4 reason="flip_sequence=-: no page-flip event of this submission"' "no flip: sequence reason"

# Values that cannot be right are n/a, not a figure.
sed 's/flip_sequence=[0-9][0-9]*/flip_sequence=0/; s/flip_ns=1016000000/flip_ns=999999000/' "$tmp/times.log" >"$tmp/odd.log"
run "$tmp/odd.log" >"$tmp/odd" || bad "odd flip exit"
grepq "$tmp/odd" 'NA metric=flip_seq_diff frames=2 reason="the sequence number did not change' "sequence stuck at 0"
has "$tmp/odd" "STAT metric=flip_seq_diff n=0 of=4 median=n/a p95=n/a max=n/a" "sequence stuck at 0: no figure"
grepq "$tmp/odd" 'NA metric=commit_to_flip_us frames=1 reason="the flip timestamp is before' "flip before the commit start"
sed 's/flip_sequence=4294967295/flip_sequence=4294967290/' "$tmp/times.log" >"$tmp/back.log"
run "$tmp/back.log" >"$tmp/back" || bad "backwards exit"
grepq "$tmp/back" 'NA metric=flip_seq_diff frames=1 reason="the sequence number went backwards"' "sequence backwards"

# A log of a run without --precompose (synthetic): frames, none composed.
run --refresh-us 16667 "$N" >"$tmp/nopre" || bad "no --precompose exit"
if grep -q '^FRAME' "$tmp/nopre"; then bad "no --precompose: no FRAME line"; else ok "no --precompose: no FRAME line"; fi
for m in blend_us commit_us commit_minus_blend_us latched_us periods commit_to_flip_us flip_seq_diff; do
	has "$tmp/nopre" "STAT metric=$m n=0 of=0 median=n/a p95=n/a max=n/a" "no --precompose: $m"
done
for c in composed=0 latched=0 dropped=n/a timed_out=n/a not_composed=n/a compose_failed=0; do
	has "$tmp/nopre" "COUNT $c" "no --precompose: $c"
done
has "$tmp/nopre" 'NA metric=not_composed frames=3 reason="no trace lines: not every commit prints a record (3 `commit` or `frame_times` records without a compose record were excluded)"' "no --precompose: excluded records"
# Without --frame-records, `rotate` then prints no line that names a frame.
grep -v '^frame_times' "$N" >"$tmp/bad.log"
run "$tmp/bad.log" >"$tmp/out" 2>"$tmp/err"
rc=$?
if [ "$rc" = 1 ] && [ ! -s "$tmp/out" ]; then ok "no --precompose, no --frame-records: exit 1"; else bad "no --precompose, no --frame-records (rc=$rc)"; fi
grepq "$tmp/err" "no frame in the log" "no --precompose, no --frame-records: reason"

# `rotate --frame-records` output mixed with --trace lines (synthetic).
run --refresh-us 16667 "$M" >"$tmp/mixed" || bad "mixed trace exit"
has "$tmp/mixed" "FRAME n=1 run=1 sub=1 pixels=4 blend_us=9000 commit_us=9400 commit_minus_blend_us=400 latched_us=16200 periods=1 commit_to_flip_us=16000 flip_seq_diff=n/a outcome=latched" "mixed trace: frame 1"
has "$tmp/mixed" "FRAME n=2 run=1 sub=2 pixels=4 blend_us=9100 commit_us=9500 commit_minus_blend_us=400 latched_us=12900 periods=1 commit_to_flip_us=12667 flip_seq_diff=1 outcome=latched" "mixed trace: frame 2"
has "$tmp/mixed" "FRAME n=3 run=1 sub=3 pixels=4 blend_us=20000 commit_us=20400 commit_minus_blend_us=400 latched_us=30100 periods=2 commit_to_flip_us=30000 flip_seq_diff=2 outcome=latched" "mixed trace: frame 3"
for c in composed=3 latched=3 dropped=0 timed_out=0 not_composed=0 compose_failed=0; do
	has "$tmp/mixed" "COUNT $c" "mixed trace: $c"
done
# The same lines as records followed by the trace file give the same output.
{ grep -v '^CETRACE' "$M"; grep '^CETRACE' "$M"; } >"$tmp/concat.log"
run --refresh-us 16667 "$tmp/concat.log" >"$tmp/concat" || bad "concatenated exit"
if cmp -s "$tmp/mixed" "$tmp/concat"; then ok "mixed and concatenated agree"; else bad "mixed and concatenated agree"; fi

# A frame without a latch and no trace: the reason names both record kinds.
has "$tmp/times" 'NA metric=latched frames=1 reason="no trace lines, and composed frames without latency_us in a `commit` or `frame_times` record"' "times: latched count reason"

# Live vkms log (observed 2026-12-30, a virtual device, no timing claim):
# submissions 26 to 33, unmodified. Expected values worked out by hand from the
# records. 27 and 28 flip before the commit call returns; 27, 28 and 33 are
# not two vertical blanks after the previous flip.
sed -n '/^compose submission=26 /,/^frame_times step=rotate submission=33 /p' "$LIVE" >"$tmp/live.log"
if [ "$(wc -l <"$tmp/live.log")" -eq 16 ]; then ok "live: excerpt is 8 frames"; else bad "live: excerpt is 8 frames"; fi
run --refresh-us 16665 "$tmp/live.log" >"$tmp/live" || bad "live exit"
if [ "$(grep -c '^FRAME ' "$tmp/live")" -eq 8 ]; then ok "live: frame count"; else bad "live: frame count"; fi
has "$tmp/live" "FRAME n=2 run=1 sub=27 pixels=196608 blend_us=7140 commit_us=9000 commit_minus_blend_us=1860 latched_us=9093 periods=1 commit_to_flip_us=8094 flip_seq_diff=1 outcome=latched" "live: flip before the commit returned"
while IFS= read -r line; do
	has "$tmp/live" "$line" "live: ${line%% median=*}"
done <<'X'
STAT metric=blend_us n=8 of=8 median=8800 p95=15711 max=15711
STAT metric=commit_us n=8 of=8 median=10457.5 p95=18835 max=18835
STAT metric=commit_minus_blend_us n=8 of=8 median=1794.5 p95=3124 max=3124
STAT metric=latched_us n=8 of=8 median=21356.5 p95=34870 max=34870
STAT metric=periods n=8 of=8 median=2 p95=3 max=3
STAT metric=commit_to_flip_us n=8 of=8 median=20741.5 p95=33100 max=33100
STAT metric=flip_seq_diff n=7 of=8 median=2 p95=3 max=3
COUNT composed=8
COUNT latched=8
COUNT dropped=n/a
COUNT timed_out=n/a
COUNT not_composed=n/a
COUNT compose_failed=0
X
# The whole log: one composed frame per `compose` record, all latched.
run --refresh-us 16665 "$LIVE" >"$tmp/whole" || bad "whole live log exit"
if [ "$(grep -c '^compose ' "$LIVE")" -eq 60 ]; then ok "live: 60 compose records"; else bad "live: 60 compose records"; fi
for c in composed=60 latched=60 dropped=n/a timed_out=n/a not_composed=n/a compose_failed=0; do
	has "$tmp/whole" "COUNT $c" "whole live log: $c"
done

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
for e in 's/commit_start_ns=1000000000/commit_start_ns=-/' 's/ flip_ns=1016000000//' \
	's/flip_ns=1016000000/flip_ns=x/' 's/flip_clock=monotonic/flip_clock=other/' \
	's/flip_clock=monotonic/flip_clock=tai/' 's/flip_sequence=1 /flip_sequence=4294967296 /'; do
	sed "$e" "$tmp/times.log" >"$tmp/bad.log"
	malformed "malformed frame_times: $e"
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
if python3 -I - "$D" "$tmp/times.log" "$N" "$M" <<'EOF_PY'
import re
import sys

def read(p):
    return open(p, encoding="utf-8").read()

def rust_keys(path, start, end=".emit()"):
    body = read(path)
    body = body[body.index(start):]
    return re.findall(r'\.field\(\s*"([a-z_]+)"', body[:body.index(end)])

def keys(line):
    return re.findall(r'(?:^| )([a-z][a-z0-9_]*)=', line)

log = [line for path in sys.argv[1:] for line in read(path).splitlines()]
bad = []
def first(prefix):
    return keys(next(l for l in log if l.startswith(prefix)))

h = "../tools/drm-harness/src/"
for what, got, want in (
    ("compose record", first("compose "),
     rust_keys(h + "precompose.rs", 'Record::new("compose")')),
    ("commit record", first("commit "),
     rust_keys(h + "precompose_rows.rs", 'Record::new("commit")')),
    ("frame_times record", first("frame_times "),
     rust_keys(h + "scenarios.rs", 'Record::new("frame_times")', "\n    }\n")),
):
    if got != want:
        bad.append("%s: %s != %s" % (what, got, want))
golden = read("../crates/composition-trace/tests/golden_lines.rs")
golden = [keys(l.replace("\\n", "")) for l in
          re.findall(r'"(CETRACE [^\n]*?)\\n"', golden.replace('\\"', "'"))]
want = [[k for k in g if k not in ("tev", "dur")] for g in golden]
# Every record and trace line of every file, not only the first of each kind.
for line in log:
    for prefix, expected in (
        ("compose ", rust_keys(h + "precompose.rs", 'Record::new("compose")')),
        ("frame_times ", rust_keys(h + "scenarios.rs",
                                   'Record::new("frame_times")', "\n    }\n")),
    ):
        if line.startswith(prefix) and keys(line) != expected:
            bad.append("%s!= %s" % (prefix, expected))
    for ev in ("compose", "commit", "latched", "released", "dropped",
               "latch_timeout"):
        if (line.startswith("CETRACE v=1 ev=%s " % ev)
                and keys(line) not in want):
            bad.append("trace %s: no golden line with the keys %s"
                       % (ev, keys(line)))
for b in bad:
    print(b)
sys.exit(1 if bad else 0)
EOF_PY
then ok "sample lines match the formatters"; else bad "sample lines match the formatters"; fi

exit "$fail"
