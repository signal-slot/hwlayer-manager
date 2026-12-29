#!/bin/sh
# Test of check-metrics-restore.sh with fixtures built under $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-metrics-restore.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/metrestore.XXXXXX") || exit 1
trap 'rm -rf "$t"' EXIT
fail=0

# mk NAME: a page with complete evidence and an empty compare.txt.
mk() {
    d=$t/$1-metrics-2026-01-02
    p=$d.md
    mkdir -p "$d/runs"
    echo "# page" > "$p"
    echo "unit: weston active" > "$d/before.txt"
    echo "unit: weston active" > "$d/after.txt"
    : > "$d/compare.txt"
}

# expect CASE CODE PATTERN PAGE...: exit status and one output substring.
expect() {
    c=$1 code=$2 pat=$3
    shift 3
    out=$(sh "$s" "$@" 2>&1)
    rc=$?
    if [ "$rc" -eq "$code" ] && printf '%s\n' "$out" | grep -qF -- "$pat"; then
        echo "ok $c"
    else
        echo "NOT OK $c: exit $rc, output: $out"
        fail=1
    fi
}

mk full
expect complete-empty-compare 0 "OK full-metrics-2026-01-02.md: before.txt and after.txt present; compare.txt prints no difference" "$p"
echo "compare-exit=0" > "$d/compare.txt"
expect compare-exit-0 0 "compare.txt prints no difference" "$p"
printf '%s\n' '$ diff before.txt after.txt' 'compare-exit=0' > "$d/compare.txt"
expect compare-command-echo 0 "compare.txt prints no difference" "$p"

mk diff
printf '%s\n' '1c1' '< unit: weston active' '---' '> unit: weston inactive' 'compare-exit=1' > "$d/compare.txt"
expect compare-difference 0 "a reader must judge it" "$p"
printf '%s\n' '-unit: weston active' '+unit: weston inactive' > "$d/compare.txt"
expect compare-unified-difference 0 "a reader must judge it" "$p"
echo "compare-exit=1" > "$d/compare.txt"
expect compare-exit-1-only 0 "a reader must judge it" "$p"

for f in before.txt after.txt compare.txt; do
    mk "no-$f"
    rm "$d/$f"
    expect "missing-$f" 1 "$f missing" "$p"
done
for f in before.txt after.txt; do
    mk "empty-$f"
    : > "$d/$f"
    expect "empty-$f" 1 "$f empty" "$p"
done

mk nr
echo "Session: not run (board in use)" >> "$p"
expect not-run-with-evidence 0 "OK nr-metrics-2026-01-02.md (not-run page):" "$p"
mk nrx
echo "Session: not run (board in use)" >> "$p"
rm -r "$d"
expect not-run-without-evidence 1 "FAIL nrx-metrics-2026-01-02.md (not-run page): before.txt missing; after.txt missing; compare.txt missing" "$p"

good_log() {
    printf '%s\n' 'DISPLAY-GUARD stopped weston.service' \
        'DISPLAY-GUARD restored weston.service active' \
        'is-active weston.service: active'
}
mk log
good_log > "$d/restore.log"
expect restore-log-good 0 "restore.log shows no failed restore and its systemctl lines say active" "$p"
mk runlog
good_log > "$d/runs/restore.log"
expect runs-restore-log-good 0 "runs/restore.log shows no failed restore" "$p"
printf '%s\n' 'DISPLAY-GUARD restore-failed weston.service failed' >> "$d/runs/restore.log"
expect restore-failed 1 "restore-failed weston.service" "$p"
mk inactive
good_log | sed 's/: active$/: inactive/' > "$d/restore.log"
expect unit-not-active 1 "is-active weston.service: inactive" "$p"
mk activating
good_log | sed 's/: active$/: activating/' > "$d/runs/restore.log"
expect unit-activating 1 "is-active weston.service: activating" "$p"
mk nostate
echo 'DISPLAY-GUARD no-state-file' > "$d/restore.log"
expect no-state-file 1 "no-state-file" "$p"
mk stopped
echo 'DISPLAY-GUARD stopped weston.service' > "$d/restore.log"
expect stopped-never-restored 1 "weston.service stopped and not shown restored" "$p"
mk nosd
printf '%s\n' 'DISPLAY-GUARD stopped init.d/S49weston' \
    'DISPLAY-GUARD restored init.d/S49weston active' > "$d/runs/restore.log"
expect restore-log-no-systemctl 0 "no systemctl lines, so unit state is not shown" "$p"

full=$t/full-metrics-2026-01-02.md
expect two-pages-one-fails 1 "OK full-metrics-2026-01-02.md" "$full" "$t/stopped-metrics-2026-01-02.md"
expect missing-page 1 "FAIL none.md: no readable page" "$t/none.md"
expect no-arguments 2 "usage:"

[ "$fail" -eq 0 ] && echo PASS
exit $fail
