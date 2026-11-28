#!/bin/sh
# Self-test for check-metrics-page.sh.
here=$(cd "$(dirname "$0")" && pwd)
base=${TMPDIR:-.}
d=$(mktemp -d "$base/cmp.XXXXXX") || exit 1
trap 'rm -rf "$d"' EXIT
good=$d/x-metrics-2026-01-02.md
bad=$d/y-metrics-2026-01-02.md
mkdir "$d/x-metrics-2026-01-02" "$d/y-metrics-2026-01-02"
cat > "$good" <<'T'
Non-milestone figures; they say nothing about M1, M2 or M3.
Kernel, driver, mode and refresh listed here. Median and spread below.
Bandwidth and power: not available.
T
grep -v -i 'milestone' "$good" > "$bad"
fail=0
sh "$here/check-metrics-page.sh" "$good" >"$d/g.out"; [ $? -eq 0 ] || { echo "good page failed"; fail=1; }
sh "$here/check-metrics-page.sh" "$bad" >"$d/b.out"; [ $? -eq 1 ] || { echo "bad page not rejected"; fail=1; }
grep -q "^FAIL .* non-milestone" "$d/b.out" || { echo "missing non-milestone FAIL"; fail=1; }
sh "$here/check-metrics-page.sh" "$d/nofile.md" >/dev/null; [ $? -eq 1 ] || { echo "bad name accepted"; fail=1; }
[ $fail -eq 0 ] && echo "check-metrics-page self-test OK"
exit $fail
