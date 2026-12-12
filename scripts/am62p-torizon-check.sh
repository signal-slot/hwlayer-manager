#!/bin/sh
# Read-only check over ssh that a Verdin AM62P is running Torizon.
#
# usage: am62p-torizon-check.sh [--boot-id-before ID] [DEST]
#   DEST  ssh destination; default: the environment variable AM62P_SSH_DEST.
#         It comes from the lease and is never printed.
#   --boot-id-before ID
#         the /proc/sys/kernel/random/boot_id read before the run. If given,
#         the board's boot_id must differ (proof of a reboot), else
#         "TORIZON NOT-UP same boot id, no reboot happened". Without it the
#         verdicts are unchanged. BOOT_ID and PROC_UPTIME lines are always
#         printed.
# Environment: SSH  ssh command (default ssh; may carry options, split on
#                   spaces). BatchMode and a connect timeout are added.
#
# One ssh connection runs read-only commands only (date -u, os-release,
# uname -r, uptime, ostree admin status, systemctl is-system-running, the
# remoteproc name/state/firmware files). Output is "KEY value" lines, then
# exactly one verdict line:
#   TORIZON UP                 os-release names Torizon and systemd is
#                              running or degraded
#   TORIZON NOT-UP <reason>
# A remote line starting with 'TORIZON ' is shown as 'REMOTE-TORIZON ...', so
# only this script's own line starts with 'TORIZON '.
# IPv4, IPv6 and MAC addresses and host names in remote lines (a word after
# 'host'/'hostname', user@host, dotted names, <name>-<digits> device names)
# are replaced by <redacted>, <ip> or <mac>; serial-number lines are removed.
# The destination is never printed.
# Exit: 0 only on TORIZON UP, 1 not up, 2 usage.

before=
dest=
while [ $# -gt 0 ]; do
	case $1 in
	--boot-id-before)
		[ $# -ge 2 ] && [ -n "$2" ] || { dest=; break; }
		before=$2
		shift 2
		;;
	*)
		[ -z "$dest" ] || { dest=; break; }
		dest=$1
		shift
		;;
	esac
done
[ $# -eq 0 ] && dest=${dest:-${AM62P_SSH_DEST:-}}
if [ -z "$dest" ] || [ $# -gt 0 ]; then
	echo "usage: am62p-torizon-check.sh [--boot-id-before ID] [DEST]  (or set AM62P_SSH_DEST)" >&2
	echo "TORIZON NOT-UP no destination given"
	exit 2
fi
SSH=${SSH:-ssh}

# Runs on the board. Reads only; writes nothing.
remote='
osv() { sed -n "s/^$1=//p" /etc/os-release 2>/dev/null | head -n 1 | tr -d "\"" ; }
echo "DATE $(date -u +%Y-%m-%dT%H:%M:%SZ)"
for k in ID NAME VERSION_ID PRETTY_NAME VARIANT; do echo "OS_$k $(osv $k)"; done
echo "KERNEL $(uname -r)"
echo "UPTIME $(uptime)"
echo "BOOT_ID $(cat /proc/sys/kernel/random/boot_id 2>/dev/null)"
echo "PROC_UPTIME $(cut -d" " -f1 /proc/uptime 2>/dev/null)"
if command -v ostree >/dev/null 2>&1; then
	ostree admin status 2>&1 | sed "s/^/OSTREE /"
fi
echo "SYSTEMD $(systemctl is-system-running 2>/dev/null)"
for d in /sys/class/remoteproc/remoteproc*; do
	[ -d "$d" ] || continue
	echo "REMOTEPROC ${d##*/} name $(cat "$d/name" 2>/dev/null) state $(cat "$d/state" 2>/dev/null) firmware $(cat "$d/firmware" 2>/dev/null)"
done
echo "END"
'

nu() { echo "TORIZON NOT-UP $1"; exit 1; }

# shellcheck disable=SC2086
raw=$($SSH -o BatchMode=yes -o ConnectTimeout=10 "$dest" "$remote" 2>/dev/null) ||
	nu "ssh failed"
case $raw in
*"
END") ;;
*) nu "incomplete answer" ;;
esac

# scrub: serial lines, IPv4/IPv6/MAC addresses, host names. Host names are
# found by shape: the word after host/hostname, user@host, names with a dot
# and an alphabetic last label, and names ending in -<4+ digits>.
out=$(printf '%s\n' "$raw" | sed '/^END$/d' | grep -vi 'serial' |
	sed -E -e 's/[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+/<ip>/g' \
		-e 's/[0-9A-Fa-f]{2}(:[0-9A-Fa-f]{2}){5}/<mac>/g' \
		-e 's/([0-9A-Fa-f]{1,4}:){7}[0-9A-Fa-f]{1,4}/<ip6>/g' \
		-e 's/[0-9A-Fa-f:]*[0-9A-Fa-f]*::[0-9A-Fa-f:]*/<ip6>/g' \
		-e 's/^TORIZON /REMOTE-TORIZON /' |
	sed -E -e '/^(BOOT_ID|DATE|PROC_UPTIME|KERNEL) /!{' \
		-e 's/(^|[^A-Za-z0-9_-])([Hh]ost(name)?[ =:]+)[A-Za-z0-9_.-]+/\1\2<redacted>/g' \
		-e 's/[A-Za-z0-9_.-]+@[A-Za-z0-9_.-]+/<redacted>/g' \
		-e 's/[A-Za-z0-9_-]*[A-Za-z_-][A-Za-z0-9_-]*(\.[A-Za-z0-9_-]+)*\.[A-Za-z]{2,}([^A-Za-z0-9_.-]|$)/<redacted>\2/g' \
		-e 's/[A-Za-z][A-Za-z0-9_]*(-[A-Za-z0-9_]+)*-[0-9]{4,}/<redacted>/g' \
		-e '}')
printf '%s\n' "$out"

os=$(printf '%s\n' "$out" | grep -E '^OS_(ID|NAME|PRETTY_NAME) ' | tr 'A-Z' 'a-z')
case $os in
*torizon*) ;;
*) nu "os-release does not name Torizon" ;;
esac
st=$(printf '%s\n' "$out" | sed -n 's/^SYSTEMD //p' | head -n 1)
case $st in
running | degraded) ;;
*) nu "system state '${st:-unknown}'" ;;
esac
if [ -n "$before" ]; then
	now=$(printf '%s\n' "$out" | sed -n 's/^BOOT_ID //p' | head -n 1)
	[ -n "$now" ] || nu "boot id unreadable"
	[ "$now" != "$before" ] || nu "same boot id, no reboot happened"
fi
echo "TORIZON UP"
exit 0
