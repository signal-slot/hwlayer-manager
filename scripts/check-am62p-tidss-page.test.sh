#!/bin/sh
# Self-test of scripts/check-am62p-tidss-page.sh (fixture pages, host only).
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-am62p-tidss-page.sh"
[ -n "${TMPDIR:-}" ] || { echo "TMPDIR not set" >&2; exit 2; }
d=$(mktemp -d "$TMPDIR/tidss-page.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT
fail=0
# secret-shaped fixture strings are assembled here so this file stays clean
at=@ usb=USB0 ip=$(printf %s.%s.%s.%s 10 1 2 3)

# expect NAME WANT TOPIC PAGE [REASON-GREP]
expect() {
    "$chk" "$3" "$4" >"$d/out" 2>&1
    got=$?
    if [ "$got" -ne "$2" ]; then
        echo "FAIL: $1 (exit $got, want $2)"; cat "$d/out"; fail=1
    elif [ -n "$5" ] && ! grep -q "PAGE-CHECK FAIL.*$5" "$d/out"; then
        echo "FAIL: $1 (reason '$5' missing)"; cat "$d/out"; fail=1
    elif [ "$2" -eq 0 ] && ! grep -qx "PAGE-CHECK OK $3" "$d/out"; then
        echo "FAIL: $1 (no OK line)"; cat "$d/out"; fail=1
    else
        echo "ok: $1"
    fi
}

# mk TOPIC [DATE]: write a passing page and raw dir under a fresh root
n=0
mk() {
    n=$((n + 1))
    root="$d/r$n"; mkdir -p "$root"
    pg="$root/am62p-tidss-$1-${2:-2026-12-15}.md"
    mkdir -p "${pg%.md}"
    echo "raw log" >"${pg%.md}/dmesg.txt"
    printf '# Page\n\nNo M3 claim is made.\n\n## Draft rows\n\nrows\n\nTORIZON UP confirmed.\n' >"$pg"
    case $1 in
    extreme-scaling)
        printf '16x up VERDICT: PASS\n40x down VERDICT: FAIL\n64x down: not measured\nSYNC_LOST seen 0 times\nregdump read\n' >>"$pg" ;;
    overlay-only)
        printf 'TEST_ONLY ok\nVERDICT: PASS\nPrimary plane required row closed\n' >>"$pg"
        : >"${pg%.md}/shot.jpg" ;;
    rebind)
        printf 'The re-bind recovers the display.\n' >>"$pg" ;;
    esac
}

for t in extreme-scaling overlay-only rebind; do
    mk $t; expect "pass $t" 0 $t "$pg"
done

mk rebind; mv "$pg" "$root/notes.md"
expect "(a) bad file name" 1 rebind "$root/notes.md" "file name"
mk rebind 2026-12-15; rm -r "${pg%.md}"
expect "(a) raw dir missing" 1 rebind "$pg" "raw directory"
mk overlay-only; mv "$pg" "$root/am62p-tidss-rebind-2026-12-15.md"
expect "(a) topic mismatch" 1 overlay-only "$root/am62p-tidss-rebind-2026-12-15.md" "file name"

mk rebind; sed 's/^## Draft rows/## Rows/' "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(b) no draft heading" 1 rebind "$pg" "draft"
mk rebind; sed 's/TORIZON UP/Torizon is fine/' "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(c) no TORIZON UP" 1 rebind "$pg" "TORIZON UP"

mk rebind; echo "ssh root${at}board7 was used" >>"$pg"
expect "(d) secret on page" 1 rebind "$pg" "board-secrets"
mk rebind; echo "link via /dev/tty${usb}" >"${pg%.md}/console.log"
expect "(d) secret in raw text file" 1 rebind "$pg" "console.log"
mk rebind; printf '\377\330 %s \000' "$ip" >"${pg%.md}/shot.jpg"
expect "(d) binary raw file is skipped" 0 rebind "$pg"

mk extreme-scaling; grep -v '^40x' "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(e) scaling: 40x missing" 1 extreme-scaling "$pg" "40x"
mk extreme-scaling; sed 's/^16x up VERDICT: PASS/16x up/' "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(e) scaling: 16x no verdict" 1 extreme-scaling "$pg" "16x"
mk extreme-scaling; grep -v SYNC_LOST "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(e) scaling: no SYNC_LOST" 1 extreme-scaling "$pg" "SYNC_LOST"
mk extreme-scaling; grep -v regdump "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(e) scaling: no regdump" 1 extreme-scaling "$pg" "regdump"

mk overlay-only; sed 's/TEST_ONLY ok/TEST_ONLY was run/' "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(e) overlay: no TEST_ONLY result" 1 overlay-only "$pg" "TEST_ONLY"
mk overlay-only; grep -v VERDICT "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(e) overlay: no VERDICT" 1 overlay-only "$pg" "VERDICT"
mk overlay-only; grep -v 'Primary plane' "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(e) overlay: no Primary plane required" 1 overlay-only "$pg" "Primary plane"
mk overlay-only; rm "${pg%.md}/shot.jpg"
expect "(e) overlay: no jpg" 1 overlay-only "$pg" "jpg"
mk rebind; grep -v recovers "$pg" >"$pg.x" && mv "$pg.x" "$pg"
expect "(e) rebind: no recovers line" 1 rebind "$pg" "recovers"

mk rebind; echo "Display works, M3 reached." >>"$pg"
expect "(f) M3 claim" 1 rebind "$pg" "M3"

"$chk" rebind >/dev/null 2>&1; [ $? -eq 2 ] || { echo "FAIL: usage exit"; fail=1; }
"$chk" bogus "$pg" >/dev/null 2>&1; [ $? -eq 2 ] || { echo "FAIL: bad topic exit"; fail=1; }

[ "$fail" -eq 0 ] && echo "all ok"
exit "$fail"
