#!/bin/sh
# Test scripts/am62p-matrix-fill.py on synthetic data and on the real matrix.
set -u
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-matrix-fill.py
data=$here/testdata/am62p-matrix-fill
real=$here/../docs/am62p-imx95-matrix.md
tmp=$(mktemp -d "${TMPDIR:-.}/mfill.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0
fail() {
    echo "FAIL: $1" >&2
    fails=$((fails + 1))
}
py() { python3 -I "$tool" "$@"; }

py "$data/matrix.md" "$data/facts.txt" --date 2026-11-29 >"$tmp/out.md" 2>"$tmp/err" || fail "synthetic run"
if ! cmp -s "$tmp/out.md" "$data/expected.md"; then
    fail "synthetic output differs"
    diff "$data/expected.md" "$tmp/out.md" >&2
fi
py "$data/matrix.md" "$data/facts.txt" --date 2026-11-29 --check 2>/dev/null && fail "--check should exit 1"
: >"$tmp/empty"
py "$data/matrix.md" "$tmp/empty" --check || fail "--check on empty facts should exit 0"

# the i.MX95 column and other text stay: drop column 3 (the AM62P cell) in both
# files, keep the rest
drop() { awk -F'|' -v OFS='|' '/^\|/ && NF > 3 { $3 = "" } { print }' "$1"; }
[ "$(drop "$data/matrix.md")" = "$(drop "$tmp/out.md")" ] || fail "text outside the AM62P cells changed"

# rejections
rej() { # facts-line [extra args]
    printf '%s\n' "$1" >"$tmp/f"
    shift
    if py "$data/matrix.md" "$tmp/f" "$@" >/dev/null 2>&1; then
        fail "accepted: $(cat "$tmp/f")"
    fi
}
rej "Nope = x | inferred"
rej "Formats = x | guessed"
rej "Formats = x | observed"
rej "Planes = x | inferred"
rej "Formats = x | observed" --date 2026-13-01
rej "Formats x inferred"
rej "Formats = a | b | inferred"
rej "Formats = x | not recorded"

# real matrix, empty facts: byte-identical
py "$real" "$tmp/empty" >"$tmp/real.md" || fail "real run"
cmp -s "$tmp/real.md" "$real" || fail "real matrix changed by empty facts"
py "$real" "$tmp/empty" --check || fail "real --check"

if [ $fails -eq 0 ]; then
    echo "am62p-matrix-fill.test: ok"
fi
[ $fails -eq 0 ]
