#!/usr/bin/env bash
# Fixture test: check-no-farm-ids.sh on NanoKVM- and STM32MP257-shaped text.
# Run: bash scripts/check-no-farm-ids-stm32.test.sh
# Each case builds a throwaway git repository under $TMPDIR holding a copy of
# the checker plus one file; the real repository is never touched.  All values
# are made up (.invalid hosts, placeholder ids) and are assembled from pieces
# so this file stays clean for the checker itself.
#
# Scope: the checker claims board addresses, .ts.net names, UART paths, ssh
# targets, MACs and credentials.  It does NOT claim lease/agent ids, relay
# ids or resource ids; those are KNOWN GAPS (see the end), recorded as cases
# that report but never fail the test.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-no-farm-ids.sh
base=${TMPDIR:-$here/../.tmp}
mkdir -p "$base"
root=$(mktemp -d "$base/nfi-stm32.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
repo=$root/r
fail=0

# Made-up pieces.
ip="10.77.1.""9"
ts="kvm-a1.tailnet9.ts"".net"
tok="to""ken=zz9plural"
pw="pass""word: s3cretvalue"
mac="02:11:22:33:44:""55"
tty="/dev/tty""USB4"
ssht="ssh root@""dk-board"
lease="lease-0000aaaa-1111-bbbb-2222-cccc33334444"
agent="agent-01a2ffff-0000-7000-8000-000000000000"
relay="NanoKVM-ZZ99"
resid="resource:kvm-stm32mp257f-dk"

build() { # CONTENT ; leaves checker output in $root/out, status in $got
    rm -rf "$repo"
    mkdir -p "$repo/scripts" "$repo/docs"
    cp "$script" "$repo/scripts/"
    printf '%s\n' "$1" >"$repo/docs/f.md"
    (cd "$repo" && git init -q . && git add . &&
        bash scripts/check-no-farm-ids.sh >"$root/out" 2>&1)
    got=$?
}

# frun NAME WANT CONTENT [PATTERN]   (WANT = checker exit status)
frun() {
    local name=$1 want=$2 pat=${4:-} got
    build "$3"
    if [ "$got" -eq "$want" ] && { [ -z "$pat" ] || grep -q -- "$pat" "$root/out"; }; then
        echo "ok   $name"
    else
        echo "FAIL $name: want $want ($pat) got $got"
        cat "$root/out"
        fail=1
    fi
}

# --- Expected FAIL: shapes the checker claims -------------------------------
frun kvm-url-with-ip 1 "MCP relay: http://$ip:8080/mcp/$relay" "== IPv4 address =="
frun kvm-url-tsnet 1 "relay https://$ts/mcp (resource id: kvm-stm32mp257f-dk)" "== .ts.net name =="
frun relay-token-in-url 1 "curl 'https://relay.invalid/mcp?$tok'" "== credential =="
frun kvm-password 1 "NanoKVM login $pw" "== credential =="
frun board-mac 1 "STM32MP257F-DK eth0 $mac" "== MAC address =="
frun console-uart 1 "console of the DK: $tty" "== serial/UART path =="
frun ssh-to-board 1 "run: $ssht uname -a" "== user@host ssh target =="
frun ip-next-to-resource-id 1 "$resid reachable at http://$ip/" "== IPv4 address =="

# --- Expected PASS: clean STM32MP257 doc text --------------------------------
frun plan-resource-ids 0 "Board: resource:stm32mp257f-dk, KVM resource:kvm-stm32mp257f-dk,
console resource:stm32mp257f-dk-console, reset resource:stm32mp257f-dk-reset." "check-no-farm-ids: clean"
frun placeholders 0 "Console: /dev/tty""USB<n>; ssh root@<board> from the host; relay at https://relay.invalid/mcp" "check-no-farm-ids: clean"
frun doc-ranges 0 "Use 192.0.2.""10 or 203.0.113.""5 for examples; connector HDMI-A-1, plane 34, kernel 6.6.157." "check-no-farm-ids: clean"
frun no-secret-wording 0 "The KVM relay returned HTTP 404; token handling is described in the runbook." "check-no-farm-ids: clean"

# --- KNOWN GAPS: shapes a STM32 doc could contain that the checker misses ----
# Today they pass the checker.  A gap case never fails the test; it prints
# 'gap' while open and 'GAP CLOSED' once the checker catches it (then move it
# to the FAIL block above).
gap() { # NAME CONTENT
    local got
    build "$2"
    if [ "$got" -eq 0 ]; then echo "gap  $1 (checker passes it)"; else echo "GAP CLOSED  $1"; fi
}
gap lease-id "lease $lease granted on the DK"
gap agent-id "run by $agent"
gap nanokvm-relay-id "capture via $relay"
gap resource-id-next-to-url "https://relay.invalid/r/$relay  ($resid)"
gap bare-hostname-no-tld "the board answers as dk-board7 on the lab net"

[ "$fail" -eq 0 ] && echo "check-no-farm-ids-stm32: all expected cases ok"
exit "$fail"
