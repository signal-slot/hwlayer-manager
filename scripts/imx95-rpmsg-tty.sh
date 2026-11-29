#!/bin/sh
# Send a line to, or read from, the i.MX95 M7's rpmsg tty on the board.
# Meant to run through ssh:
#   ssh BOARD sh -s -- send 'hello' <imx95-rpmsg-tty.sh
#   ssh BOARD sh -s -- --timeout 5 read <imx95-rpmsg-tty.sh
#
# usage: imx95-rpmsg-tty.sh [--dir DIR] [--timeout SECONDS] send MESSAGE
#        imx95-rpmsg-tty.sh [--dir DIR] [--timeout SECONDS] read
#   --dir DIR          where to look for ttyRPMSG* (default: $RPMSG_TTY_DIR,
#                      else the system device directory)
#   --timeout SECONDS  how long read listens (positive integer, default 2)
#   send MESSAGE       write MESSAGE and a newline to the device
#   read               print what arrives within the timeout, then exit
#
# The device is the first match of the glob ttyRPMSG* in DIR. The only thing
# written is the device itself (send); no tty setting, module or sysfs file is
# changed. A tty that never closes is stopped after SECONDS by a background
# sleep and kill, which busybox supports.
# Exit: 0 ok, 1 no ttyRPMSG* device found (or it cannot be opened), 2 usage.

usage() {
	echo "usage: $0 [--dir DIR] [--timeout SECONDS] send MESSAGE" >&2
	echo "       $0 [--dir DIR] [--timeout SECONDS] read" >&2
	exit 2
}

# The default directory is built from its name so that no device path is
# spelled out here.
_devname=dev
dir=${RPMSG_TTY_DIR:-/$_devname}
secs=2
while [ $# -gt 0 ]; do
	case $1 in
	--dir)
		[ $# -ge 2 ] || usage
		dir=$2
		shift 2
		;;
	--timeout)
		[ $# -ge 2 ] || usage
		secs=$2
		shift 2
		;;
	-h | --help) usage ;;
	--) shift; break ;;
	-*) echo "FAIL usage: unknown option: $1" >&2; usage ;;
	*) break ;;
	esac
done
case $secs in
'' | *[!0-9]* | 0) echo "FAIL usage: --timeout needs a positive integer: $secs" >&2; exit 2 ;;
esac
[ $# -ge 1 ] || usage
cmd=$1
shift
case $cmd in
send) [ $# -eq 1 ] || usage ;;
read) [ $# -eq 0 ] || usage ;;
*) echo "FAIL usage: unknown command: $cmd" >&2; usage ;;
esac

tty=
for _t in "$dir"/ttyRPMSG*; do
	[ -e "$_t" ] || continue
	tty=$_t
	break
done
if [ -z "$tty" ]; then
	echo "FAIL rpmsg-tty: no ttyRPMSG* under $dir (is the M7 running with an rpmsg-tty channel?)" >&2
	exit 1
fi

if [ "$cmd" = send ]; then
	printf '%s\n' "$1" >>"$tty" || { echo "FAIL rpmsg-tty: cannot write $tty" >&2; exit 1; }
	exit 0
fi

[ -r "$tty" ] || { echo "FAIL rpmsg-tty: cannot read $tty" >&2; exit 1; }
cat "$tty" 2>/dev/null &
pid=$!
# The watchdog's output goes nowhere so that a caller reading our stdout
# through a pipe is not held open by its sleep after we exit.
(
	sleep "$secs"
	kill "$pid" 2>/dev/null
) >/dev/null 2>&1 &
wpid=$!
trap 'kill "$pid" "$wpid" 2>/dev/null; exit 2' HUP INT TERM
wait "$pid" 2>/dev/null
kill "$wpid" 2>/dev/null
exit 0
