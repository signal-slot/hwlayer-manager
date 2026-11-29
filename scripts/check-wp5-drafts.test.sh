#!/bin/sh
# Test for check-wp5-drafts.sh with fixtures in a mktemp directory.
set -u
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-wp5-drafts.sh
tmp=$(mktemp -d "${TMPDIR:-$here}/wp5drafts.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

expect() { # name want_rc pattern file...
    name=$1 want=$2 pat=$3
    shift 3
    rc=0
    out=$(sh "$s" "$@" 2>&1) || rc=$?
    if [ "$rc" -ne "$want" ] || ! printf '%s\n' "$out" | grep -qE -- "$pat"; then
        echo "FAIL $name (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "pass $name"
    fi
}

printf '%s\n' '# Draft: libliftoff discussion post' \
    'Status: UNSENT draft for the owner, 2026-11-29.' \
    'Acceptance is not guaranteed.' \
    'We know nothing is agreed; no one has said it will be merged.' \
    'Whether it lands cannot be guaranteed.' > "$tmp/pass.md"
expect pass 0 '^ok$' "$tmp/pass.md"

printf '%s\n' '# Draft' 'Date: 2026-11-29' 'Text for the owner.' > "$tmp/nobanner.md"
expect no-banner 1 'nobanner.md:1: no "unsent" banner' "$tmp/nobanner.md"

# "unsent" after line 15 does not count
{ echo '# Draft'; echo 'Date: 2026-11-29'
  i=0; while [ $i -lt 14 ]; do echo x; i=$((i + 1)); done
  echo 'unsent'; } > "$tmp/latebanner.md"
expect late-banner 1 'no "unsent" banner' "$tmp/latebanner.md"

printf '%s\n' '# Unsent draft' 'Date: soon' > "$tmp/nodate.md"
expect no-date 1 'nodate.md:1: no date \(2026-MM-DD\)' "$tmp/nodate.md"

printf '%s\n' '# Unsent draft' '2026-11-29' 'Line three.' \
    'This patch will be accepted by upstream.' \
    'Upstream has agreed, it is guaranteed now.' \
    'We know it Will Be Merged.' > "$tmp/promise.md"
expect promise 1 'promise.md:4: acceptance promise' "$tmp/promise.md"
n=$(sh "$s" "$tmp/promise.md" 2>&1 | grep -c 'acceptance promise')
if [ "$n" = 3 ]; then echo "pass promise-count"; else
    echo "FAIL promise-count: expected 3, got $n"; fails=$((fails + 1)); fi

expect missing-file 2 'no such file' "$tmp/pass.md" "$tmp/missing.md"

# One failing file among several gives exit 1 and no "ok".
expect mixed 1 'nobanner.md:1' "$tmp/pass.md" "$tmp/nobanner.md"

# Default mode: a copy of the script in a fake repo.
mkdir -p "$tmp/repo/scripts" "$tmp/repo/docs"
cp "$s" "$tmp/repo/scripts/"
rc=0; out=$(sh "$tmp/repo/scripts/check-wp5-drafts.sh" 2>&1) || rc=$?
if [ "$rc" = 0 ] && [ "$out" = "ok (no drafts)" ]; then echo "pass no-drafts"; else
    echo "FAIL no-drafts (rc=$rc): $out"; fails=$((fails + 1)); fi
cp "$tmp/nobanner.md" "$tmp/repo/docs/wp5-x-draft.md"
cp "$tmp/pass.md" "$tmp/repo/docs/wp5-y-draft.md"
cp "$tmp/nobanner.md" "$tmp/repo/docs/wp5-proposal.md"
rc=0; out=$(sh "$tmp/repo/scripts/check-wp5-drafts.sh" 2>&1) || rc=$?
if [ "$rc" = 1 ] && [ "$out" = 'docs/wp5-x-draft.md:1: no "unsent" banner in the first 15 lines' ]; then
    echo "pass default-glob"; else
    echo "FAIL default-glob (rc=$rc): $out"; fails=$((fails + 1)); fi

if [ "$fails" -ne 0 ]; then
    echo "$fails failure(s)"
    exit 1
fi
echo "all passed"
