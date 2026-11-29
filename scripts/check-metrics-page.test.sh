#!/bin/sh
# Self-test for check-metrics-page.sh.
here=$(cd "$(dirname "$0")" && pwd)
base=${TMPDIR:-.}
d=$(mktemp -d "$base/cmp.XXXXXX") || exit 1
trap 'rm -rf "$d"' EXIT
good=$d/x-metrics-2026-01-02.md
bad=$d/y-metrics-2026-01-02.md
notag=$d/t-metrics-2026-01-02.md
nodate=$d/u-metrics-2026-01-02.md
non=$d/v-metrics-2026-01-02.md
notable=$d/w-metrics-2026-01-02.md
mkdir "$d/x-metrics-2026-01-02" "$d/y-metrics-2026-01-02" "$d/t-metrics-2026-01-02" \
  "$d/u-metrics-2026-01-02" "$d/v-metrics-2026-01-02" "$d/w-metrics-2026-01-02"
cat > "$good" <<'T'
Non-milestone figures; they say nothing about M1, M2 or M3.
Kernel, driver, mode and refresh listed here. Median and spread below.
Bandwidth and power: not available.
N was chosen as 3 runs: enough to show the spread, short enough for one session.

| Item | Value | Tag |
| --- | --- | --- |
| Kernel | 6.1 | observed 2026-01-02 |
| Refresh period | 16667 us | inferred 2026-01-02 |
| Latency to light | not measured | not measured 2026-01-02 |

Run table without a Tag column is not a figure table.

| Run | Frames |
| --- | ---: |
| 1 | 300 |
T
grep -v -i 'milestone' "$good" > "$bad"
grep -v 'Refresh period' "$good" | sed 's/Kernel | 6.1 | observed 2026-01-02/Kernel | 6.1 | 2026-01-02/' > "$notag"
sed 's/| observed 2026-01-02 |/| observed |/' "$good" > "$nodate"
grep -v '^N was chosen' "$good" > "$non"
grep -v '^|' "$good" > "$notable"
fail=0
sh "$here/check-metrics-page.sh" "$good" >"$d/g.out"; [ $? -eq 0 ] || { echo "good page failed"; cat "$d/g.out"; fail=1; }
grep -q "^PASS .* tag-date (i)" "$d/g.out" || { echo "missing tag-date PASS"; fail=1; }
grep -q "^PASS .* n-choice (i)" "$d/g.out" || { echo "missing n-choice PASS"; fail=1; }
sh "$here/check-metrics-page.sh" "$bad" >"$d/b.out"; [ $? -eq 1 ] || { echo "bad page not rejected"; fail=1; }
grep -q "^FAIL .* non-milestone" "$d/b.out" || { echo "missing non-milestone FAIL"; fail=1; }
sh "$here/check-metrics-page.sh" "$notag" >"$d/t.out"; [ $? -eq 1 ] || { echo "untagged page not rejected"; fail=1; }
grep -q "^FAIL .* tag-date (i)" "$d/t.out" || { echo "missing tag FAIL (i)"; fail=1; }
sh "$here/check-metrics-page.sh" "$nodate" >"$d/u.out"; [ $? -eq 1 ] || { echo "undated page not rejected"; fail=1; }
grep -q "^FAIL .* tag-date (i)" "$d/u.out" || { echo "missing date FAIL (i)"; fail=1; }
sh "$here/check-metrics-page.sh" "$non" >"$d/v.out"; [ $? -eq 1 ] || { echo "page without N statement not rejected"; fail=1; }
grep -q "^FAIL .* n-choice (i)" "$d/v.out" || { echo "missing n-choice FAIL (i)"; fail=1; }
grep -q "^PASS .* tag-date (i)" "$d/v.out" || { echo "tag-date should pass without N sentence"; fail=1; }
sh "$here/check-metrics-page.sh" "$notable" >"$d/w.out"; [ $? -eq 1 ] || { echo "page without figure table not rejected"; fail=1; }
grep -q "^FAIL .* tag-date (i)" "$d/w.out" || { echo "missing no-table FAIL (i)"; fail=1; }
sh "$here/check-metrics-page.sh" "$d/nofile.md" >/dev/null; [ $? -eq 1 ] || { echo "bad name accepted"; fail=1; }
[ $fail -eq 0 ] && echo "check-metrics-page self-test OK"
exit $fail
