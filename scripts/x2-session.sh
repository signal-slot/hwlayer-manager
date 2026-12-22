#!/bin/sh
# x2-session.sh - one board session on the Atmark Armadillo-X2, fixed order.
# See x2-session-README.md.
#
# usage: X2_SSH='ssh <dest>' x2-session.sh [--by-path NAME | --driver NAME]
#            [--bin FILE]... [--out DIR] -- COMMAND [ARG...]
#   {card} in COMMAND/ARGs becomes the selected /dev/dri/cardN path,
#   {dir} the fresh /tmp directory on the board that holds the --bin files.
# exit: 0 ok, 1 command failed, 2 usage, 3 setup failed (state, select,
#       deploy), 4 display state differs after the run, 5 cleanup failed.
# Test-only env: X2_SESSION_SELECT_EXTRA (extra args to drm-card-select.sh),
#       X2_SESSION_STATE_ARGS (extra args to x2-display-state.sh).
set -u
set -f

here=$(cd "$(dirname "$0")" && pwd)
bypath=platform-display-subsystem-card
driver=
out=
bins=
nl='
'

usage() {
    echo "usage: X2_SSH='ssh <dest>' $0 [--by-path NAME | --driver NAME] [--bin FILE]... [--out DIR] -- COMMAND [ARG...]" >&2
    exit 2
}

while [ $# -gt 0 ]; do
    case $1 in
    --by-path) [ $# -ge 2 ] || usage; bypath=$2; driver=; shift 2 ;;
    --driver) [ $# -ge 2 ] || usage; driver=$2; bypath=; shift 2 ;;
    --bin) [ $# -ge 2 ] || usage; bins=$bins$2$nl; shift 2 ;;
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2 ;;
    --) shift; break ;;
    *) usage ;;
    esac
done
[ $# -ge 1 ] || usage
[ -n "${X2_SSH:-}" ] || { echo "x2-session: X2_SSH is not set (command prefix that runs a shell on the board)" >&2; exit 2; }
for t in x2-display-state.sh drm-card-select.sh x2-board-cleanup.sh; do
    [ -f "$here/$t" ] || { echo "x2-session: missing $here/$t" >&2; exit 2; }
done
names=
old_ifs=$IFS; IFS=$nl
for b in $bins; do
    [ -f "$b" ] || { echo "x2-session: no such file: $b" >&2; exit 2; }
    n=$(basename "$b")
    case $n in *[!A-Za-z0-9._+-]*|.*) echo "x2-session: unsafe file name: $n" >&2; exit 2 ;; esac
    case "$nl$names" in *"$nl$n$nl"*) echo "x2-session: duplicate file name: $n" >&2; exit 2 ;; esac
    names=$names$n$nl
done
IFS=$old_ifs

if [ -z "$out" ]; then
    out=$(mktemp -d "${TMPDIR:-/tmp}/x2-session.XXXXXX") || exit 2
else
    mkdir -p "$out" || exit 2
fi

rssh() { $X2_SSH "$@"; }
q() { printf "'"; printf '%s' "$1" | sed "s/'/'\\\\''/g"; printf "'"; }

dir=
rc=0
note() { echo "x2-session: $*" >&2; }
fail() { # code message
    [ "$rc" -eq 0 ] && rc=$1
    note "$2"
}

cleanup() {
    trap '' INT TERM HUP
    [ -n "$dir" ] || return 0
    list=
    for n in x2-display-state.sh drm-card-select.sh before.txt after.txt $names; do
        list="$list $dir/$n"
    done
    note "cleanup: removing deployed files"
    # shellcheck disable=SC2086
    if ! sh "$here/x2-board-cleanup.sh" $list >&2; then
        [ "$rc" -eq 0 ] && rc=5
        note "cleanup failed; files may remain in $dir on the board"
        return 0
    fi
    if ! rssh "rmdir $(q "$dir")" >&2; then
        [ "$rc" -eq 0 ] && rc=5
        note "cleanup: could not remove directory $dir"
    fi
}
finish() {
    cleanup
    exit "$rc"
}
trap finish EXIT
trap 'rc=130; exit 130' INT
trap 'rc=143; exit 143' TERM
trap 'rc=129; exit 129' HUP

# Fresh directory on the board, checked before anything is written to it.
d=$(rssh "mktemp -d /tmp/x2-session.XXXXXX") || { fail 3 "cannot create a directory on the board"; exit "$rc"; }
case $d in
/tmp/x2-session.[A-Za-z0-9]*) case ${d#/tmp/} in */*|*[!A-Za-z0-9.-]*) d= ;; esac ;;
*) d= ;;
esac
[ -n "$d" ] || { fail 3 "unexpected directory name from the board"; exit "$rc"; }
dir=$d

put() { # local-file remote-name
    rssh "cat > $(q "$dir/$2") && chmod 755 $(q "$dir/$2")" < "$1"
}
state_args=${X2_SESSION_STATE_ARGS:-}

# helper scripts, then (1) display state before
for t in x2-display-state.sh drm-card-select.sh; do
    put "$here/$t" "$t" || { fail 3 "cannot copy $t"; exit "$rc"; }
done
note "1/6 display state before"
rssh "sh $(q "$dir/x2-display-state.sh") $state_args snapshot $(q "$dir/before.txt")" || { fail 3 "state snapshot (before) failed"; exit "$rc"; }

# (2) card
note "2/6 select the DRM card"
if [ -n "$driver" ]; then sel="--driver $(q "$driver")"; else sel="--by-path $(q "$bypath")"; fi
card=$(rssh "sh $(q "$dir/drm-card-select.sh") $sel ${X2_SESSION_SELECT_EXTRA:-}") || { fail 3 "DRM card selection failed"; exit "$rc"; }
case $card in */card[0-9]*) ;; *) fail 3 "bad card path from the board: $card"; exit "$rc" ;; esac
note "selected $card"

# (3) deploy
note "3/6 copy binaries to $dir"
old_ifs=$IFS; IFS=$nl
for b in $bins; do
    IFS=$old_ifs # rssh and cleanup split words at spaces
    put "$b" "$(basename "$b")" || { fail 3 "cannot copy $b"; exit "$rc"; }
done
IFS=$old_ifs

# (4) run, with {card} and {dir} substituted
note "4/6 run"
pc='{card}'
pd='{dir}'
cmd=
for a in "$@"; do
    r=
    while :; do
        case $a in
        *"$pc"*) r=$r${a%%"$pc"*}$card; a=${a#*"$pc"} ;;
        *"$pd"*) r=$r${a%%"$pd"*}$dir; a=${a#*"$pd"} ;;
        *) r=$r$a; break ;;
        esac
    done
    cmd="$cmd $(q "$r")"
done
rssh "cd $(q "$dir") && exec$cmd"
cs=$?
if [ "$cs" -ne 0 ]; then fail 1 "command exited with status $cs"; fi

# (5) state after, diff
note "5/6 display state after"
if rssh "sh $(q "$dir/x2-display-state.sh") $state_args snapshot $(q "$dir/after.txt")"; then
    cmp_out=$(rssh "sh $(q "$dir/x2-display-state.sh") $state_args compare $(q "$dir/before.txt") $(q "$dir/after.txt")")
    cs=$?
    printf '%s\n' "$cmp_out"
    for f in before.txt after.txt; do
        rssh "cat $(q "$dir/$f")" > "$out/$f" 2>/dev/null || note "could not fetch $f"
    done
    note "state records kept in $out"
    if [ "$cs" -ne 0 ]; then fail 4 "display state differs after the run (services were not touched)"; fi
else
    fail 3 "state snapshot (after) failed"
fi
note "6/6 cleanup (exit trap)"
exit "$rc"
