#!/bin/sh
# Check that board-side helper scripts are POSIX sh: they must parse under
# dash (or sh -n when dash is missing) and contain no common bashisms.
# Usage: scripts/check-board-scripts-posix.sh [script ...]
# Output: "ok <path>", "skip <path>: not present", "fail <path>:<line>: <reason>".
# Exit 1 on any fail. See check-board-scripts-posix-README.md.

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)

if [ "$#" -eq 0 ]; then
    set -- scripts/proc-sample.sh scripts/drm-info.sh scripts/display-state.sh \
        scripts/board-metrics-run.sh scripts/drm-holders.sh scripts/cpu-clock-context.sh \
        scripts/check-precompose-observed-page.sh
    default=1
else
    default=0
fi

if command -v dash >/dev/null 2>&1; then
    syntax=dash
else
    syntax=sh
    echo "note: dash not found, falling back to sh -n" >&2
fi

tmp=$(mktemp -d "${TMPDIR:-/tmp}/bsposix.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# One pattern per line: "reason<TAB>regex" (grep -E, full-line comments skipped).
tab=$(printf '\t')
cat >"$tmp/patterns" <<EOP
[[ ]] is a bashism${tab}\\[\\[[[:space:]]
== inside [ ] is a bashism (use =)${tab}\\[ [^]]*[^=!<>]==[^=]
function keyword is a bashism${tab}^[[:space:]]*function[[:space:]]+[A-Za-z_]
local - is a bashism${tab}(^|[[:space:];&|])local[[:space:]]+-
dollar-quote is a bashism${tab}(^|[[:space:]=(])[\$]'
array assignment is a bashism${tab}(^|[[:space:];&|(])[A-Za-z_][A-Za-z0-9_]*\\+?=\\(
array expansion is a bashism${tab}[\$][{][A-Za-z_][A-Za-z0-9_]*\\[
here-string <<< is a bashism${tab}<<<
source is a bashism (use .)${tab}(^|[;&|(])[[:space:]]*source[[:space:]]
echo -e is not portable (use printf)${tab}echo[[:space:]]+-e([[:space:]]|\$)
EOP

status=0
for f in "$@"; do
    path=$f
    if [ -f "$f" ]; then
        file=$f
    elif [ "$default" -eq 1 ] && [ -f "$root/$f" ]; then
        file=$root/$f
    else
        echo "skip $path: not present"
        continue
    fi
    : >"$tmp/out"
    if ! "$syntax" -n "$file" 2>"$tmp/err"; then
        echo "fail $path:0: syntax error ($syntax -n): $(head -n 1 "$tmp/err")" >>"$tmp/out"
    fi
    while IFS="$tab" read -r reason re; do
        [ -n "$re" ] || continue
        grep -n -E -e "$re" "$file" |
            grep -v -E '^[0-9]+:[[:space:]]*#' |
            sed -e "s|^\([0-9]*\):.*|fail $path:\1: $reason|"
    done <"$tmp/patterns" >>"$tmp/out"
    if [ -s "$tmp/out" ]; then
        sort -u "$tmp/out"
        status=1
    else
        echo "ok $path"
    fi
done
exit $status
