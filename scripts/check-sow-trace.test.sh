#!/bin/bash
# Tests for check-sow-trace.sh using fake repositories in a temporary directory.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-sow-trace.sh
tmp=$(mktemp -d "${TMPDIR:-$here}/sowtrace.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

expect() { # name want_rc pattern args...
    local name=$1 want=$2 pat=$3 out rc
    shift 3
    out=$(sh "$script" "$@" 2>&1); rc=$?
    if [ "$rc" -ne "$want" ] || ! printf '%s\n' "$out" | grep -qE -- "$pat"; then
        echo "FAIL $name (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "pass $name"
    fi
}

mk() { # dir body
    mkdir -p "$1/docs"
    touch "$1/docs/a.md"
    printf '%s\n' "$2" > "$1/docs/sow-traceability.md"
}

hdr='| WP | Deliverable | Evidence | Status |
|---|---|---|---|'

mk "$tmp/pass" "$hdr
| WP1 | X | \`docs/a.md\` and [a](a.md) and \`docs/glob*.md\` and https://x.example/y.md | host only |"
expect pass 0 '^ok$' "$tmp/pass"

mk "$tmp/miss" "$hdr
| WP1 | X | \`docs/gone.md\` | host only |"
expect missing-code 1 'sow-traceability.md:3: missing docs/gone.md' "$tmp/miss"

mk "$tmp/link" "$hdr
| WP1 | X | [b](b.md#frag) | host only |"
expect missing-link 1 'missing b.md' "$tmp/link"

mk "$tmp/prose" "Text with \`docs/gone.md\` outside a table.
$hdr"
expect non-table-ignored 0 '^ok$' "$tmp/prose"

mk "$tmp/w5" "$hdr
| WP5 | Upstreaming proposal | None. \`docs/a.md\` | not started |
| WP5 | Done thing | \`docs/a.md\` | host only |
| WP4 | Other | None | not started |"
expect wp5-off 0 '^ok$' "$tmp/w5"
expect wp5-report 0 'report: 3: WP5 Upstreaming proposal: status says not started' --wp5-status "$tmp/w5"
out=$(sh "$script" --wp5-status "$tmp/w5")
case $out in *"report: 4"*|*"report: 5"*) echo "FAIL wp5 extra rows"; fails=$((fails + 1)) ;; *) echo "pass wp5-only-flagged" ;; esac

expect no-file 2 'not found' "$tmp/none"
expect bad-flag 2 'usage' --bogus "$tmp/pass"
expect two-roots 2 'usage' "$tmp/pass" "$tmp/miss"

[ "$fails" -eq 0 ] && echo "all passed"
exit "$fails"
