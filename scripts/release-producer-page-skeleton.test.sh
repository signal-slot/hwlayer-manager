#!/bin/bash
# Test for release-producer-page-skeleton.py. Usage: bash scripts/release-producer-page-skeleton.test.sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
gen="$here/release-producer-page-skeleton.py"
tmp=$(mktemp -d "${TMPDIR:-$here}/rpps.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }

cat >"$tmp/pass.txt" <<'X'
producers releases_passed_on=12 release_fences_passed_on=12 problems=0
fences_sent=12
fences_received=12
fences_signalled_before_redraw=12
buffers_with_two_fences=0
verdict PASS fences sent 12, received 12, all signalled before the redraw
X
cat >"$tmp/blocked.txt" <<'X'
verdict BLOCKED no OUT_FENCE_PTR on this CRTC
fences_sent=0
X
printf '%s\n' '```' 'stray fence line' 'verdict FAIL tricky' 'fences_sent=1' >"$tmp/fence.txt"

check_page() { # name file date
    local n=$1 f=$2 d=$3 rc=0
    grep -q "$d" "$f" || { bad "$n: date missing"; rc=1; }
    grep -q 'portability evidence only' "$f" || { bad "$n: sentence missing"; rc=1; }
    for c in check-fence-claims.sh check-timing-claims.sh check-no-board-secrets.sh check-no-farm-ids.sh; do
        if ! (cd "$here/.." && sh "scripts/$c" "$f") >"$tmp/chk.out" 2>&1; then
            bad "$n: $c"; sed 's/^/     /' "$tmp/chk.out"; rc=1
        fi
    done
    [ $rc -eq 0 ] && ok "$n"
}

gen_page() { # name date [extra args]
    local n=$1 d=$2; shift 2
    python3 -I "$gen" --board rpi4 --soc-label 'BCM2711, vc4' --date "$d" \
        --raw-dir release-producer-rpi4-"$d" "$@" >"$tmp/$n.md" || { bad "$n: generator failed"; return 1; }
    check_page "$n" "$tmp/$n.md" "$d"
}

gen_page nosummary 2026-12-13
gen_page withsummary 2026-12-14 --summary "$tmp/pass.txt"
gen_page blocked 2026-12-15 --summary "$tmp/blocked.txt"
gen_page fenced 2026-12-16 --summary "$tmp/fence.txt"
cat >"$tmp/sum.txt" <<'X'
release_producer_summary releases_passed_on=5 fences_received=3 received_pending_on_receipt=2 waits_on_pending=2 pending_wait_us_max=1500 early_release=on
RELEASE_PRODUCER_VERDICT PASS 3 fences sent and received
X
gen_page pending 2026-12-17 --pending
grep -q '^# Pending release-fence producer run on rpi4' "$tmp/pending.md" && grep -q -- '--early-release' "$tmp/pending.md" \
    && grep -q 'received_pending_on_receipt' "$tmp/pending.md" && ok "pending placeholders" || bad "pending placeholders"
gen_page pendingsum 2026-12-18 --pending --summary "$tmp/sum.txt"
grep -q '^| `waits_on_pending` | `2` | observed 2026-12-18 |' "$tmp/pendingsum.md" \
    && grep -q '^| `pending_wait_us_median` | <count' "$tmp/pendingsum.md" \
    && grep -q '^> `verdict PASS' "$tmp/pendingsum.md" && ok "summary line becomes rows" || bad "summary line rows"
cat >"$tmp/base.txt" <<'X'
release_producer_summary releases_passed_on=5 fences_received=3 received_pending_on_receipt=0 early_release=off
RELEASE_PRODUCER_VERDICT PASS 3 fences sent and received, baseline
X
gen_page baseline 2026-12-19 --pending --summary "$tmp/sum.txt" --baseline "$tmp/base.txt"
n=$(grep -cE 'RELEASE_PRODUCER_VERDICT[[:space:]]+(PASS|FAIL|BLOCKED)[[:space:]]+[^[:space:]]' "$tmp/baseline.md")
[ "$n" = 1 ] && ok "baseline: one RELEASE_PRODUCER_VERDICT line" || bad "baseline: $n RELEASE_PRODUCER_VERDICT lines"
grep -q 'baseline verdict PASS 3 fences' "$tmp/baseline.md" && grep -q 'early_release=off' "$tmp/baseline.md" \
    && ok "baseline verdict kept under its own label" || bad "baseline verdict lost"
if (cd "$here/.." && bash scripts/check-fence-board-page.sh "$tmp/baseline.md") >"$tmp/chk.out" 2>&1; then
    ok "baseline page: check-fence-board-page.sh"
else
    grep -q 'duplicate RELEASE_PRODUCER_VERDICT' "$tmp/chk.out" && { bad "baseline page: duplicate verdict"; sed 's/^/     /' "$tmp/chk.out"; } \
        || ok "baseline page: no duplicate verdict (other linter findings are placeholders)"
fi
grep -q -- '--early-release' "$tmp/withsummary.md" && bad "plain page mentions --early-release" || ok "plain page unchanged"
grep -q 'fences_received' "$tmp/withsummary.md" && grep -q 'verdict PASS' "$tmp/withsummary.md" && ok "summary pasted" || bad "summary not pasted"
grep -q 'BLOCKED' "$tmp/blocked.md" && ok "blocked noted" || bad "blocked not noted"

for d in 2026-13-01 20261212 2026-02-30 "" x; do
    if python3 -I "$gen" --board rpi4 --soc-label s --date "$d" --raw-dir r >/dev/null 2>&1; then
        bad "malformed date accepted: '$d'"
    else ok "malformed date rejected: '$d'"; fi
done
python3 -I "$gen" --board 'Bad Board' --soc-label s --date 2026-12-12 --raw-dir r >/dev/null 2>&1 \
    && bad "bad board accepted" || ok "bad board rejected"

[ $fail -eq 0 ] && echo "all passed" || echo "FAILED"
exit $fail
