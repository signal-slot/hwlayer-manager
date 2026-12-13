#!/bin/sh
# Bounded repeat runs of m2scene with dated logs. See board-metrics-run-README.md.
# Stops nothing but its own children, unless -g STATEFILE is given: then it
# stops and restores the display units of display-guard.sh around the whole
# set of runs. No sudo, udev, seat or vkms.

usage() {
    echo "usage: $0 -b M2SCENE_BIN -o OUTDIR [-r REPEATS] [-f FRAMES] [-t TIMEOUT_S] [-s SAMPLER] [-g STATEFILE] [-d DISPLAY_GUARD] [-- extra m2scene args]" >&2
    exit 64
}

bin=; out=; repeats=3; frames=300; tmo=120
sampler="$(dirname "$0")/proc-sample.sh"
gstate=; guard="$(dirname "$0")/display-guard.sh"
while [ $# -gt 0 ]; do
    case $1 in
        -b) [ $# -ge 2 ] || usage; bin=$2; shift 2 ;;
        -o) [ $# -ge 2 ] || usage; out=$2; shift 2 ;;
        -r) [ $# -ge 2 ] || usage; repeats=$2; shift 2 ;;
        -f) [ $# -ge 2 ] || usage; frames=$2; shift 2 ;;
        -t) [ $# -ge 2 ] || usage; tmo=$2; shift 2 ;;
        -s) [ $# -ge 2 ] || usage; sampler=$2; shift 2 ;;
        -g) [ $# -ge 2 ] || usage; gstate=$2; shift 2 ;;
        -d) [ $# -ge 2 ] || usage; guard=$2; shift 2 ;;
        --) shift; break ;;
        *) usage ;;
    esac
done
[ -n "$bin" ] && [ -n "$out" ] || usage
for n in "$repeats" "$frames" "$tmo"; do
    case $n in ''|*[!0-9]*) usage ;; esac
done
[ "$repeats" -ge 1 ] && [ "$tmo" -ge 1 ] || usage
if [ -n "$gstate" ]; then
    case $gstate in
        */../*|*/..) usage ;;
        /tmp/?*) ;;
        *) usage ;;
    esac
    [ -r "$guard" ] || { echo "$0: $guard is not readable" >&2; exit 64; }
fi
[ -x "$bin" ] || { echo "$0: $bin is not executable" >&2; exit 64; }
mkdir -p "$out" || exit 64
: > "$out/summary.txt"

extra="$*"
status=0
tpid=; spid=
restored=0

# Guarded mode: restore the display units once, log it, check each is active.
# Sets gfail=1 if the restore failed or a unit is not active.
guard_restore() {
    [ "$restored" -eq 0 ] || return 0
    restored=1
    gfail=0
    sh "$guard" restore "$gstate" >> "$out/restore.log" 2>&1 || gfail=1
    if [ -r "$gstate" ] && command -v systemctl > /dev/null 2>&1; then
        while IFS= read -r u; do
            [ -n "$u" ] || continue
            st=$(systemctl is-active "$u" 2>/dev/null)
            echo "is-active $u: ${st:-unknown}" >> "$out/restore.log"
            [ "$st" = active ] || gfail=1
        done < "$gstate"
    fi
    if [ "$gfail" -eq 0 ]; then
        echo "display-guard: restore ok" >> "$out/summary.txt"
    else
        echo "display-guard: restore FAILED" >> "$out/summary.txt"
    fi
}

# finish CODE: leave; in guarded mode restore first and exit 70 if that failed.
finish() {
    if [ -n "$gstate" ]; then
        guard_restore
        [ "$gfail" -eq 0 ] || exit 70
    fi
    exit "$1"
}

if [ -n "$gstate" ]; then
    on_sig() {
        [ -n "$tpid" ] && kill -TERM "$tpid" 2>/dev/null
        [ -n "$spid" ] && kill -TERM "$spid" 2>/dev/null
        finish "$1"
    }
    trap 'on_sig 129' HUP
    trap 'on_sig 130' INT
    trap 'on_sig 143' TERM
    : > "$out/restore.log"
    gs=$(sh "$guard" stop "$gstate" 2>&1); grc=$?
    printf '%s\n' "$gs" >> "$out/restore.log"
    if [ "$grc" -ne 0 ]; then
        echo "display-guard: stop FAILED" >> "$out/summary.txt"
        finish 70
    fi
    case $gs in
        *no-systemd*) echo "display-guard: no-systemd" >> "$out/summary.txt" ;;
        *"DISPLAY-GUARD stopped "*)
            n=$(printf '%s\n' "$gs" | grep -c '^DISPLAY-GUARD stopped ')
            echo "display-guard: stopped $n unit(s)" >> "$out/summary.txt" ;;
        *) echo "display-guard: none" >> "$out/summary.txt" ;;
    esac
fi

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
        2)   if [ -n "$gstate" ]; then
                 echo "run $k: exit 2 (not DRM master; display units were stopped by -g)" >> "$out/summary.txt"
             else
                 echo "run $k: exit 2 (not DRM master; nothing stopped)" >> "$out/summary.txt"
             fi
             status=2; break ;;
        124) echo "run $k: exit 124 (timed out after ${tmo}s)" >> "$out/summary.txt"
             [ "$status" -eq 0 ] && status=124 ;;
        *)   echo "run $k: exit $rc" >> "$out/summary.txt"
             [ "$status" -eq 0 ] && status=$rc ;;
    esac
    k=$((k + 1))
done
finish "$status"
