#!/bin/bash
# Host test for replaced-drop-run.sh with a fake harness (passed by path).
# The fake writes the records and trace-check counts the real harness would,
# chosen by environment variables; no DRM device is touched.
here=$(cd "$(dirname "$0")" && pwd)
run=$here/replaced-drop-run.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/rdr.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT
fail=0
check() { if [ "$2" = "$3" ]; then echo "ok $1"; else echo "FAIL $1: got '$2' want '$3'"; fail=1; fi; }

cat > "$t/harness" <<'EOS'
#!/bin/sh
echo "harness $*" >> "$CALL_LOG"
if [ "$1" = trace-check ]; then
	cat "$2.counts"
	exit "${TC_EXIT:-0}"
fi
tr= last=
while [ $# -gt 0 ]; do
	case $1 in --trace) tr=$2; shift ;; esac
	last=$1
	shift
done
echo "CETRACE v=1 ev=hdr seq=0" > "$tr"
case $last in
two-planes)
	o=${OLD_OUTCOME:-commit_err_busy}
	echo "provoke trigger=replaced outcome=$o claim=harness-injected first=2 second=-"
	if [ "$o" = dropped_replaced ]; then d=1 e=0; else d=0 e=1; fi
	printf 'TRACE commit_ok 2\nTRACE commit_err %s\nTRACE latched 2\nTRACE released 1\nTRACE dropped %s\nTRACE dropped_replaced %s\nTRACE dropped_device_lost 0\n' "$e" "$d" "$d" > "$tr.counts"
	echo "VERDICT two-planes PASS"
	echo "trace lines=12 failed=0" ;;
replaced-gate)
	d=${GATE_DR:-2}
	for r in timeout failed; do
		echo "replaced_gate route=$r outcome=${GATE_OUTCOME:-dropped_replaced} token=harness sub=2 buffer=2 reached_drm=no late_error=-"
	done
	printf 'TRACE commit_ok 4\nTRACE commit_err 0\nTRACE latched 2\nTRACE released 3\nTRACE dropped %s\nTRACE dropped_replaced %s\nTRACE dropped_device_lost 0\n' "$d" "$d" > "$tr.counts"
	echo "VERDICT replaced-gate ${GATE_VERDICT:-PASS} timeout and failure each dropped the gated frame"
	echo "trace lines=20 failed=${TRACE_FAILED:-0}" ;;
esac
exit "${HEXIT:-0}"
EOS
chmod +x "$t/harness"
export CALL_LOG=$t/calls

v() { grep "^VERDICT $2 " "$1/result.txt" | cut -d' ' -f3; }

# defaults: both PASS, the options passed on, the order of the calls
: > "$CALL_LOG"
sh "$run" --device /dev/dri/card1 --connector HDMI-A-1 --seconds 5 "$t/harness" "$t/o1" > "$t/o1.log" 2>&1
check exit0 "$?" 0
want="harness --device /dev/dri/card1 --connector HDMI-A-1 --source master --seconds 5 --trace $t/o1/provoke-replaced.trace --provoke replaced two-planes
harness trace-check $t/o1/provoke-replaced.trace
harness --device /dev/dri/card1 --connector HDMI-A-1 --source master --seconds 5 --trace $t/o1/replaced-gate.trace replaced-gate
harness trace-check $t/o1/replaced-gate.trace"
check order "$(cat "$CALL_LOG")" "$want"
check old-verdict "$(grep '^VERDICT provoke-replaced' "$t/o1/result.txt")" "VERDICT provoke-replaced PASS outcome=commit_err_busy"
check gate-verdict "$(grep '^VERDICT replaced-gate' "$t/o1/result.txt")" "VERDICT replaced-gate PASS dropped_replaced=2"
check gate-counts "$(grep '^RUN replaced-gate' "$t/o1/result.txt")" \
	"RUN replaced-gate commit_ok=4 commit_err=0 latched=2 released=3 dropped=2 dropped_replaced=2 dropped_device_lost=0"
check old-counts "$(grep '^RUN provoke-replaced' "$t/o1/result.txt")" \
	"RUN provoke-replaced outcome=commit_err_busy commit_ok=2 commit_err=1 latched=2 released=1 dropped=0 dropped_replaced=0 dropped_device_lost=0"
check stdout-is-result "$(cat "$t/o1.log")" "$(cat "$t/o1/result.txt")"
for f in provoke-replaced.log provoke-replaced.trace provoke-replaced.trace-check \
	replaced-gate.log replaced-gate.trace replaced-gate.trace-check exit-status.txt result.txt; do
	[ -f "$t/o1/$f" ] && r=yes || r=no
	check "file $f" "$r" yes
done
check exit-status "$(cat "$t/o1/exit-status.txt")" "provoke-replaced 0
replaced-gate 0"

# default seconds, no device options
: > "$CALL_LOG"
sh "$run" "$t/harness" "$t/o2" > /dev/null 2>&1
check default-seconds "$(head -n 1 "$CALL_LOG")" "harness --source master --seconds 3 --trace $t/o2/provoke-replaced.trace --provoke replaced two-planes"

# the old route dropping is a PASS too
OLD_OUTCOME=dropped_replaced sh "$run" "$t/harness" "$t/o3" > /dev/null 2>&1
check old-dropped-rc "$?" 0
check old-dropped "$(grep '^VERDICT provoke-replaced' "$t/o3/result.txt")" "VERDICT provoke-replaced PASS outcome=dropped_replaced"

# another old outcome FAILs that run, but only the gate decides the exit
OLD_OUTCOME=first_latched sh "$run" "$t/harness" "$t/o4" > /dev/null 2>&1
check old-other-rc "$?" 0
check old-other "$(v "$t/o4" provoke-replaced)" FAIL

# gate failures: exit 1
for c in GATE_DR=1 GATE_VERDICT=FAIL GATE_OUTCOME=latched TC_EXIT=1 TRACE_FAILED=3 HEXIT=1; do
	env "$c" sh "$run" "$t/harness" "$t/o5" > /dev/null 2>&1
	check "gate-fail $c rc" "$?" 1
	check "gate-fail $c verdict" "$(v "$t/o5" replaced-gate)" FAIL
	rm -rf "$t/o5"
done

# usage errors: exit 2, no harness call
for a in "" "$t/harness" "--seconds abc $t/harness $t/o6" "--bogus $t/harness $t/o6" \
	"$t/nonexistent $t/o6" "--device $t/harness $t/o6 extra"; do
	: > "$CALL_LOG"
	# shellcheck disable=SC2086
	sh "$run" $a > /dev/null 2>&1
	check "usage '$a' rc" "$?" 2
	check "usage '$a' calls" "$(wc -c < "$CALL_LOG" | tr -d ' ')" 0
done

# no address, user name, host or device path in the script
grep -Eq '(/dev/(tty|dri|fb|sd|mmc)|[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+|[a-z]@[a-z])' "$run" && r=found || r=none
check no-secrets "$r" none
sh -n "$run"
check syntax "$?" 0
if command -v shellcheck > /dev/null 2>&1; then
	shellcheck -s sh "$run" > /dev/null 2>&1
	check shellcheck "$?" 0
fi
exit "$fail"
