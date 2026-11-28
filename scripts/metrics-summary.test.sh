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

# stdin
got=$(timeout 20 python3 -I "$s" < "$d/run1.txt" 2>&1)
case $got in
*"runs=1 variant=none"*) echo "ok   stdin" ;;
*) echo "FAIL stdin"; fail=1 ;;
esac

[ "$fail" = 0 ] && echo "metrics-summary.test.sh: all passed"
exit "$fail"
