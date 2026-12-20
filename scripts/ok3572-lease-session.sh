#!/bin/sh
# ok3572-lease-session.sh: board-side driver for the OK3572-C drm-lease-client
# session of docs/wp5-lease-client-runbook-ok3572.md (plan #474). It runs
# sections 4 to 6 and the teardown of section 10: stop the factory Weston,
# start drm-lease-manager first so that it is the only opener of the DRM card,
# then the AGL-patched Weston as a lessee, then this repository's harness on
# the second lease. 'down' undoes that and puts the factory Weston back.
#
# usage: ok3572-lease-session.sh up PREFIX RUNDIR
#        ok3572-lease-session.sh snapshot RUNDIR
#        ok3572-lease-session.sh down RUNDIR
#
#   up        stop the factory Weston with /etc/init.d/S49weston stop, then
#             start drm-lease-manager, the patched Weston and the harness, one
#             after another, each detached with stdout and stderr in a log under
#             RUNDIR and its pid in RUNDIR/<name>.pid.
#   snapshot  capture the DRM lease state (debugfs clients, holders, dlm
#             sockets, processes) into RUNDIR/snapshot-<UTC stamp>.txt.
#   down      stop the harness, the Weston and drm-lease-manager, in that
#             order, by the pids this script recorded; remove the files it
#             created; then /etc/init.d/S49weston start and check that a weston
#             process runs. Prints RESTORE-OK or RESTORE-FAILED as the last
#             line.
#
# PREFIX is the private prefix of the patched Weston ($P of the runbook:
# PREFIX/bin/weston, PREFIX/lib). RUNDIR is the session directory ($W of the
# runbook): the staged binaries, dlm.toml, the Weston config, the dlm socket
# directory and every log. Both are absolute, hold no ".." and no character
# outside [A-Za-z0-9_./-], because the command lines below are split on spaces.
#
# Environment (the defaults follow the runbook; the README marks every default
# that is inferred rather than read from source):
#   ROOT        prefix for /etc, /proc and /sys. Empty on a board; the host
#               test points it at a fake root. Nothing outside ROOT is read
#               from /proc or /sys in that mode.
#   DLM_BIN, HARNESS_BIN, WESTON_BIN
#               the three binaries (default RUNDIR/drm-lease-manager,
#               RUNDIR/drm-harness, PREFIX/bin/weston).
#   DLM_DEVICE  the DRM device drm-lease-manager opens.
#   DLM_ARGS, WESTON_ARGS, HARNESS_ARGS
#               the arguments after each binary; split on spaces.
#   WESTON_LEASE, HARNESS_LEASE, HARNESS_SECONDS, WESTON_CONFIG, WESTON_LOG,
#   WESTON_LIBDIRS, DLM_DIR, XDG_DIR
#               the pieces those defaults are built from.
#   START_WAIT, STOP_WAIT, RESTORE_WAIT
#               seconds to wait for a start, for a stop and for the restored
#               Weston.
#   SNAPSHOT_SH the read-only snapshot script to use; default the
#               drm-lease-state-snapshot.sh next to this script.
#
# It writes only under RUNDIR. It never touches DRM, udev or seat
# configuration, never edits anything under /etc, and starts nothing but the
# three programs above. POSIX sh plus busybox-compatible tools (sh, env,
# setsid where it exists, sleep, kill, cat, date, readlink, awk-free shell
# parameter expansion).
# See ok3572-lease-session-README.md.

here=$(cd "$(dirname "$0")" && pwd)
ROOT=${ROOT:-}

usage() {
	sed -n '2,/^# See/s/^# \{0,1\}//p' "$0" >&2
	exit 2
}
die() {
	echo "ok3572-lease-session: $*" >&2
	exit 2
}

# check_path PATH: refuse anything that would break word splitting or escape
# RUNDIR. Every path this script is given or builds goes through it.
check_path() {
	case $1 in
	/*) ;;
	*) die "path must be absolute: $1" ;;
	esac
	case $1 in
	*/../* | */..) die "path must not contain ..: $1" ;;
	esac
	case $1 in
	*[!A-Za-z0-9_./-]*) die "path has a character outside [A-Za-z0-9_./-]: $1" ;;
	esac
}

# --- process helpers --------------------------------------------------------

# alive PID: is PID running and not a zombie? A pid this shell started becomes
# a zombie until it is waited for, and kill -0 still succeeds on a zombie, so
# the state letter decides. This reads the real /proc even with ROOT set: the
# pid is one this script started, not board state, and a stub that exits at
# once must be seen as dead.
alive() {
	kill -0 "$1" 2>/dev/null || return 1
	s=$(cat "/proc/$1/stat" 2>/dev/null) || return 0
	[ -n "$s" ] || return 0
	st=${s#*\)}
	st=${st# }
	st=${st%% *}
	[ "$st" != Z ]
}

# my_pids: the pids this session recorded, one per line.
my_pids() {
	for n in harness weston dlm; do
		[ -f "$rundir/$n.pid" ] || continue
		p=$(cat "$rundir/$n.pid" 2>/dev/null)
		case $p in
		'' | *[!0-9]*) ;;
		*) echo "$p" ;;
		esac
	done
}

# weston_pids: every pid whose comm is exactly "weston" under $ROOT/proc that
# this session did not start. The patched Weston is also named weston, so the
# recorded pids are excluded; the factory one is /usr/bin/weston.
weston_pids() {
	mine=" $(my_pids) "
	for d in "$ROOT"/proc/[0-9]*; do
		[ -r "$d/comm" ] || continue
		c=$(cat "$d/comm" 2>/dev/null) || continue
		[ "$c" = weston ] || continue
		p=${d##*/}
		case $mine in
		*" $p "*) continue ;;
		esac
		echo "$p"
	done
}

# card0_holders: fds that point at /dev/dri/card0, one "pid fd" per line.
card0_holders() {
	for l in "$ROOT"/proc/[0-9]*/fd/*; do
		[ -L "$l" ] || continue
		t=$(readlink "$l" 2>/dev/null) || continue
		case $t in
		*/dev/dri/card0 | /dev/dri/card0)
			p=${l#"$ROOT"/proc/}
			echo "${p%%/*} ${l##*/}"
			;;
		esac
	done
}

# dir_entries NAME: the names of the entries of a directory, one per line.
dir_entries() {
	for f in "$1"/*; do
		[ -e "$f" ] || continue
		echo "${f##*/}"
	done
}

# --- the run directory ------------------------------------------------------

# record PATH: remember a file or directory this script created, so that
# 'down' removes exactly those and nothing else.
record() {
	printf '%s\n' "$1" >>"$manifest"
}

# manifest_of RUNDIR: set $manifest.
manifest_of() {
	manifest=$rundir/.ok3572-lease-session.files
}

# cleanup: remove the recorded files and directories, and the manifest itself.
# Only paths under RUNDIR are removed, only with rmdir (never recursive), and
# a recorded path that is gone is skipped.
cleanup() {
	[ -f "$manifest" ] || return 0
	while read -r p; do
		[ -n "$p" ] || continue
		case $p in
		"$rundir"/*) ;;
		*)
			echo "KEEP (outside RUNDIR) $p"
			continue
			;;
		esac
		if [ -d "$p" ]; then
			rmdir "$p" 2>/dev/null && echo "REMOVED $p"
		elif [ -f "$p" ] || [ -L "$p" ]; then
			rm -f "$p" && echo "REMOVED $p"
		fi
	done <"$manifest"
	rm -f "$manifest"
}

# --- starting and stopping --------------------------------------------------

# run_bg NAME LOG CMDLINE: run CMDLINE (split on spaces) detached, with both
# streams in LOG, write its pid to RUNDIR/NAME.pid and wait for the pid to
# stay alive. The pid is written by the child itself before it execs, so it is
# right even where setsid has to fork.
run_bg() {
	_name=$1
	_log=$2
	_cmd=$3
	_pidf=$rundir/$_name.pid
	rm -f "$_pidf"
	record "$_log"
	set -f
	# shellcheck disable=SC2086
	set -- $_cmd
	set +f
	[ $# -gt 0 ] || {
		echo "ok3572-lease-session: empty command line for $_name" >&2
		return 1
	}
	if [ -n "$SETSID" ]; then
		$SETSID sh -c 'echo $$ > "$1"; shift; exec "$@"' sh "$_pidf" "$@" >"$_log" 2>&1 </dev/null &
	else
		sh -c 'echo $$ > "$1"; shift; exec "$@"' sh "$_pidf" "$@" >"$_log" 2>&1 </dev/null &
	fi
	i=0
	while [ ! -s "$_pidf" ]; do
		if [ "$i" -ge "$START_WAIT" ]; then
			echo "ok3572-lease-session: $_name wrote no pid within ${START_WAIT}s" >&2
			return 1
		fi
		sleep 1
		i=$((i + 1))
	done
	_pid=$(cat "$_pidf")
	i=0
	while ! alive "$_pid"; do
		if [ "$i" -ge "$START_WAIT" ]; then
			echo "ok3572-lease-session: $_name (pid $_pid) is not running after ${START_WAIT}s; see $_log" >&2
			return 1
		fi
		sleep 1
		i=$((i + 1))
	done
	record "$_pidf"
	echo "START $_name pid=$_pid log=$_log"
	return 0
}

# stop_one NAME: stop the process of NAME by its recorded pid, TERM first and
# then KILL. A missing or unreadable pid file is not an error: 'down' follows
# a partial 'up'.
stop_one() {
	_name=$1
	_pidf=$rundir/$_name.pid
	[ -f "$_pidf" ] || {
		echo "SKIP $_name (no pid file)"
		return 0
	}
	_pid=$(cat "$_pidf" 2>/dev/null)
	rm -f "$_pidf"
	case $_pid in
	'' | *[!0-9]*)
		echo "SKIP $_name (unreadable pid file)"
		return 0
		;;
	esac
	if alive "$_pid"; then
		kill -TERM "$_pid" 2>/dev/null || :
		i=0
		while alive "$_pid"; do
			[ "$i" -ge "$STOP_WAIT" ] && break
			sleep 1
			i=$((i + 1))
		done
		if alive "$_pid"; then
			kill -KILL "$_pid" 2>/dev/null || :
			sleep 1
		fi
	fi
	echo "STOPPED $_name pid=$_pid"
	return 0
}

# --- subcommands ------------------------------------------------------------

cmd_up() {
	prefix=$1
	rundir=$2
	check_path "$prefix"
	check_path "$rundir"
	manifest_of

	dlm_dir=${DLM_DIR:-$rundir/dlm}
	xdg_dir=${XDG_DIR:-$rundir/xdg}
	weston_config=${WESTON_CONFIG:-$rundir/weston-lease.ini}
	weston_log=${WESTON_LOG:-$rundir/weston-lease.log}
	weston_libdirs=${WESTON_LIBDIRS:-$prefix/lib:$prefix/lib/libweston-15}
	weston_lease=${WESTON_LEASE:-dsi}
	harness_lease=${HARNESS_LEASE:-hdmi}
	harness_seconds=${HARNESS_SECONDS:-600}
	dlm_device=${DLM_DEVICE:-/dev/dri/card0}
	weston_bin=${WESTON_BIN:-$prefix/bin/weston}
	dlm_bin=${DLM_BIN:-$rundir/drm-lease-manager}
	harness_bin=${HARNESS_BIN:-$rundir/drm-harness}

	if [ -z "${DLM_ARGS:-}" ]; then
		# read from source, docs/dlm-aarch64.md: --config takes the path, -u
		# takes a dummy argument and the device goes last.
		dlm_args="--config $rundir/dlm.toml -v -u 1 $dlm_device"
		[ -f "$rundir/dlm.toml" ] || die "$rundir/dlm.toml is not there (stage it as the runbook does)"
	else
		dlm_args=$DLM_ARGS
	fi
	if [ -z "${WESTON_ARGS:-}" ]; then
		# --drm-lease is the option the AGL patch adds (read from source,
		# docs/agl-drm-lease-patches-source.md rows 5, 8).
		weston_args="--drm-lease=$weston_lease --config=$weston_config --renderer=pixman --log=$weston_log"
		[ -f "$weston_config" ] || die "$weston_config is not there (stage it as the runbook does)"
	else
		weston_args=$WESTON_ARGS
	fi
	if [ -z "${HARNESS_ARGS:-}" ]; then
		harness_args="--source dlm --lease $harness_lease --seconds $harness_seconds two-planes"
	else
		harness_args=$HARNESS_ARGS
	fi

	check_path "$dlm_dir"
	check_path "$xdg_dir"
	check_path "$weston_bin"
	check_path "$dlm_bin"
	check_path "$harness_bin"

	[ -x "$weston_bin" ] || die "not executable: $weston_bin"
	[ -x "$dlm_bin" ] || die "not executable: $dlm_bin"
	[ -x "$harness_bin" ] || die "not executable: $harness_bin"
	command -v env >/dev/null 2>&1 || die "env is not on PATH"

	# A session that is still up must be brought down first: two drm-lease
	# managers on one card would not be the runbook's cast.
	for n in harness weston dlm; do
		[ -f "$rundir/$n.pid" ] || continue
		p=$(cat "$rundir/$n.pid" 2>/dev/null)
		case $p in
		'' | *[!0-9]*) continue ;;
		esac
		alive "$p" || continue
		echo "ok3572-lease-session: $n is still running (pid $p); run 'down' first" >&2
		exit 1
	done

	init_script=$ROOT/etc/init.d/S49weston
	[ -x "$init_script" ] || die "not executable: $init_script"

	if [ ! -d "$rundir" ]; then
		mkdir -p "$rundir" || die "cannot create $rundir"
		record "$rundir"
	fi
	for d in "$dlm_dir" "$xdg_dir"; do
		[ -d "$d" ] && continue
		mkdir -p "$d" || die "cannot create $d"
		record "$d"
	done
	# Weston refuses an XDG_RUNTIME_DIR that is not private (runbook section 5).
	[ -d "$xdg_dir" ] && chmod 700 "$xdg_dir" 2>/dev/null || :

	# Runbook 4.1: stop the factory Weston the way the board stops it.
	echo "STOP $init_script stop"
	"$init_script" stop </dev/null >/dev/null 2>&1 || die "S49weston stop failed"
	i=0
	while [ -n "$(weston_pids)" ]; do
		[ "$i" -ge "$STOP_WAIT" ] && break
		sleep 1
		i=$((i + 1))
	done
	left=$(weston_pids)
	if [ -n "$left" ]; then
		if [ -n "$ROOT" ]; then
			# A pid seen under a fake root need not be a pid on this machine.
			echo "ok3572-lease-session: weston still runs after the stop: $(echo $left)" >&2
			echo "UP-FAILED factory-weston (not killing a pid found under ROOT)" >&2
			exit 1
		fi
		killed=$(echo $left)
		for p in $left; do
			kill -TERM "$p" 2>/dev/null || :
		done
		sleep 2
		left=$(weston_pids)
		[ -z "$left" ] || {
			echo "ok3572-lease-session: weston still runs after TERM: $(echo $left)" >&2
			echo "UP-FAILED factory-weston" >&2
			exit 1
		}
		echo "STOPPED factory-weston by pid: $killed"
	fi
	echo "STOPPED factory-weston"

	# Runbook 4.2: drm-lease-manager first, so that it is the only opener of
	# the card and therefore DRM master.
	run_bg dlm "$rundir/dlm.log" "env DLM_RUNTIME_PATH=$dlm_dir $dlm_bin $dlm_args" || {
		echo "UP-FAILED dlm" >&2
		exit 1
	}
	# dlm binds one socket per lease and does not create its directory
	# (read from source, docs/dlm-aarch64.md). No entry means no lease.
	i=0
	while [ -z "$(dir_entries "$dlm_dir")" ]; do
		[ "$i" -ge "$START_WAIT" ] && break
		sleep 1
		i=$((i + 1))
	done
	[ -n "$(dir_entries "$dlm_dir")" ] || {
		echo "ok3572-lease-session: no lease entry appeared in $dlm_dir within ${START_WAIT}s; see $rundir/dlm.log" >&2
		echo "UP-FAILED dlm-sockets" >&2
		exit 1
	}
	echo "DLM-SOCKETS $(dir_entries "$dlm_dir" | tr '\n' ' ')"

	# Runbook 5: the patched Weston as the lessee of the DSI-1 lease.
	run_bg weston "$rundir/weston.out" \
		"env LD_LIBRARY_PATH=$weston_libdirs XDG_RUNTIME_DIR=$xdg_dir DLM_RUNTIME_PATH=$dlm_dir $weston_bin $weston_args" || {
		echo "UP-FAILED weston" >&2
		exit 1
	}
	record "$weston_log"

	# Runbook 6: this repository's harness on the second lease.
	run_bg harness "$rundir/harness.log" "env DLM_RUNTIME_PATH=$dlm_dir $harness_bin $harness_args" || {
		echo "UP-FAILED harness" >&2
		exit 1
	}

	echo "UP-OK"
	exit 0
}

cmd_snapshot() {
	rundir=$1
	check_path "$rundir"
	manifest_of
	[ -d "$rundir" ] || die "no such directory: $rundir"
	dlm_dir=${DLM_DIR:-$rundir/dlm}
	check_path "$dlm_dir"
	snap=${SNAPSHOT_SH:-$here/drm-lease-state-snapshot.sh}
	stamp=$(date -u +%Y%m%dT%H%M%SZ 2>/dev/null)
	case $stamp in
	'' | *[!0-9T]*) stamp=$(date +%Y%m%dT%H%M%S) ;;
	esac
	out=$rundir/snapshot-$stamp.txt
	n=2
	while [ -e "$out" ]; do
		out=$rundir/snapshot-$stamp-$n.txt
		n=$((n + 1))
	done
	{
		if [ -f "$snap" ]; then
			echo "=== snapshot script"
			# The snapshot script prefixes its socket path with ROOT, so under
			# a fake ROOT its socket section can be wrong; the sections below
			# are the driver's own and are right in both cases.
			DLM_RUNTIME_PATH="$dlm_dir" sh "$snap" "$ROOT" "$rundir" 2>&1 ||
				echo "the snapshot script exited non-zero"
		else
			echo "no snapshot script at $snap"
		fi
		echo "=== date"
		date -u
		echo "=== drm cards"
		any=0
		for d in "$ROOT"/sys/kernel/debug/dri/*; do
			[ -d "$d" ] || continue
			any=1
			name=$(cat "$d/name" 2>/dev/null)
			echo "--- ${d##*/} name=${name:-?}"
			if [ -r "$d/clients" ]; then
				cat "$d/clients"
			else
				echo "clients unavailable"
			fi
		done
		[ "$any" = 1 ] || echo "none"
		echo "=== dlm entries"
		if [ -n "$(dir_entries "$dlm_dir")" ]; then
			for e in $(dir_entries "$dlm_dir"); do
				echo "entry $e"
			done
		else
			echo "none"
		fi
		echo "=== weston processes"
		weston_pids | while read -r p; do
			echo "pid=$p comm=weston"
		done
	} >"$out" 2>&1
	case $out in
	"$rundir"/*) ;;
	*) die "internal: snapshot path outside RUNDIR" ;;
	esac
	[ -f "$out" ] || die "snapshot was not written to $out"
	record "$out"
	echo "SNAPSHOT $out"
	exit 0
}

cmd_down() {
	rundir=$1
	check_path "$rundir"
	manifest_of
	[ -d "$rundir" ] || die "no such directory: $rundir"
	dlm_dir=${DLM_DIR:-$rundir/dlm}
	init_script=$ROOT/etc/init.d/S49weston
	rc=0

	# Reverse of the start order, by the pids 'up' recorded.
	for n in harness weston dlm; do
		stop_one "$n" || rc=1
	done

	h=$(card0_holders | wc -l)
	echo "HOLDERS $h"

	cleanup

	# Runbook 10.3 and 10.4: the factory Weston comes back, and the run ends
	# only with a process that is really there.
	[ -x "$init_script" ] || {
		echo "RESTORE-FAILED: $init_script is not executable"
		exit 1
	}
	echo "RESTORE $init_script start"
	"$init_script" start </dev/null >/dev/null 2>&1 || echo "ok3572-lease-session: S49weston start returned non-zero" >&2
	i=0
	found=
	while [ "$i" -lt "$RESTORE_WAIT" ]; do
		found=$(weston_pids)
		[ -n "$found" ] && break
		sleep 1
		i=$((i + 1))
	done
	if [ -n "$found" ]; then
		# An init script only forks its process: make sure it is still there.
		sleep 1
		found=$(weston_pids)
	fi
	if [ -n "$found" ]; then
		echo "RESTORE-OK pids: $(echo $found)"
	else
		echo "RESTORE-FAILED: no weston process after ${RESTORE_WAIT}s"
		rc=1
	fi
	[ "$rc" = 0 ] || exit 1
	echo "DOWN-OK"
	exit 0
}

# --- entry ------------------------------------------------------------------

SETSID=
command -v setsid >/dev/null 2>&1 && SETSID=setsid

START_WAIT=${START_WAIT:-5}
STOP_WAIT=${STOP_WAIT:-10}
RESTORE_WAIT=${RESTORE_WAIT:-15}
case $START_WAIT$STOP_WAIT$RESTORE_WAIT in
'' | *[!0-9]*) die "START_WAIT, STOP_WAIT and RESTORE_WAIT must be whole numbers" ;;
esac
case $ROOT in
'') ;;
/*) ;;
*) die "ROOT must be absolute or empty" ;;
esac
case $ROOT in
*/../* | */..) die "ROOT must not contain .." ;;
esac

cmd=${1:-}
[ $# -gt 0 ] && shift
case $cmd in
up)
	[ $# -eq 2 ] || usage
	cmd_up "$1" "$2"
	;;
snapshot | down)
	[ $# -eq 1 ] || usage
	if [ "$cmd" = snapshot ]; then
		cmd_snapshot "$1"
	else
		cmd_down "$1"
	fi
	;;
*) usage ;;
esac