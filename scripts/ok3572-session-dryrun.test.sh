#!/bin/sh
# Host dry run of the OK3572-C lessee session's judging pipeline, fixtures only, no board.
# See scripts/ok3572-session-dryrun-README.md.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
root=$(dirname "$here")
cd "$root" || exit 2
cs=scripts/coexistence-summary-fixtures
bj=scripts/lease-bypass-judge-fixtures
pg=scripts/check-coexistence-page-fixtures
fails=0
out=$(mktemp "${TMPDIR:-/tmp}/ok3572-dryrun.XXXXXX") || exit 2
trap 'rm -f "$out"' EXIT INT TERM

check() { # name expected-rc actual-rc
    if [ "$2" = "$3" ]; then echo "ok   $1 exit $3"; else echo "FAIL $1: exit $3, want $2"; fails=$((fails+1)); fi
}
has() { # name exact-line
    if grep -qxF -- "$2" "$out"; then echo "ok   $1"; else echo "FAIL $1: line not found: $2"; fails=$((fails+1)); fi
}

# (a) coexistence-summary on lessee Weston logs paired with a harness log
for w in lessee-weston lessee-weston-agl; do
    f=$cs/$w.log
    [ -f "$f" ] || { echo "skip $w (fixture absent)"; continue; }
    python3 -I scripts/coexistence-summary.py --case lessee \
        --client weston="$f" --client harness=$cs/order2-hdmi.log >"$out" 2>&1
    check "summary $w" 0 $?
    has "summary $w case" "CASE lessee weston=lease(commits ok=n/a fail=n/a errors=-) harness=lease(commits ok=1 fail=0 errors=-) dlm=not-given RESULT COEXIST-OK"
    has "summary $w overall" "OVERALL COEXIST-OK"
done
# a lone lessee Weston is incomplete (fewer than two clients)
python3 -I scripts/coexistence-summary.py --case c --client weston=$cs/lessee-weston.log >"$out" 2>&1
check "summary lone lessee" 3 $?
has "summary lone lessee overall" "OVERALL COEXIST-INCOMPLETE"
# a refused lease is incomplete
python3 -I scripts/coexistence-summary.py --case lf --client weston=$cs/lease-failed-weston.log \
    --client harness=$cs/order2-hdmi.log >"$out" 2>&1
check "summary lease-failed" 3 $?
has "summary lease-failed overall" "OVERALL COEXIST-INCOMPLETE"

# (b) lease-bypass-judge
python3 -I scripts/lease-bypass-judge.py --role drm-lease-manager=lessor --role weston=lessee \
    --role drm-harness=lessee $bj/dlm-weston-lessee-harness-lessee.clients >"$out" 2>&1
check "bypass lessee" 0 $?
has "bypass snapshot" "SNAPSHOT name=dlm-weston-lessee-harness-lessee.clients#1 section=clients clients=3 labelled=3 master-y=3 master-n=0 verdict=NOT-NEEDED reason=all-labelled-clients-master detail=-"
has "bypass overall" "BYPASS NOT-NEEDED reason=all-labelled-clients-master detail=- snapshots=1 needed=0 unknown=0 not-needed=1 labels-unused=-"

# (c) check-coexistence-page
sh scripts/check-coexistence-page.sh $pg/ok3572-c-coexistence-2026-01-02-leaseclient.md >"$out" 2>&1
check "page leaseclient" 0 $?
has "page ok line" "ok $pg/ok3572-c-coexistence-2026-01-02-leaseclient.md"
sh scripts/check-coexistence-page.sh $pg/ok3572-c-coexistence-2026-01-02-leaseclient-bad-restore.md >"$out" 2>&1
check "page bad-restore" 1 $?
has "page bad-restore fail" "FAIL $pg/ok3572-c-coexistence-2026-01-02-leaseclient-bad-restore.md: State after: the section does not record the confirmation over ssh, board ok3572-c: the section does not name the restoration path (S49weston)"

if [ "$fails" -eq 0 ]; then echo "all ok"; exit 0; fi
echo "$fails failure(s)"; exit 1
