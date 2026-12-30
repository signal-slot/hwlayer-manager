#!/bin/sh
# Self-test of scripts/metrics-summary.py on the synthetic fixtures in
# scripts/testdata/metrics-summary/. Set UPDATE=1 to regenerate expected-*.out.
set -u
here=$(cd "$(dirname "$0")" && pwd)
d=$here/testdata/metrics-summary
s=$here/metrics-summary.py
fail=0

check() { # name, then input files
    name=$1
    shift
    got=$(cd "$d" && timeout 20 python3 -I "$s" "$@" 2>&1)
    if [ "${UPDATE:-}" = 1 ]; then
        printf '%s\n' "$got" > "$d/expected-$name.out"
    fi
    if printf '%s\n' "$got" | diff -u "$d/expected-$name.out" - >/dev/null; then
        echo "ok   $name"
    else
        echo "FAIL $name"
        printf '%s\n' "$got" | diff -u "$d/expected-$name.out" - | head -20
        fail=1
    fi
}

check three run1.txt run2.txt run3.txt
check four run1.txt run2.txt run3.txt run4.txt
check missing run1.txt run2.txt missing.txt
check variant run1.txt run2.txt variant.txt
check malformed malformed.txt
check spaced spaced.txt
check empty empty.txt
check nofile nonexistent.txt

# exit codes
for f in malformed.txt empty.txt nonexistent.txt; do
    (cd "$d" && timeout 20 python3 -I "$s" "$f" >/dev/null 2>&1)
    rc=$?
    if [ "$rc" = 2 ]; then echo "ok   exit2 $f"; else echo "FAIL exit $rc for $f"; fail=1; fi
done
(cd "$d" && timeout 20 python3 -I "$s" run1.txt run2.txt run3.txt >/dev/null 2>&1) \
    && echo "ok   exit0" || { echo "FAIL exit0"; fail=1; }

# unedited trace-to-metrics.py output, M-5.plane included
log=$here/testdata/trace-to-metrics/linux-ok.log
run=$(timeout 20 python3 -I "$here/trace-to-metrics.py" "$log" 2>&1)
got=$(printf '%s\n' "$run" | timeout 20 python3 -I "$s" 2>&1)
rc=$?
if printf '%s\n' "$run" | grep -q '^METRIC id=M-5\.plane .* value=layer 0 plane ' \
    && [ "$rc" = 0 ] && printf '%s\n' "$got" \
    | grep -q '^METRIC id=M-5\.plane .* n=1 skipped=non-numeric$'; then
    echo "ok   trace-to-metrics output"
else
    echo "FAIL trace-to-metrics output (exit $rc)"
    printf '%s\n' "$got" | head -20
    fail=1
fi

# still malformed: text before the first key or after another field or a
# quoted value, METRIC without id or value
for line in 'METRIC junk id=M-1 value=1' 'METRIC id=M-1 junk value=1' \
    'METRIC id=M-1 value="a b" junk' 'METRIC value=layer 0 plane 34' \
    'METRIC id=M-5.plane name="plane assignment"'; do
    printf 'RUN date=2026-01-02\n%s\n' "$line" \
        | timeout 20 python3 -I "$s" >/dev/null 2>&1
    rc=$?
    if [ "$rc" = 2 ]; then echo "ok   exit2 $line"; else echo "FAIL exit $rc for $line"; fail=1; fi
done

# stdin
got=$(timeout 20 python3 -I "$s" < "$d/run1.txt" 2>&1)
case $got in
*"runs=1 variant=none"*) echo "ok   stdin" ;;
*) echo "FAIL stdin"; fail=1 ;;
esac

# top_format= keeps runs apart: from the scene, from another format, and from
# the same plane alpha or variant= label without it
got=$(for f in '' top_format=NV12 top_format=YUYV alpha=0xffff \
    'alpha=0xffff top_format=NV12' variant=yuv-top 'variant=yuv-top top_format=NV12'; do
    printf 'RUN date=2026-01-02 %s\nMETRIC id=X value=1\n' "$f"
done | timeout 20 python3 -I "$s" 2>&1 | grep '^SUMMARY')
want=$(for v in none alpha=0xffff alpha=0xffff,top_format=NV12 top_format=NV12 \
    top_format=YUYV yuv-top yuv-top,top_format=NV12; do
    echo "SUMMARY dates=2026-01-02 runs=1 variant=$v"
done)
if [ "$got" = "$want" ]; then echo "ok   top_format groups"; else echo "FAIL top_format groups"; printf '%s\n' "$got"; fail=1; fi

[ "$fail" = 0 ] && echo "metrics-summary.test.sh: all passed"
exit "$fail"
