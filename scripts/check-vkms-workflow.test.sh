#!/bin/sh
# Offline test for check-vkms-workflow.sh. Run: sh scripts/check-vkms-workflow.test.sh
set -u

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-vkms-workflow.sh
data=$here/testdata/vkms-workflow
fails=0

pass() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }

# expect NAME FILE RC PATTERN: exit code RC and PATTERN (fixed string) in output.
expect() {
    out=$(sh "$script" "$2" 2>&1)
    rc=$?
    if [ "$rc" -ne "$3" ]; then
        bad "$1: exit $rc, want $3: $out"
    elif ! printf '%s\n' "$out" | grep -qF -- "$4"; then
        bad "$1: output lacks '$4': $out"
    else
        pass "$1"
    fi
}

expect good "$data/good.yml" 0 "check-vkms-workflow: ok"
expect a "$data/bad-a-trigger.yml" 1 "FAIL (a)"
expect b "$data/bad-b-order.yml" 1 "FAIL (b)"
expect c "$data/bad-c-env.yml" 1 "FAIL (c): VKMS_MODULES"
expect d "$data/bad-d-unpinned.yml" 1 "FAIL (d)"
expect e "$data/bad-e-timeout.yml" 1 "FAIL (e): job without job-level timeout-minutes: vkms"
expect f "$data/bad-f-slim.yml" 1 "FAIL (f)"
expect g "$data/bad-g-selfhosted.yml" 1 "FAIL (g)"
expect h "$data/bad-h-tmp.yml" 1 "FAIL (h)"
expect missing "$data/does-not-exist.yml" 0 "SKIP: $data/does-not-exist.yml not present"

# Each bad fixture must fail only its own check (no cross-talk).
for pair in a-trigger:a b-order:b c-env:c d-unpinned:d e-timeout:e f-slim:f g-selfhosted:g h-tmp:h; do
    name=${pair%%:*}
    letter=${pair##*:}
    out=$(sh "$script" "$data/bad-$name.yml" 2>&1)
    others=$(printf '%s\n' "$out" | grep '^FAIL' | grep -vF "FAIL ($letter)")
    if [ -n "$others" ]; then bad "isolated $name: $others"; else pass "isolated $name"; fi
done

# A step-level timeout-minutes must not satisfy (e).
tmpd=$(mktemp -d "${TMPDIR:-.}/vkms-wf-test.XXXXXX") || exit 2
trap 'rm -rf "$tmpd"' EXIT HUP INT TERM
sed 's/^    timeout-minutes: 30$//; s/^        run: scripts\/vkms-vm-test.sh$/        run: scripts\/vkms-vm-test.sh\n        timeout-minutes: 5/' \
    "$data/good.yml" > "$tmpd/step-timeout.yml"
expect step-timeout "$tmpd/step-timeout.yml" 1 "FAIL (e)"

# Comments never satisfy a check.
sed 's/^\(.*\)$/\1/; s/^    runs-on: ubuntu-24.04$/    # runs-on: ubuntu-slim\n    runs-on: ubuntu-24.04/' \
    "$data/good.yml" > "$tmpd/comment.yml"
expect comment-ignored "$tmpd/comment.yml" 0 "check-vkms-workflow: ok"

# Block-list form of the main branch is accepted; pull_request_target is not.
sed 's/^    branches: \[main\]$/    branches:\n      - main/' "$data/good.yml" > "$tmpd/list.yml"
expect branches-list "$tmpd/list.yml" 0 "check-vkms-workflow: ok"
sed 's/^  pull_request:$/  pull_request_target:/' "$data/good.yml" > "$tmpd/target.yml"
expect pull-request-target "$tmpd/target.yml" 1 "FAIL (a)"

# Default path: absent workflow in a copy of the repo layout is a SKIP.
mkdir -p "$tmpd/repo/scripts"
cp "$script" "$tmpd/repo/scripts/"
out=$(sh "$tmpd/repo/scripts/check-vkms-workflow.sh" 2>&1)
rc=$?
if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -q '^SKIP: .*vkms.yml not present$'; then
    pass default-skip-absent
else
    bad "default-skip-absent: rc=$rc $out"
fi

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
