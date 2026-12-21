#!/bin/sh
# display-guard.sh: stop a display manager or compositor only for a board
# run, then show it active again.
#
# Usage: display-guard.sh [--wait N] detect
#        display-guard.sh [--wait N] stop STATEFILE
#        display-guard.sh [--wait N] restore STATEFILE
#        display-guard.sh [--wait N] run [--drm-master] STATEFILE -- CMD...
#
# STATEFILE must be an absolute path under /tmp (no ".." component); any
# other path is refused with exit 2. Copying this script to the board with scp
# drops the execute bit: run it as `sh display-guard.sh ...` or chmod +x it
# first.
#
#   detect   print each active display unit, one per line. The candidates are
#            a fixed list of display managers, compositors and kiosk units
#            plus display-manager.service; a unit counts when
#            `systemctl is-active` says "active".
#   stop     `systemctl stop` each active unit and record it, one per line,
#            in STATEFILE (the caller names it, e.g. under /tmp on the
#            board). Prints "DISPLAY-GUARD stopped <unit>" per unit, or
#            "DISPLAY-GUARD none" (and writes an empty STATEFILE) when
#            nothing was active. Exit 1 if a stop command failed; every unit
#            is recorded before it is stopped, so restore still covers it.
#   restore  `systemctl start` every recorded unit, in the reverse of the
#            recorded (stop) order, then wait up to N seconds
#            (--wait, default 15) for each to be active. Prints
#            "DISPLAY-GUARD restored <unit> active" or
#            "DISPLAY-GUARD restore-failed <unit> <state>" per unit; exit 0
#            only if all are active. An empty STATEFILE prints
#            "DISPLAY-GUARD none" and exits 0. A missing STATEFILE prints
#            "DISPLAY-GUARD no-state-file" and exits 2 (nothing can be
#            shown to be active again, so it is not reported as success).
#            Only entries that are in CANDIDATES (or "init.d/<script>" with
#            <script> in INIT_CANDIDATES) are started or checked; any other
#            line of STATEFILE is ignored with
#            "display-guard: ignoring unlisted entry ..." on stderr.
#
#   run      run CMD. Without --drm-master nothing is stopped: CMD just runs
#            and its exit status is returned. With --drm-master the active
#            units are recorded and stopped first, and on EVERY exit path
#            (CMD succeeds, CMD fails, stop fails, SIGINT, SIGTERM, SIGHUP)
#            they are started again and confirmed with `systemctl is-active`
#            (weston is confirmed as `weston`). Exit status is CMD's, or
#            128+signal after a signal; if a unit does not come back the
#            helper prints "DISPLAY-GUARD restore-failed ..." and
#            "display-guard: FAILED: ..." on stderr and exits 70, whatever
#            CMD returned.
#
# Without a usable systemctl (not on PATH: a board without systemd) the
# helper looks at a second fixed list, INIT_CANDIDATES: SysV init scripts in
# /etc/init.d with the process each one starts (S49weston runs weston, as on
# the Forlinx Buildroot image). An entry counts as active when the script is
# executable and `pidof PROCESS` finds the process; it is recorded as
# "init.d/<script>". stop runs "<script> stop" and waits up to N seconds for
# the process to be gone; restore runs "<script> start" (detached with
# setsid, output to /dev/null) and waits for the process to run, then checks
# once more a second later. The output lines are the same as for units.
# When no init candidate is active either, nothing can be stopped or
# restored: stop and restore print
# "DISPLAY-GUARD no-systemd: units not managed" (never the "none" form, which
# means "looked and found nothing active"), exit 0 so the callers carry on,
# and a stop still writes an empty STATEFILE. detect prints nothing. run
# --drm-master prints the same line from its stop and its restore step.
#
# STATEFILE must be an absolute path under /tmp without "..": the helper
# writes nothing anywhere else.
#
# The helper only runs systemctl is-active, stop and start, on units that
# were already active (without systemd: the listed init scripts' stop and
# start, and pidof). It never enables, disables, masks or edits units, and
# never touches DRM, udev or seat configuration.

# Order matters: stop walks this list top to bottom, restore walks the
# recorded units bottom to top. Display managers and compositor sessions come
# first (weston-graphical-session before weston itself), the seat daemon
# seatd-weston last, so it is stopped after, and started before, the
# compositor that uses it.
CANDIDATES="display-manager.service gdm.service gdm3.service lightdm.service
sddm.service lxdm.service xdm.service greetd.service
weston-graphical-session.service weston.service
cage.service cog.service sway.service plasma-kiosk.service kiosk.service
seatd-weston.service"

# Without systemd only: "<init script>:<process>" pairs, stopped in list
# order and restored in reverse. DISPLAY_GUARD_INITDIR replaces /etc/init.d
# (for the host test only).
INIT_CANDIDATES="S49weston:weston"
initdir=${DISPLAY_GUARD_INITDIR:-/etc/init.d}

wait_s=15

NOSYSTEMD="DISPLAY-GUARD no-systemd: units not managed"
have_systemd() { command -v systemctl > /dev/null 2>&1; }

die() { echo "display-guard: $*" >&2; exit 2; }

# init_proc NAME: the process of init script NAME, empty if it is not listed.
init_proc() {
	for e in $INIT_CANDIDATES; do
		[ "${e%%:*}" = "$1" ] && { echo "${e#*:}"; return 0; }
	done
	return 0
}
proc_running() { pidof "$1" > /dev/null 2>&1; }

# unit_state UNIT: "active" or another word, for systemd units and init.d/ entries.
unit_state() {
	case $1 in
	init.d/*)
		p=$(init_proc "${1#init.d/}")
		if [ -n "$p" ] && proc_running "$p"; then echo active; else echo inactive; fi
		;;
	*) systemctl is-active "$1" 2>/dev/null ;;
	esac
}

# unit_stop UNIT: stop it; for an init script wait for its process to end.
unit_stop() {
	case $1 in
	init.d/*)
		s=${1#init.d/}
		p=$(init_proc "$s")
		[ -n "$p" ] && [ -x "$initdir/$s" ] || return 1
		"$initdir/$s" stop < /dev/null > /dev/null 2>&1
		i=0
		while proc_running "$p"; do
			[ "$i" -ge "$wait_s" ] && return 1
			sleep 1
			i=$((i + 1))
		done
		return 0
		;;
	*) systemctl stop "$1" ;;
	esac
}

# listed UNIT: is UNIT one of CANDIDATES, or "init.d/<script>" with
# <script> in INIT_CANDIDATES? Exact names only, so "/" or ".." never match.
listed() {
	case $1 in
	init.d/*) [ -n "$(init_proc "${1#init.d/}")" ] ;;
	*)
		for c in $CANDIDATES; do
			[ "$c" = "$1" ] && return 0
		done
		return 1
		;;
	esac
}

# unit_start UNIT: start it, detached from the caller's terminal and files.
# Only a listed unit is ever started.
unit_start() {
	listed "$1" || return 1
	case $1 in
	init.d/*)
		s=${1#init.d/}
		[ -x "$initdir/$s" ] || return 1
		if command -v setsid > /dev/null 2>&1; then
			setsid "$initdir/$s" start < /dev/null > /dev/null 2>&1
		else
			"$initdir/$s" start < /dev/null > /dev/null 2>&1
		fi
		;;
	*) systemctl start "$1" ;;
	esac
}

# has_init_units STATEFILE: does it record a listed init.d/ entry?
has_init_units() {
	[ -r "$1" ] || return 1
	while read -r u; do
		case $u in
		init.d/*) listed "$u" && return 0 ;;
		esac
	done < "$1"
	return 1
}

# listed_units STATEFILE: the recorded entries that are listed, in order.
# Anything else (a state file under /tmp can be written by anyone) is
# reported on stderr and never started or checked.
listed_units() {
	while read -r u; do
		[ -n "$u" ] || continue
		if listed "$u"; then
			echo "$u"
		else
			echo "display-guard: ignoring unlisted entry $u" >&2
		fi
	done < "$1"
}

# Only /tmp may be written (board rule).
check_state_path() {
	case $1 in
	*/../* | */..) die "STATEFILE must not contain .." ;;
	/tmp/?*) ;;
	*) die "STATEFILE must be an absolute path under /tmp" ;;
	esac
}

# restore_units STATEFILE: start every recorded unit, wait, print the verdict.
# Returns 0 only if every unit is confirmed active.
restore_units() {
	have_systemd || has_init_units "$1" || { echo "$NOSYSTEMD"; return 0; }
	units=$(listed_units "$1")
	[ -n "$units" ] || { echo "DISPLAY-GUARD none"; return 0; }
	# Reverse the recorded (stop) order: seat daemon first, compositor last.
	rev=
	for u in $units; do
		rev="$u $rev"
	done
	units=$rev
	for u in $units; do
		unit_start "$u" || :
	done
	rc=0
	for u in $units; do
		i=0
		while :; do
			st=$(unit_state "$u")
			[ "$st" = active ] && break
			[ "$i" -ge "$wait_s" ] && break
			sleep 1
			i=$((i + 1))
		done
		# The board rule names `systemctl is-active weston`: confirm that
		# form too, so a differently-spelled unit cannot hide a failure.
		if [ "$st" = active ] && [ "$u" = weston.service ]; then
			st=$(systemctl is-active weston 2>/dev/null)
		fi
		# An init script only forks its process: make sure it is still
		# there a second later, not a compositor that died at start.
		case $u in
		init.d/*)
			if [ "$st" = active ]; then
				sleep 1
				st=$(unit_state "$u")
			fi
			;;
		esac
		if [ "$st" = active ]; then
			echo "DISPLAY-GUARD restored $u active"
		else
			echo "DISPLAY-GUARD restore-failed $u ${st:-unknown}"
			rc=1
		fi
	done
	return $rc
}

# stop_units STATEFILE: record, then stop, each active unit.
stop_units() {
	: > "$1" || die "cannot write $1"
	units=$(detect)
	if [ -z "$units" ] && ! have_systemd; then
		echo "$NOSYSTEMD"
		return 0
	fi
	if [ -z "$units" ]; then
		echo "DISPLAY-GUARD none"
		return 0
	fi
	rc=0
	for u in $units; do
		# Record first: a half-failed stop must still be restored.
		echo "$u" >> "$1"
		if unit_stop "$u"; then
			echo "DISPLAY-GUARD stopped $u"
		else
			echo "DISPLAY-GUARD stop-failed $u"
			rc=1
		fi
	done
	return $rc
}

detect() {
	if ! have_systemd; then
		for e in $INIT_CANDIDATES; do
			s=${e%%:*}
			[ -x "$initdir/$s" ] || continue
			proc_running "${e#*:}" && echo "init.d/$s"
		done
		return 0
	fi
	for u in $CANDIDATES; do
		if [ "$(systemctl is-active "$u" 2>/dev/null)" = active ]; then
			echo "$u"
		fi
	done
	return 0
}

while [ $# -gt 0 ]; do
	case $1 in
	--wait)
		[ $# -ge 2 ] || die "--wait needs a number"
		wait_s=$2
		shift 2 ;;
	--wait=*)
		wait_s=${1#--wait=}
		shift ;;
	*) break ;;
	esac
done
case $wait_s in
'' | *[!0-9]*) die "--wait must be a whole number of seconds" ;;
esac

cmd=${1:-}
case $cmd in
detect)
	detect
	;;
stop)
	state=${2:-}
	[ -n "$state" ] || die "stop needs a STATEFILE"
	check_state_path "$state"
	stop_units "$state"
	exit $?
	;;
restore)
	state=${2:-}
	[ -n "$state" ] || die "restore needs a STATEFILE"
	check_state_path "$state"
	if ! have_systemd && ! has_init_units "$state"; then
		echo "$NOSYSTEMD"
		exit 0
	fi
	if [ ! -f "$state" ]; then
		echo "DISPLAY-GUARD no-state-file"
		exit 2
	fi
	restore_units "$state"
	exit $?
	;;
run)
	shift
	master=0
	if [ "${1:-}" = --drm-master ]; then
		master=1
		shift
	fi
	state=${1:-}
	[ -n "$state" ] || die "run needs a STATEFILE"
	shift
	[ "${1:-}" = -- ] || die "run needs -- before the command"
	shift
	[ $# -gt 0 ] || die "run needs a command"
	if [ $master -eq 0 ]; then
		# DRM master not requested: leave every display client alone.
		"$@"
		exit $?
	fi
	check_state_path "$state"
	pid=
	sig=0
	done_restore=0
	finish() {
		# Idempotent: runs once, from EXIT or from a signal.
		[ $done_restore -eq 0 ] || return 0
		done_restore=1
		trap '' INT TERM HUP
		if [ -n "$pid" ]; then
			kill "$pid" 2>/dev/null
			wait "$pid" 2>/dev/null
		fi
		[ -f "$state" ] || return 0
		if ! restore_units "$state"; then
			echo "display-guard: FAILED: display not restored; the board is not in its starting state" >&2
			return 1
		fi
		return 0
	}
	on_sig() { sig=$1; finish; fin=$?; [ $fin -eq 0 ] || exit 70; exit $((128 + sig)); }
	trap 'on_sig 2' INT
	trap 'on_sig 15' TERM
	trap 'on_sig 1' HUP
	trap 'finish' EXIT
	if ! stop_units "$state"; then
		finish || exit 70
		exit 1
	fi
	"$@" &
	pid=$!
	wait "$pid"
	crc=$?
	pid=
	finish || exit 70
	exit $crc
	;;
*)
	die "usage: display-guard.sh [--wait N] detect|stop STATEFILE|restore STATEFILE|run [--drm-master] STATEFILE -- CMD... (STATEFILE: absolute path under /tmp; scp drops the execute bit, so use sh or chmod +x)"
	;;
esac
