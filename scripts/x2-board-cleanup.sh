#!/bin/sh
# x2-board-cleanup.sh - remove deployed board files, only regular paths under /tmp.
# See x2-board-cleanup-README.md.
#
# usage: x2-board-cleanup.sh [--dry-run] [-f MANIFEST] [PATH...]
# env:   X2_SSH   command prefix that runs a shell command on the board
#                 (word-split, e.g. 'ssh <dest>'); unset = run locally.
#        X2_CLEANUP_ROOT  test-only override of the /tmp prefix; refused
#                 when X2_SSH is set.
# exit:  0 ok (missing files are not an error), 1 a path was refused
#        (nothing is removed), 2 usage, 3 board command failed.
set -u
set -f  # no pathname expansion: a glob argument must reach check() literally

root=${X2_CLEANUP_ROOT:-/tmp}
if [ -n "${X2_SSH:-}" ] && [ -n "${X2_CLEANUP_ROOT:-}" ]; then
    echo "x2-board-cleanup: X2_CLEANUP_ROOT is not allowed with X2_SSH" >&2
    exit 2
fi

dry=0
manifest=
paths=
nl='
'
while [ $# -gt 0 ]; do
    case $1 in
    --dry-run) dry=1 ;;
    -f) [ $# -ge 2 ] || { echo "x2-board-cleanup: -f needs a file" >&2; exit 2; }
        manifest=$2; shift ;;
    -h|--help) sed -n '2,12p' "$0"; exit 0 ;;
    --) shift; break ;;
    -*) echo "x2-board-cleanup: unknown option $1" >&2; exit 2 ;;
    *) break ;;
    esac
    shift
done
for a in "$@"; do paths=$paths$a$nl; done
if [ -n "$manifest" ]; then
    [ -r "$manifest" ] || { echo "x2-board-cleanup: cannot read $manifest" >&2; exit 2; }
    while IFS= read -r line || [ -n "$line" ]; do
        case $line in ''|'#'*) continue ;; esac
        paths=$paths$line$nl
    done < "$manifest"
fi
[ -n "$paths" ] || { echo "x2-board-cleanup: no paths given" >&2; exit 2; }

# Lexical check. Prints a reason and returns 1 when refused.
check() {
    p=$1
    case $p in
    *[!A-Za-z0-9._/+@%=,:-]*) echo "unsafe character (globs, spaces, quotes, ...)"; return 1 ;;
    "$root"|"$root"/) echo "is the root itself"; return 1 ;;
    "$root"/*) ;;
    *) echo "not under $root/"; return 1 ;;
    esac
    rest=${p#"$root"/}
    case $rest in
    */) echo "trailing slash"; return 1 ;;
    esac
    old_ifs=$IFS; IFS=/
    # shellcheck disable=SC2086
    set -- $rest
    IFS=$old_ifs
    for c in "$@"; do
        case $c in
        ''|.|..) echo "empty, '.' or '..' component"; return 1 ;;
        esac
    done
    return 0
}

bad=0
list=
old_ifs=$IFS; IFS=$nl
for p in $paths; do
    if reason=$(check "$p"); then
        list=$list$p$nl
    else
        echo "REFUSED $p: $reason" >&2
        bad=1
    fi
done
IFS=$old_ifs
if [ "$bad" -ne 0 ]; then
    echo "x2-board-cleanup: refused, nothing removed" >&2
    exit 1
fi

# Runs on the board (stdin of sh -s): $1=mode $2=root $3=path.
# Resolves the parent directory physically, so a symlinked directory that
# leads outside root is refused; a final symlink is unlinked, never followed.
remote_script='
mode=$1; root=$2; p=$3
rr=$(cd "$root" 2>/dev/null && pwd -P) || { echo "MISSING $p"; exit 0; }
parent=${p%/*}; base=${p##*/}
if [ ! -e "$parent" ]; then echo "MISSING $p"; exit 0; fi
rp=$(cd "$parent" 2>/dev/null && pwd -P) || { echo "MISSING $p"; exit 0; }
case $rp in "$rr"|"$rr"/*) ;; *) echo "REFUSED $p: parent resolves outside root"; exit 1 ;; esac
f=$rp/$base
if [ -L "$f" ]; then :
elif [ -d "$f" ]; then echo "REFUSED $p: is a directory"; exit 1
elif [ -e "$f" ]; then [ -f "$f" ] || { echo "REFUSED $p: not a regular file"; exit 1; }
else echo "MISSING $p"; exit 0; fi
if [ "$mode" = dry ]; then echo "WOULD-REMOVE $p"; exit 0; fi
rm -f -- "$f" || { echo "FAILED $p"; exit 3; }
echo "REMOVED $p"
'

run_one() { # mode path
    if [ -n "${X2_SSH:-}" ]; then
        # shellcheck disable=SC2086
        printf '%s\n' "$remote_script" | $X2_SSH sh -s -- "$1" "$root" "$2"
    else
        printf '%s\n' "$remote_script" | sh -s -- "$1" "$root" "$2"
    fi
}

# Pass 1 examines everything without removing, so one refusal removes nothing.
old_ifs=$IFS; IFS=$nl
for p in $list; do
    IFS=$old_ifs
    out=$(run_one dry "$p"); st=$?
    case $out in
    REFUSED*) echo "$out" >&2; bad=1 ;;
    *) [ "$st" -eq 0 ] || { echo "x2-board-cleanup: board command failed for $p" >&2; exit 3; } ;;
    esac
    IFS=$nl
done
IFS=$old_ifs
if [ "$bad" -ne 0 ]; then
    echo "x2-board-cleanup: refused, nothing removed" >&2
    exit 1
fi

# Pass 2 removes (or, with --dry-run, only reports).
mode=run; [ "$dry" -eq 1 ] && mode=dry
removed=0; missing=0; rc=0
old_ifs=$IFS; IFS=$nl
for p in $list; do
    IFS=$old_ifs
    out=$(run_one "$mode" "$p"); st=$?
    echo "$out"
    case $out in
    REMOVED*|WOULD-REMOVE*) removed=$((removed + 1)) ;;
    MISSING*) missing=$((missing + 1)) ;;
    *) rc=3 ;;
    esac
    [ "$st" -eq 0 ] || rc=3
    IFS=$nl
done
IFS=$old_ifs
if [ "$dry" -eq 1 ]; then
    echo "x2-board-cleanup: dry run: would remove $removed, missing $missing"
else
    echo "x2-board-cleanup: removed $removed, missing $missing"
fi
exit $rc
