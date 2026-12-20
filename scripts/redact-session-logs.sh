#!/bin/sh
# redact-session-logs.sh - replace board identifiers in collected session logs
# by fixed placeholders. POSIX sh + sed; runs under busybox. See
# redact-session-logs-README.md.
#
# Usage: redact-session-logs.sh [--out DIR] [--host NAME]... [--user NAME] [PATH...]
#   PATH   a text file or a directory (searched recursively); with no PATH the
#          script filters stdin to stdout.
#   --out DIR   write the redacted copies to DIR (a directory input keeps its
#          relative layout; a file input lands under its base name). Without
#          it the files are rewritten in place.
#   --host NAME a host name to redact, repeatable; REDACT_HOSTS (blank or comma
#          separated) adds more.
#   --user NAME the local login user name to redact: the name as a whole word,
#          and a /home/NAME/ path prefix (which becomes /home/<user>/).
#          Defaults to $USER; when neither is set the step is skipped.
# Exit: 0 done, 2 usage error, 3 a binary file was skipped.
set -u

usage() {
    sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

out=
hosts=${REDACT_HOSTS:-}
user=${USER:-}
while [ $# -gt 0 ]; do
    case $1 in
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2 ;;
    --host) [ $# -ge 2 ] || usage; hosts="$hosts $2"; shift 2 ;;
    --user) [ $# -ge 2 ] || usage; user=$2; shift 2 ;;
    -h | --help) usage ;;
    --) shift; break ;;
    -*) echo "redact-session-logs: unknown option: $1" >&2; usage ;;
    *) break ;;
    esac
done

work=$(mktemp -d "${TMPDIR:-.}/redact.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
sed_file=$work/redact.sed
soh=$(printf '\001')

# One rule per --host name (twice, for neighbours); metacharacters escaped.
: >"$work/hosts.sed"
for h in $(printf '%s\n' "$hosts" | tr ',' ' '); do
    e=$(printf '%s\n' "$h" | sed 's/[][\\.*^$+?(){}|#]/\\&/g')
    for _ in 1 2; do
        printf 's#(^|[^A-Za-z0-9_-])%s([^A-Za-z0-9_-]|$)#\\1<host>\\2#g\n' "$e" >>"$work/hosts.sed"
    done
done

# The local login user name (--user, else $USER): a /home/NAME/ prefix rule
# and the whole-word rule, each twice for neighbours, metacharacters escaped.
# Empty when neither is set: no rule, the step is skipped.
: >"$work/users.sed"
if [ -n "$user" ]; then
    ue=$(printf '%s\n' "$user" | sed 's/[][\\.*^$+?(){}|#]/\\&/g')
    for _ in 1 2; do
        printf 's#(^|[^A-Za-z0-9_-])/home/%s([^A-Za-z0-9_-]|$)#\\1/home/<user>\\2#g\n' "$ue" >>"$work/users.sed"
        printf 's#(^|[^A-Za-z0-9_-])%s([^A-Za-z0-9_-]|$)#\\1<user>\\2#g\n' "$ue" >>"$work/users.sed"
    done
fi

# serial keyword: serial, serial number, serial_no, serial#, any case
SK='[Ss][Ee][Rr][Ii][Aa][Ll]([ _-]?([Nn][Uu][Mm][Bb][Ee][Rr]|[Nn][Oo]))?#?'
TX='([Vv][Ee][Rr][Dd][Ii][Nn]|[Cc][Oo][Ll][Ii][Bb][Rr][Ii]|[Aa][Pp][Aa][Ll][Ll][Ii][Ss]|[Aa][Qq][Uu][Ii][Ll][Aa]|[Ss][Mm][Aa][Rr][Cc])'
HEX4='[0-9A-Fa-f]{1,4}'
HX='[0-9A-Fa-f]'
HC='0-9A-Fa-f:'

{
    cat <<'EOF2'
s/.*-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY.*/<private-key>/
/(^|[^A-Za-z])(ssh|scp|sftp|rsync)([^A-Za-z]|$)/!{
s/@([0-9a-f]{1,40})(\.?$|[^A-Za-z0-9_.-])/%%S%%\1\2/g
s/@([0-9a-f]{1,40})(\.?$|[^A-Za-z0-9_.-])/%%S%%\1\2/g
s/(serial-getty|getty|modprobe)@/\1%%S%%/g
}
s/([0-9]+x[0-9]+)@/\1%%S%%/g
EOF2
    for _ in 1 2; do
        printf '%s\n' 's/(^|[^0-9A-Fa-f:-])(([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}|([0-9A-Fa-f]{2}-){5}[0-9A-Fa-f]{2})($|[^0-9A-Fa-f:-])/\1<mac>\5/g'
        printf '%s\n' "s/(^|[^A-Za-z0-9:_])((($HEX4:){7}$HEX4)|(::$HX[$HC]*)|($HX[$HC]*::[$HC]*))(%[A-Za-z0-9]+)?(\$|[^A-Za-z0-9:_])/\\1<ip>\\8/g"
    done
    # user@host before the IPv4 rule, so the user name goes with the address
    printf '%s\n' 's/[A-Za-z0-9_][A-Za-z0-9._-]*@([A-Za-z][A-Za-z0-9.-]*|([0-9]{1,3}\.){3}[0-9]{1,3})/<host>/g'
    for _ in 1 2; do
        printf '%s\n' 's/(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])/\1<ip>\3/g'
        printf '%s\n' "s/(^|[^A-Za-z0-9_])$TX-[A-Za-z0-9]+-[0-9]{8}(\$|[^A-Za-z0-9_])/\\1<host>\\3/g"
    done
    cat "$work/hosts.sed"
    cat "$work/users.sed"
    printf '%s\n' "s/($SK[^A-Za-z0-9@]{0,4})[0-9]{8}[0-9A-Za-z]*/\\1<serial>/g"
    printf '%s\n' "s/($SK[[:space:]:=#]+)[0-9A-Fa-f]{12,}/\\1<serial>/g"
    printf '%s\n' 's/^[0-9]{8,12}(\r?)$/<serial>\1/'
    cat <<'EOF2'
s#/dev/serial/by-(id|path)/[^ "']*#<uart>#g
s#/dev/tty[A-Za-z0-9_]+#<uart>#g
s/(^|[^A-Za-z0-9_])tty(S|USB|ACM|AMA|O|MXC|SAC|TCU)[0-9]+/\1<uart>/g
s/([Pp]assword|[Pp]asswd|[Tt]oken|[Ss]ecret|api_key)( *= *["']?)[A-Za-z0-9+\/_.-]+/\1\2<secret>/g
EOF2
} | sed "s/%%S%%/$soh/g" >"$sed_file"
printf 's/%s/@/g\n' "$soh" >>"$sed_file"

redact() { sed -E -f "$sed_file"; }

skipped=0
do_file() { # src dst (dst empty: rewrite in place)
    if [ -s "$1" ] && ! grep -Iq . "$1"; then
        echo "redact-session-logs: skipped binary file: $1" >&2
        skipped=1
        return 0
    fi
    if [ -z "$2" ]; then
        redact <"$1" >"$work/tmp" && cat "$work/tmp" >"$1"
    else
        mkdir -p "$(dirname "$2")"
        redact <"$1" >"$2"
    fi
}

if [ $# -eq 0 ]; then
    redact
    exit 0
fi
for p in "$@"; do
    if [ -d "$p" ]; then
        base=${p%/}
        find "$base" -type f >"$work/list"
        while IFS= read -r f; do
            if [ -n "$out" ]; then do_file "$f" "$out/${f#"$base"/}"; else do_file "$f" ""; fi
        done <"$work/list"
    elif [ -f "$p" ]; then
        if [ -n "$out" ]; then do_file "$p" "$out/$(basename "$p")"; else do_file "$p" ""; fi
    else
        echo "redact-session-logs: no such file or directory: $p" >&2
        exit 2
    fi
done
[ "$skipped" -eq 1 ] && exit 3
exit 0
