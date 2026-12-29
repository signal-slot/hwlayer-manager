#!/bin/sh
# Self-test of m2scene-run-summary.py. The inputs are SYNTHETIC: invented
# numbers written here, not board data.
set -u
here=$(cd "$(dirname "$0")" && pwd)
S=$here/m2scene-run-summary.py
tmp=$(mktemp -d "${TMPDIR:-/tmp}/m2scene-run-summary-test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() {
    echo "FAIL: $1"
    fail=1
}

# mk K VALIDATE_NS COMMIT_NS M1_MEDIAN CPU_UTIME HWM_KIB
# validate: frame 0 (9000 ns), two equal values V and 3V, then an empty frame.
# commit: sub=1 (2 ms), values C and 3C, and one that failed.
mk() {
    cat >"$tmp/d/run-$1.log" <<EOT
# date: 2000-01-01 (synthetic fixture, not a board measurement)
CETRACE v=1 ev=validate layers=2 dur=9000
CETRACE v=1 ev=commit result=ok sub=1 dur=2000000
CETRACE v=1 ev=validate layers=2 dur=$2
CETRACE v=1 ev=commit result=ok sub=2 dur=$3
CETRACE v=1 ev=validate layers=2 dur=$(($2 * 3))
CETRACE v=1 ev=commit result=ok sub=3 dur=$(($3 * 3))
CETRACE v=1 ev=commit result=busy sub=4 dur=999999999
CETRACE v=1 ev=validate layers=0 dur=999999999
RESULT frames=4 committed=4 latched=4 dropped=0 timeouts=0
VERDICT m2scene: DONE (synthetic $1)
EOT
    cat >"$tmp/d/run-$1.metrics.txt" <<EOT
METRIC id=M-1.median name="x" unit=ms value=$4
METRIC id=M-1.max name="x" unit=ms value=20.5
METRIC id=M-1.outliers name="x" unit=intervals value=0
METRIC id=M-3.late name="x" unit=intervals value=0
METRIC id=M-2a.median name="x" unit=ms value=1.25
METRIC id=M-2a.p95 name="x" unit=ms value=1.5
METRIC id=M-2a.max name="x" unit=ms value=1.75
METRIC id=M-5.plane name="x" value=top:plane-1:1
METRIC id=M-6.violations name="x" unit=events value=0
EOT
    cat >"$tmp/d/run-$1.extra.txt" <<EOT
METRIC id=X-1.median name="x" unit=ms value=16.5 variant=none
METRIC id=X-1.p95 name="x" unit=ms value=17 variant=none
METRIC id=X-1.max name="x" unit=ms value=18 variant=none
EOT
    cat >"$tmp/d/run-$1.proc" <<EOT
# adapter: sampled pid=1 comm=m2scene
METRIC name=cpu_utime_ticks unit=ticks value=1 t=1.0
METRIC name=cpu_stime_ticks unit=ticks value=1 t=1.0
METRIC name=cpu_utime_ticks unit=ticks value=$5 t=1.1
METRIC name=cpu_stime_ticks unit=ticks value=2 t=1.1
METRIC name=cpu_total_ms unit=ms value=50 samples=2
METRIC name=rss_max_kib unit=KiB value=4096 samples=2
EOT
    printf 'HWM t=1.0 vmhwm_kib=100\nHWM t=1.1 vmhwm_kib=%s\nHWM t=1.2 vmhwm_kib=200\n' "$6" >"$tmp/d/run-$1.hwm"
}

mkdir "$tmp/d"
mk 1 10000 30000 16.5 4 5000
mk 2 20000 50000 16.75 6 7000
mk 3 12000 40000 16.625 10 6000

cat >"$tmp/want" <<'EOF'
run-1 VERDICT m2scene: DONE (synthetic 1)
  committed=4 latched=4 dropped=0 timeouts=0 M-1.median=16.5 M-1.max=20.5 M-1.outliers=0.0 M-3.late=0.0 M-2a.median=1.25 M-2a.p95=1.5 M-2a.max=1.75 X-1.median=16.5 X-1.p95=17.0 X-1.max=18.0 validate_med_us=20.0 validate_p95_us=30.0 validate_max_us=30.0 commit_med_us=60.0 commit_p95_us=90.0 commit_max_us=90.0 commit0_ms=2.0 cpu_ticks=6 cpu_ms_per_frame=15.0 cpu_total_ms=50 vmhwm_kib=5000 rss_max_kib=4096 M-6.violations=0.0
  utime=4 stime=2
run-2 VERDICT m2scene: DONE (synthetic 2)
  committed=4 latched=4 dropped=0 timeouts=0 M-1.median=16.75 M-1.max=20.5 M-1.outliers=0.0 M-3.late=0.0 M-2a.median=1.25 M-2a.p95=1.5 M-2a.max=1.75 X-1.median=16.5 X-1.p95=17.0 X-1.max=18.0 validate_med_us=40.0 validate_p95_us=60.0 validate_max_us=60.0 commit_med_us=100.0 commit_p95_us=150.0 commit_max_us=150.0 commit0_ms=2.0 cpu_ticks=8 cpu_ms_per_frame=20.0 cpu_total_ms=50 vmhwm_kib=7000 rss_max_kib=4096 M-6.violations=0.0
  utime=6 stime=2
run-3 VERDICT m2scene: DONE (synthetic 3)
  committed=4 latched=4 dropped=0 timeouts=0 M-1.median=16.625 M-1.max=20.5 M-1.outliers=0.0 M-3.late=0.0 M-2a.median=1.25 M-2a.p95=1.5 M-2a.max=1.75 X-1.median=16.5 X-1.p95=17.0 X-1.max=18.0 validate_med_us=24.0 validate_p95_us=36.0 validate_max_us=36.0 commit_med_us=80.0 commit_p95_us=120.0 commit_max_us=120.0 commit0_ms=2.0 cpu_ticks=12 cpu_ms_per_frame=30.0 cpu_total_ms=50 vmhwm_kib=6000 rss_max_kib=4096 M-6.violations=0.0
  utime=10 stime=2
summary over runs 1-3: median (min-max) spread
  committed                          4.000 (4.000-4.000) spread 0.000
  latched                            4.000 (4.000-4.000) spread 0.000
  dropped                            0.000 (0.000-0.000) spread 0.000
  timeouts                           0.000 (0.000-0.000) spread 0.000
  M-1 median ms                      16.625 (16.500-16.750) spread 0.250
  M-1 max ms                         20.500 (20.500-20.500) spread 0.000
  M-1 outliers                       0.000 (0.000-0.000) spread 0.000
  M-3 late                           0.000 (0.000-0.000) spread 0.000
  M-2a median ms                     1.250 (1.250-1.250) spread 0.000
  M-2a p95 ms                        1.500 (1.500-1.500) spread 0.000
  M-2a max ms                        1.750 (1.750-1.750) spread 0.000
  X-1 median ms                      16.500 (16.500-16.500) spread 0.000
  X-1 p95 ms                         17.000 (17.000-17.000) spread 0.000
  X-1 max ms                         18.000 (18.000-18.000) spread 0.000
  validate dur median us             24.000 (20.000-40.000) spread 20.000
  validate dur p95 us                36.000 (30.000-60.000) spread 30.000
  validate dur max us                36.000 (30.000-60.000) spread 30.000
  commit dur median us               80.000 (60.000-100.000) spread 40.000
  commit dur p95 us                  120.000 (90.000-150.000) spread 60.000
  commit dur max us                  120.000 (90.000-150.000) spread 60.000
  frame-0 commit dur ms              2.000 (2.000-2.000) spread 0.000
  CPU ticks utime+stime              8.000 (6.000-12.000) spread 6.000
  CPU ms/frame                       20.000 (15.000-30.000) spread 15.000
  proc-sample cpu_total_ms           50.000 (50.000-50.000) spread 0.000
  peak VmHWM kB                      6000.000 (5000.000-7000.000) spread 2000.000
  proc-sample rss_max_kib (VmRSS)    4096.000 (4096.000-4096.000) spread 0.000
  M-6 violations                     0.000 (0.000-0.000) spread 0.000
EOF

python3 -I "$S" "$tmp/d" >"$tmp/out" 2>"$tmp/err"
rc=$?
[ "$rc" -eq 0 ] && ok "exit 0" || { bad "exit $rc"; cat "$tmp/err"; }
if diff "$tmp/want" "$tmp/out"; then ok "whole output"; else bad "output differs"; fi

# A refused run as m2scene and the other tools leave it: no frame committed,
# one validate, no latch, no CPU sample, an empty .hwm.
refuse() {
    cat >"$tmp/d/run-$1.log" <<EOT
# date: 2000-01-01 (synthetic fixture, not a board measurement)
CETRACE v=1 ev=validate layers=2 dur=9000
RESULT frames=300 committed=0 latched=0 dropped=0 timeouts=0
VERDICT m2scene: FAIL frame 0: plan.no_plane layer=1 reasons=0x41$1
EOT
    echo 'METRIC id=M-6.violations name="x" unit=events value=0' >"$tmp/d/run-$1.metrics.txt"
    echo 'no latched event in the log' >"$tmp/d/run-$1.extra.txt"
    echo '# adapter: sampled pid=1 comm=' >"$tmp/d/run-$1.proc"
    : >"$tmp/d/run-$1.hwm"
}
refused_line() {
    echo "run-$1 RESULT frames=300 committed=0 latched=0 dropped=0 timeouts=0 VERDICT m2scene: FAIL frame 0: plan.no_plane layer=1 reasons=0x41$1"
}
check_refused() { # name
    python3 -I "$S" "$tmp/d" >"$tmp/out" 2>"$tmp/err"
    rc=$?
    [ "$rc" -eq 3 ] && ok "$1: exit 3" || { bad "$1: exit $rc"; cat "$tmp/err"; }
    if diff "$tmp/want" "$tmp/out"; then ok "$1: whole output"; else bad "$1: output differs"; fi
    [ -s "$tmp/err" ] && bad "$1: stderr not empty" || ok "$1: stderr empty"
}

refuse 1
refuse 2
refuse 3
{ refused_line 1; refused_line 2; refused_line 3; echo "no figures: the scene was refused"; } >"$tmp/want"
check_refused "three refused"

mk 1 10000 30000 16.5 4 5000
mk 3 12000 40000 16.625 10 6000
{ refused_line 2; echo "no figures: the scene was refused in 1 of 3 runs; no median over the remaining runs"; } >"$tmp/want"
check_refused "one refused of three"

mk 2 20000 50000 16.75 6 7000
refuse 1
refuse 3
{ refused_line 1; refused_line 3; echo "no figures: the scene was refused in 2 of 3 runs; no median over the remaining runs"; } >"$tmp/want"
check_refused "two refused of three"

# Errors stay errors beside refused runs.
expect_error() { # name pattern
    python3 -I "$S" "$tmp/d" >"$tmp/out" 2>"$tmp/err"
    rc=$?
    [ "$rc" -eq 1 ] && grep -q -e "$2" "$tmp/err" && [ ! -s "$tmp/out" ] && ok "$1" || bad "$1: rc=$rc"
}
rm "$tmp/d/run-1.proc"
expect_error "refused run with a missing file fails" 'run-1\.proc'
refuse 1
: >"$tmp/d/run-2.log"
expect_error "malformed log beside refused runs fails" Traceback
mk 2 20000 50000 16.75 6 7000

# A failure that is not a planner refusal is not reported as one.
refuse 1
refuse 2
refuse 3
sed 's/plan\.no_plane.*/dumb buffer 1: synthetic/' "$tmp/d/run-1.log" >"$tmp/log" && cp "$tmp/log" "$tmp/d/run-1.log"
expect_error "other FAIL at committed=0 fails" Traceback

mk 1 10000 30000 16.5 4 5000
mk 2 20000 50000 16.75 6 7000
mk 3 12000 40000 16.625 10 6000

# A missing input file is not skipped over.
rm "$tmp/d/run-3.hwm"
python3 -I "$S" "$tmp/d" >"$tmp/out" 2>"$tmp/err"
rc=$?
[ "$rc" -ne 0 ] && grep -q 'run-3\.hwm' "$tmp/err" && ok "missing file fails" || bad "missing file rc=$rc"
[ ! -s "$tmp/out" ] && ok "missing file: no figures" || bad "missing file printed figures"

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
