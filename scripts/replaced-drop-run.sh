#!/bin/sh
# replaced-drop-run.sh: the two drm-harness routes to an engine
# `dropped reason=replaced` on one board, each with --trace and trace-check.
# Runs ON the board; every output goes to OUT. See replaced-drop-run-README.md.
#
# usage: replaced-drop-run.sh [--device PATH] [--connector NAME]
#                             [--profile NAME] [--seconds N] HARNESS OUT
#   HARNESS   path of the drm-harness binary (built for the board)
#   OUT       result directory, created if missing
#   --device, --connector, --profile
#             passed to the harness unchanged when given (as in
#             board-scenarios.sh)
#   --seconds how long each picture is held (default 3)
#
# Runs, each `--source master --trace FILE`:
#   provoke-replaced  `--provoke replaced two-planes` (the old route: a second
#                     commit while the first is pending; EBUSY on vc4)
#   replaced-gate     `replaced-gate` (the gated frame withdrawn by the
#                     engine's readiness timeout and by a declared failure)
# then `HARNESS trace-check FILE` on each, and writes OUT/result.txt.
# Exit: 0 when replaced-gate PASSes, 1 when it FAILs, 2 for usage.
# POSIX sh, busybox-compatible.

usage() {
	echo "usage: $0 [--device PATH] [--connector NAME] [--profile NAME] [--seconds N] HARNESS OUT" >&2
	exit 2
}

common=
seconds=3
while [ $# -gt 0 ]; do
	case $1 in
	--device | --connector | --profile)
		[ $# -ge 2 ] || usage
		case $2 in '' | *[[:space:]]*) echo "replaced-drop-run: $1 needs one word" >&2; exit 2 ;; esac
		common="$common $1 $2"
		shift 2 ;;
	--seconds)
		[ $# -ge 2 ] || usage
		case $2 in '' | *[!0-9]*) echo "replaced-drop-run: --seconds must be a whole number" >&2; exit 2 ;; esac
		seconds=$2
		shift 2 ;;
	--help | -h) usage ;;
	-*) echo "replaced-drop-run: unknown option $1" >&2; usage ;;
	*) break ;;
	esac
done
[ $# -eq 2 ] || usage
harness=$1
out=$2
[ -x "$harness" ] || { echo "replaced-drop-run: $harness is not executable" >&2; exit 2; }
mkdir -p "$out" || exit 2

# tc FILE NAME: a count from a trace-check output, empty if absent
tc() { awk -v n="$2" '$1 == "TRACE" && $2 == n { print $3 }' "$1" 2>/dev/null; }

# run NAME ARGS...: one harness run; sets rc, log, tr, chk, bad
run() {
	name=$1
	shift
	log=$out/$name.log tr=$out/$name.trace chk=$out/$name.trace-check
	bad=
	# shellcheck disable=SC2086
	"$harness" $common --source master --seconds "$seconds" --trace "$tr" "$@" > "$log" 2>&1
	rc=$?
	echo "$name $rc" >> "$out/exit-status.txt"
	if [ ! -s "$tr" ]; then
		bad="$bad no trace file;"
		: > "$chk"
		return
	fi
	"$harness" trace-check "$tr" > "$chk" 2> "$chk.err"
	tcrc=$?
	[ "$tcrc" -eq 0 ] || bad="$bad trace-check exit $tcrc: $(sed -n 1p "$chk.err");"
	tl=$(grep '^trace lines=' "$log" | tail -n 1)
	case $tl in
	'') bad="$bad no 'trace lines=' record;" ;;
	*' failed=0'*) ;;
	*) bad="$bad harness $tl;" ;;
	esac
}

counts() {
	for k in commit_ok commit_err latched released dropped dropped_replaced dropped_device_lost; do
		printf ' %s=%s' "$k" "$(tc "$chk" "$k")"
	done
}

: > "$out/exit-status.txt"
echo "replaced-drop-run seconds=$seconds options=${common# }" > "$out/result.txt"

# 1: the old route. dropped_replaced or commit_err_busy are both PASS (the
# board's answer); the outcome word says which.
run provoke-replaced --provoke replaced two-planes
outcome=$(sed -n 's/^provoke trigger=replaced outcome=\([a-z_]*\).*/\1/p' "$log" | tail -n 1)
[ "$rc" -eq 0 ] || bad="$bad exit status $rc;"
case $outcome in
dropped_replaced) [ "$(tc "$chk" dropped_replaced)" -ge 1 ] 2>/dev/null || bad="$bad outcome dropped_replaced without a dropped_replaced trace line;" ;;
commit_err_busy) [ "$(tc "$chk" commit_err)" -ge 1 ] 2>/dev/null || bad="$bad outcome commit_err_busy without a commit_err trace line;" ;;
'') bad="$bad no provoke record;" ;;
*) bad="$bad outcome $outcome;" ;;
esac
line="provoke-replaced outcome=${outcome:--}$(counts)"
echo "RUN $line" >> "$out/result.txt"
if [ -z "$bad" ]; then
	echo "VERDICT provoke-replaced PASS outcome=$outcome" >> "$out/result.txt"
else
	echo "VERDICT provoke-replaced FAIL$bad" >> "$out/result.txt"
fi

# 2: the gate route. Must PASS, with two dropped(replaced) lines, one per
# step, and the next frame latched.
run replaced-gate replaced-gate
[ "$rc" -eq 0 ] || bad="$bad exit status $rc;"
v=$(grep '^VERDICT replaced-gate ' "$log" | tail -n 1)
case $v in
'VERDICT replaced-gate PASS'*) ;;
'') bad="$bad no VERDICT line;" ;;
*) bad="$bad $v;" ;;
esac
for step in timeout failed; do
	grep -q "^replaced_gate route=$step outcome=dropped_replaced .*reached_drm=no" "$log" \
		|| bad="$bad step $step not dropped_replaced;"
done
dr=$(tc "$chk" dropped_replaced)
[ "${dr:-0}" -ge 2 ] 2>/dev/null || bad="$bad dropped_replaced=${dr:-?}, want 2;"
echo "RUN replaced-gate$(counts)" >> "$out/result.txt"
if [ -z "$bad" ]; then
	echo "VERDICT replaced-gate PASS dropped_replaced=$dr" >> "$out/result.txt"
	status=0
else
	echo "VERDICT replaced-gate FAIL$bad" >> "$out/result.txt"
	status=1
fi
cat "$out/result.txt"
exit "$status"
