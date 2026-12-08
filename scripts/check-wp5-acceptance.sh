#!/bin/sh
# Run plan 470's WP5 acceptance checks c1-c6 and print one line per criterion.
# Usage: sh scripts/check-wp5-acceptance.sh [root-dir]   (default: repository root)
# Exit: 0 only if c1-c6 all pass, 1 otherwise. Prints 'cN PASS' or 'cN FAIL: <check>'.
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=${1:-$here/..}
cd "$root" || { echo "check-wp5-acceptance: cannot cd to $root" >&2; exit 2; }
rc=0

# why: first failing check message of the current criterion, empty if none
why=
need_file() { [ -n "$why" ] || [ -f "$1" ] || why="test -f $1"; }
need_grep() { # flags pattern file
    [ -n "$why" ] && return 0
    grep -q $1 -e "$2" "$3" 2>/dev/null || why="grep $1 '$2' $3"
}
report() {
    if [ -z "$why" ]; then echo "$1 PASS"; else echo "$1 FAIL: $why"; rc=1; fi
    why=
}

p=docs/wp5-proposal.md
need_file $p
for w in libliftoff meta-agl-drm-lease ce_advise DriverProfile MIT; do need_grep -F "$w" $p; done
need_grep -i 'not measured' $p
need_grep -i DCO $p
report c1

t=docs/third-party-licences.md
need_grep -F drm-lease-manager $t
need_grep -E 'read from source \(2026-' $t
report c2

w=docs/weston-imx-lease.md
need_grep -E 'observed 2026-' $w
need_grep -F L8 $w
report c3

d=docs/wp5-demo.md
need_file $d
need_grep -F scripts/cross-aarch64.sh $d
need_grep -iE 'walk-through' $d
need_grep -F 2026- $d
report c4

# c5: at least one dated coexistence record docs/observed/bcm2711-cm4-coexistence-*.md
found=
for f in docs/observed/bcm2711-cm4-coexistence-*.md; do
    [ -n "$found" ] && break
    [ -f "$f" ] && found=$f
done
[ -n "$found" ] || why="no file matches docs/observed/bcm2711-cm4-coexistence-*.md"
report c5

for f in README.md docs/sow-traceability.md; do need_grep -F wp5-proposal.md $f; done
for f in README.md docs/sow-traceability.md docs/open-issues.md; do need_grep -F wp5-demo.md $f; done
if [ -z "$why" ] && grep -qE '\| WP5 \| (Upstreaming proposal|Reproducible demo) \| None' docs/sow-traceability.md 2>/dev/null; then
    why="grep -E '| WP5 | (Upstreaming proposal|Reproducible demo) | None' docs/sow-traceability.md matched (must not)"
fi
report c6
exit $rc
