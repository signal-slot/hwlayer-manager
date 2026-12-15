#!/bin/sh
# check-am62p-tidss-page.sh - validate one AM62P tidss session page.
#
# Usage: scripts/check-am62p-tidss-page.sh <topic> <page.md>
#   topic: extreme-scaling | overlay-only | rebind
# Self-test: sh scripts/check-am62p-tidss-page.test.sh
# Prints one "PAGE-CHECK OK <topic>" line, or "PAGE-CHECK FAIL <reason>"
# lines (one per broken rule), and exits 1. Exit 2 on a usage error.
# Needs only POSIX sh, grep, sed, find and scripts/check-no-board-secrets.sh.
# Host only: it never opens a device. See check-am62p-tidss-page-README.md.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
secrets="$here/check-no-board-secrets.sh"
if [ $# -ne 2 ]; then
    echo "usage: $0 <extreme-scaling|overlay-only|rebind> <page.md>" >&2
    exit 2
fi
topic=$1 page=$2
case $topic in
extreme-scaling | overlay-only | rebind) ;;
*)
    echo "usage: unknown topic '$topic'" >&2
    exit 2
    ;;
esac
[ -f "$page" ] || { echo "PAGE-CHECK FAIL page not found: $page"; exit 1; }

bad=0
fail() { echo "PAGE-CHECK FAIL $*"; bad=1; }
has() { grep -Eq -- "$1" "$page"; }
hasi() { grep -Eiq -- "$1" "$page"; }

# (a) file name and raw directory
base=$(basename "$page")
if printf '%s\n' "$base" | grep -Eq "^am62p-tidss-$topic-[0-9]{4}-[0-9]{2}-[0-9]{2}\.md\$"; then
    raw=${page%.md}
    [ -d "$raw" ] || fail "raw directory missing: ${raw}/"
else
    fail "file name must be am62p-tidss-$topic-YYYY-MM-DD.md, got $base"
    raw=
fi

# (b) draft rows heading
grep -Eiq '^#+ .*draft' "$page" ||
    fail "no heading containing 'draft' (rows for platform-capabilities, AM62P matrix, open-issues)"

# (c) Torizon confirmation
has 'TORIZON UP' || fail "page does not contain 'TORIZON UP'"

# (d) board secrets, page and raw text files
out=$("$secrets" "$page" 2>&1) || fail "check-no-board-secrets on page: $(printf '%s' "$out" | tr '\n' ' ')"
if [ -n "$raw" ] && [ -d "$raw" ]; then
    # raw file names contain no spaces (dated, plain names)
    for f in $(find "$raw" -type f | sort); do
        [ -s "$f" ] && grep -Iq . "$f" 2>/dev/null || continue
        out=$("$secrets" "$f" 2>&1) || fail "check-no-board-secrets on $f: $(printf '%s' "$out" | tr '\n' ' ')"
    done
fi

# (e) topic markers
case $topic in
extreme-scaling)
    for f in 16x 40x 64x; do
        grep -E "(^|[^0-9A-Za-z])$f([^0-9A-Za-z]|\$)" "$page" |
            grep -Eiq 'VERDICT: (PASS|FAIL)|not measured' ||
            fail "no 'VERDICT: PASS|FAIL' or 'not measured' line for $f"
    done
    hasi 'SYNC_LOST|underflow' || fail "no SYNC_LOST/underflow line"
    hasi 'regdump' || fail "no regdump/REGDUMP line"
    ;;
overlay-only)
    has 'TEST_ONLY (ok|E[A-Z]+)' || fail "no 'TEST_ONLY ok|E<NAME>' line"
    has 'VERDICT' || fail "no VERDICT line"
    has 'Primary plane required' || fail "no 'Primary plane required' text"
    if [ -z "$raw" ] || [ ! -d "$raw" ] ||
        [ -z "$(find "$raw" -type f -name '*.jpg' | head -n 1)" ]; then
        fail "no .jpg in the raw directory"
    fi
    ;;
rebind)
    hasi 're-?bind recovers' || fail "no 're-bind recovers' / 'rebind recovers' line"
    ;;
esac

# (f) no M3 milestone claim
m3=$(grep -nw 'M3' "$page" | grep -Eiv 'no M3 claim')
if [ -n "$m3" ]; then
    fail "M3 claim (a line may mention M3 only to say no M3 claim is made): $(printf '%s' "$m3" | head -n 1)"
fi

[ "$bad" -eq 0 ] || exit 1
echo "PAGE-CHECK OK $topic"
