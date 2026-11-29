#!/bin/sh
# Self-test of proc-sample.sh on a fake PROC_ROOT plus one live case.
# Every invocation is under timeout; no unbounded loops.
set -u
here=$(cd "$(dirname "$0")" && pwd)
S=$here/proc-sample.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/proc-sample-test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() {
    echo "FAIL: $1"
    fail=1
}
has() { # name file pattern
    if grep -qE -e "$3" "$2"; then ok "$1"; else bad "$1 (missing: $3)"; fi
}

fake=$tmp/fake
mkdir -p "$fake/42"
printf '1000.50 2000.00\n' >"$fake/uptime"
# comm contains spaces and a ')'; utime=150 stime=50.
printf '42 (my prog (x)) S 1 42 42 0 -1 4194304 100 0 0 0 150 50 0 0 20 0 1 0 5 1000 200 18446744073709551615\n' >"$fake/42/stat"
printf 'Name:\tmy prog\nVmRSS:\t    4096 kB\n' >"$fake/42/status"

out=$tmp/out
timeout 20 sh "$S" -p 42 -r "$fake" -i 0 -n 3 -l fake >"$out" 2>"$tmp/err"
rc=$?
[ "$rc" -eq 0 ] && ok "fake exit 0" || bad "fake exit $rc"
has "date line" "$out" '^# date: [0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z$'
has "RUN line" "$out" '^RUN label=fake pid=42 interval_s=0 clk_tck=[0-9]+'
has "utime" "$out" '^METRIC name=cpu_utime_ticks unit=ticks value=150 t=1000.50$'
has "stime" "$out" '^METRIC name=cpu_stime_ticks unit=ticks value=50 t=1000.50$'
has "rss" "$out" '^METRIC name=rss_kib unit=KiB value=4096 t=1000.50$'
n=$(grep -c '^METRIC name=rss_kib' "$out")
[ "$n" -eq 3 ] && ok "3 samples" || bad "samples=$n"
has "cpu_total zero" "$out" '^METRIC name=cpu_total_ms unit=ms value=0 samples=3$'
has "rss_max" "$out" '^METRIC name=rss_max_kib unit=KiB value=4096 samples=3$'

# Summary arithmetic: utime grows by 100 ticks while sampling.
(
    sleep 0.3
    printf '42 (my prog (x)) S 1 42 42 0 -1 4194304 100 0 0 0 250 50 0 0 20 0 1 0 5 1000 200 1\n' >"$fake/42/stat"
    printf 'Name:\tmy prog\nVmRSS:\t    9000 kB\n' >"$fake/42/status"
) &
timeout 20 sh "$S" -p 42 -r "$fake" -i 0.2 -n 4 >"$out" 2>/dev/null
wait
hz=$(getconf CLK_TCK 2>/dev/null)
case $hz in *[!0-9]* | '') hz=100 ;; esac
exp=$((100 * 1000 / hz))
has "cpu_total delta" "$out" "^METRIC name=cpu_total_ms unit=ms value=$exp samples=4$"
has "rss_max grows" "$out" '^METRIC name=rss_max_kib unit=KiB value=9000 samples=4$'

# PID vanishes: stat removed during the run -> loop stops early, exit 0.
mkdir -p "$tmp/gone/7"
cp "$fake/uptime" "$tmp/gone/uptime"
cp "$fake/42/stat" "$tmp/gone/7/stat"
cp "$fake/42/status" "$tmp/gone/7/status"
(
    sleep 0.3
    rm -f "$tmp/gone/7/stat"
) &
timeout 20 sh "$S" -p 7 -r "$tmp/gone" -i 0.2 -n 50 >"$out" 2>/dev/null
rc=$?
wait
[ "$rc" -eq 0 ] && ok "vanish exit 0" || bad "vanish exit $rc"
n=$(grep -c '^METRIC name=rss_kib' "$out")
if [ "$n" -ge 1 ] && [ "$n" -lt 50 ]; then ok "vanish stops early ($n)"; else bad "vanish samples=$n"; fi
has "vanish summary" "$out" '^METRIC name=cpu_total_ms '

# Missing PID -> exit 2 with a message.
timeout 20 sh "$S" -p 999 -r "$fake" -n 2 >/dev/null 2>"$tmp/err"
rc=$?
[ "$rc" -eq 2 ] && ok "missing pid exit 2" || bad "missing pid exit $rc"
[ -s "$tmp/err" ] && ok "missing pid message" || bad "no message"
timeout 20 sh "$S" -n 2 >/dev/null 2>&1
[ $? -eq 2 ] && ok "no -p exit 2" || bad "no -p exit"

# Live case against a real short process.
sleep 1 &
lp=$!
timeout 20 sh "$S" -p "$lp" -i 0.5 -n 2 -l live >"$out" 2>/dev/null
rc=$?
wait "$lp" 2>/dev/null
[ "$rc" -eq 0 ] && ok "live exit 0" || bad "live exit $rc"
has "live RUN" "$out" "^RUN label=live pid=$lp "
n=$(grep -c '^METRIC name=cpu_utime_ticks' "$out")
[ "$n" -eq 2 ] && ok "live 2 samples" || bad "live samples=$n"
has "live rss" "$out" '^METRIC name=rss_kib unit=KiB value=[0-9]+ t='
has "live summary" "$out" '^METRIC name=rss_max_kib '

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
