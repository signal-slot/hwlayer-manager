#!/bin/sh
# Host test: the three SoW §12 reference docs exist and each has a
# '## Tags' legend section and a 'Status:' line.
# Run: sh scripts/check-sow-12-docs.test.sh
# Optional argument: a repository root to check instead of this one (used to
# try the failure paths).

here=$(cd "$(dirname "$0")" && pwd)
root=${1:-$(dirname "$here")}
fail=0
ok() { echo "PASS: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

for name in buffer-lifecycle agl-integration validation; do
    f=$root/docs/$name.md
    if [ ! -f "$f" ]; then
        bad "docs/$name.md exists"
        continue
    fi
    ok "docs/$name.md exists"
    if grep -q '^## Tags[[:space:]]*$' "$f"; then ok "docs/$name.md has '## Tags'"; else bad "docs/$name.md has '## Tags'"; fi
    if grep -q '^Status:' "$f"; then ok "docs/$name.md has 'Status:'"; else bad "docs/$name.md has 'Status:'"; fi
done

exit $fail
