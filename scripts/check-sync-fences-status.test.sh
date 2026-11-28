#!/bin/sh
# Test scripts/check-sync-fences-status.sh against fixtures in a temp dir.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk=$here/check-sync-fences-status.sh
tmp=$(mktemp -d) || exit 2
trap 'rm -rf "$tmp"' EXIT
fail=0

# gen FILE LINE : sections 3..7; section 3 gets LINE (omitted when empty)
gen() {
    {
        echo "# T"; echo "## 1. x"; echo "Status: design note"
        for n in 3 4 5 6 7; do
            echo "## $n. sec"
            if [ "$n" = 3 ]; then
                if [ -n "$2" ]; then echo "$2"; fi
            else
                echo "Status: **not implemented**"
            fi
            echo "text"
        done
    } > "$1"
}
expect() { # name want_rc file grep-pattern
    out=$(sh "$chk" "$3" 2>&1); rc=$?
    if [ "$rc" != "$2" ]; then echo "FAIL $1: rc=$rc want $2"; echo "$out"; fail=1; return; fi
    if [ -n "$4" ] && ! printf '%s\n' "$out" | grep -q "$4"; then
        echo "FAIL $1: output lacks '$4'"; echo "$out"; fail=1; return
    fi
    echo "ok $1"
}

gen "$tmp/pass.md" "Status: implemented (host, vkms)."
expect pass 0 "$tmp/pass.md" "section 3: ok"
lines=$(sh "$chk" "$tmp/pass.md" | wc -l)
[ "$lines" -eq 5 ] || { echo "FAIL: $lines output lines, want 5"; fail=1; }

gen "$tmp/missing.md" ""
expect missing 1 "$tmp/missing.md" "section 3: FAIL: no Status"

gen "$tmp/hw.md" "Status: implemented (host), measured on hardware"
expect hardware 1 "$tmp/hw.md" "forbidden claim"

gen "$tmp/m1.md" "Status: implemented (host), M1 done"
expect m1 1 "$tmp/m1.md" "forbidden claim"

gen "$tmp/vocab.md" "Status: done"
expect vocab 1 "$tmp/vocab.md" "not in vocabulary"

expect missing-file 2 "$tmp/nonexistent.md" ""
exit $fail
