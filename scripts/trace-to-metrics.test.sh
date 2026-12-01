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
sed 's/ev=released/ev=check/' $D/released.log >"$tmp/rel2.log"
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
$T $D/variant-scene.log >"$tmp/vs.txt" 2>"$tmp/vs.err"
has "$tmp/vs.txt" "id=M-3.submitted" "RUN without alpha is the scene"
[ ! -s "$tmp/vs.err" ] && ok "scene: no stderr" || bad "scene: no stderr"

out=$(python3 -I m2-compare-report.py "$tmp/linux.txt" "$tmp/zephyr.txt") || bad "report exit"
rhas() { grep -qF -- "$1" <<<"$out" && ok "$2" || bad "$2"; }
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

# usage error: no LOG argument
$T >"$tmp/u.out" 2>"$tmp/u.err"
[ $? -eq 2 ] && ok "usage exit 2" || bad "usage exit 2"
[ ! -s "$tmp/u.out" ] && ok "usage: no stdout" || bad "usage: no stdout"
has "$tmp/u.err" "usage: trace-to-metrics.py" "usage message"

# unknown event type: exit 2, line number and name on stderr, nothing on stdout
sed 's/ev=latched/ev=bogus/' $D/linux-ok.log >"$tmp/unk.log"
$T "$tmp/unk.log" >"$tmp/k.out" 2>"$tmp/k.err"
[ $? -eq 2 ] && ok "unknown event exit 2" || bad "unknown event exit 2"
[ ! -s "$tmp/k.out" ] && ok "unknown event: no stdout" || bad "unknown event: no stdout"
has "$tmp/k.err" "unknown event bogus" "unknown event message"
grep -q 'line [0-9]*: unknown event' "$tmp/k.err" && ok "unknown event line number" || bad "unknown event line number"
# every known event type is accepted
for e in hdr check validate commit latched released dropped latch_timeout device_lost caps_changed; do
    [ $e = hdr ] && ok "known event hdr (the header line itself)" && continue
    { echo "# date: 2026-01-01"
      echo "CETRACE v=1 ev=hdr src=linux clock=ns freq=1000000000"
      echo "CETRACE v=1 ev=$e seq=1 t=1"; } >"$tmp/ev.log"
    $T "$tmp/ev.log" >/dev/null 2>"$tmp/ev.err" && ok "known event $e" || { bad "known event $e"; cat "$tmp/ev.err"; }
done
exit $fail
