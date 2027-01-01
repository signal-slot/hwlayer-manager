#!/bin/sh
# presented-modes-board-run.sh: one session of presented composed frames in the
# five blender modes on a board: interleaved runs, optional uncomposed controls,
# CPU conditions around every run and the governor restored on every exit. See
# presented-modes-board-run-README.md. POSIX sh (dash, busybox ash).
# Exit: 0 all runs passed; 1 a run or a step failed; 2 usage or refusal;
# 3 the governor could not be restored; 128+N stopped by signal N.

usage() {
    cat <<'EOF'
usage: presented-modes-board-run.sh --harness <drm-harness> --out <dir> --device <node>
           [--connector <name>] [--cpu <N>] [--tag <name>] [--pin-governor]
           [--rounds <N>] [--frames <N>] [--controls <N>] [--delay <seconds>]
           [--conditions <script>] [--memdir <dir>] [--dry-run]
  --harness       the drm-harness binary
  --out           output directory on the board's disk (created if missing)
  --device        DRM device node, passed to the harness
  --connector     connector name, passed to the harness [default: its choice]
  --cpu           run the harness on this CPU with taskset, if taskset exists
  --tag           [a-z0-9]*, core name added to the set names
  --pin-governor  pin the performance governor of that CPU (needs --cpu)
  --rounds        runs of each set [default: 5]
  --frames        frames per run [default: 300]
  --controls      uncomposed control runs [default: 0]
  --delay         seconds to wait before the first run [default: 0]
  --conditions    precompose-board-conditions.sh [default: beside this script]
  --memdir        memory filesystem holding a run's output until it ends
                  [default: the first of /dev/shm, /run, /tmp that is one]
  --dry-run       print the commands in order; run and create nothing
EOF
}
die() { echo "presented-modes-board-run: $1" >&2; exit 2; }
is_uint() { case $1 in '' | *[!0-9]*) return 1 ;; esac; return 0; }

# The sets, in the order of round 1: <name>:<blend mode>:<overlay>.
SETS="opinplace:in-place:opaque opdirect:direct:opaque
pminplace:in-place:premultiplied pmshadows1:shadow-s1:premultiplied
pmshadows3:shadow-s3:premultiplied"
nsets=5

here=$(cd "$(dirname "$0")" && pwd) || exit 2
harness=; out=; device=; connector=; cpu=; tag=; pin=no
rounds=5; frames=300; controls=0; delay=0; dry=no; memdir=
cond=$here/precompose-board-conditions.sh
while [ $# -gt 0 ]; do
    case $1 in
        -h | --help) usage; exit 0 ;;
        --pin-governor) pin=yes; shift; continue ;;
        --dry-run) dry=yes; shift; continue ;;
        --harness | --out | --device | --connector | --cpu | --tag | --rounds | --frames | \
            --controls | --delay | --conditions | --memdir)
            [ $# -ge 2 ] || die "$1 needs a value" ;;
        *) usage >&2; die "unknown argument: $1" ;;
    esac
    case $1 in
        --harness) harness=$2 ;;
        --out) out=$2 ;;
        --device) device=$2 ;;
        --connector) connector=$2 ;;
        --cpu) cpu=$2 ;;
        --tag) tag=$2 ;;
        --rounds) rounds=$2 ;;
        --frames) frames=$2 ;;
        --controls) controls=$2 ;;
        --delay) delay=$2 ;;
        --conditions) cond=$2 ;;
        --memdir) memdir=$2 ;;
    esac
    shift 2
done

[ -n "$harness" ] || die "--harness is required"
[ -n "$out" ] || die "--out is required"
[ -n "$device" ] || die "--device is required"
case $device$connector in
    *[!A-Za-z0-9_./:-]*) die "bad character in --device or --connector" ;;
esac
case $tag in *[!abcdefghijklmnopqrstuvwxyz0123456789]*) die "bad --tag: $tag" ;; esac
[ -z "$cpu" ] || is_uint "$cpu" || die "--cpu must be a CPU number"
[ "$pin" = no ] || [ -n "$cpu" ] || die "--pin-governor needs --cpu"
is_uint "$rounds" && [ "$rounds" -ge 1 ] || die "--rounds must be a positive number"
is_uint "$frames" && [ "$frames" -ge 1 ] || die "--frames must be a positive number"
is_uint "$controls" || die "--controls must be a number"
is_uint "$delay" || die "--delay must be a whole number of seconds"
case $harness in */*) ;; *) harness=./$harness ;; esac

tasksetcmd=no
if [ -z "$cpu" ]; then
    affinity="unpinned (no --cpu)"
elif command -v taskset >/dev/null 2>&1; then
    tasksetcmd=yes
    affinity="taskset -c $cpu"
else
    affinity="unpinned (no taskset)"
fi

# The run list, in order. Each round runs every set once and starts one set
# later than the round before. Control k goes before round
# (k-1)*rounds/controls+1, so the controls are spread over the session.
plan=
r=1
k=1
while [ "$r" -le "$rounds" ]; do
    while [ "$k" -le "$controls" ] && [ $(((k - 1) * rounds / controls + 1)) -le "$r" ]; do
        plan="$plan control:-:-:$k"
        k=$((k + 1))
    done
    i=0
    while [ "$i" -lt "$nsets" ]; do
        want=$(((r - 1 + i) % nsets))
        j=0
        for s in $SETS; do
            [ "$j" -ne "$want" ] || plan="$plan $s:$r"
            j=$((j + 1))
        done
        i=$((i + 1))
    done
    r=$((r + 1))
done
total=$((rounds * nsets + controls))

# split <entry>: set name, mode, overlay, num and stem.
split() {
    name=${1%%:*}; rest=${1#*:}
    mode=${rest%%:*}; rest=${rest#*:}
    overlay=${rest%%:*}; num=${rest#*:}
    stem=$name$tag-run$num
}

# quote <word>: print it so that a shell reads it back as one word.
quote() {
    case $1 in
        '' | *[!A-Za-z0-9_./:=-]*)
            printf "'"
            q=$1
            while :; do
                case $q in
                    *\'*) printf "%s'\\\\''" "${q%%\'*}"; q=${q#*\'} ;;
                    *) break ;;
                esac
            done
            printf "%s'" "$q" ;;
        *) printf '%s' "$1" ;;
    esac
}

# harness_cmd <print|exec>: the command of the run split() last set.
harness_cmd() {
    how=$1
    set -- "$harness" --device "$device"
    [ -z "$connector" ] || set -- "$@" --connector "$connector"
    if [ "$name" = control ]; then
        set -- "$@" --source master
    else
        set -- "$@" --source kernel-lease --planes= --precompose --blend-mode "$mode" \
            --overlay "$overlay"
    fi
    set -- "$@" --frame-records --frames "$frames" rotate
    [ "$tasksetcmd" = no ] || set -- taskset -c "$cpu" "$@"
    if [ "$how" = print ]; then
        sep=
        for a in "$@"; do
            printf '%s' "$sep"
            quote "$a"
            sep=' '
        done
    else
        exec "$@"
    fi
}

if [ "$dry" = yes ]; then
    c=$(quote "$cond")
    o=$(quote "$out")
    echo "# affinity: $affinity; $total runs; <mem> is a directory on a memory filesystem"
    [ "$pin" = no ] || echo "sh $c pin $cpu $o/state$tag.txt"
    for entry in $plan; do
        split "$entry"
        echo "sh $c snapshot > <mem>/$stem.before.txt"
        harness_cmd print
        echo " > <mem>/$stem.log 2> <mem>/$stem.err"
        echo "sh $c snapshot > <mem>/$stem.after.txt"
        echo "cp <mem>/$stem.* $o/ && sync"
    done
    [ "$pin" = no ] || echo "sh $c restore $o/state$tag.txt"
    echo "write $o/DONE$tag; sync"
    exit 0
fi

[ -f "$harness" ] && [ -x "$harness" ] || die "not an executable file: $harness"
[ -f "$cond" ] || die "conditions script not found: $cond"

# fstype <dir>: the type of the filesystem holding dir, from /proc/mounts.
fstype() (
    d=$(cd "$1" 2>/dev/null && pwd -P) || exit 1
    best=0 type=unknown
    while read -r _ mnt t _; do
        case $d/ in
            "${mnt%/}"/*)
                if [ "${#mnt}" -ge "$best" ]; then best=${#mnt}; type=$t; fi ;;
        esac
    done </proc/mounts
    echo "$type"
)
memroot=$memdir
if [ -z "$memroot" ]; then
    for d in /dev/shm /run /tmp; do
        [ -d "$d" ] && [ -w "$d" ] || continue
        case $(fstype "$d") in tmpfs | ramfs) memroot=$d; break ;; esac
    done
    [ -n "$memroot" ] || die "no writable memory filesystem found; give --memdir"
fi
[ -d "$memroot" ] || die "not a directory: $memroot"

mkdir -p "$out" || die "cannot create $out"
meta=$out/meta$tag.txt
for f in "$meta" "$out/DONE$tag" "$out/state$tag.txt"; do
    [ ! -e "$f" ] || die "$out already holds a session of this tag (${f##*/})"
done
for entry in $plan; do
    split "$entry"
    for f in "$out/$stem".*; do
        [ ! -e "$f" ] || die "$out already holds ${f##*/}"
    done
done
# noclobber: of two drivers started with the same tag, only one goes on.
(set -C; : >"$meta") 2>/dev/null || die "cannot create $meta"

note() { printf '%s\n' "$1" >>"$meta"; }
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }

status=error
runs_ok=0
runs_failed=0
hpid=      # the running harness
pinned=no  # pin was attempted, so restore is due
mem=       # this session's directory on the memory filesystem
stem=      # the run whose files are still in $mem

# store: move what $mem holds to the output directory, then sync.
store() {
    stored=0
    for f in "$mem"/*; do
        [ -e "$f" ] || continue
        if cp "$f" "$out/"; then
            rm -f "$f"
        else
            stored=1
        fi
    done
    sync
    return $stored
}

# Stops only the harness this script started.
finish() {
    rc=$?
    trap '' INT TERM HUP
    trap - EXIT
    [ "$hpid" != pending ] || hpid=$!
    [ -z "$hpid" ] || kill "$hpid" 2>/dev/null

    # Restore before waiting for anything: a harness stuck in the kernel must
    # not leave the governor pinned.
    restore=not-pinned
    if [ "$pinned" = yes ] && [ -s "$out/state$tag.txt" ]; then
        if sh "$cond" restore "$out/state$tag.txt" >"$out/restore$tag.txt"; then
            restore=ok
        else
            restore=failed
            echo "presented-modes-board-run: governor NOT restored, see $out/state$tag.txt" >&2
            status=restore-failed
            rc=3
        fi
    fi

    if [ -n "$hpid" ]; then
        n=0
        while [ "$n" -lt 5 ] && kill -0 "$hpid" 2>/dev/null; do
            sleep 1
            n=$((n + 1))
        done
        kill -9 "$hpid" 2>/dev/null
        wait "$hpid" 2>/dev/null
        note "run=$stem stopped end=$(now)"
    fi
    if [ -n "$mem" ]; then
        # What cannot be copied stays in memory for the operator to fetch.
        if store; then rmdir "$mem"; else note "store=failed, files left in $mem"; fi
    fi
    note "restore=$restore"
    note "end=$(now)"
    sync
    # Written last and renamed into place: a waiter never reads half a file.
    printf 'status=%s\nruns_ok=%s\nruns_failed=%s\nruns=%s\nrestore=%s\nexit=%s\n' \
        "$status" "$runs_ok" "$runs_failed" "$total" "$restore" "$rc" >"$out/DONE$tag.tmp" &&
        mv "$out/DONE$tag.tmp" "$out/DONE$tag"
    sync
    exit "$rc"
}
trap finish EXIT
trap 'status=signal-HUP; exit 129' HUP
trap 'status=signal-INT; exit 130' INT
trap 'status=signal-TERM; exit 143' TERM

mem=$(mktemp -d "$memroot/presented-modes.XXXXXX") || exit 1

note "tag=$tag"
note "pid=$$"
note "device=$device"
note "connector=${connector:-default}"
note "affinity=$affinity"
note "pin_requested=$pin"
note "rounds=$rounds frames=$frames controls=$controls runs=$total"
note "output_held_on=$(fstype "$memroot")"
note "start=$(now)"

if [ "$pin" = yes ]; then
    pinned=yes
    sh "$cond" pin "$cpu" "$out/state$tag.txt" >"$out/pin$tag.txt" || exit 1
    pinline=
    IFS= read -r pinline <"$out/pin$tag.txt"
    note "pin=$pinline"
    case $pinline in
        "PIN performance" | "PIN skipped"*) ;;
        *) exit 1 ;;
    esac
else
    note "pin=not requested"
fi
sync

n=0
while [ "$n" -lt "$delay" ]; do
    sleep 1
    n=$((n + 1))
done

# Nothing is written to $out between the start and the end of a run.
for entry in $plan; do
    split "$entry"
    start=$(now)
    sh "$cond" snapshot >"$mem/$stem.before.txt"
    before=$?
    # In the background and waited for, so that a signal is handled at once.
    hpid=pending
    harness_cmd exec >"$mem/$stem.log" 2>"$mem/$stem.err" &
    hpid=$!
    wait "$hpid"
    rc=$?
    hpid=
    sh "$cond" snapshot >"$mem/$stem.after.txt"
    after=$?
    note "run=$stem exit=$rc start=$start end=$(now)"
    [ "$before$after" = 00 ] || note "run=$stem snapshot=failed"
    if [ "$rc" -eq 0 ]; then
        runs_ok=$((runs_ok + 1))
    else
        runs_failed=$((runs_failed + 1))
        echo "presented-modes-board-run: $stem failed with status $rc" >&2
    fi
    # Stop here if storage fails: later runs would fill the memory filesystem.
    store || { status=store-failed; exit 1; }
done
if [ "$runs_failed" -eq 0 ]; then
    status=ok
    exit 0
fi
status=run-failed
exit 1
