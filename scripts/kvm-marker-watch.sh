#!/bin/sh
# kvm-marker-watch.sh - host side of the marker-file picture hook.
# Polls the marker file written by board-hook-marker.sh. For each new line
# it waits a delay, then calls kvm-snapshot.sh PICTURE_SHOTS times (default 3)
# back to back and keeps the last shot (earlier KVM frames can be stale):
# OUTDIR/ROW-PHASE-LABEL.jpg.
# Lines already in the file at the first successful read are stale (an earlier
# run) and are skipped; only lines appended afterwards count. Stops at an A6
# line whose phase contains "end" (no picture for it unless
# HWL_MARKER_A6_END_SHOT=1), at SIGTERM/SIGINT, or after HWL_MARKER_MAX
# seconds if set.
# Usage: HWL_BOARD_CAT='<command that prints the marker file>' \
#        sh scripts/kvm-marker-watch.sh [-d DELAY] [-p POLL] OUTDIR
#   HWL_BOARD_CAT      required; run with sh -c, e.g. an ssh command
#   PICTURE_SHOTS      snapshots per marker line, back to back; only the
#                      last is kept (default 3; same variable as picture-hook.sh)
#   HWL_MARKER_DELAY   seconds to wait per line (default 20)
#   HWL_MARKER_POLL    seconds between polls (default 2)
#   HWL_MARKER_MAX     give up after this many seconds (default: never)
#   HWL_MARKER_ALL     1: do not skip lines present at start (watcher
#                      started after the run began)
#   HWL_MARKER_A6_END_SHOT  1: take a picture (after the delay) for the A6
#                      end line before stopping (default: no picture)
#   HWL_KVM_SNAPSHOT   snapshot command (default: kvm-snapshot.sh beside
#                      this script); gets OUT.jpg as its only argument
# Exit: 0 stopped (A6 end, signal or max), 2 usage. Pictures are named by
# the marker fields; judge them later with camera-check.py.
here=$(cd "$(dirname "$0")" && pwd)
delay=${HWL_MARKER_DELAY:-20}
poll=${HWL_MARKER_POLL:-2}
shots=${PICTURE_SHOTS:-3}
usage() { echo "kvm-marker-watch: usage: kvm-marker-watch.sh [-d DELAY] [-p POLL] OUTDIR" >&2; exit 2; }
while getopts d:p: o; do
    case $o in
    d) delay=$OPTARG ;;
    p) poll=$OPTARG ;;
    *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -eq 1 ] || usage
out=$1
for v in "$delay" "$poll" "${HWL_MARKER_MAX:-0}"; do
    case $v in '' | *[!0-9]*) echo "kvm-marker-watch: numbers must be non-negative integers" >&2; exit 2 ;; esac
done
case $shots in '' | 0* | *[!0-9]*) echo "kvm-marker-watch: PICTURE_SHOTS must be a positive integer" >&2; exit 2 ;; esac
[ -n "${HWL_BOARD_CAT:-}" ] || { echo "kvm-marker-watch: HWL_BOARD_CAT is not set" >&2; exit 2; }
snap=${HWL_KVM_SNAPSHOT:-$here/kvm-snapshot.sh}
mkdir -p "$out" || exit 2
tmp=$(mktemp "${TMPDIR:-/tmp}/kvm-marker.XXXXXX") || exit 1
stop=0
trap 'rm -f "$tmp"' EXIT
trap 'stop=1' TERM INT

# nap SECS: sleep that a signal interrupts.
nap() {
    [ "$1" -gt 0 ] || return 0
    sleep "$1" &
    wait $!
}

shoot() { # NAME
    n=1
    while [ "$n" -lt "$shots" ]; do
        sh -c "$snap \"\$1\"" _ "$out/$1.shot.tmp" >/dev/null 2>&1 || echo "kvm-marker-watch: $1: shot $n failed" >&2
        rm -f "$out/$1.shot.tmp"
        n=$((n + 1))
    done
    if sh -c "$snap \"\$1\"" _ "$out/$1.jpg" >/dev/null 2>&1; then
        echo "kvm-marker-watch: saved $out/$1.jpg"
    else
        echo "kvm-marker-watch: $1: last shot ($shots) failed" >&2
    fi
}

done_n=0
based=0
[ "${HWL_MARKER_ALL:-0}" != 1 ] || based=1
started=$(date +%s)
while [ "$stop" -eq 0 ]; do
    if [ "${HWL_MARKER_MAX:-0}" -gt 0 ] && [ $(($(date +%s) - started)) -ge "$HWL_MARKER_MAX" ]; then
        echo "kvm-marker-watch: HWL_MARKER_MAX reached" >&2
        break
    fi
    if sh -c "$HWL_BOARD_CAT" > "$tmp" 2>/dev/null; then
        # only complete lines count: drop a trailing partial one
        total=$(grep -c '' "$tmp")
        [ -z "$(tail -c 1 "$tmp")" ] || total=$((total - 1))
        if [ "$based" -eq 0 ]; then
            # lines left from an earlier run: skip them
            based=1
            done_n=$total
            [ "$total" -eq 0 ] || echo "kvm-marker-watch: ignoring $total stale line(s) present at start" >&2
        fi
        # file truncated or recreated (new run): read it from the top
        [ "$total" -ge "$done_n" ] || done_n=0
        while [ "$stop" -eq 0 ] && [ "$done_n" -lt "$total" ]; do
            done_n=$((done_n + 1))
            line=$(sed -n "${done_n}p" "$tmp")
            set -f # no glob expansion of board-supplied fields
            set -- $line
            set +f
            [ $# -eq 4 ] || { echo "kvm-marker-watch: skipping malformed line $done_n" >&2; continue; }
            row=$2 phase=$3 label=$4
            # fields become part of a host file name: allow only safe characters
            bad=0
            for f in "$row" "$phase" "$label"; do
                case $f in '' | . | .. | *[!A-Za-z0-9._-]*) bad=1 ;; esac
            done
            [ "$bad" -eq 0 ] || { echo "kvm-marker-watch: skipping unsafe line $done_n" >&2; continue; }
            case $row:$phase in
            A6:*end*) [ "${HWL_MARKER_A6_END_SHOT:-0}" = 1 ] || { echo "kvm-marker-watch: A6 end seen, stopping"; stop=1; break; } ;;
            esac
            nap "$delay"
            [ "$stop" -eq 0 ] || break
            name=$row-$phase
            [ "$label" = - ] || name=$name-$label
            shoot "$name"
            case $row:$phase in
            A6:*end*) echo "kvm-marker-watch: A6 end seen, stopping"; stop=1; break ;;
            esac
        done
    fi
    [ "$stop" -eq 0 ] || break
    nap "$poll"
done
exit 0
