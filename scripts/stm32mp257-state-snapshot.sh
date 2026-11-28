#!/bin/sh
# stm32mp257-state-snapshot.sh - read-only display-state snapshot of the
# STM32MP257F-DK over ssh. Runs on the HOST. See stm32mp257-state-snapshot-README.md.
#   STM32MP257_SSH_TARGET=<ssh target> stm32mp257-state-snapshot.sh OUTDIR
# STM32MP257_SSH replaces the ssh command (tests). Nothing is stopped or written
# on the board; the target is never written to a file.
set -u
usage() { echo "usage: STM32MP257_SSH_TARGET=<ssh target> $0 OUTDIR" >&2; exit 2; }
[ $# -eq 1 ] || usage
OUT=$1
[ -n "${STM32MP257_SSH_TARGET:-}" ] || { echo "STM32MP257_SSH_TARGET is not set" >&2; exit 2; }
SSH=${STM32MP257_SSH:-ssh -o BatchMode=yes -o ConnectTimeout=10}
mkdir -p "$OUT" || exit 1

rc_all=0
# section NAME REMOTE-COMMAND: one file per section; a failed command leaves
# a '# unavailable (rc=N)' line, never an address (ssh stderr is dropped).
section() {
    name=$1
    cmd=$2
    # shellcheck disable=SC2086
    if $SSH "$STM32MP257_SSH_TARGET" "$cmd" >"$OUT/$name.txt" 2>/dev/null; then
        :
    else
        rc=$?
        echo "# unavailable (rc=$rc)" >>"$OUT/$name.txt"
        rc_all=1
    fi
}

# Host UTC time (the board clock is not NTP-synchronised).
date -u +%Y-%m-%dT%H:%M:%SZ >"$OUT/host-utc.txt"
section uname 'uname -r'
section drm-debugfs 'n=0; for f in /sys/kernel/debug/dri/*/state; do [ -r "$f" ] || continue; echo "== $f"; cat "$f"; n=1; done; [ $n = 1 ] || { echo "# debugfs state not readable"; exit 1; }'
section modetest-connectors 'command -v modetest >/dev/null 2>&1 || { echo "# modetest not installed"; exit 1; }; modetest -c'
section modetest-planes 'command -v modetest >/dev/null 2>&1 || { echo "# modetest not installed"; exit 1; }; modetest -p'
section connectors 'for c in /sys/class/drm/card*-*; do [ -r "$c/status" ] || continue; echo "$(basename "$c") $(cat "$c/status")"; done'
section services 'systemctl is-active weston-graphical-session seatd-weston'
section dmesg 'dmesg 2>&1 | grep -Ei "ltdc|dsi|adv75|lvds" || true'
exit $rc_all
