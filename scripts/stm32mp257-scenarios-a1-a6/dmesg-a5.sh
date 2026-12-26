#!/bin/bash
# dmesg-a5.sh before|after OUTDIR: save one board dmesg read as OUTDIR/dmesg-a5-<when>.txt
# (plain dmesg output, the two inputs of scripts/dmesg-ltdc-diff.py).
# Environment: BOARD_SSH (required), BOARD_SUDO (optional prefix, e.g. "sudo -n").
set -u
when=${1:-}; out=${2:-}
case $when in before|after) ;; *) echo "usage: dmesg-a5.sh before|after OUTDIR" >&2; exit 2 ;; esac
[ -n "$out" ] || { echo "usage: dmesg-a5.sh before|after OUTDIR" >&2; exit 2; }
[ -n "${BOARD_SSH:-}" ] || { echo "dmesg-a5: BOARD_SSH is not set" >&2; exit 2; }
mkdir -p "$out" || exit 2
# A read right after the last commit can miss a late warning (docs/stm32mp257-ltdc-recovery-source.md): the
# "after" read waits DMESG_SETTLE seconds (default 5).
[ "$when" = after ] && sleep "${DMESG_SETTLE:-5}"
ssh -o BatchMode=yes "$BOARD_SSH" "${BOARD_SUDO:-} dmesg" > "$out/dmesg-a5-$when.txt" || { echo "dmesg-a5: read failed" >&2; exit 1; }
echo "DMESG a5 $when $(date -u +%Y-%m-%dT%H:%M:%SZ) $(wc -l < "$out/dmesg-a5-$when.txt") lines -> $out/dmesg-a5-$when.txt"
