#!/bin/sh
# Guarded tidss unbind/bind on a Verdin AM62P (Torizon, Linux tidss on the A53),
# driven from the host over ssh. See am62p-tidss-rebind-README.md.
#
# usage: am62p-tidss-rebind.sh [--dry-run] [-o DIR] [--stop-unit UNIT]...
#            [--timeout SEC] [--wait SEC] [DEST]
#   DEST  ssh destination; default: AM62P_SSH_DEST (from the lease, never
#         stored in a file, never printed).
# Environment: SSH  ssh command (default ssh; split on spaces).
#
# Never reboots, never touches the boot chain or bootloader, never loads or
# unloads a module: the only writes are the driver's unbind and bind files.
# Exit: 0 both steps ok (or dry run), 1 a step failed, 2 usage.

usage() {
	echo "usage: am62p-tidss-rebind.sh [--dry-run] [-o DIR] [--stop-unit UNIT]... [--timeout SEC] [--wait SEC] [DEST]  (or set AM62P_SSH_DEST)" >&2
	exit 2
}
isnum() { case $1 in '' | *[!0-9]*) return 1 ;; *) [ "$1" -gt 0 ] ;; esac; }

dry=0
out=
units=
tmo=15
wait_s=2
dest=
while [ $# -gt 0 ]; do
	case $1 in
	--dry-run) dry=1; shift ;;
	-o) [ $# -ge 2 ] && [ -n "$2" ] || usage; out=$2; shift 2 ;;
	--stop-unit)
		[ $# -ge 2 ] || usage
		case $2 in
		'' | *[!A-Za-z0-9_.@:-]*) echo "bad unit name" >&2; exit 2 ;;
		esac
		units="$units $2"; shift 2 ;;
	--timeout) [ $# -ge 2 ] && isnum "$2" || usage; tmo=$2; shift 2 ;;
	--wait) [ $# -ge 2 ] && isnum "$2" || usage; wait_s=$2; shift 2 ;;
	-h | --help) usage ;;
	-*) usage ;;
	*) [ -z "$dest" ] || usage; dest=$1; shift ;;
	esac
done
dest=${dest:-${AM62P_SSH_DEST:-}}
if [ "$dry" -eq 0 ] && [ -z "$dest" ]; then
	echo "REBIND FAIL no destination given" >&2
	usage
fi
[ -n "$dest" ] || dest='<dest>'
SSH=${SSH:-ssh}
DRV=/sys/bus/platform/drivers/tidss

if [ -n "$out" ] && [ "$dry" -eq 0 ]; then
	mkdir -p "$out" || { echo "cannot create $out" >&2; exit 2; }
fi

# rr NAME CMD: run (or print) one remote command; raw output to $out/NAME.txt.
# Returns the remote exit status; output is left in $RR_OUT.
RR_OUT=
rr() {
	name=$1
	cmd=$2
	if [ "$dry" -eq 1 ]; then
		echo "DRYRUN [$name] $cmd"
		RR_OUT=
		return 0
	fi
	# shellcheck disable=SC2086
	RR_OUT=$($SSH -o BatchMode=yes -o ConnectTimeout=10 "$dest" "$cmd" 2>&1)
	rc=$?
	if [ -n "$out" ]; then printf '%s\n' "$RR_OUT" > "$out/$name.txt"; fi
	return $rc
}

# Remote state capture (read only). $1 is the dmesg tail length.
state_cmd() {
	cat <<EOS
echo '## dmesg tail'; dmesg 2>&1 | tail -n $1
echo '## connectors'
for d in /sys/class/drm/card*-*; do [ -d "\$d" ] || continue
  echo "CONNECTOR \${d##*/} \$(cat "\$d/status" 2>&1) enabled=\$(cat "\$d/enabled" 2>&1)"; done
echo '## modetest'
if command -v modetest >/dev/null 2>&1; then modetest -M tidss -c 2>&1; modetest -M tidss -p 2>&1; else echo 'modetest not found'; fi
echo '## holders of /dev/dri/card*'
if command -v fuser >/dev/null 2>&1; then fuser -v /dev/dri/card* 2>&1
elif command -v lsof >/dev/null 2>&1; then lsof /dev/dri/card* 2>&1
else echo 'neither fuser nor lsof found'; fi
exit 0
EOS
}

# 1. device name, from the driver directory (links other than module).
find_cmd="for p in $DRV/*; do [ -L \"\$p\" ] || continue; n=\${p##*/}; case \$n in module) continue ;; esac; echo \"\$n\"; done"
if [ "$dry" -eq 1 ]; then
	echo "DRYRUN [find-device] $find_cmd"
	dev='<tidss-device>'
else
	rr find-device "$find_cmd" || { echo "REBIND FAIL cannot list $DRV"; exit 1; }
	dev=$(printf '%s\n' "$RR_OUT" | sed -n '1p')
	n=$(printf '%s\n' "$RR_OUT" | grep -c .)
	case $dev in
	'' | *[!A-Za-z0-9_.:-]*) echo "REBIND FAIL no tidss device bound under $DRV"; exit 1 ;;
	esac
	[ "$n" -eq 1 ] || { echo "REBIND FAIL $n devices under $DRV, expected 1"; exit 1; }
	echo "REBIND DEVICE found"
fi

# 2. state before
rr state-before "$(state_cmd 60)"
[ "$dry" -eq 1 ] || echo "REBIND STATE before saved"

# 3. optional: stop named display users
for u in $units; do
	rr "stop-$u" "systemctl stop $u 2>&1"
	[ "$dry" -eq 1 ] || { [ "$rc" -eq 0 ] && echo "REBIND STOP $u ok" || echo "REBIND STOP $u FAIL"; }
done

# 4. unbind, wait, bind; each with a timeout.
w() { # FILE: write the device name to the driver's FILE, with a timeout
	echo "if command -v timeout >/dev/null 2>&1; then timeout $tmo sh -c \"echo '$dev' > $DRV/$1\"; else echo '$dev' > $DRV/$1; fi"
}
mark="dmesg | wc -l"
rr dmesg-mark "$mark"
lines=${RR_OUT:-0}
case $lines in *[!0-9]*) lines=0 ;; esac
rr unbind "$(w unbind)"
urc=$rc
if [ "$dry" -eq 0 ]; then [ "$urc" -eq 0 ] && echo "REBIND UNBIND ok" || echo "REBIND UNBIND FAIL"; fi
rr wait "sleep $wait_s"
rr bind "$(w bind)"
brc=$rc
if [ "$dry" -eq 0 ]; then [ "$brc" -eq 0 ] && echo "REBIND BIND ok" || echo "REBIND BIND FAIL"; fi
rr wait2 "sleep $wait_s"

# 5. state after, plus dmesg since the unbind
rr state-after "$(state_cmd 60)"
rr dmesg-since "dmesg 2>&1 | tail -n +$((lines + 1))"
if [ "$dry" -eq 1 ]; then
	echo "DRYRUN nothing was run on the board"
	exit 0
fi

# 6. verdict lines
printf '%s\n' "$RR_OUT" | sed 's/^/REBIND DMESG /' | head -n 80
rr connectors "for d in /sys/class/drm/card*-*; do [ -d \"\$d\" ] || continue; echo \"\${d##*/} \$(cat \$d/status 2>&1)\"; done; true"
printf '%s\n' "$RR_OUT" | grep . | sed 's/^card[0-9]*-//; s/^/REBIND CONNECTOR /'
[ "$urc" -eq 0 ] && [ "$brc" -eq 0 ] || exit 1
exit 0
