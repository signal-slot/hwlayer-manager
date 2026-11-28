#!/bin/sh
# check-commit-msg-secrets.sh - fail if commit messages of a range carry board
# addresses, host names, IPs, serial paths or credentials.
#
# Usage: scripts/check-commit-msg-secrets.sh [REV_RANGE]
#   Default range: origin/main..HEAD; without origin/main, HEAD~20..HEAD, or
#   every commit when HEAD has fewer than 21 commits.
# Output: "FAIL <short-sha> <pattern-name>" per matching message line (the
#   matched text is never printed), then "PASS" or "FAIL".
# Exit: 0 clean, 1 hits, 2 bad range or not a git repository.
#
# Patterns are copied (not sourced, the scanners stay unchanged) from
# scripts/check-no-farm-ids.sh and scripts/check-no-board-secrets.sh; ipv6 is
# new. Documentation values (RFC 5737, RFC 3849) ARE flagged: a commit message
# has no reason to carry any address. Placeholders (<board-ip>, the tty names
# ending in <n>, user@host, $VAR values) and the Co-Authored-By / Signed-off-by
# trailers are not flagged.

git rev-parse --git-dir >/dev/null 2>&1 || {
    echo "check-commit-msg-secrets: not a git repository" >&2
    exit 2
}

if [ "$#" -gt 1 ]; then
    echo "usage: $0 [REV_RANGE]" >&2
    exit 2
fi
if [ "$#" -eq 1 ]; then
    range=$1
elif git rev-parse --verify --quiet 'origin/main^{commit}' >/dev/null; then
    range=origin/main..HEAD
elif git rev-parse --verify --quiet 'HEAD~20^{commit}' >/dev/null; then
    range=HEAD~20..HEAD
else
    range=HEAD
fi
commits=$(git rev-list "$range" 2>/dev/null) || {
    echo "check-commit-msg-secrets: bad revision range" >&2
    exit 2
}

SQ="'"
# From check-no-farm-ids.sh (IPV4, TSNET, SSHUH) and check-no-board-secrets.sh
# (MAC, TTY, SECRET).
IPV4='(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])'
MAC='(^|[^0-9A-Fa-f:-])(([0-9A-Fa-f]{2}:){5}|([0-9A-Fa-f]{2}-){5})[0-9A-Fa-f]{2}($|[^0-9A-Fa-f:-])'
# A real device name carries digits (ttyUSB0); a name without digits or ending
# in <n> / $N is a placeholder. /dev/ttyRPMSG* is the rpmsg driver node.
TTY='/dev/(tty[A-Za-z]*[0-9]+|serial/by-)'
SSHUH='(^|[^A-Za-z0-9_.@/-])[a-z_][a-z0-9_-]*@[A-Za-z0-9][A-Za-z0-9.-]*'
TSNET='[A-Za-z0-9-]+\.ts\.net'
SECRET='(password|passwd|token|secret|api_key)[[:space:]]*=[[:space:]]*["'"$SQ"']?[A-Za-z0-9+/_.-]|(password|passwd)[[:space:]]*:[[:space:]]*["'"$SQ"']?[A-Za-z0-9+/_.-]{3,}'
# New: IPv6 with "::" compression, or the full eight-group form. A leading
# alphanumeric is refused so "std::vec" and "12:30:45" do not match.
H='[0-9A-Fa-f]{1,4}'
IPV6="(^|[^0-9A-Za-z:])((${H}:){1,7}:(${H}(:${H}){0,6})?|(${H}:){7}${H})(\$|[^0-9A-Za-z:])"

# Blanked before matching: loopback and documented placeholders.
mask='s#/dev/ttyRPMSG[0-9]*# #g;
s#(^|[^0-9.])(127\.0\.0\.1|0\.0\.0\.0)($|[^0-9])#\1 #g;
s#(user@host|git@github\.com|git@gitlab\.com|[A-Za-z0-9_.-]+@example\.(com|org|net|invalid)|[A-Za-z0-9_.-]*noreply[A-Za-z0-9_.-]*@[A-Za-z0-9.-]+)# #g;
s#(password|passwd|token|secret|api_key)[[:space:]]*[=:][[:space:]]*["'"$SQ"']?(none|null|true|false|x{3,}|redacted|changeme|self[.]|ReadyToken)# #gI'

work=$(mktemp -d "${TMPDIR:-.}/cms.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
: >"$work/out"

for c in $commits; do
    s=$(git rev-parse --short "$c")
    git log -1 --format=%B "$c" |
        grep -viE '^[[:space:]]*(co-authored-by|signed-off-by):' |
        sed -E "$mask; $mask" >"$work/msg"
    for p in ipv4 ipv6 mac tty user@host tsnet secret; do
        f=
        case $p in
        ipv4) re=$IPV4 ;;
        ipv6) re=$IPV6 ;;
        mac) re=$MAC ;;
        tty) re=$TTY ;;
        user@host) re=$SSHUH ;;
        tsnet) re=$TSNET f=-i ;;
        secret) re=$SECRET f=-i ;;
        esac
        # shellcheck disable=SC2086
        grep -E $f -e "$re" "$work/msg" | while IFS= read -r _; do
            echo "FAIL $s $p"
        done >>"$work/out"
    done
done

if [ -s "$work/out" ]; then
    cat "$work/out"
    echo FAIL
    exit 1
fi
echo PASS
