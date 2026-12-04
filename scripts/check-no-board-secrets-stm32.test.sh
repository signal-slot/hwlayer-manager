#!/usr/bin/env bash
# Fixture test: the secret checks must catch NanoKVM- and STM32MP257-shaped leaks.
# Run: bash scripts/check-no-board-secrets-stm32.test.sh
#
# Each case builds a throwaway git repository under $TMPDIR with copies of
# scripts/check-no-board-secrets.sh and scripts/check-no-farm-ids.sh and one
# small doc fixture shaped like docs/platform-capabilities.md (STM32MP257 section) or a session
# file. Both checks run on it. It never touches the real repository.
#
# Expectation per check: "pass" (exit 0), "fail" (exit 1) or "gap". "gap"
# means: the shape is forbidden by the project rule, but the check does not
# catch it today (exit 0). A gap is NOT an error. If a check starts to catch a
# gap, the case fails so that the marker is removed.
# Known gaps are listed in the summary. Do not hide them by editing the
# fixtures; change the check script in its own task.
#
# Fake values use documentation ranges (192.0.2.x, example.invalid) and
# obviously fake ids. They are assembled from pieces, so this file itself
# stays clean for both checks.

here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "${TMPDIR:-$PWD/.tmp}"
root=$(mktemp -d "${TMPDIR:-$PWD/.tmp}/stm32-secrets-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
repo=$root/r
fail=0
gaps=()

ip="192.0.2.""10"
relay="http://kvm.example.""invalid:8080/mcp"
relay_ip="http://192.0.2.""11:8080/mcp"
ssh_target="ssh root""@stm32-board7 true"
ssh_example="ssh root""@board.example.""invalid true"
tty="/dev/tty""ACM0"
lease="00000000-0000-4000-8000-""000000000001"

# judge LABEL EXPECT EXIT_STATUS OUTPUT_FILE
judge() {
    local label=$1 want=$2 got=$3 out=$4
    case $want in
    pass) [ "$got" -eq 0 ] && { echo "ok   $label (clean)"; return; } ;;
    fail) [ "$got" -eq 1 ] && { echo "ok   $label (caught)"; return; } ;;
    gap)
        if [ "$got" -eq 0 ]; then
            echo "gap  $label (forbidden shape not caught)"
            gaps+=("$label")
            return
        fi
        echo "FAIL $label: marked as gap, but the check now catches it; change the case to 'fail'"
        cat "$out"
        fail=1
        return
        ;;
    esac
    echo "FAIL $label: want $want, got exit $got"
    cat "$out"
    fail=1
}

# case_run NAME BOARD_SECRETS_EXPECT FARM_IDS_EXPECT FILE CONTENT
case_run() {
    local name=$1 want_bs=$2 want_fi=$3 file=$4 content=$5 got_bs got_fi
    rm -rf "$repo"
    mkdir -p "$repo/scripts" "$repo/$(dirname "$file")"
    cp "$here/check-no-board-secrets.sh" "$here/check-no-farm-ids.sh" "$repo/scripts/"
    printf '%s\n' "$content" >"$repo/$file"
    (
        cd "$repo" || exit 2
        git init -q -b trunk . &&
            git config user.email t@example.invalid &&
            git config user.name t &&
            git add . &&
            git commit -q -m fixture
    ) || { echo "FAIL $name: fixture repository setup"; fail=1; return; }
    # No main branch exists, so check-no-board-secrets.sh scans all of HEAD.
    (cd "$repo" && sh scripts/check-no-board-secrets.sh >"$root/out-bs" 2>&1)
    got_bs=$?
    (cd "$repo" && bash scripts/check-no-farm-ids.sh >"$root/out-fi" 2>&1)
    got_fi=$?
    judge "$name/board-secrets" "$want_bs" "$got_bs" "$root/out-bs"
    judge "$name/farm-ids" "$want_fi" "$got_fi" "$root/out-fi"
}

kvm_doc='# STM32MP257F-DK KVM
The KVM capture is read through the relay. The relay URL is not recorded here.
Board address: <board> (not recorded). Console: /dev/ttyUSB<n> (not recorded).
Verdict 2026-11-29T10:00Z: capture returns a frame, camera-check reads it.'
session_doc='# Session C
Plane 34 scaling: not run. Plane 42 NV12: not run.
Run on host UTC 2026-11-29T10:30Z. Connect with ssh torizon@<board>.'

# Clean fixtures.
case_run clean-kvm pass pass docs/observed/stm32mp257-kvm.md "$kvm_doc"
case_run clean-session pass pass docs/stm32mp257-session.md "$session_doc"
case_run clean-example-address pass pass docs/x.md "mail dev@example.invalid about it"

# Fake board address in an RFC 5737 range (192.0.2.x). Both checks allow
# these ranges as documentation placeholders on purpose, so it passes both.
case_run fake-ip pass pass docs/observed/stm32mp257-kvm.md "$kvm_doc
Board at $ip."

# Leaks that both checks must catch.
case_run tty-path fail fail docs/stm32mp257-session.md "$session_doc
Console read from $tty."
case_run ssh-target fail fail docs/stm32mp257-session.md "$session_doc
Ran: $ssh_target"

# Relay URL with a port. Both checks allow RFC 5737 addresses (192.0.2.x)
# on purpose, so an IP in that range passes both.
case_run relay-url-ip pass pass docs/observed/stm32mp257-kvm.md "$kvm_doc
Relay: $relay_ip"
# A relay URL with a host name has no address, so neither check has a pattern.
case_run relay-url-host gap gap docs/observed/stm32mp257-kvm.md "$kvm_doc
Relay: $relay"

# check-no-farm-ids.sh flags an ssh command line even when the host is on
# example.invalid; check-no-board-secrets.sh allows any host ending in
# .invalid as a documentation placeholder on purpose.
case_run ssh-example-invalid pass fail docs/stm32mp257-session.md "$session_doc
Ran: $ssh_example"

# Lease-id-shaped token (a UUID). Neither check has a pattern for it.
case_run lease-id gap gap docs/stm32mp257-session.md "$session_doc
Lease: $lease"

if [ "${#gaps[@]}" -gt 0 ]; then
    echo "known gaps (shapes the project rule forbids, not caught today):"
    printf '  %s\n' "${gaps[@]}"
fi
if [ "$fail" -ne 0 ]; then
    echo "check-no-board-secrets-stm32.test: FAILED" >&2
    exit 1
fi
echo "check-no-board-secrets-stm32.test: all cases behaved as expected"
