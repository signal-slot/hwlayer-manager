#!/bin/sh
# Test for check-wp5-claims.sh against scripts/testdata/check-wp5-claims/.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
t=$here/testdata/check-wp5-claims
s=$here/check-wp5-claims.sh
fail=0
ok() { echo "ok: $1"; }
ng() { echo "FAIL: $1" >&2; fail=1; }

if sh "$s" "$t/pass-paragraph-tag.md" "$t/pass-plain.md" >/dev/null; then ok pass; else ng pass; fi
if out=$(sh "$s" "$t/fail-untagged.md" 2>&1); then
    ng "fail case exited 0"
else
    n=$(printf '%s\n' "$out" | grep -c 'untagged claim' || true)
    if [ "$n" = 3 ]; then ok "fail case flags 3 lines"; else ng "expected 3 findings, got $n"; fi
fi
rc=0
sh "$s" "$t/missing.md" >/dev/null 2>&1 || rc=$?
if [ "$rc" = 2 ]; then ok "missing file exits 2"; else ng "missing file exit $rc"; fi
# --sources mode (WP5_CLAIMS_DOCS points the script at fixture docs dirs)
rc=0; out=$(WP5_CLAIMS_DOCS=$t/sources-bad sh "$s" "$t/pass-plain.md" 2>&1) || rc=$?
if [ "$rc" = 0 ] && ! printf '%s' "$out" | grep -q untagged; then ok "bad sources unchecked without flag"; else ng "bad sources checked without flag"; fi
rc=0; out=$(WP5_CLAIMS_DOCS=$t/sources-bad sh "$s" --sources "$t/pass-plain.md" 2>&1) || rc=$?
n=$(printf '%s\n' "$out" | grep -c 'untagged claim' || true)
if [ "$rc" = 1 ] && [ "$n" = 2 ]; then ok "--sources flags 2 findings, exit 1"; else ng "--sources bad: rc=$rc n=$n"; fi
rc=0; out=$(WP5_CLAIMS_DOCS=$t/sources-clean sh "$s" --sources "$t/pass-plain.md" 2>&1) || rc=$?
if [ "$rc" = 0 ] && printf '%s' "$out" | grep -q 'skipping missing docs/advise-host-metrics.md'; then ok "--sources clean, missing skipped with note"; else ng "--sources clean: rc=$rc"; fi
rc=0; out=$(WP5_CLAIMS_DOCS=$t/sources-empty sh "$s" --sources "$t/pass-plain.md" 2>&1) || rc=$?
n=$(printf '%s\n' "$out" | grep -c 'skipping missing' || true)
if [ "$rc" = 0 ] && [ "$n" = 10 ]; then ok "--sources with no source docs exits 0"; else ng "--sources empty: rc=$rc n=$n"; fi
exit $fail
