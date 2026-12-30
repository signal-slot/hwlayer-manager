#!/usr/bin/env bash
# Self-test for trace-to-metrics.py. Fixtures are synthetic.
set -u
cd "$(dirname "$0")"
D=testdata/trace-to-metrics
T="python3 -I trace-to-metrics.py"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/t2m.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT

$T --stage A $D/linux-ok.log >"$tmp/linux.txt" || bad "linux exit"
$T $D/zephyr-wrap.log >"$tmp/zephyr.txt" || bad "zephyr exit"
$T $D/zephyr-no-latch.log >"$tmp/nolatch.txt" || bad "no-latch exit"
$T $D/violation.log >"$tmp/viol.txt" || bad "violation exit"

has() { grep -qF -- "$2" "$1" && ok "$3" || bad "$3"; }
lacks() { grep -qF -- "$2" "$1" && bad "$3" || ok "$3"; }
has "$tmp/linux.txt" "RUN date=2026-01-02 side=linux stage=A tool=trace-to-metrics" "RUN line from log date"
has "$tmp/linux.txt" 'id=M-1.median name="frame interval median" unit=ms value=16.667000' "frame interval (tev)"
has "$tmp/linux.txt" 'id=M-2a.max name="commit-to-latch max" unit=ms value=16.367000' "commit-to-latch max"
has "$tmp/linux.txt" 'id=M-3.dropped name="dropped frames" unit=frames value=1' "dropped"
has "$tmp/linux.txt" 'id=M-3.timeouts name="latch timeouts" unit=events value=1' "latch timeouts"
has "$tmp/linux.txt" 'value=layer 0 plane 31 zpos 0' "plane assignment"
has "$tmp/linux.txt" 'id=M-6.violations name="event order violations" unit=events value=0' "no violations"
has "$tmp/zephyr.txt" 'id=M-1.median name="frame interval median" unit=ms value=16.846000' "cyc32 wrap interval"
has "$tmp/zephyr.txt" 'id=M-2a.median name="commit-to-latch median" unit=ms value=7.875000' "cyc32 wrap latency"
lacks "$tmp/zephyr.txt" "id=M-4" "CPU load never derived"
lacks "$tmp/zephyr.txt" "id=M-2b" "latch-to-light never derived"
has "$tmp/nolatch.txt" "id=M-3.submitted" "no-latch keeps counts"
lacks "$tmp/nolatch.txt" "id=M-1" "no-latch omits M-1"
lacks "$tmp/nolatch.txt" "id=M-2a" "no-latch omits M-2a"
has "$tmp/viol.txt" 'id=M-6.violations name="event order violations" unit=events value=2' "violations counted"
has "$tmp/linux.txt" 'id=M-3.released name="released buffers" unit=events value=0' "no released events: 0"
$T $D/released.log >"$tmp/rel.txt" || bad "released exit"
has "$tmp/rel.txt" 'id=M-3.released name="released buffers" unit=events value=3' "released counted"
has "$tmp/rel.txt" 'id=M-3.latched name="latched frames" unit=frames value=2' "released does not change latched"
sed 's/ev=released/ev=device_lost/' $D/released.log >"$tmp/rel2.log"
$T "$tmp/rel2.log" 2>/dev/null | grep -qF 'M-3.released name="released buffers" unit=events value=0' && ok "other ev not counted" || bad "other ev not counted"

for f in bad-nodate bad-version; do
	$T $D/$f.log >/dev/null 2>&1
	[ $? -eq 2 ] && ok "$f exit 2" || bad "$f exit 2"
done
$T /nonexistent >/dev/null 2>&1
[ $? -eq 2 ] && ok "missing file exit 2" || bad "missing file exit 2"

# --refresh-us: optional M-1.outliers / M-3.late; no flag = unchanged output
$T --refresh-us 16667 $D/refresh-late.log >"$tmp/rf.txt" || bad "refresh exit"
has "$tmp/rf.txt" 'id=M-1.outliers name="frame interval outliers" unit=intervals value=2' "refresh outliers"
has "$tmp/rf.txt" 'id=M-3.late name="late latches" unit=intervals value=1' "refresh late"
$T $D/refresh-late.log >"$tmp/norf.txt" || bad "no-refresh exit"
lacks "$tmp/norf.txt" "id=M-1.outliers" "no flag: no outliers"
lacks "$tmp/norf.txt" "id=M-3.late" "no flag: no late"
grep -vE 'id=(M-1.outliers|M-3.late) ' "$tmp/rf.txt" | cmp -s - "$tmp/norf.txt" && ok "flag only adds lines" || bad "flag only adds lines"
$T --refresh-us 16667 $D/zephyr-no-latch.log >"$tmp/rn.txt" || bad "refresh no-latch exit"
lacks "$tmp/rn.txt" "id=M-1.outliers" "refresh without latches: no outliers"
for v in 0 abc -5; do
	$T --refresh-us $v $D/refresh-late.log >/dev/null 2>&1
	[ $? -eq 2 ] && ok "refresh-us $v exit 2" || bad "refresh-us $v exit 2"
done
python3 -I m2-compare-report.py "$tmp/rf.txt" "$tmp/zephyr.txt" | grep -qF "M-3.late" && ok "report shows M-3.late" || bad "report shows M-3.late"

# variant runs (RUN alpha=): no stdout, stderr note, exit 0; plain RUN line is the scene
$T $D/variant-alpha.log >"$tmp/va.txt" 2>"$tmp/va.err"
[ $? -eq 0 ] && ok "variant exit 0" || bad "variant exit 0"
[ ! -s "$tmp/va.txt" ] && ok "variant: no stdout" || bad "variant: no stdout"
has "$tmp/va.err" "variant run (RUN alpha=0xffff)" "variant: stderr note"
for f in NV12 YUYV; do
	sed "s/ alpha=0xffff\$/ top_format=$f/" $D/variant-alpha.log >"$tmp/yuv.log"
	$T "$tmp/yuv.log" >"$tmp/y.txt" 2>"$tmp/y.err"
	[ $? -eq 0 ] && ok "top_format=$f exit 0" || bad "top_format=$f exit 0"
	[ ! -s "$tmp/y.txt" ] && ok "top_format=$f: no stdout" || bad "top_format=$f: no stdout"
	has "$tmp/y.err" "variant run (RUN top_format=$f)" "top_format=$f: stderr note"
done
$T $D/variant-yuv.log >"$tmp/y.txt" 2>"$tmp/y.err"
[ $? -eq 0 ] && [ ! -s "$tmp/y.txt" ] && ok "alpha and top_format: no stdout, exit 0" || bad "alpha and top_format"
has "$tmp/y.err" "variant run (RUN alpha=0xffff top_format=NV12)" "alpha and top_format: note names both"
$T $D/variant-scene.log >"$tmp/vs.txt" 2>"$tmp/vs.err"
has "$tmp/vs.txt" "id=M-3.submitted" "RUN without alpha is the scene"
[ ! -s "$tmp/vs.err" ] && ok "scene: no stderr" || bad "scene: no stderr"

out=$(python3 -I m2-compare-report.py "$tmp/linux.txt" "$tmp/zephyr.txt") || bad "report exit"
rhas() { printf '%s\n' "$out" | grep -qF -- "$1" && ok "$2" || bad "$2"; }
rhas "(measured on Linux 2026-01-02, Zephyr 2026-01-03)" "report dates"
rhas "| M-1.median frame interval median | 16.667000 ms | 16.846000 ms | +0.179 ms |" "report M-1 diff"
rhas "| M-3.dropped dropped frames | 1 frames | 0 frames | -1 frames |" "report counts"
rhas "| M-5.plane plane assignment (first validate ok) | layer 0 plane 31 zpos 0 | not measured | not measured |" "report not measured"

# hand-computed fixture: latch tev 16.667 / 33.334 ms after t0; commits return at 0.3 / 17.0 ms
$T $D/valid.trace >"$tmp/v.txt" || bad "valid.trace exit"
has "$tmp/v.txt" 'RUN date=2026-11-29 side=linux tool=trace-to-metrics' "valid.trace RUN line"
has "$tmp/v.txt" 'id=M-1.max name="frame interval max" unit=ms value=16.667000' "valid.trace interval max"
has "$tmp/v.txt" 'id=M-2a.median name="commit-to-latch median" unit=ms value=16.350500' "valid.trace latency median"
has "$tmp/v.txt" 'id=M-2a.p95 name="commit-to-latch p95" unit=ms value=16.367000' "valid.trace latency p95"
has "$tmp/v.txt" 'id=M-3.latched name="latched frames" unit=frames value=2' "valid.trace latched"

# malformed CETRACE line (t=abc): exit 2, message on stderr, nothing on stdout
$T $D/bad.trace >"$tmp/b.out" 2>"$tmp/b.err"
[ $? -eq 2 ] && ok "bad.trace exit 2" || bad "bad.trace exit 2"
[ ! -s "$tmp/b.out" ] && ok "bad.trace: no stdout" || bad "bad.trace: no stdout"
has "$tmp/b.err" "trace-to-metrics: line 4: t=abc is not an unsigned integer" "bad.trace message"

# unknown or missing ev=: same message shape as check-trace-log.sh, exit 2
sed 's/ev=released/ev=bogus/' $D/released.log >"$tmp/unk.log"
$T "$tmp/unk.log" >"$tmp/unk.out" 2>"$tmp/unk.err"
[ $? -eq 2 ] && ok "unknown ev exit 2" || bad "unknown ev exit 2"
[ ! -s "$tmp/unk.out" ] && ok "unknown ev: no stdout" || bad "unknown ev: no stdout"
has "$tmp/unk.err" 'trace-to-metrics.py: '"$tmp"'/unk.log:' "unknown ev: message prefix"
has "$tmp/unk.err" 'unknown event "bogus"' "unknown ev: message"
sed 's/ ev=released//' $D/released.log >"$tmp/noev.log"
$T "$tmp/noev.log" >/dev/null 2>"$tmp/noev.err"
[ $? -eq 2 ] && ok "missing ev exit 2" || bad "missing ev exit 2"
has "$tmp/noev.err" 'unknown event ""' "missing ev: message"

# every event type the parser knows (hdr + TraceEvent variants; list kept in
# step with scripts/trace-events.sh EVENTS) passes: exit 0, no stderr
{
	echo "# date: 2026-01-02"
	echo 'CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1000000000 at_unit=same build="synthetic"'
	n=1
	for e in check validate commit compose fill latched released dropped latch_timeout device_lost caps_changed; do
		echo "CETRACE v=1 ev=$e seq=$n t=$((1000000000 + n)) at=0"
		n=$((n + 1))
	done
} >"$tmp/all.log"
$T "$tmp/all.log" >"$tmp/all.out" 2>"$tmp/all.err"
[ $? -eq 0 ] && ok "every known ev: exit 0" || bad "every known ev: exit 0"
[ ! -s "$tmp/all.err" ] && ok "every known ev: no stderr" || bad "every known ev: no stderr"
sed -n 's/^EVENTS="\(.*\)"$/\1/p' trace-events.sh >"$tmp/te.txt"
echo "hdr check validate commit compose fill latched released dropped latch_timeout device_lost caps_changed" | cmp -s - "$tmp/te.txt" \
	&& ok "known ev list matches trace-events.sh" || bad "known ev list matches trace-events.sh"

# usage error: no LOG argument
$T >"$tmp/u.out" 2>"$tmp/u.err"
[ $? -eq 2 ] && ok "usage exit 2" || bad "usage exit 2"
[ ! -s "$tmp/u.out" ] && ok "usage: no stdout" || bad "usage: no stdout"
has "$tmp/u.err" "usage: trace-to-metrics.py" "usage message"
exit $fail
