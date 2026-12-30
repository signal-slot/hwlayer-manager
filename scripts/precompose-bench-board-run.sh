#!/bin/sh
# precompose-bench-board-run.sh: one set of repeated `drm-harness
# precompose-bench` runs on a board, with the CPU conditions recorded around it
# and the governor restored on every exit. See
# precompose-bench-board-run-README.md. POSIX sh (dash, busybox ash).
# Exit: 0 all runs passed; 1 a run or a step failed; 2 usage or refusal;
# 3 the governor could not be restored; 128+N stopped by signal N.

usage() {
    cat <<'EOF'
usage: precompose-bench-board-run.sh --harness <drm-harness> --out <dir> --label <name>
           [--conditions <script>] [--runs <N>] [--cpu <N>] [--pin-governor]
           [--interval <seconds>] [-- <precompose-bench arguments>]
  --harness       the drm-harness binary
  --out           output directory (created if missing)
  --label         set label, [A-Za-z0-9_.-], not starting with - or .
  --conditions    precompose-board-conditions.sh [default: beside this script]
  --runs          number of runs [default: 5]
  --cpu           run on this CPU with taskset, if taskset exists
  --pin-governor  pin the performance governor of that CPU (needs --cpu)
  --interval      sampling interval in seconds [default: 1]
EOF
}
die() { echo "precompose-bench-board-run: $1" >&2; exit 2; }
is_uint() { case $1 in '' | *[!0-9]*) return 1 ;; esac; return 0; }

here=$(cd "$(dirname "$0")" && pwd) || exit 2
harness=; cond=$here/precompose-board-conditions.sh; out=; label=
runs=5; cpu=; pin=no; interval=1
while [ $# -gt 0 ]; do
    case $1 in
        --) shift; break ;;
        -h | --help) usage; exit 0 ;;
        --pin-governor) pin=yes; shift; continue ;;
        --harness | --conditions | --out | --label | --runs | --cpu | --interval)
            [ $# -ge 2 ] || die "$1 needs a value" ;;
        *) usage >&2; die "unknown argument: $1" ;;
    esac
    case $1 in
        --harness) harness=$2 ;;
        --conditions) cond=$2 ;;
        --out) out=$2 ;;
        --label) label=$2 ;;
        --runs) runs=$2 ;;
        --cpu) cpu=$2 ;;
        --interval) interval=$2 ;;
    esac
    shift 2
done
# "$@" is now what follows `--`.

[ -n "$harness" ] || die "--harness is required"
[ -n "$out" ] || die "--out is required"
[ -n "$label" ] || die "--label is required"
case $label in
    -* | .* | *[!A-Za-z0-9_.-]*) die "bad --label: $label" ;;
esac
is_uint "$runs" && [ "$runs" -ge 1 ] || die "--runs must be a positive number"
[ -z "$cpu" ] || is_uint "$cpu" || die "--cpu must be a CPU number"
[ "$pin" = no ] || [ -n "$cpu" ] || die "--pin-governor needs --cpu"
case $interval in
    *[!0-9.]* | *.*.*) die "--interval must be a number of seconds" ;;
    *[1-9]*) ;;
    *) die "--interval must be greater than 0" ;;
esac
case $harness in */*) ;; *) harness=./$harness ;; esac
[ -f "$harness" ] && [ -x "$harness" ] || die "not an executable file: $harness"
[ -f "$cond" ] || die "conditions script not found: $cond"
# A sleep that rejects the interval would turn the sampler into a busy loop.
sleep "$interval" 2>/dev/null || die "sleep does not accept --interval $interval"

mkdir -p "$out" || die "cannot create $out"
p=$out/$label
for f in "$p"-run*.log "$p"-run*.err "$p"-meta.txt "$p"-snap-before.txt \
    "$p"-snap-after.txt "$p"-sample.txt "$p"-pin.txt "$p"-state.txt \
    "$p"-restore.txt "$p".DONE; do
    if [ -e "$f" ]; then die "$out already holds logs of label $label (${f##*/})"; fi
done
meta=$p-meta.txt
# noclobber: of two runners started with the same label, only one goes on.
(set -C; : >"$meta") 2>/dev/null || die "cannot create $meta"

note() { printf '%s\n' "$1" >>"$meta"; }
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }

status=error
runs_ok=0
bpid=      # the running bench
spid=      # the sampler
pinned=no  # pin was attempted, so restore is due

# Stops only the two processes this script started.
finish() {
    rc=$?
    trap '' INT TERM HUP
    trap - EXIT
    [ "$bpid" != pending ] || bpid=$!
    [ "$spid" != pending ] || spid=$!
    [ -z "$spid" ] || kill "$spid" 2>/dev/null
    [ -z "$bpid" ] || kill "$bpid" 2>/dev/null

    # Restore before waiting for anything: a bench stuck in the kernel must
    # not leave the governor pinned.
    restore=not-pinned
    if [ "$pinned" = yes ] && [ -s "$p-state.txt" ]; then
        if sh "$cond" restore "$p-state.txt" >"$p-restore.txt"; then
            restore=ok
        else
            restore=failed
            echo "precompose-bench-board-run: governor NOT restored, see $p-state.txt" >&2
            status=restore-failed
            rc=3
        fi
    fi
    note "restore=$restore"

    if [ -n "$bpid" ]; then
        n=0
        while [ "$n" -lt 5 ] && kill -0 "$bpid" 2>/dev/null; do
            sleep 1
            n=$((n + 1))
        done
        kill -9 "$bpid" 2>/dev/null
        wait "$bpid" 2>/dev/null
        note "run$run.end=$(now) stopped"
    fi
    [ -z "$spid" ] || wait "$spid" 2>/dev/null

    sh "$cond" snapshot >"$p-snap-after.txt"
    note "end=$(now)"
    # Renamed into place so that a waiter never reads half a file.
    printf 'status=%s\nruns_ok=%s\nruns=%s\nrestore=%s\nexit=%s\n' \
        "$status" "$runs_ok" "$runs" "$restore" "$rc" >"$p.DONE.tmp" &&
        mv "$p.DONE.tmp" "$p.DONE"
    exit "$rc"
}
trap finish EXIT
trap 'status=signal-HUP; exit 129' HUP
trap 'status=signal-INT; exit 130' INT
trap 'status=signal-TERM; exit 143' TERM

tasksetcmd=no
if [ -z "$cpu" ]; then
    affinity="unpinned (no --cpu)"
elif command -v taskset >/dev/null 2>&1; then
    tasksetcmd=yes
    affinity="taskset -c $cpu"
else
    affinity="unpinned (no taskset)"
fi

note "label=$label"
note "pid=$$"
note "runs=$runs"
note "affinity=$affinity"
note "pin_requested=$pin"
note "interval=$interval"
note "args=$*"
note "start=$(now)"

sh "$cond" snapshot >"$p-snap-before.txt" || exit 1

if [ "$pin" = yes ]; then
    pinned=yes
    sh "$cond" pin "$cpu" "$p-state.txt" >"$p-pin.txt" || exit 1
    pinline=
    IFS= read -r pinline <"$p-pin.txt"
    note "pin=$pinline"
    case $pinline in
        "PIN performance" | "PIN skipped"*) ;;
        *) exit 1 ;;
    esac
else
    note "pin=not requested"
fi

# Without --cpu the sampled clock is the one of CPU 0.
spid=pending
sh "$cond" sample "${cpu:-0}" "$interval" "$p-sample.txt" >/dev/null 2>&1 &
spid=$!

run=1
while [ "$run" -le "$runs" ]; do
    note "run$run.start=$(now)"
    # In the background and waited for, so that a signal is handled at once.
    bpid=pending
    if [ "$tasksetcmd" = yes ]; then
        taskset -c "$cpu" "$harness" precompose-bench "$@" \
            >"$p-run$run.log" 2>"$p-run$run.err" &
    else
        "$harness" precompose-bench "$@" >"$p-run$run.log" 2>"$p-run$run.err" &
    fi
    bpid=$!
    wait "$bpid"
    rc=$?
    bpid=
    note "run$run.end=$(now)"
    note "run$run.exit=$rc"
    if [ "$rc" -ne 0 ]; then
        echo "precompose-bench-board-run: run $run failed with status $rc" >&2
        status=run-failed
        exit 1
    fi
    runs_ok=$run
    run=$((run + 1))
done
status=ok
exit 0
