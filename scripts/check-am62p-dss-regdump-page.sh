#!/bin/sh
# check-am62p-dss-regdump-page.sh - validate the dated AM62P DSS regdump page.
#
# Usage: scripts/check-am62p-dss-regdump-page.sh docs/am62p-dss-regdump-<YYYY-MM-DD>.md
# Self-test: sh scripts/check-am62p-dss-regdump-page.test.sh
# Prints "REGDUMP-PAGE OK <file>", or one "REGDUMP-PAGE FAIL <reason>" line
# per broken rule, and exits 1. Exit 2 on a usage error.
# Needs only POSIX sh, grep, awk, sed and scripts/check-no-board-secrets.sh.
# Host only: it never opens a device. See check-am62p-dss-regdump-page-README.md.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
secrets="$here/check-no-board-secrets.sh"
if [ $# -ne 1 ]; then
    echo "usage: $0 <am62p-dss-regdump-YYYY-MM-DD.md>" >&2
    exit 2
fi
page=$1
[ -f "$page" ] || { echo "REGDUMP-PAGE FAIL page not found: $page"; exit 1; }

bad=0
fail() { echo "REGDUMP-PAGE FAIL $*"; bad=1; }
hasi() { grep -Eiq -- "$1" "$page"; }

# (1) file name carries a date
base=$(basename "$page")
printf '%s\n' "$base" | grep -Eq '^am62p-dss-regdump-[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])\.md$' ||
    fail "file name must be am62p-dss-regdump-YYYY-MM-DD.md, got $base"

# section TEXT-ERE: print the body of the first heading whose lower-cased
# text matches TEXT-ERE, up to the next heading of the same or higher level.
section() {
    awk -v pat="$1" '
        /^#+[ \t]/ {
            match($0, /^#+/); lvl = RLENGTH
            if (on && lvl <= olvl) exit
            if (!on && tolower($0) ~ pat) { on = 1; olvl = lvl }
            next
        }
        on { print }
    ' "$page"
}
has_heading() {
    awk -v pat="$1" '/^#+[ \t]/ && tolower($0) ~ pat { f = 1 } END { exit !f }' "$page"
}

# (2)+(4) six cases: heading, then REGDUMP / decoded block / REGDUMP SKIP+reason
while IFS= read -r c; do
    name=${c%%|*} pat=${c#*|}
    if ! has_heading "$pat"; then
        fail "no heading for case '$name'"
        continue
    fi
    body=$(section "$pat")
    if printf '%s\n' "$body" | grep -Eq 'REGDUMP[ :]+SKIP[ :,;(-]*[^ :,;(-]'; then
        :   # explicit skip with a reason
    elif printf '%s\n' "$body" | grep -E 'REGDUMP' | grep -Eqv 'REGDUMP[ :]+SKIP'; then
        :   # at least one REGDUMP line
    elif printf '%s\n' "$body" | grep -Eiq 'decoded' &&
        printf '%s\n' "$body" | grep -Fq '```'; then
        :   # decoded block
    else
        fail "case '$name': no REGDUMP line, decoded block or 'REGDUMP SKIP <reason>'"
    fi
done <<'CASES'
overlay-only 400x240|overlay.?only.*400x240
overlay-only full screen|overlay.?only.*full.?(screen|size)
16x upscale|(^|[^0-9])16x
40x downscale|(^|[^0-9])40x
64x downscale|(^|[^0-9])64x
two-plane reference|two.?plane
CASES

# (3) tags
hasi 'observed' || fail "tag 'observed' not used"
hasi 'read from source' || fail "tag 'read from source' not used"
hasi 'inferred' || fail "tag 'inferred' not used"

# (5) register names
hasi 'DISPC_VID_ATTRIBUTES|VID[_ ]ATTRIBUTES' || fail "register VID_ATTRIBUTES missing"
for r in OVR_ATTRIBUTES DEFAULT_COLOR SYNC_LOST FIRH FIRV PIXEL_INC ROW_INC; do
    hasi "$r" || fail "register/field $r missing"
done

# (6) Torizon confirmation
grep -Fq 'TORIZON UP' "$page" || fail "page does not contain 'TORIZON UP'"

# (7) update blocks
has_heading 'update|paste' || fail "no heading containing 'update' or 'paste' (update blocks)"
grep -Fq 'platform-capabilities.md' "$page" || fail "update blocks do not mention platform-capabilities.md"
grep -Fq 'open-issues.md' "$page" || fail "update blocks do not mention open-issues.md"

# (8) board secrets
out=$("$secrets" "$page" 2>&1) ||
    fail "check-no-board-secrets: $(printf '%s' "$out" | tr '\n' ' ')"

[ "$bad" -eq 0 ] || exit 1
echo "REGDUMP-PAGE OK $base"
