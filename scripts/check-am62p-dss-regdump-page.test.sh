#!/bin/sh
# Self-test of scripts/check-am62p-dss-regdump-page.sh (fixture pages, host only).
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-am62p-dss-regdump-page.sh"
[ -n "${TMPDIR:-}" ] || { echo "TMPDIR not set" >&2; exit 2; }
d=$(mktemp -d "$TMPDIR/dss-regdump-page.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT
fail=0
# secret-shaped fixture strings are assembled here so this file stays clean
at=@ ip=$(printf %s.%s.%s.%s 10 1 2 3)

# expect NAME WANT PAGE [REASON-GREP]
expect() {
    "$chk" "$3" >"$d/out" 2>&1
    got=$?
    if [ "$got" -ne "$2" ]; then
        echo "FAIL: $1 (exit $got, want $2)"; cat "$d/out"; fail=1
    elif [ -n "$4" ] && ! grep -q "REGDUMP-PAGE FAIL.*$4" "$d/out"; then
        echo "FAIL: $1 (reason '$4' missing)"; cat "$d/out"; fail=1
    elif [ "$2" -eq 0 ] && ! grep -q '^REGDUMP-PAGE OK ' "$d/out"; then
        echo "FAIL: $1 (no OK line)"; cat "$d/out"; fail=1
    else
        echo "ok: $1"
    fi
}

# mk: write a passing page under a fresh root, path in $pg
n=0
mk() {
    n=$((n + 1))
    root="$d/r$n"; mkdir -p "$root"
    pg="$root/am62p-dss-regdump-${1:-2026-12-16}.md"
    cat >"$pg" <<'PAGE'
# AM62P DSS register dumps

Cells are tagged observed, read from source or inferred.
Registers: DISPC_VID_ATTRIBUTES, OVR_ATTRIBUTES, OVR_DEFAULT_COLOR,
VP_IRQSTATUS SYNC_LOST, FIRH, FIRV, PIXEL_INC, ROW_INC.

## Case overlay-only 400x240

REGDUMP VID2_ATTRIBUTES 0x00000001 (observed)

## Case overlay-only full screen

REGDUMP VID2_ATTRIBUTES 0x00000001 (observed)

## Case 16x upscale

REGDUMP VID2_FIRH 0x00001000 (observed)

## Case 40x downscale

REGDUMP SKIP: no python3 on the image (observed)

## Case 64x downscale

Decoded output:

```
VID2 xinc=64 (inferred)
```

## Case two-plane reference

REGDUMP VID1_ATTRIBUTES 0x00000001 (observed)

## Update blocks

Paste into platform-capabilities.md (AM62P row) and open-issues.md.

TORIZON UP
PAGE
}

# drop NAME-GREP: delete lines matching ERE in $pg
drop() { grep -Ev "$1" "$pg" >"$pg.x"; mv "$pg.x" "$pg"; }
# sub SED-EXPR: apply a sed edit to $pg
sub() { sed "$1" "$pg" >"$pg.x"; mv "$pg.x" "$pg"; }

mk; expect "pass" 0 "$pg"
mk 2026-12-16; sub 's/^## Case 40x downscale/## 40x DOWNSCALE/'
expect "pass: heading wording varies" 0 "$pg"

# (1) file name
mk; mv "$pg" "$root/notes.md"; expect "(1) no date in name" 1 "$root/notes.md" "file name"
mk 2026-13-45; expect "(1) invalid date" 1 "$pg" "file name"
expect "missing page" 1 "$d/nothing.md" "not found"

# (2) one heading missing per case
mk; drop '^## Case overlay-only 400x240'; expect "(2) no 400x240 heading" 1 "$pg" "overlay-only 400x240"
mk; drop '^## Case overlay-only full'; expect "(2) no full screen heading" 1 "$pg" "full screen"
mk; drop '^## Case 16x'; expect "(2) no 16x heading" 1 "$pg" "16x upscale"
mk; drop '^## Case 40x'; expect "(2) no 40x heading" 1 "$pg" "40x downscale"
mk; drop '^## Case 64x'; expect "(2) no 64x heading" 1 "$pg" "64x downscale"
mk; drop '^## Case two-plane'; expect "(2) no two-plane heading" 1 "$pg" "two-plane"
# 400x240 must not satisfy the 40x case
mk; drop '^## Case 40x'; expect "(2) 400x240 does not count as 40x" 1 "$pg" "40x downscale"

# (3) tags
mk; sub 's/observed/seen/g'; expect "(3) no observed" 1 "$pg" "observed"
mk; sub 's/read from source/found/'; expect "(3) no read from source" 1 "$pg" "read from source"
mk; sub 's/inferred/guessed/g'; expect "(3) no inferred" 1 "$pg" "inferred"

# (4) per case: no REGDUMP line, bare SKIP
mk; drop '^REGDUMP VID2_FIRH'; expect "(4) 16x without REGDUMP" 1 "$pg" "case '16x upscale'"
mk; sub 's/^REGDUMP SKIP: .*/REGDUMP SKIP/'; expect "(4) SKIP without reason" 1 "$pg" "case '40x downscale'"
mk; drop '^```'; expect "(4) decoded without block" 1 "$pg" "case '64x downscale'"
mk; sub 's/^REGDUMP VID1_ATTRIBUTES.*/REGDUMP SKIP/'; expect "(4) two-plane bare SKIP" 1 "$pg" "case 'two-plane reference'"
# a REGDUMP line in another case does not help
mk; drop '^REGDUMP VID1_ATTRIBUTES'; expect "(4) two-plane empty" 1 "$pg" "case 'two-plane reference'"

# (5) register names
for r in OVR_ATTRIBUTES DEFAULT_COLOR SYNC_LOST FIRH FIRV PIXEL_INC ROW_INC; do
    mk; sub "s/$r/XX/g"; expect "(5) no $r" 1 "$pg" "$r"
done
mk; sub 's/DISPC_VID_ATTRIBUTES/X/; s/VID2_ATTRIBUTES/X/; s/VID1_ATTRIBUTES/X/'
expect "(5) no VID_ATTRIBUTES" 1 "$pg" "VID_ATTRIBUTES"

# (6) TORIZON UP
mk; sub 's/TORIZON UP/Torizon is fine/'; expect "(6) no TORIZON UP" 1 "$pg" "TORIZON UP"

# (7) update blocks
mk; sub 's/platform-capabilities.md/platform table/'; expect "(7) no platform-capabilities.md" 1 "$pg" "platform-capabilities.md"
mk; sub 's/open-issues.md/the issue list/'; expect "(7) no open-issues.md" 1 "$pg" "open-issues.md"
mk; sub 's/^## Update blocks/## Rows/'; expect "(7) no update heading" 1 "$pg" "update"

# (8) secrets
mk; echo "ssh root${at}board7 was used" >>"$pg"; expect "(8) secret on page" 1 "$pg" "board-secrets"
mk; echo "target $ip" >>"$pg"; expect "(8) address on page" 1 "$pg" "board-secrets"

[ "$fail" -eq 0 ] && echo "ALL PASS"
exit "$fail"
