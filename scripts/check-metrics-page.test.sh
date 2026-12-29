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
# guarded pages: restore.log in the raw directory
mkg() { # name extra-lines-file-content -> page $d/name-metrics-2026-01-02.md with restore.log
  g=$d/$1-metrics-2026-01-02.md
  mkdir "$d/$1-metrics-2026-01-02"
  echo "DISPLAY-GUARD restored weston.service active" > "$d/$1-metrics-2026-01-02/restore.log"
  cp "$good" "$g"
}
mkg gok; gok=$g; printf '%s\n' "Raw: [restore.log](gok-metrics-2026-01-02/restore.log)." \
  "Display units were active again after the run (observed 2026-01-02)." >> "$gok"
mkg gnl; gnl=$g; echo "Display units were active again after the run (observed 2026-01-02)." >> "$gnl"
mkg gnt; gnt=$g; printf '%s\n' "Raw: [restore.log](gnt-metrics-2026-01-02/restore.log)." \
  "Display units were active again after the run." >> "$gnt"
mkg gfl; gfl=$g; printf '%s\n' "Raw: [restore.log](gfl-metrics-2026-01-02/restore.log)." \
  "Finding: restore-failed for weston.service, recovered over console (observed 2026-01-02)." >> "$gfl"
# a hand-written restore.log (no DISPLAY-GUARD lines) is not a guarded session
mkg hand; hand=$g; echo "restore checked by hand" > "$d/hand-metrics-2026-01-02/restore.log"
# not-run pages: a marker line, tagged tables, no measured figures
mkn() { # name -> page with $marker, $d/name-metrics-2026-01-02.md
  p=$d/$1-metrics-2026-01-02.md
  mkdir "$d/$1-metrics-2026-01-02"
  cat > "$p" <<T
Non-milestone figures; they say nothing about M1, M2 or M3.

$marker

| Item | Value | Tag |
| --- | --- | --- |
| End-to-end latency | not measured | not measured 2026-01-02 |
| Bandwidth | not available | not measured 2026-01-02 |
| Power | not available | not measured 2026-01-02 |
T
}
marker='Session: not run (board in use)'
mkn nr; nr=$p
mkn nre; nre=$p; sed 's/^Session: not run (.*/Session: not run ()/' "$nr" > "$nre"
mkn nrb; nrb=$p; sed 's/^Session: not run (.*/Session: not run (  )/' "$nr" > "$nrb"
mkn nrt; nrt=$p; sed 's/| not measured 2026-01-02 |$/| 2026-01-02 |/' "$nr" > "$nrt"
mkn nrd; nrd=$p; sed 's/| not measured 2026-01-02 |$/| not measured |/' "$nr" > "$nrd"
mkn nrm; nrm=$p; grep -v -i 'milestone' "$nr" > "$nrm"
mkn nra; nra=$p; printf '%s\n' 'Non-milestone.' "$marker" > "$nra"
mkn nri; nri=$p; sed 's/^Session: not run/  Session: not run/' "$nr" > "$nri"
mkn nrg; nrg=$p; echo "DISPLAY-GUARD restored weston.service active" > "$d/nrg-metrics-2026-01-02/restore.log"
# a page of a session that was run but lacks figures (no marker)
mkn lack; lack=$p; sed '/^Session: not run/d' "$nr" > "$lack"
fail=0
sh "$here/check-metrics-page.sh" "$nr" >"$d/n.out"; [ $? -eq 0 ] || { echo "not-run page failed"; cat "$d/n.out"; fail=1; }
[ "$(grep -c '^NOT-RUN ' "$d/n.out")" -eq 1 ] || { echo "not one NOT-RUN line"; fail=1; }
grep -q "^PASS .* not-run-reason" "$d/n.out" || { echo "missing not-run-reason PASS"; fail=1; }
grep -q "^PASS .* tag-date (i)" "$d/n.out" || { echo "not-run page lost tag-date"; fail=1; }
grep -Eq " (kernel|median|spread|n-choice \(i\))$" "$d/n.out" && { echo "not-run page got figure checks"; fail=1; }
for p in "$nre" "$nrb"; do
  sh "$here/check-metrics-page.sh" "$p" >"$d/o.out"; [ $? -eq 1 ] || { echo "empty reason not rejected: $p"; fail=1; }
  grep -q "^FAIL .* not-run-reason" "$d/o.out" || { echo "missing not-run-reason FAIL: $p"; fail=1; }
done
for p in "$nrt" "$nrd" "$nra"; do
  sh "$here/check-metrics-page.sh" "$p" >"$d/o.out"; [ $? -eq 1 ] || { echo "not-run page without tag or date accepted: $p"; fail=1; }
  grep -q "^FAIL .* tag-date (i)" "$d/o.out" || { echo "missing tag-date FAIL: $p"; fail=1; }
done
sh "$here/check-metrics-page.sh" "$nrm" >"$d/o.out"; [ $? -eq 1 ] || { echo "not-run page without non-milestone accepted"; fail=1; }
grep -q "^FAIL .* non-milestone" "$d/o.out" || { echo "missing not-run non-milestone FAIL"; fail=1; }
sh "$here/check-metrics-page.sh" "$nrg" >"$d/o.out"; [ $? -eq 1 ] || { echo "guarded not-run page without restore statement accepted"; fail=1; }
grep -q "^FAIL .* restore-statement" "$d/o.out" || { echo "missing not-run restore-statement FAIL"; fail=1; }
for p in "$lack" "$nri"; do
  sh "$here/check-metrics-page.sh" "$p" >"$d/o.out"; [ $? -eq 1 ] || { echo "page lacking figures accepted: $p"; fail=1; }
  grep -q "^FAIL .* median" "$d/o.out" || { echo "missing median FAIL: $p"; fail=1; }
  grep -q "^NOT-RUN" "$d/o.out" && { echo "page without marker reported NOT-RUN: $p"; fail=1; }
done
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
sh "$here/check-metrics-page.sh" "$gok" >"$d/o.out"; [ $? -eq 0 ] || { echo "guarded page failed"; cat "$d/o.out"; fail=1; }
grep -q "^PASS .* restore-statement" "$d/o.out" || { echo "missing restore-statement PASS"; fail=1; }
sh "$here/check-metrics-page.sh" "$gnl" >"$d/o.out"; [ $? -eq 1 ] || { echo "missing link not rejected"; fail=1; }
grep -q "^FAIL .* restore-link" "$d/o.out" || { echo "missing restore-link FAIL"; fail=1; }
sh "$here/check-metrics-page.sh" "$gnt" >"$d/o.out"; [ $? -eq 1 ] || { echo "untagged statement not rejected"; fail=1; }
grep -q "^FAIL .* restore-statement" "$d/o.out" || { echo "missing restore-statement FAIL"; fail=1; }
sh "$here/check-metrics-page.sh" "$gfl" >"$d/o.out"; [ $? -eq 0 ] || { echo "restore-failed finding failed"; cat "$d/o.out"; fail=1; }
grep -q "restore-link\|restore-statement" "$d/g.out" && { echo "page without restore.log got restore checks"; fail=1; }
sh "$here/check-metrics-page.sh" "$hand" >"$d/o.out"; [ $? -eq 0 ] || { echo "hand-written restore.log page failed"; fail=1; }
[ $fail -eq 0 ] && echo "check-metrics-page self-test OK"
exit $fail
