#!/bin/sh
# redact-board-log.sh - minimal redaction of a board log (stdin or FILE -> stdout).
#   redact-board-log.sh [FILE]
# Replaces: IPv4 -> <ip>, IPv6 -> <ip6>, MAC -> <mac>, /dev/tty* and
# /dev/serial/by-id/* -> <tty>, Serial / serial number values -> <serial>,
# host name (uname -n style lines, user@host) -> <host>.
# Lines starting with "CETRACE " or "VERDICT " pass through unchanged.
# Not covered (ambiguous): bare host names in free text, IPv6 with an
# embedded IPv4 tail, zone ids (%eth0).
set -u
[ $# -le 1 ] || {
    echo "usage: $0 [FILE]" >&2
    exit 2
}
if [ $# -eq 1 ]; then
    [ -r "$1" ] || {
        echo "$0: cannot read $1" >&2
        exit 2
    }
    exec <"$1"
fi
H='[0-9A-Fa-f]{1,4}'
# Order matters: serial, host, tty, mac, ipv6, ipv4. MAC and IPv4 appear twice
# so that two matches separated by one character are both replaced.
rsed() { sed -E "$@"; } # busybox-ok: busybox sed supports -E
rsed \
    -e '/^(CETRACE|VERDICT) /b' \
    -e 's/^([[:space:]]*(Serial|Serial Number|serial number|serial_no)[[:space:]]*[:=][[:space:]]*)[^[:space:]].*$/\1<serial>/' \
    -e 's/(serial number[[:space:]]*(is|[:=])?[[:space:]]*)[0-9A-Za-z]{6,}/\1<serial>/g' \
    -e 's/^(Linux )[^[:space:]]+( [0-9])/\1<host>\2/' \
    -e 's/^(hostname|nodename|host name|Hostname|Static hostname)([[:space:]]*[:=][[:space:]]*)[^[:space:]]+/\1\2<host>/' \
    -e 's/([A-Za-z0-9_.-]+)@[A-Za-z][A-Za-z0-9_.-]*([:~# $]|$)/\1@<host>\2/g' \
    -e 's#/dev/tty[A-Za-z0-9_]*#<tty>#g' \
    -e 's#/dev/serial/by-id/[^[:space:]"'"'"']*#<tty>#g' \
    -e 's/(^|[^0-9A-Fa-f:-])([0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}($|[^0-9A-Fa-f:-])/\1<mac>\3/g' \
    -e 's/(^|[^0-9A-Fa-f:-])([0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}($|[^0-9A-Fa-f:-])/\1<mac>\3/g' \
    -e "s/(^|[^0-9A-Za-z_:])($H:){7}$H(\$|[^0-9A-Za-z_:])/\1<ip6>\3/g" \
    -e "s/(^|[^0-9A-Za-z_:])(($H:){1,6}|:):($H(:$H){0,5})?(\$|[^0-9A-Za-z_:])/\1<ip6>\6/g" \
    -e 's/(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])/\1<ip>\3/g' \
    -e 's/(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])/\1<ip>\3/g'
