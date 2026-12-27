#!/bin/sh
# Run rows A1-A6 of docs/board-scenarios.md on a Linux board with no
# compositor, by driving the drm-harness binary and judging its records.
#
# usage: board-scenarios.sh [options] HARNESS
#   HARNESS         path of the drm-harness binary (built for the board)
#   --out DIR       result directory (default /tmp/board-scenarios); the only
#                   place the script writes to
#   --rows LIST     comma-separated rows to run, default A1,A2,A3,A4,A5,A6;
#                   the others get NOT-RUN
#   --hold SECS     A2 steady-state hold (default 10 seconds); with --fps
#                   (default 60, assumed, not read from the sink) it gives
#                   `rotate --frames HOLD*FPS --buffers 3`
#   --frames N      A2 frame count, overrides --hold/--fps
#   --seconds N     how long each picture is held in A1, A3, A4, A5, A6
#                   (default 3); a hold that a picture is taken 20 s or more
#                   into needs --seconds of 25 or more
#   --pause SECS    A3: how long the screen is held between the signal and the
#                   restart (default: the --seconds value); the hook is
#                   called during it as post-stop-start/post-stop-end
#   --a5-mode WxH[@HZ]
#                   row A5 only: modeset to this mode instead of the first
#                   other mode that passes TEST_ONLY (harness `--mode`). The
#                   connector must advertise it as a progressive mode other
#                   than the current one, else the harness fails with an
#                   error listing the advertised modes; without @HZ the
#                   first refresh of that size. Absent: A5 as before
#   --loss NAME     A6: how the harness loses the display, master or disable
#                   (default: the harness's, master)
#   --allow-drops N dropped frames A2 may report (default 0)
#   --stop-wait N   seconds to wait for a signalled run to exit (default 10)
#                   and, unless BOARD_SCENARIOS_START_WAIT is set, for a
#                   run's first record (A3's first commit, the hold-start
#                   record, A6's first commit)
#   A4_PRE_REVOKE_MS  environment, default 3000: with --hook, A4's revoke
#                   run gets `--pre-revoke-ms N`, a hold after the
#                   before_revoke record and before the revoke, so a slow
#                   KVM picture still sees both planes; without --hook the
#                   option is not passed. 3000 is a default chosen from the
#                   KVM lag seen on the NanoPC-T6 and the RPi5, not a
#                   measured requirement. The hold adds N ms to A4's wall
#                   time and, with --trace, extra commit/latched/released
#                   events. Not a number is a usage error.
#   --trace         pass `--trace FILE` (FILE next to the run's log, .trace for
#                   .log) to every harness run, run the harness's
#                   `trace-check FILE` on it (strict parse; a malformed line
#                   fails the row) and compare its counts with the harness's
#                   own records of the same run:
#                     two-planes (A1, A3 restart): commit == `commit` records,
#                       latched == those with latency_us, dropped == 0
#                     modeset (A5): the same for commit and latched
#                     recovery (A6): commit >= records, latched == records
#                       with latency_us
#                     revoke (A4): latched == before_revoke frames, plus
#                       the `pre_revoke_hold frames=` record's frames when
#                       the hold ran (--hook sets --pre-revoke-ms),
#                       device_lost == device_lost_events
#                     rotate (A2): latched == presented, dropped == dropped,
#                       released == releases, commit >= presented
#                     A3 stop runs: TERM compares commit and latched with the
#                       `commit` records and needs the `trace lines=` record;
#                       KILL (no such record): trace commit >= `commit` records
#                   and, when the log has the harness's `trace lines= failed=`
#                   record, lines == the file's line count and failed == 0.
#                   A mismatch or a parse failure fails the row.
#   --modeset-compare changed|drawing
#                   row A5 only: the hook gets PICTURE_MODESET_COMPARE with
#                   this value (see picture-hook-README.md); no other row
#   --provoke       opt in, off by default: after the rows, one more run per
#                   selected row A4 and A6, each with --trace and
#                   `--provoke` (the harness's trace-event triggers):
#                     A4 selected: `--source kernel-lease revoke --provoke
#                       pending-loss`, must write a `dropped` line with
#                       reason device_lost (trace-check dropped_device_lost)
#                     A6 selected: `--source master recovery --provoke
#                       latch-timeout`, must write a `latch_timeout` line
#                   Each run exits 0 with VERDICT PASS and a trace that
#                   trace-check parses, or it FAILs. It prints
#                   `PROVOKE name RESULT host_start=.. host_end=..
#                   host_seconds=..` and `VERDICT provoke-name PASS|FAIL
#                   reason`, writes OUT/PROVOKE-name/result.txt and
#                   .log/.trace/.trace-check, and a FAIL makes the exit
#                   status 1. Without the flag nothing changes. With --hook
#                   the runs call it with ROW provoke-pending-loss or
#                   provoke-latch-timeout: hold-start (pending-loss: the
#                   `hold` record, after the loss; latch-timeout: the first
#                   commit), hold-end at the exit, then for pending-loss
#                   `after`. A hook failure is only noted (result.txt).
#   --provoke-only  skip every row A1-A6 (no ROW lines, --rows ignored) and
#                   run only the provoked runs asked for with --provoke,
#                   --provoke-replaced and --provoke-caps-changed, each as if
#                   its row were selected. Exit 2 if none of them is given.
#   --provoke-replaced, --provoke-caps-changed
#                   opt in, off by default, independent of --provoke: when row
#                   A1 is selected, one more run each of `--source master
#                   --trace F --provoke replaced two-planes` or `--provoke
#                   caps-changed two-planes` (the harness's wrapper-injected
#                   triggers). Same reporting as --provoke (PROVOKE / VERDICT
#                   provoke-replaced|provoke-caps-changed, OUT/PROVOKE-name/).
#                     replaced: the harness's `provoke trigger=replaced
#                       outcome=` word decides. dropped_replaced needs a
#                       `dropped` line with reason replaced in the trace;
#                       commit_err_busy (a board refusing the second commit)
#                       is PASS, noted as observed, and needs a commit_err
#                       line; any other outcome without a dropped_replaced
#                       line FAILs.
#                     caps-changed: must write at least one `caps_changed`.
#                   With --hook the ROW is provoke-replaced or
#                   provoke-caps-changed: hold-start at the first commit,
#                   hold-end at the exit.
#   --precompose    opt in, off by default: every harness run of rows A1-A6
#                   gets `--precompose` (the one-plane pre-composition
#                   variants of docs/board-scenarios.md §6); the provoked
#                   runs do not (the harness refuses the two together).
#                   Each row is judged as without it, plus (§6.5): the
#                   VERDICT line of every run that prints one must say
#                   `composed N` with N >= 1, else the row FAILs with "not
#                   composed"; A2 needs composed == presented+dropped (every
#                   frame committed is composed) and counts
#                   releases as presented-1+dropped (one plane) plus the
#                   rotate_result blend_releases (one per composed commit,
#                   at the blend), which must equal composed; with --trace,
#                   trace-check's `compose` count must equal the VERDICT's
#                   N (not for the SIGKILLed A3 run). Evidence:
#                   `precompose: composed=N` and `trace: compose=N`. A
#                   composed frame is a CPU-flattened framebuffer, never
#                   hardware composition and never M1-M3 evidence.
#   --max-compositions N
#                   opt in, needs --precompose or --precompose-fill: 1 or 2
#                   (default: not passed, the harness's 1); every
#                   --precompose run, and the FILL run, gets
#                   `--max-compositions N` (Engine::set_max_compositions,
#                   docs/precomposition-q10-multi.md). With N=2 each such
#                   VERDICT must then carry the harness's `max-compositions
#                   N: 1 composition in A frames, 2 in B frames` (or `no
#                   frame composed`), else the row FAILs; evidence:
#                   `precompose: max-compositions=N one=A two=B`. Rows A1-A6
#                   have one engine-writable layer, so B is 0 there. CPU
#                   pre-composition, not hardware composition.
#   --precompose-fill
#                   opt in, off by default: after the rows (and the provoked
#                   runs), one more run `precompose-fill --source master
#                   --seconds N` [--frames F] (the stopped-producer row:
#                   the producer of the bottom layer stops, the engine fills
#                   one of two spares from a background each frame with
#                   Engine::fill_buffer, the moving overlay is presented
#                   over it; docs/precomposition-q10-stopped-producer.md).
#                   Reported as row FILL (`FILL precompose-fill RESULT
#                   host_start=..`, OUT/FILL/result.txt and
#                   OUT/FILL/precompose-fill.log); independent of --rows.
#                   PASS: exit 0, VERDICT PASS, the `precompose-fill`
#                   record's frames and fills both equal the `step`
#                   record's frames (>= 1), every `commit` latched, and the
#                   VERDICT says `composed N` with N >= 1 (as a --precompose
#                   row, §6.5: a run that composed nothing is not a variant
#                   run); with --trace, trace-check parses the trace and
#                   its `compose` count equals that N. Evidence:
#                   `fill: frames=F fills=F composed=C compositions=K`.
#                   With --hook: ROW FILL, hold-start at the `hold` record
#                   after the frames, hold-end at the exit. CPU writes, not
#                   hardware composition, never M1-M3 evidence.
#   --fill-frames N frames of the FILL run (default: the harness's, 120)
#   --device PATH, --connector NAME, --profile NAME
#                   passed to the harness unchanged when given
#   --palette NAME  scene colours, passed unchanged to every harness run of
#                   every row (A1-A6 and the provoked runs): harness (the
#                   harness's own) or camera (below full scale, for a camera
#                   that clips); the name is written as one line to
#                   OUT/palette (harness when not given)
#   --hook CMD      command called as `CMD ROW PHASE [LABEL]` around each
#                   hold, so the caller can take a camera or KVM picture; its
#                   failure is only noted. hold-start is called once the
#                   hold is under way (the first `commit` record of the run
#                   is seen; for A2 and A4, which print none, their `step`
#                   record; after --stop-wait at the latest), while the hold goes on, so the hook may sleep
#                   and then take its picture; hold-end follows the end of
#                   the hold. PHASEs, by row (LABEL in brackets):
#                     A1  hold-start/hold-end [master | kernel-lease]
#                     A2  hold-start/hold-end
#                     A3  hold-start/hold-end [TERM | KILL]: the run before
#                         the signal, held --seconds; the signal follows
#                         hold-end at once
#                         post-stop-start/post-stop-end [TERM | KILL]: the
#                         process has exited; the screen is held --pause
#                         restart-start/restart-end [TERM | KILL]: the
#                         restarted run, held --seconds
#                     A4  before-revoke: fired at the harness's
#                         `before_revoke` record, with both planes on
#                         screen (they stay up only until the revoke, which
#                         follows at once, so the hook should take its
#                         picture at once)
#                         hold-start/hold-end: the screen after the revoke
#                         (from the `hold` record to the exit)
#                     A5  hold-start/hold-end: the modeset run; hold-start
#                         comes with its first commit on the original mode,
#                         about 1 s before the switch, so a picture taken
#                         20 s in shows the second mode if --seconds >= 25
#                     A6  hold-start/hold-end twice: first the hold before
#                         the loss (from the first commit; hold-end once the
#                         loss is made), then the new run's hold after the
#                         recovery (from its first commit to the exit)
#
# Rows (each writes OUT/ROW/result.txt: first line
# `SCENARIO <name> PASS|FAIL|BLOCKED|NOT-RUN`, then the evidence lines, and
# OUT/ROW/*.log with the raw harness records):
#   A1 startup       two-planes --source master, then --source kernel-lease:
#                    exit 0, VERDICT PASS, every `commit` record has a
#                    latency_us (latched), at least one commit, and a
#                    `lease` record of the kernel-lease run, whose first line
#                    is kept as evidence.
#   A2 steady state  rotate: VERDICT PASS, presented == frames, dropped <=
#                    --allow-drops, releases == 2*(presented-1)+2*dropped
#                    (the harness's own count, > 0), no order violations.
#   A3 stop/restart  two-planes held long, SIGTERM once the first commit is
#                    seen; separately SIGKILL; each must exit within
#                    --stop-wait, then A1's master check must pass again.
#                    The TERM run's own log is judged too: a harness that
#                    handles SIGTERM prints `VERDICT two-planes PASS ...`
#                    and exits 0, which must be that PASS. A harness with no
#                    SIGTERM handler exits 143 having printed no VERDICT;
#                    that stays accepted and is noted. A SIGKILL run prints
#                    no VERDICT and is judged by its status alone.
#   A4 lease loss    revoke --source kernel-lease: VERDICT PASS,
#                    revoke_result with DeviceLost on the first attempt,
#                    device_lost_events=1, nothing busy, no outputs/planes
#                    after, and no commit/frame/step_result record after
#                    before_revoke.
#   A5 modeset       modeset --source master --seconds N (N is 1 unless
#                    --seconds is given): the harness commits on the current
#                    mode, switches to --a5-mode if given, else to the first other
#                    mode the connector offers that passes TEST_ONLY, re-plans, commits for N
#                    seconds and restores the mode. PASS: exit 0, VERDICT
#                    PASS, at least one `commit step=modeset-after` record
#                    and each of them latched (latency_us), and
#                    modeset_result restored= the original mode. VERDICT
#                    BLOCKED (exit 3; the connector offers one mode):
#                    BLOCKED with the harness's reason. Anything else: FAIL.
#   A6 display-recovery
#                    recovery --source master --seconds N [--loss NAME]: the
#                    harness commits for N seconds, loses the display (master
#                    taken by a second descriptor that turns the CRTC off, or
#                    the CRTC turned off), checks that the engine reports it
#                    and holds no buffer, then a new run commits for N
#                    seconds. PASS: exit 0, VERDICT PASS, recovery_result with
#                    reported=true, not_released=-, relatched >= 1 and
#                    crtc_active_end=true, commits before the loss and after
#                    the recovery all latched, no commit of the first run
#                    after the loss record, and a resources record.
#
# Never starts or stops a display manager, never touches DRM, udev or seat
# configuration: stop the compositor yourself before, restore it after. The
# A5 mode switch and the A6 CRTC off are commits of the harness on the
# device it was given, undone before it exits. Only --source master and
# kernel-lease are used.
#
# Every row records host_start=, host_end= (UTC ISO-8601) and host_seconds=
# (whole seconds) in result.txt, whatever its result.
# Prints one `ROW name RESULT host_start=.. host_end=.. host_seconds=..`
# summary line per row. Exit: 0 every selected
# row PASS, 1 a row FAILed, 2 usage, 3 no FAIL but a row is BLOCKED or
# NOT-RUN among the selected ones.

out=/tmp/board-scenarios
rows=A1,A2,A3,A4,A5,A6
hold=10
fps=60
frames=
seconds=3
allow_drops=0
stop_wait=10
hook=
trace=
modeset_compare=
common=
seconds_given=
pause=
loss=
provoke=
prov_replaced=
prov_caps=
prov_only=
palette=
precompose=
max_comp=
fill=
fill_frames=
a5_mode=
while [ $# -gt 0 ]; do
	case $1 in
	--out) shift; out=${1:-} ;;
	--rows) shift; rows=${1:-} ;;
	--hold) shift; hold=${1:-} ;;
	--fps) shift; fps=${1:-} ;;
	--frames) shift; frames=${1:-} ;;
	--seconds) shift; seconds=${1:-}; seconds_given=1 ;;
	--allow-drops) shift; allow_drops=${1:-} ;;
	--stop-wait) shift; stop_wait=${1:-} ;;
	--hook) shift; hook=${1:-} ;;
	--pause) shift; pause=${1:-} ;;
	--a5-mode) shift; a5_mode=${1:-} ;;
	--loss) shift; loss=${1:-} ;;
	--modeset-compare) shift; modeset_compare=${1:-} ;;
	--trace) trace=1 ;;
	--provoke) provoke=1 ;;
	--provoke-replaced) prov_replaced=1 ;;
	--provoke-caps-changed) prov_caps=1 ;;
	--provoke-only) prov_only=1 ;;
	--precompose) precompose=1 ;;
	--max-compositions) shift; max_comp=${1:-} ;;
	--precompose-fill) fill=1 ;;
	--fill-frames) shift; fill_frames=${1:-} ;;
	--device) shift; common="$common --device ${1:-}" ;;
	--connector) shift; common="$common --connector ${1:-}" ;;
	--profile) shift; common="$common --profile ${1:-}" ;;
	--palette) shift; palette=${1:-} ;;
	--) shift; break ;;
	-*) echo "unknown option: $1" >&2; exit 2 ;;
	*) break ;;
	esac
	shift
done
usage() { sed -n '2,/^$/s/^# \{0,1\}//p' "$0" >&2; exit 2; }
[ $# -eq 1 ] || usage
harness=$1
if [ -n "$prov_only" ] && [ -z "$provoke$prov_replaced$prov_caps" ]; then
	echo "--provoke-only needs a provoked run: --provoke, --provoke-replaced or --provoke-caps-changed" >&2
	exit 2
fi
[ -x "$harness" ] || { echo "harness not executable: $harness" >&2; exit 2; }
for n in "$hold" "$fps" "$seconds" $pause "$allow_drops" "$stop_wait" $frames; do
	case $n in ''|*[!0-9]*) echo "not a number: $n" >&2; exit 2 ;; esac
done
for r in $(echo "$rows" | tr ',' ' '); do
	case $r in A1|A2|A3|A4|A5|A6) ;; *) echo "unknown row: $r" >&2; exit 2 ;; esac
done
case $max_comp in
'') ;;
1|2) [ -n "$precompose$fill" ] || { echo "--max-compositions needs --precompose or --precompose-fill" >&2; exit 2; } ;;
*) echo "--max-compositions: 1 or 2, not $max_comp" >&2; exit 2 ;;
esac
case $fill_frames in
'') ;;
*[!0-9]*|0) echo "--fill-frames: not a positive number: $fill_frames" >&2; exit 2 ;;
*) [ -n "$fill" ] || { echo "--fill-frames needs --precompose-fill" >&2; exit 2; } ;;
esac
case $modeset_compare in ''|changed|drawing) ;; *) echo "unknown modeset compare: $modeset_compare" >&2; exit 2 ;; esac
case $a5_mode in
'') ;;
*[!0-9x@]*|*x*x*|*@*@*|x*|*x|*@|*x@*|@*|*@x*) echo "--a5-mode: expected WxH or WxH@HZ, not $a5_mode" >&2; exit 2 ;;
*x*) ;;
*) echo "--a5-mode: expected WxH or WxH@HZ, not $a5_mode" >&2; exit 2 ;;
esac
case $loss in ''|master|disable) ;; *) echo "unknown loss: $loss" >&2; exit 2 ;; esac
[ -n "$frames" ] || frames=$((hold * fps))
# Seconds to poll for a run's first record; the environment can set it apart
# from --stop-wait (e.g. a short exit wait on a loaded host).
start_wait=${BOARD_SCENARIOS_START_WAIT:-$stop_wait}
case $start_wait in ''|*[!0-9]*) echo "not a number: BOARD_SCENARIOS_START_WAIT=$start_wait" >&2; exit 2 ;; esac
a4_pre=${A4_PRE_REVOKE_MS:-3000}
case $a4_pre in ''|*[!0-9]*) echo "not a number: A4_PRE_REVOKE_MS=$a4_pre" >&2; exit 2 ;; esac
case $palette in
'') palette_name=harness ;;
*[!a-z0-9-]*) echo "unknown palette: $palette" >&2; exit 2 ;;
*) palette_name=$palette; common="$common --palette $palette" ;;
esac
mkdir -p "$out" || exit 2
echo "$palette_name" > "$out/palette" || exit 2

# fld FILE KIND KEY: value of KEY on the last KIND record (quotes dropped).
fld() {
	awk -v k="$2" -v key="$3" '
	$1 == k { for (i = 2; i <= NF; i++) if (index($i, key "=") == 1) {
		v = substr($i, length(key) + 2); gsub(/"/, "", v); r = v } }
	END { print r }' "$1"
}
count() { awk -v k="$2" '$1 == k { n++ } END { print n + 0 }' "$1"; }
is_num() { case $1 in ''|*[!0-9]*) return 1 ;; esac; }

# Evidence and failures of the row being judged.
ev=
bad=
note() { ev="$ev$*
"; }
fail() { bad="$bad$*
"; }

# targ LOG: the harness arguments of --trace for the run that writes LOG.
targ() { [ -z "$trace" ] || printf '%s\n' --trace "${1%.log}.trace"; }

# pcarg: the harness argument of --precompose (rows A1-A6 only).
pcarg() {
	[ -z "$precompose" ] || printf '%s\n' --precompose
	[ -z "$precompose" ] || mcarg
}

# mcarg: the harness arguments of --max-compositions (with --precompose and
# the FILL run only).
mcarg() { [ -z "$max_comp" ] || printf '%s\n' --max-compositions "$max_comp"; }

# check_max_comp LOG NAME: with --max-compositions, the VERDICT line must
# carry the harness's per-frame composition counts.
check_max_comp() {
	# 1 is the harness's default: it adds no note then.
	case $max_comp in '' | 1) return 0 ;; esac
	mv=$(grep "^VERDICT $2 " "$1" | tail -n 1)
	case $mv in
	*"max-compositions $max_comp: no frame composed"*)
		note "precompose: max-compositions=$max_comp one=0 two=0" ;;
	*"max-compositions $max_comp: 1 composition in "*)
		m1=$(printf '%s\n' "$mv" | sed -n "s/.*max-compositions $max_comp: 1 composition in \([0-9][0-9]*\) frames, 2 in \([0-9][0-9]*\) frames.*/\1/p")
		m2=$(printf '%s\n' "$mv" | sed -n "s/.*max-compositions $max_comp: 1 composition in \([0-9][0-9]*\) frames, 2 in \([0-9][0-9]*\) frames.*/\2/p")
		note "precompose: max-compositions=$max_comp one=${m1:-?} two=${m2:-?}" ;;
	*) fail "$2: no \`max-compositions $max_comp:\` note in the VERDICT line" ;;
	esac
}

# composed_of LOG NAME: N of `composed N` in LOG's last `VERDICT NAME`
# line; empty if there is none.
composed_of() {
	grep "^VERDICT $2 " "$1" | tail -n 1 |
		sed -n 's/.*[ ;(]composed \([0-9][0-9]*\).*/\1/p' | head -n 1
}

# check_composed LOG NAME: with --precompose, the VERDICT line must say
# `composed N`, N >= 1 (docs/board-scenarios.md §6.5, check 2).
check_composed() {
	[ -n "$precompose" ] || return 0
	cn=$(composed_of "$1" "$2")
	note "precompose: composed=${cn:-none}"
	if ! is_num "$cn" || [ "$cn" -lt 1 ]; then
		fail "$2: not composed (no \`composed N\` with N >= 1 in the VERDICT line)"
	fi
}

# tget NAME: the count of `TRACE NAME N` in the trace-check output.
tget() { awk -v n="$1" '$1 == "TRACE" && $2 == n { print $3 }' "$tcout"; }

# texpect NAME GOT WANT: a count that must equal the harness's own.
texpect() {
	[ "$2" = "$3" ] || fail "trace: $1=$2 but the harness's records say ${3:-no composed record}"
}

# check_trace LOG KIND: with --trace, parse LOG's trace file strictly and
# compare its counts with the harness's records in LOG (see --trace above).
# KIND: two-planes modeset recovery rotate revoke stop-term stop-kill.
check_trace() {
	[ -n "$trace" ] || return 0
	tl=$1 tk=$2 tf=${1%.log}.trace tcout=${1%.log}.trace-check
	if [ ! -s "$tf" ]; then
		if [ "$tk" = blocked ]; then note "trace: none (blocked)"; else fail "trace: no trace file written"; fi
		return
	fi
	"$harness" trace-check "$tf" > "$tcout" 2> "$tcout.err"
	trc=$?
	if [ "$trc" -ne 0 ]; then
		fail "trace: trace-check exit $trc: $(sed -n 1p "$tcout.err")"
		return
	fi
	tc=$(tget commit_ok) tla=$(tget latched) tre=$(tget released)
	tdr=$(tget dropped) tdl=$(tget device_lost)
	note "trace: commit=$tc latched=$tla released=$tre dropped=$tdr device_lost=$tdl lines=$(tget lines)"
	if [ -n "$precompose" ]; then
		# One `compose` line per composed commit; the VERDICT counts the
		# same commits. A SIGKILLed run has no VERDICT to compare with.
		tco=$(tget compose)
		note "trace: compose=${tco:-none}"
		case $tk in
		two-planes | stop-term) tvn=two-planes ;;
		modeset | recovery | rotate | revoke) tvn=$tk ;;
		*) tvn= ;;
		esac
		if [ -n "$tvn" ] && grep -q "^VERDICT $tvn " "$tl"; then
			texpect compose "${tco:-none}" "$(composed_of "$tl" "$tvn")"
		fi
	fi
	rl=$(fld "$tl" trace lines)
	if [ -n "$rl" ]; then
		# SIGKILL: the sink flushes each line and the harness writes the
		# record only after its last line, so the file holds at least the
		# record's lines: a prefix is fine, fewer lines than recorded is not.
		if [ "$tk" = stop-kill ]; then
			[ "$(tget lines)" -ge "$rl" ] || fail "trace: lines=$(tget lines) below the log's trace lines=$rl after the SIGKILL"
		else
			texpect lines "$(tget lines)" "$rl"
		fi
		[ "$(fld "$tl" trace failed)" = 0 ] || fail "trace: the harness reports failed=$(fld "$tl" trace failed)"
	elif [ "$tk" = stop-term ]; then
		fail "trace: no \`trace lines=\` record in the log of the SIGTERM-stopped run (the harness did not finish its trace)"
	elif [ "$tk" != stop-kill ] && [ "$tk" != blocked ]; then
		fail "trace: no trace record in the log"
	fi
	cm=$(count "$tl" commit)
	lt=$(awk '$1 == "commit" { for (i = 2; i <= NF; i++)
		if ($i ~ /^latency_us=[0-9]+$/) n++ } END { print n + 0 }' "$tl")
	case $tk in
	two-planes)
		texpect commit "$tc" "$cm"; texpect latched "$tla" "$lt"; texpect dropped "$tdr" 0 ;;
	stop-term | modeset | blocked)
		texpect commit "$tc" "$cm"; texpect latched "$tla" "$lt" ;;
	stop-kill)
		[ "$tc" -ge "$cm" ] || fail "trace: commit=$tc below the log's $cm commit records after the SIGKILL" ;;
	recovery)
		[ "$tc" -ge "$cm" ] || fail "trace: commit=$tc below the harness's $cm commit records"
		texpect latched "$tla" "$lt" ;;
	rotate)
		p=$(fld "$tl" rotate_result presented)
		texpect latched "$tla" "$p"
		texpect dropped "$tdr" "$(fld "$tl" rotate_result dropped)"
		texpect released "$tre" "$(fld "$tl" rotate_result releases)"
		[ "$tc" -ge "${p:-0}" ] 2>/dev/null || fail "trace: commit=$tc below presented=$p" ;;
	revoke)
		# `pre_revoke_hold frames=H` (A4 with --hook): the harness's
		# `present` waits for each held frame's `Presented`, so all H
		# latch before the revoke. Expected latched = frames + H, exact.
		hf=$(fld "$tl" pre_revoke_hold frames)
		texpect latched "$tla" $(( $(fld "$tl" before_revoke frames) + ${hf:-0} ))
		texpect device_lost "$tdl" "$(fld "$tl" revoke_result device_lost_events)" ;;
	esac
}

# check_trace_blocked LOG: a BLOCKED row's trace is judged too, but a failure
# goes to `tbad` (reported as "trace failure:" in result.txt and the summary)
# and the row stays BLOCKED. No trace lines: `trace: none (blocked)`, which is
# not a failure.
check_trace_blocked() {
	sb=$bad bad=
	check_trace "$1" blocked
	tbad=$bad bad=$sb
}

# runhook ROW PHASE [LABEL]
runhook() {
	[ -n "$hook" ] || return 0
	# Row A5 only: tell the hook which --modeset-compare to judge with.
	if [ "$1" = A5 ] && [ -n "$modeset_compare" ]; then
		PICTURE_MODESET_COMPARE=$modeset_compare $hook "$1" "$2" ${3:+"$3"} ||
			note "hook $1 $2 ${3:-} failed"
	else
		$hook "$1" "$2" ${3:+"$3"} || note "hook $1 $2 ${3:-} failed"
	fi
}

# run_held ROW LABEL START END LOG CMD...: run CMD in the background, call
# the hook START once the hold has started (a record matching $hmark, an
# extended regexp, default the first `commit`; or the run has ended), wait for
# it, then call the hook END. Sets rc to its exit status. A2 and A4 print no
# `commit` record, so they set hmark to their `step` record, which the
# harness prints just before the hold. If the record never comes, the hook
# fires after --stop-wait and that is noted. With hprogress set (FILL) the
# wait restarts at every new record: it is a silence limit, not a total.
run_held() {
	hrow=$1 hlab=$2 hs=$3 he=$4 hlog=$5
	shift 5
	# The log exists before the job starts, so the poll below never reads
	# a missing file.
	: > "$hlog"
	"$@" > "$hlog" 2>&1 &
	hpid=$!
	# A4: the planes are on screen only until the revoke, so the hook
	# $hpre PHASE fires at the `before_revoke` record (hmarkpre), before
	# the hold-start wait below.
	if [ -n "${hpre:-}" ]; then
		t=0
		while ! grep -Eq "$hmarkpre" "$hlog" && kill -0 "$hpid" 2>/dev/null \
			&& ! grep -q '^VERDICT ' "$hlog" \
			&& [ "$t" -lt $((start_wait * 10)) ]; do
			sleep 0.1; t=$((t + 1))
		done
		[ "$t" -lt $((start_wait * 10)) ] || note "$hrow: no before_revoke record in ${start_wait}s, hook $hpre fired on the timeout"
		runhook "$hrow" "$hpre" "$hlab"
		hpre=
	fi
	t=0 hsz=0
	while ! grep -Eq "${hmark:-^commit }" "$hlog" && kill -0 "$hpid" 2>/dev/null \
		&& ! grep -q '^VERDICT ' "$hlog" \
		&& [ "$t" -lt $((start_wait * 10)) ]; do
		sleep 0.1; t=$((t + 1))
		# hprogress: the wait runs out only after start_wait seconds
		# with no new record, so a long run of frames is not a timeout.
		if [ -n "${hprogress:-}" ]; then
			nsz=$(wc -c < "$hlog")
			[ "$nsz" -eq "$hsz" ] || { hsz=$nsz; t=0; }
		fi
	done
	[ "$t" -lt $((start_wait * 10)) ] || note "$hrow: no start record in ${start_wait}s, hook $hs fired on the timeout"
	hmark= hprogress=
	runhook "$hrow" "$hs" "$hlab"
	wait "$hpid"
	rc=$?
	runhook "$hrow" "$he" "$hlab"
}

# hold_for ROW START END LABEL [SECS]: hold SECS (default --seconds) with the hook START running
# meanwhile, then call END.
hold_for() {
	sleep "${5:-$seconds}" &
	hsp=$!
	runhook "$1" "$2" "$4"
	wait "$hsp"
	runhook "$1" "$3" "$4"
}

# check_verdict LOG NAME RC: exit status and VERDICT line.
check_verdict() {
	note "exit=$3"
	[ "$3" -eq 0 ] || fail "$2: exit status $3"
	v=$(grep "^VERDICT $2 " "$1" | tail -n 1)
	if [ -z "$v" ]; then fail "$2: no VERDICT line"; else
		note "$v"
		case $v in "VERDICT $2 PASS"*) ;; *) fail "$2: $v" ;; esac
		check_composed "$1" "$2"
		[ -z "$precompose" ] || check_max_comp "$1" "$2"
	fi
}

# check_commits LOG: at least one commit, each latched (latency_us set).
check_commits() {
	c=$(count "$1" commit)
	l=$(awk '$1 == "commit" { for (i = 2; i <= NF; i++)
		if ($i ~ /^latency_us=[0-9]+$/) n++ } END { print n + 0 }' "$1")
	note "commits=$c latched=$l"
	[ "$c" -ge 1 ] || fail "no commit record"
	[ "$l" -eq "$c" ] || fail "latched=$l differs from commits=$c"
}

# run_two_planes LOG SOURCE [ROW LABEL START END]: the A1 check on one
# source; the hook defaults are A1, the source, hold-start, hold-end.
run_two_planes() {
	# shellcheck disable=SC2086
	run_held "${3:-A1}" "${4:-$2}" "${5:-hold-start}" "${6:-hold-end}" "$1" \
		"$harness" $common --source "$2" --seconds "$seconds" $(pcarg) $(targ "$1") two-planes
	note "-- two-planes --source $2"
	check_verdict "$1" two-planes "$rc"
	check_commits "$1"
	check_trace "$1" two-planes
}

# host_now: h_iso (UTC ISO-8601) and h_epoch from one date call.
host_now() {
	h_now=$(date -u +'%Y-%m-%dT%H:%M:%SZ %s')
	h_iso=${h_now% *} h_epoch=${h_now#* }
}

finish() { # ROW NAME: write result.txt from ev/bad
	d=$out/$1
	mkdir -p "$d"
	if [ -n "$bad" ]; then st=FAIL; else st=${forced:-PASS}; fi
	{ echo "SCENARIO $2 $st"
	  echo "host_start=$h_start"; echo "host_end=$h_end"
	  echo "host_seconds=$h_secs"; printf '%s' "$ev"
	  printf '%s' "$bad" | sed 's/^/failed: /'
	  printf '%s' "$tbad" | sed 's/^/trace failure: /'; } > "$d/result.txt"
	echo "$1 $2 $st host_start=$h_start host_end=$h_end host_seconds=$h_secs"
	[ -z "$tbad" ] || printf '%s' "$tbad" | sed "s/^/$1 $2 trace failure: /"
	eval "res_$1=$st"
}

row_a1() {
	d=$out/A1; mkdir -p "$d"
	run_two_planes "$d/master.log" master
	run_two_planes "$d/kernel-lease.log" kernel-lease
	# The lease record is the row's evidence that a lease was made: keep the
	# first one, so result.txt shows which lessee and CRTC the run got.
	lease=$(grep '^lease ' "$d/kernel-lease.log" | sed -n 1p)
	if [ -z "$lease" ]; then
		fail "kernel-lease: no lease record"
	else
		note "kernel-lease: $lease"
	fi
}

row_a2() {
	d=$out/A2; mkdir -p "$d"
	note "hold=${hold}s fps=${fps} (assumed) frames=$frames buffers=3 allow_drops=$allow_drops"
	hmark='^step '
	# shellcheck disable=SC2086
	run_held A2 "" hold-start hold-end "$d/rotate.log" \
		"$harness" $common --source master --frames "$frames" --buffers 3 \
		$(pcarg) $(targ "$d/rotate.log") rotate
	check_verdict "$d/rotate.log" rotate "$rc"
	f=$d/rotate.log
	check_trace "$f" rotate
	p=$(fld "$f" rotate_result presented)
	dr=$(fld "$f" rotate_result dropped)
	rel=$(fld "$f" rotate_result releases)
	ov=$(fld "$f" rotate_result order_violations)
	note "frames=$frames presented=$p dropped=$dr releases=$rel order_violations=$ov"
	if ! is_num "$p" || ! is_num "$dr" || ! is_num "$rel" || ! is_num "$ov"; then
		fail "rotate_result missing or incomplete"
		return
	fi
	[ "$p" -eq "$frames" ] || fail "presented=$p, expected $frames"
	[ "$dr" -le "$allow_drops" ] || fail "dropped=$dr exceeds $allow_drops"
	[ "$ov" -eq 0 ] || fail "order_violations=$ov"
	pm=$p
	[ "$pm" -eq 0 ] || pm=$((pm - 1))
	want=$((2 * pm + 2 * dr))
	co=$(fld "$f" rotate_result composed)
	if [ -n "$precompose" ] && is_num "$co" && [ "$co" -gt 0 ]; then
		# One plane per composed frame, and one release of the blended
		# buffer per composed commit, at the blend (docs/board-scenarios.md
		# §6.2, Releases).
		br=$(fld "$f" rotate_result blend_releases)
		note "composed=$co blend_releases=$br"
		if ! is_num "$br"; then
			fail "rotate_result has composed= but no blend_releases="
			br=0
		fi
		[ "$co" -eq $((p + dr)) ] || fail "composed=$co, expected presented+dropped=$((p + dr))"
		[ "$br" -eq "$co" ] || fail "blend_releases=$br, expected composed=$co"
		want=$((pm + dr + br))
	fi
	[ "$rel" -gt 0 ] || fail "no releases"
	[ "$rel" -eq "$want" ] || fail "releases=$rel, expected $want"
	[ "$(count "$f" violation)" -eq 0 ] || fail "violation records present"
}

# stop_run LOG SIGNAL: start a long hold, signal it, check the exit.
stop_run() {
	log=$1 sig=$2
	ta=$(targ "$log")
	# The log exists before the job starts: the background redirect below
	# races with the first `count`, which would read a missing file.
	: > "$log"
	# shellcheck disable=SC2086
	"$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1 &
	pid=$!
	t=0
	while [ "$(count "$log" commit)" -eq 0 ] && kill -0 "$pid" 2>/dev/null \
		&& [ "$t" -lt $((start_wait * 10)) ]; do
		sleep 0.1; t=$((t + 1))
	done
	if [ "$(count "$log" commit)" -eq 0 ]; then
		kill -KILL "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
		fail "$sig: no commit before the signal (polled ${start_wait}s)"
		return
	fi
	hold_for A3 hold-start hold-end "$sig"
	kill -"$sig" "$pid"
	t=0
	while kill -0 "$pid" 2>/dev/null && [ "$t" -lt $((stop_wait * 10)) ]; do
		sleep 0.1; t=$((t + 1))
	done
	if kill -0 "$pid" 2>/dev/null; then
		kill -KILL "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
		fail "$sig: still running after ${stop_wait}s"
		return
	fi
	wait "$pid"; rc=$?
	note "$sig: exit=$rc after commits=$(count "$log" commit)"
	hold_for A3 post-stop-start post-stop-end "$sig" "${pause:-$seconds}"
	case $sig in TERM) check_trace "$log" stop-term ;; *) check_trace "$log" stop-kill ;; esac
	case $sig:$rc in
	TERM:0|TERM:143|KILL:137) ;;
	*) fail "$sig: unexpected exit status $rc" ;;
	esac
	# The exit status alone says nothing about what the stopped run reported,
	# so the TERM run's log goes through check_verdict too, the check A1, A2
	# and A4-A6 use: a harness that handles SIGTERM releases its buffers,
	# prints `resources` and a `VERDICT two-planes` and exits 0, and that
	# VERDICT must be a PASS. A 143 with no VERDICT at all comes from a
	# harness without a SIGTERM handler, whose kernel-default disposition
	# left it nothing to print: there the status is all there is, and it is
	# noted as such rather than failed. A SIGKILL run is killed by the kernel
	# and writes neither record, so its path is unchanged.
	if [ "$sig" = TERM ]; then
		case $rc in
		0) check_verdict "$log" two-planes "$rc" ;;
		143)
			if grep -q '^VERDICT two-planes ' "$log"; then
				check_verdict "$log" two-planes "$rc"
			else
				note "TERM: no VERDICT line, exit 143: the harness has no SIGTERM handler"
			fi ;;
		esac
	fi
}

row_a3() {
	d=$out/A3; mkdir -p "$d"
	for sig in TERM KILL; do
		stop_run "$d/$sig.log" "$sig"
		# Restart and repeat A1's check.
		run_two_planes "$d/restart-after-$sig.log" master A3 "$sig" \
			restart-start restart-end
	done
}

row_a4() {
	d=$out/A4; mkdir -p "$d"; f=$d/revoke.log
	# before-revoke at the `before_revoke` record (planes on screen);
	# hold-start at the `hold` record the harness prints once the revoke
	# is done.
	hpre=before-revoke hmarkpre='^before_revoke '
	hmark='^hold '
	pre=
	[ -z "$hook" ] || pre="--pre-revoke-ms $a4_pre"
	# shellcheck disable=SC2086
	run_held A4 "" hold-start hold-end "$f" \
		"$harness" $common --source kernel-lease --frames 60 --buffers 3 \
		--seconds "$seconds" $pre $(pcarg) $(targ "$f") revoke
	check_verdict "$f" revoke "$rc"
	check_trace "$f" revoke
	fa=$(fld "$f" revoke_result first_attempt)
	lost=$(fld "$f" revoke_result device_lost_events)
	busy=$(fld "$f" revoke_result still_busy)
	oa=$(fld "$f" revoke_result outputs_after)
	pa=$(fld "$f" revoke_result planes_after)
	note "lease_revoked=$(count "$f" lease_revoked) first_attempt=$fa device_lost_events=$lost still_busy=$busy outputs_after=$oa planes_after=$pa"
	if [ -z "$fa" ]; then fail "no revoke_result record"; return; fi
	case $fa in *DeviceLost*) ;; *) fail "first_attempt is not DeviceLost" ;; esac
	[ "$lost" = 1 ] || fail "device_lost_events=$lost, expected 1"
	[ "$busy" = - ] || fail "buffers still busy: $busy"
	[ "$oa" = 0 ] && [ "$pa" = 0 ] || fail "outputs/planes reported after the loss"
	# No commit may follow the revocation.
	after=$(awk '/^before_revoke /{s=1; next}
		s && ($1=="commit"||$1=="frame"||$1=="step_result") {n++}
		END{print n+0}' "$f")
	grep -q '^before_revoke ' "$f" || fail "no before_revoke record"
	note "commit-like records after before_revoke=$after"
	[ "$after" -eq 0 ] || fail "$after commit records after the revocation"
}

row_a5() {
	d=$out/A5; mkdir -p "$d"; f=$d/modeset.log
	s=1
	[ -z "$seconds_given" ] || s=$seconds
	# shellcheck disable=SC2086
	run_held A5 "" hold-start hold-end "$f" \
		"$harness" $common --source master --seconds "$s" ${a5_mode:+--mode "$a5_mode"} $(pcarg) $(targ "$f") modeset
	note "exit=$rc"
	mc=$(fld "$f" connector_modes count)
	if [ -n "$mc" ]; then
		note "modes=$mc $(fld "$f" connector_modes modes | tr ',' ' ')"
	fi
	note "connector=$(fld "$f" connector_modes connector) current=$(fld "$f" connector_modes current) modes listed=$(fld "$f" connector_modes count)"
	v=$(grep '^VERDICT modeset ' "$f" | tail -n 1)
	[ -z "$v" ] || note "$v"
	case $v in
	'')
		fail "modeset: no VERDICT line"
		return
		;;
	"VERDICT modeset BLOCKED"*)
		[ "$rc" -eq 3 ] || fail "modeset: BLOCKED with exit status $rc, expected 3"
		forced=BLOCKED
		note "reason=${v#VERDICT modeset BLOCKED }"
		note "BLOCKED: ${v#VERDICT modeset BLOCKED }"
		check_trace_blocked "$f"
		return
		;;
	"VERDICT modeset PASS"*)
		[ "$rc" -eq 0 ] || fail "modeset: exit status $rc"
		check_composed "$f" modeset
		[ -z "$precompose" ] || check_max_comp "$f" modeset
		;;
	*)
		fail "modeset: $v"
		;;
	esac
	from=$(fld "$f" modeset_result from)
	to=$(fld "$f" modeset_result to)
	restored=$(fld "$f" modeset_result restored)
	note "from=$from to=$to restored=$restored"
	ac=$(awk '$1 == "commit" && / step=modeset-after / { n++ } END { print n + 0 }' "$f")
	al=$(awk '$1 == "commit" && / step=modeset-after / { for (i = 2; i <= NF; i++)
		if ($i ~ /^latency_us=[0-9]+$/) n++ } END { print n + 0 }' "$f")
	note "after the switch: commits=$ac latched=$al"
	check_trace "$f" modeset
	[ "$al" -ge 1 ] || fail "no latch after the switch"
	[ "$al" -eq "$ac" ] || fail "after the switch latched=$al differs from commits=$ac"
	[ -n "$from" ] && [ "$restored" = "$from" ] ||
		fail "original mode ${from:-?} not restored (restored=${restored:-?})"
}

# wait_line LOG PID PATTERN SECS: until a line of LOG matches PATTERN, PID
# has exited or SECS have passed.
wait_line() {
	t=0
	while ! grep -q "$3" "$1" && kill -0 "$2" 2>/dev/null \
		&& [ "$t" -lt $(($4 * 10)) ]; do
		sleep 0.1; t=$((t + 1))
	done
}

# latched_step LOG STEP: "commits latched" of the commit records of STEP.
latched_step() {
	awk -v s="step=$2" '$1 == "commit" { m = 0
		for (i = 2; i <= NF; i++) { if ($i == s) m = 1 }
		if (!m) next; c++
		for (i = 2; i <= NF; i++) if ($i ~ /^latency_us=[0-9]+$/) l++ }
		END { print c + 0, l + 0 }' "$1"
}

row_a6() {
	d=$out/A6; mkdir -p "$d"; f=$d/recovery.log
	ta=$(targ "$f")
	: > "$f"
	# shellcheck disable=SC2086
	"$harness" $common --source master --seconds "$seconds" ${loss:+--loss "$loss"} \
		$(pcarg) $ta recovery > "$f" 2>&1 &
	pid=$!
	limit=$((seconds + stop_wait))
	wait_line "$f" "$pid" '^commit .*step=recovery-before' "$start_wait"
	runhook A6 hold-start
	wait_line "$f" "$pid" '^loss ' "$limit"
	runhook A6 hold-end
	wait_line "$f" "$pid" '^commit .*step=recovery-after' "$limit"
	runhook A6 hold-start
	wait "$pid"
	rc=$?
	runhook A6 hold-end
	check_verdict "$f" recovery "$rc"
	check_trace "$f" recovery
	rr=recovery_result
	note "loss=$(fld "$f" loss method) made=$(fld "$f" "$rr" made) crtc_active_after_loss=$(fld "$f" loss crtc_active)"
	note "first=$(fld "$f" "$rr" first) first_ms=$(fld "$f" "$rr" first_ms) second=$(fld "$f" "$rr" second) master_back=$(fld "$f" "$rr" master_back)"
	rep=$(fld "$f" "$rr" reported)
	busy=$(fld "$f" "$rr" not_released)
	shown=$(fld "$f" "$rr" last_shown)
	rl=$(fld "$f" "$rr" relatched)
	act=$(fld "$f" "$rr" crtc_active_end)
	note "reported=$rep still_busy=$(fld "$f" "$rr" still_busy) last_shown=$shown not_released=$busy relatched=$rl crtc_active_end=$act"
	if ! grep -q "^$rr " "$f"; then fail "no $rr record"; return; fi
	[ "$rep" = true ] || fail "the engine did not report the loss (first=$(fld "$f" "$rr" first))"
	[ "$busy" = - ] || fail "buffers still held after the loss: $busy"
	is_num "$rl" && [ "$rl" -ge 1 ] || fail "the new run latched no commit"
	[ "$act" = true ] || fail "CRTC not on at the end (crtc_active_end=$act)"
	for step in recovery-before recovery-after; do
		cl=$(latched_step "$f" "$step")
		c=${cl% *} l=${cl#* }
		note "$step: commits=$c latched=$l"
		[ "$c" -ge 1 ] && [ "$l" -eq "$c" ] || fail "$step: latched=$l of commits=$c"
	done
	# The first run commits nothing once the display is lost.
	late=$(awk '/^loss /{s=1; next} s && $1 == "commit" && / step=recovery-before / {n++}
		END{print n+0}' "$f")
	[ "$late" -eq 0 ] || fail "$late commits of the first run after the loss"
	grep -q '^resources scenario=recovery ' "$f" || fail "no resources record"
}

sel=",$rows,"
# --provoke-only: no A row runs or is reported; every provoked run asked for
# is selected as if its row were.
if [ -n "$prov_only" ]; then sel=",A1,A2,A3,A4,A5,A6,"; fi
overall=0
for r in A1 A2 A3 A4 A5 A6; do
	[ -z "$prov_only" ] || continue
	case $r in
	A1) name=startup ;; A2) name=steady-state ;; A3) name=stop-restart ;;
	A4) name=lease-loss ;; A5) name=modeset ;; A6) name=display-recovery ;;
	esac
	ev= bad= forced= tbad=
	host_now; h_start=$h_iso; s_epoch=$h_epoch
	case $sel in
	*",$r,"*) "row_$(echo "$r" | tr 'A' 'a')" ;;
	*)
		forced=NOT-RUN
		note "row not selected"
		;;
	esac
	host_now; h_end=$h_iso; h_secs=$((h_epoch - s_epoch))
	[ "$h_secs" -ge 0 ] || h_secs=0
	finish "$r" "$name"
	eval "st=\$res_$r"
	case $st in
	PASS) ;;
	FAIL) overall=1 ;;
	*) [ "$overall" -eq 1 ] || { case $sel in *",$r,"*) overall=3 ;; esac; } ;;
	esac
done

# provoked_run NAME SCENARIO WANT_TYPE ARGS...: one extra run with --trace and
# --provoke; it must exit 0 with VERDICT PASS and the trace must hold WANT_TYPE
# (a trace-check count). Never touches ev/bad of the rows.
provoked_run() {
	pn=$1 ps=$2 pw=$3
	shift 3
	pd=$out/PROVOKE-$pn
	mkdir -p "$pd"
	pl=$pd/$ps.log ptf=$pd/$ps.trace
	pbad= pnotes=
	host_now; ps_iso=$h_iso; ps_epoch=$h_epoch
	# shellcheck disable=SC2086
	if [ -z "$hook" ]; then
		"$harness" $common "$@" --trace "$ptf" "$ps" > "$pl" 2>&1
		prc=$?
	else
		# With --hook: the hook START is called once the hold is under way
		# (pending-loss: the `hold` record, after the loss; latch-timeout:
		# the first commit), hold-end follows the run, and pending-loss gets
		# an `after` call last. Failures are only noted, as in rows A1-A6;
		# the notes go to result.txt, not to a row's evidence.
		: > "$pl"
		"$harness" $common "$@" --trace "$ptf" "$ps" > "$pl" 2>&1 &
		ppid=$!
		pmark='^commit '
		[ "$pn" != pending-loss ] || pmark='^hold '
		pt=0
		while ! grep -Eq "$pmark" "$pl" && kill -0 "$ppid" 2>/dev/null \
			&& ! grep -q '^VERDICT ' "$pl" \
			&& [ "$pt" -lt $((start_wait * 10)) ]; do
			sleep 0.1; pt=$((pt + 1))
		done
		pev=$ev ev=
		[ "$pt" -lt $((start_wait * 10)) ] || note "provoke-$pn: no start record in ${start_wait}s, hook hold-start fired on the timeout"
		runhook "provoke-$pn" hold-start
		wait "$ppid"
		prc=$?
		runhook "provoke-$pn" hold-end
		[ "$pn" != pending-loss ] || runhook "provoke-$pn" after
		pnotes=$ev ev=$pev
	fi
	[ "$prc" -eq 0 ] || pbad="$pbad exit status $prc;"
	pv=$(grep "^VERDICT $ps " "$pl" | tail -n 1)
	case $pv in
	"VERDICT $ps PASS"*) ;;
	'') pbad="$pbad no VERDICT line;" ;;
	*) pbad="$pbad $pv;" ;;
	esac
	pn_got=
	if [ ! -s "$ptf" ]; then pbad="$pbad no trace file written;"; else
		"$harness" trace-check "$ptf" > "$pd/$ps.trace-check" 2> "$pd/$ps.trace-check.err"
		ptc=$?
		if [ "$ptc" -ne 0 ]; then
			pbad="$pbad trace-check exit $ptc: $(sed -n 1p "$pd/$ps.trace-check.err");"
		else
			pn_got=$(awk -v n="$pw" '$1 == "TRACE" && $2 == n { print $3 }' "$pd/$ps.trace-check")
			case $pn_got in ''|0)
				pbusy=
				if [ "$pn" = replaced ] && grep -q '^provoke trigger=replaced outcome=commit_err_busy' "$pl"; then
					pn_got=$(awk '$1 == "TRACE" && $2 == "commit_err" { print $3 }' "$pd/$ps.trace-check")
					case $pn_got in ''|0) ;; *) pbusy=1; pw=commit_err
						pnotes="${pnotes}observed: commit_err Busy instead of dropped(replaced)
" ;; esac
				fi
				[ -n "$pbusy" ] || pbad="$pbad no $pw line in the trace (${pn_got:-no count});" ;;
			esac
		fi
	fi
	host_now
	pe_secs=$((h_epoch - ps_epoch))
	[ "$pe_secs" -ge 0 ] || pe_secs=0
	if [ -n "$pbad" ]; then pst=FAIL; overall=1; else pst=PASS; fi
	{ echo "SCENARIO provoke-$pn $pst"
	  echo "host_start=$ps_iso"; echo "host_end=$h_iso"
	  echo "host_seconds=$pe_secs"
	  echo "trace: $pw=${pn_got:-?}"
	  [ -z "${pnotes:-}" ] || printf '%s' "$pnotes" | sed 's/^/note: /'
	  [ -z "$pbad" ] || echo "failed:$pbad"; } > "$pd/result.txt"
	echo "PROVOKE $pn $pst host_start=$ps_iso host_end=$h_iso host_seconds=$pe_secs"
	if [ -z "$pbad" ]; then echo "VERDICT provoke-$pn PASS $pw=$pn_got"
	else echo "VERDICT provoke-$pn FAIL$pbad"; fi
}

if [ -n "$provoke" ]; then
	case $sel in
	*,A4,*)
		# shellcheck disable=SC2086
		provoked_run pending-loss revoke dropped_device_lost \
			--source kernel-lease --frames 60 --buffers 3 --seconds "$seconds" \
			--provoke pending-loss ;;
	esac
	case $sel in
	*,A6,*)
		provoked_run latch-timeout recovery latch_timeout \
			--source master --seconds "$seconds" ${loss:+--loss "$loss"} \
			--provoke latch-timeout ;;
	esac
fi
case $sel in
*,A1,*)
	if [ -n "$prov_replaced" ]; then
		# shellcheck disable=SC2086
		provoked_run replaced two-planes dropped_replaced \
			--source master --seconds "$seconds" --provoke replaced
	fi
	if [ -n "$prov_caps" ]; then
		provoked_run caps-changed two-planes caps_changed \
			--source master --seconds "$seconds" --provoke caps-changed
	fi ;;
esac

# The FILL run (--precompose-fill): see the usage above.
row_fill() {
	f=$out/FILL/precompose-fill.log
	mkdir -p "$out/FILL"
	hmark='^hold step=precompose-fill'
	# The `hold` record comes only after all the frames (about 0.5 s each
	# on a board), so the start wait counts silence, not total time.
	hprogress=1
	# shellcheck disable=SC2086
	run_held FILL "" hold-start hold-end "$f" \
		"$harness" $common --source master --seconds "$seconds" \
		${fill_frames:+--frames "$fill_frames"} $(mcarg) $(targ "$f") precompose-fill
	note "-- precompose-fill --source master"
	note "exit=$rc"
	[ "$rc" -eq 0 ] || fail "precompose-fill: exit status $rc"
	v=$(grep '^VERDICT precompose-fill ' "$f" | tail -n 1)
	if [ -z "$v" ]; then fail "precompose-fill: no VERDICT line"; else
		note "$v"
		case $v in "VERDICT precompose-fill PASS"*) ;; *) fail "precompose-fill: $v" ;; esac
		# The fill row is a --precompose row of its own (§6.5).
		pc_was=$precompose precompose=1
		check_composed "$f" precompose-fill
		precompose=$pc_was
		check_max_comp "$f" precompose-fill
	fi
	want=$(fld "$f" step frames)
	got=$(fld "$f" precompose-fill frames)
	fills=$(fld "$f" precompose-fill fills)
	note "fill: frames=${got:-none} fills=${fills:-none} composed=$(fld "$f" precompose-fill composed) compositions=$(fld "$f" precompose-fill compositions)"
	if ! is_num "$want" || [ "$want" -lt 1 ]; then
		fail "no \`step label=precompose-fill frames=N\` record"
	elif ! is_num "$got" || ! is_num "$fills"; then
		fail "no \`precompose-fill frames= fills=\` record"
	else
		[ "$got" -eq "$want" ] || fail "frames=$got, expected $want"
		[ "$fills" -eq "$want" ] || fail "fills=$fills, expected $want"
	fi
	check_commits "$f"
	if [ -n "$trace" ]; then
		tf=${f%.log}.trace tcout=${f%.log}.trace-check
		if [ ! -s "$tf" ]; then fail "trace: no trace file written"; else
			"$harness" trace-check "$tf" > "$tcout" 2> "$tcout.err"
			trc=$?
			if [ "$trc" -ne 0 ]; then
				fail "trace: trace-check exit $trc: $(sed -n 1p "$tcout.err")"
			else
				tco=$(tget compose)
				note "trace: compose=${tco:-none} lines=$(tget lines)"
				texpect compose "${tco:-none}" "$(composed_of "$f" precompose-fill)"
				tfi=$(tget fill)
				note "trace: fill=${tfi:-none}"
				texpect fill "${tfi:-none}" "${fills:-none}"
			fi
		fi
	fi
}

if [ -n "$fill" ]; then
	ev= bad= forced= tbad=
	host_now; h_start=$h_iso; s_epoch=$h_epoch
	row_fill
	host_now; h_end=$h_iso; h_secs=$((h_epoch - s_epoch))
	[ "$h_secs" -ge 0 ] || h_secs=0
	finish FILL precompose-fill
	case $res_FILL in
	PASS) ;;
	*) overall=1 ;;
	esac
fi
exit "$overall"
