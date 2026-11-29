#!/bin/sh
# Bounded repeat runs of m2scene with dated logs. See board-metrics-run-README.md.
# Stops nothing but its own children; no sudo, udev, seat or vkms.

usage() {
    echo "usage: $0 -b M2SCENE_BIN -o OUTDIR [-r REPEATS] [-f FRAMES] [-t TIMEOUT_S] [-s SAMPLER] [-- extra m2scene args]" >&2
    exit 64
}

bin=; out=; repeats=3; frames=300; tmo=120
sampler="$(dirname "$0")/proc-sample.sh"
while [ $# -gt 0 ]; do
    case $1 in
        -b) [ $# -ge 2 ] || usage; bin=$2; shift 2 ;;
        -o) [ $# -ge 2 ] || usage; out=$2; shift 2 ;;
        -r) [ $# -ge 2 ] || usage; repeats=$2; shift 2 ;;
        -f) [ $# -ge 2 ] || usage; frames=$2; shift 2 ;;
        -t) [ $# -ge 2 ] || usage; tmo=$2; shift 2 ;;
        -s) [ $# -ge 2 ] || usage; sampler=$2; shift 2 ;;
        --) shift; break ;;
        *) usage ;;
    esac
done
[ -n "$bin" ] && [ -n "$out" ] || usage
for n in "$repeats" "$frames" "$tmo"; do
    case $n in ''|*[!0-9]*) usage ;; esac
done
[ "$repeats" -ge 1 ] && [ "$tmo" -ge 1 ] || usage
[ -x "$bin" ] || { echo "$0: $bin is not executable" >&2; exit 64; }
mkdir -p "$out" || exit 64
: > "$out/summary.txt"

extra="$*"
status=0
k=1
while [ "$k" -le "$repeats" ]; do
    log=$out/run-$k.log
    {
        echo "# date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
        echo "# cmd: timeout $tmo $bin --profile generic --frames $frames $extra"
    } > "$log"

    timeout "$tmo" "$bin" --profile generic --frames "$frames" "$@" >> "$log" 2>&1 &
    tpid=$!
    target=$tpid
    # Sample the m2scene child of timeout when /proc tells us; else timeout itself.
    child=
    if [ -r "/proc/$tpid/task/$tpid/children" ]; then
        child=$(cut -d' ' -f1 "/proc/$tpid/task/$tpid/children" 2>/dev/null)
    fi
    [ -n "$child" ] && target=$child
    spid=
    if [ -r "$sampler" ]; then
        # -n is a sample count; at -i 1 that is TIMEOUT_S samples. The sampler
        # also ends by itself when the PID is gone. Output goes to run-k.proc.
        sh "$sampler" -p "$target" -i 1 -n "$tmo" -l "run-$k" >"$out/run-$k.proc" 2>/dev/null &
        spid=$!
    fi
    wait "$tpid"
    rc=$?
    [ -n "$spid" ] && wait "$spid" 2>/dev/null

    case $rc in
        0)   echo "run $k: exit 0" >> "$out/summary.txt" ;;
        2)   echo "run $k: exit 2 (not DRM master; nothing stopped)" >> "$out/summary.txt"
             status=2; break ;;
        124) echo "run $k: exit 124 (timed out after ${tmo}s)" >> "$out/summary.txt"
             [ "$status" -eq 0 ] && status=124 ;;
        *)   echo "run $k: exit $rc" >> "$out/summary.txt"
             [ "$status" -eq 0 ] && status=$rc ;;
    esac
    k=$((k + 1))
done
exit "$status"
