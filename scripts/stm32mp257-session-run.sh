#!/usr/bin/env bash
# stm32mp257-session-run.sh: one-pass STM32MP257F-DK board session runner.
#
# Usage: stm32mp257-session-run.sh [--dry-run] --out DIR
#            [--bin FILE]... (--cmd "COMMAND ARGS..." | --cmds FILE)...
#
# Environment:
#   BOARD_SSH   ssh target (required unless --dry-run). Never printed and
#               never written to a file.
#   BOARD_SUDO  optional board-side prefix for systemctl and the commands
#               (e.g. "sudo -n").
#   RESTORE_TRIES / RESTORE_WAIT  attempts and seconds between attempts for
#               the final is-active check (default 5 / 1).
#
# Flow:
#   1. record the host UTC start time
#   2. copy each --bin FILE into a fresh directory under the board's /tmp
#   3. stop weston-graphical-session and seatd-weston
#   4. run each command from that directory, collecting stdout, stderr and the
#      exit code into DIR/NN-cmd.txt (a failing command does not stop the
#      later ones)
#   5. on every exit (trap) start seatd-weston and weston-graphical-session
#      again and check that `systemctl is-active` prints "active" twice;
#      the last restore line is "RESTORE: OK" or "RESTORE: FAIL"
#   6. remove the copied binaries (the board directory) from /tmp
#
# A command is a line for the board's sh; a --cmds FILE has one per line,
# blank lines and # comments skipped. Commands that mention reboot, poweroff,
# flashing, module loading or DRM/udev/seat/U-Boot changes are refused.
# Exit status: 0 only if every command and the restore succeeded.
set -u

svc_a=weston-graphical-session
svc_b=seatd-weston
utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }
die() { echo "stm32mp257-session-run: $*" >&2; exit 2; }

dry=0
outdir=
bins=()
cmds=()

forbidden='(^|[^[:alnum:]_-])(reboot|poweroff|halt|shutdown|kexec|modprobe|insmod|rmmod|udevadm|fw_setenv|flashcp|nandwrite|dd|mkfs[.[:alnum:]]*|mount|umount|loginctl|seatd|ostree|ln|rm|mv|tee|sysctl|systemctl)([^[:alnum:]_-]|$)'

add_cmd() {
	local c=$1
	if printf '%s\n' "$c" | grep -Eq "$forbidden"; then
		die "refused command (device rules): $c"
	fi
	case $c in
	*/dev/mmcblk* | */sys/module* | */etc/udev* | */etc/seatd* | */boot* | */sys/kernel/debug/dri/*/crc/*)
		die "refused command (device rules): $c" ;;
	esac
	cmds+=("$c")
}

while [ $# -gt 0 ]; do
	case $1 in
	--dry-run) dry=1; shift ;;
	--out) [ $# -ge 2 ] || die "--out needs a value"; outdir=$2; shift 2 ;;
	--bin) [ $# -ge 2 ] || die "--bin needs a value"; bins+=("$2"); shift 2 ;;
	--cmd) [ $# -ge 2 ] || die "--cmd needs a value"; add_cmd "$2"; shift 2 ;;
	--cmds)
		[ $# -ge 2 ] || die "--cmds needs a file"
		[ -f "$2" ] || die "no such commands file: $2"
		while IFS= read -r line || [ -n "$line" ]; do
			case $line in '' | '#'*) continue ;; esac
			add_cmd "$line"
		done < "$2"
		shift 2 ;;
	-h | --help) sed -n '2,32p' "$0"; exit 0 ;;
	*) die "unknown argument '$1'" ;;
	esac
done

[ -n "$outdir" ] || die "--out is required"
[ ${#cmds[@]} -gt 0 ] || die "no commands given"
for b in ${bins[@]+"${bins[@]}"}; do
	[ -f "$b" ] || die "no such binary: $b"
	case $(basename "$b") in *[!A-Za-z0-9._-]*) die "unsafe binary name: $b" ;; esac
done
if [ "$dry" = 0 ]; then
	[ -n "${BOARD_SSH:-}" ] || die "BOARD_SSH is not set"
fi

sp=${BOARD_SUDO:-}
tries=${RESTORE_TRIES:-5}
wait_s=${RESTORE_WAIT:-1}

if [ "$dry" = 1 ]; then
	echo "DRY-RUN plan (nothing is executed, no ssh)"
	echo "start: host UTC time recorded to $outdir/session.txt"
	echo "ssh \"\$BOARD_SSH\" 'mktemp -d /tmp/stm32-session.XXXXXX'   # -> RDIR"
	for b in ${bins[@]+"${bins[@]}"}; do
		echo "copy $(basename "$b") to \$RDIR (board /tmp)"
	done
	echo "ssh \"\$BOARD_SSH\" '$sp systemctl stop $svc_a $svc_b'"
	i=0
	for c in "${cmds[@]}"; do
		i=$((i + 1))
		printf 'step %02d -> %s/%02d-cmd.txt\n  | cd $RDIR && %s %s\n' "$i" "$outdir" "$i" "$sp" "$c"
	done
	echo "on exit (trap): ssh \"\$BOARD_SSH\" '$sp systemctl start $svc_b $svc_a'"
	echo "on exit (trap): ssh \"\$BOARD_SSH\" 'systemctl is-active $svc_a $svc_b'   # must print active twice"
	echo "on exit (trap): RESTORE: OK or RESTORE: FAIL"
	echo "on exit (trap): ssh \"\$BOARD_SSH\" \"rm -rf \$RDIR\"   # binaries removed from /tmp"
	exit 0
fi

mkdir -p "$outdir" || die "cannot create $outdir"
sshc() { ssh -o BatchMode=yes "$BOARD_SSH" "$@"; }

started=$(utc)
echo "# START $started (host UTC)" > "$outdir/session.txt"

RDIR=$(sshc 'mktemp -d /tmp/stm32-session.XXXXXX') || die "cannot reach the board"
case $RDIR in /tmp/stm32-session.*) ;; *) die "unexpected board directory" ;; esac

final_rc=0
finish() {
	local rc=$? ok=0 n=0 out
	trap - EXIT INT TERM
	[ "$final_rc" = 0 ] || rc=$final_rc
	# 5. restore: start both services, check is-active prints active twice.
	sshc "$sp systemctl start $svc_b $svc_a" > /dev/null 2>&1
	while [ "$n" -lt "$tries" ]; do
		out=$(sshc "systemctl is-active $svc_a $svc_b" 2>/dev/null)
		if [ "$(printf '%s\n' "$out" | grep -cx active)" = 2 ]; then ok=1; break; fi
		n=$((n + 1))
		[ "$n" -lt "$tries" ] && sleep "$wait_s"
	done
	# 6. remove the copied binaries.
	if sshc "rm -rf '$RDIR'" > /dev/null 2>&1; then
		echo "cleanup: board session directory removed"
	else
		echo "cleanup: FAILED to remove board session directory" >&2
		rc=1
	fi
	{
		echo "# END $(utc) (host UTC)"
		if [ "$ok" = 1 ]; then echo "RESTORE: OK"; else echo "RESTORE: FAIL"; fi
	} | tee -a "$outdir/session.txt"
	[ "$ok" = 1 ] || rc=1
	exit "$rc"
}
trap finish EXIT
trap 'final_rc=1; exit 1' INT TERM

echo "start: $started (host UTC)"

# 2. copy binaries.
for b in ${bins[@]+"${bins[@]}"}; do
	tar -cf - -C "$(dirname "$b")" "$(basename "$b")" | sshc "tar -xf - -C '$RDIR'" \
		|| { echo "copy of $(basename "$b") failed" >&2; final_rc=1; exit 1; }
done

# 3. stop the display services only for the run.
if ! sshc "$sp systemctl stop $svc_a $svc_b"; then
	echo "stop of display services failed" >&2
	final_rc=1
	exit 1
fi

# 4. run the commands.
i=0
for c in "${cmds[@]}"; do
	i=$((i + 1))
	f=$(printf '%s/%02d-cmd.txt' "$outdir" "$i")
	{
		echo "# DATE $(utc) (host UTC)"
		echo "# STEP $i: $c"
	} > "$f"
	q=$(printf '%s' "$c" | sed "s/'/'\\\\''/g")
	printf 'cd %s || exit 97\n%s sh -c '"'%s'"'; echo "CMD-EXIT=$?"\n' "$RDIR" "$sp" "$q" | sshc 'sh -s' >> "$f" 2>&1
	echo "# END $(utc) (host UTC)" >> "$f"
	crc=$(sed -n 's/^CMD-EXIT=//p' "$f" | tail -n1)
	printf 'step %02d: exit=%s -> %s\n' "$i" "${crc:-?}" "$f"
	[ "${crc:-1}" = 0 ] || final_rc=1
done
exit "$final_rc"
