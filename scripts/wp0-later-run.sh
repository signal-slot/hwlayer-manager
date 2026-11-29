#!/bin/sh
# wp0-later-run.sh: run the three WP0 'Later' scenarios (video-ui,
# priority-hold, producer-crash) with a cross-built drm-harness, on the board.
# See scripts/wp0-later-run-README.md.
#
# Usage: wp0-later-run.sh [--dry-run] [--connector NAME] [--seconds N]
#            [--device PATH] [--hold N] HARNESS OUTDIR
#
# HARNESS is the drm-harness binary, OUTDIR a new directory under /tmp. The
# runner does not stop or start any display manager or compositor.

set -u

SCENARIOS="video-ui priority-hold producer-crash"

die() { echo "wp0-later-run: $*" >&2; exit 2; }

dry=0
connector=
seconds=8
device=/dev/dri/card0
hold=15
harness=
out=

while [ $# -gt 0 ]; do
	case $1 in
	--dry-run) dry=1; shift ;;
	--connector) [ $# -ge 2 ] || die "--connector needs a value"; connector=$2; shift 2 ;;
	--seconds) [ $# -ge 2 ] || die "--seconds needs a value"; seconds=$2; shift 2 ;;
	--device) [ $# -ge 2 ] || die "--device needs a value"; device=$2; shift 2 ;;
	--hold) [ $# -ge 2 ] || die "--hold needs a value"; hold=$2; shift 2 ;;
	-h | --help) sed -n '2,9p' "$0"; exit 0 ;;
	-*) die "unknown argument: $1" ;;
	*)
		if [ -z "$harness" ]; then harness=$1
		elif [ -z "$out" ]; then out=$1
		else die "too many arguments: $1"
		fi
		shift ;;
	esac
done

[ -n "$harness" ] && [ -n "$out" ] || die "need HARNESS and OUTDIR"
case $seconds in '' | *[!0-9]*) die "--seconds must be a number" ;; esac
case $hold in '' | *[!0-9]*) die "--hold must be a number" ;; esac
root=${WP0_OUT_ROOT:-/tmp}   # the host test points this at its own directory
case $out in "$root"/*) ;; *) die "OUTDIR must be under $root" ;; esac
case $out in *[!A-Za-z0-9_./-]*) die "odd characters in OUTDIR" ;; esac
case $device in *[!A-Za-z0-9_./-]*) die "odd characters in --device" ;; esac
case $connector in *[!A-Za-z0-9_.-]*) die "odd characters in --connector" ;; esac
[ -x "$harness" ] || die "not an executable file: $harness"

# Harness options shared by the three scenarios, as one line.
opts="--device $device"
[ -n "$connector" ] && opts="$opts --connector $connector"
opts="$opts --seconds $seconds --source master"

cmd_for() {
	case $1 in
	producer-crash) echo "$harness $opts --producers external $1" ;;
	*) echo "$harness $opts $1" ;;
	esac
}

utc() { date -u '+%Y-%m-%d %H:%MZ'; }

if [ $dry -eq 1 ]; then
	echo "DRY-RUN: nothing is executed; logs would go to $out"
	echo "record: uname -r, date -u"
	echo "run: $harness $opts topology   # if the harness has it"
	for s in $SCENARIOS; do
		echo "PICTURE NOW: $s   (hold ${hold}s)"
		echo "run: $(cmd_for "$s") > $out/$s.log 2>&1"
	done
	exit 0
fi

mkdir -p "$out" || die "cannot create $out"
summary=$out/summary.txt
: > "$summary"
say() { echo "$*" | tee -a "$summary"; }

kernel=$(uname -r)
say "SESSION start=$(utc) (UTC) kernel=$kernel"
{
	echo "DATE $(utc) (UTC)"
	echo "KERNEL $kernel"
} > "$out/session.txt"

# A topology dump, when the harness has one; its absence is not an error.
# shellcheck disable=SC2086
if "$harness" $opts topology > "$out/topology.log" 2>&1; then
	say "TOPOLOGY recorded in topology.log"
else
	say "TOPOLOGY not available from this harness (see topology.log)"
fi

: > "$out/commands.txt"
fails=0
for s in $SCENARIOS; do
	c=$(cmd_for "$s")
	echo "$s: $c" >> "$out/commands.txt"
	echo "PICTURE NOW: $s"
	[ "$hold" -eq 0 ] || sleep "$hold"
	{
		echo "DATE $(utc) (UTC)"
		echo "KERNEL $kernel"
		echo "CMD $c"
	} > "$out/$s.log"
	# shellcheck disable=SC2086
	$c >> "$out/$s.log" 2>&1
	rc=$?
	echo "EXIT $rc" >> "$out/$s.log"
	say "SCENARIO $s exit=$rc"
	[ "$rc" -eq 0 ] || fails=1
done

say "--- VERDICT lines"
for s in $SCENARIOS; do
	v=$(grep '^VERDICT ' "$out/$s.log" | tail -n 1)
	[ -n "$v" ] || v="VERDICT $s MISSING no verdict line in $s.log"
	say "$v"
	case $v in *" PASS "*) ;; *) fails=1 ;; esac
done
exit $fails
