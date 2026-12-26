#!/bin/sh
# Host test for board-scenarios.sh against a mocked drm-harness: a fake
# executable that prints canned records in the harness's real format.
# No board, no DRM device. Behaviour is chosen by MOCK_* variables:
#   MOCK_TP       two-planes: ok | nolatch | exit1 | nocommit  (all sources)
#   MOCK_TP_LEASE the same, for --source kernel-lease only
#   MOCK_HOLD     the long two-planes (--seconds 600): ok | nocommit |
#                 ignoreterm | termexit1 | termok | termfailverdict
#   MOCK_ROT      rotate: ok | drop | norelease | noresult | exit1
#   MOCK_REV      revoke: ok | commitafter | nolost | busy | exit1
#   MOCK_MS       modeset: ok | blocked | blockedexit0 | switchfail | nolatch |
#                 noafter | norestore | exit1 | noverdict
#   MOCK_LINGER   seconds rotate and revoke keep running after their `step`
#                 record, as a hold does; with MOCK_ORDER, at most that long:
#                 they end as soon as MOCK_ORDER has a `hook ` line
#   MOCK_ORDER    file to which rotate and revoke append `harness-done`
#                 after the linger
#   MOCK_CONN     connector name of the selected output (default HDMI-A-1;
#                 the real harness prints e.g. HDMIA-1, DisplayPort-2)
#   MOCK_REC      recovery: ok | fail | noverdict | stall | passbusy |
#                 norelatch | late | crtcoff
#   MOCK_PC       a run given --precompose: ok (VERDICT says `composed N`,
#                 rotate_result has composed= and blend_releases=, the trace
#                 a compose line per composed commit) | none (nothing
#                 composed: `precompose: no composition`) | tracemiss (no
#                 compose line in the trace) | blendrel (one blend release
#                 short)
#   MOCK_MC       a run given --max-compositions N: ok (VERDICT adds
#                 `max-compositions N: 1 composition in P frames, 2 in 0
#                 frames`) | missing (no such note)
#   MOCK_FILL     precompose-fill (implies --precompose): ok | none (nothing
#                 composed) | short (one fill fewer than frames) | exit1

here=$(cd "$(dirname "$0")" && pwd)
script=$here/board-scenarios.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/board-scen-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

cat > "$T/harness" <<'EOF'
#!/bin/sh
# Mock drm-harness: the scenario is the last argument.
# `trace-check FILE` counts the lines of a trace file like the real one (the
# strict parse itself is tested in tools/drm-harness); MOCK_TRACE chooses what
# a --trace run writes: ok | mismatch (one latched too many) | malformed |
# norecord (no `trace` record) | nofile.
if [ "$1" = trace-check ]; then
	[ -f "$2" ] || { echo "cannot read the file" >&2; exit 2; }
	if grep -q ' t=abc' "$2"; then echo "line 3: malformed trace line: BadNumber(\"t\") at offset 30" >&2; exit 1; fi
	awk '/^CETRACE/ { l++ }
		/ ev=commit / && / result=ok/ { c++ }
		/ ev=latched / { la++ } / ev=released / { r++ } / ev=dropped / { d++ }
		/ ev=dropped / && / reason=replaced/ { drp++ } / ev=commit / && !/ result=ok/ { ce++ }
		/ ev=caps_changed/ { cc++ } / ev=fill / { fi++ }
		/ ev=device_lost/ { dl++ } / ev=latch_timeout/ { lt++ } / ev=compose / { co++ }
		/ ev=dropped / && / reason=device_lost/ { ddl++ }
		END { print "TRACE lines " l + 0; print "TRACE commit_ok " c + 0
			print "TRACE latched " la + 0; print "TRACE released " r + 0
			print "TRACE dropped " d + 0; print "TRACE device_lost " dl + 0
			print "TRACE dropped_device_lost " ddl + 0; print "TRACE latch_timeout " lt + 0
			print "TRACE dropped_replaced " drp + 0; print "TRACE commit_err " ce + 0
			print "TRACE caps_changed " cc + 0; print "TRACE compose " co + 0; print "TRACE fill " fi + 0 }' "$2"
	exit 0
fi
for a; do scen=$a; done
src=master; secs=5; tf=; prov=; pc=; mc=
prev=
[ "$scen" = precompose-fill ] && pc=${MOCK_PC:-ok}
[ "$scen" = precompose-fill ] && [ "${MOCK_FILL:-}" = none ] && pc=none
for a; do
	[ "$a" = --precompose ] && pc=${MOCK_PC:-ok}
	[ "$prev" = --max-compositions ] && mc=$a
	[ "$prev" = --provoke ] && prov=$a
	[ "$prev" = --source ] && src=$a
	[ "$prev" = --seconds ] && secs=$a
	[ "$prev" = --trace ] && tf=$a
	prev=$a
done
hdrline='CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1 at_unit=ms build="mock" board="mock"'
body() {
echo "harness version=0.1.0 scenario=$scen args=\"$*\""
echo "session scenario=$scen source=$src device=/dev/dri/card0 driver=mockdrm master=yes"
echo "output index=0 id=31 connector=${MOCK_CONN:-HDMI-A-1} width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes"
[ "$src" = kernel-lease ] && echo "lease route=kernel device=/dev/dri/card0 lessee=1 connector=31 connector_name=HDMI-A-1 crtc=40 primary=50 overlays=51,52 objects=5"
# With --precompose the real harness ends the reason with what it composed;
# pcn is the number of composed commits of the scenario.
pcn=0
verdict() {
	mcn=
	if [ -n "$mc" ] && [ "$mc" != 1 ] && [ "${MOCK_MC:-ok}" = ok ]; then
		case $pc in
		none) mcn="; max-compositions $mc: no frame composed" ;;
		*) mcn="; max-compositions $mc: 1 composition in $pcn frames, 2 in 0 frames" ;;
		esac
	fi
	case $pc in
	'') echo "VERDICT $1 $2 $3" ;;
	none) echo "VERDICT $1 $2 $3; precompose: no composition, the frames fit the planes$mcn" ;;
	*) echo "VERDICT $1 $2 $3; composed $pcn (layer 1 into layer 0, $((pcn * 518400)) pixels)$mcn" ;;
	esac
}
# linger: stay alive after the `step` record. With MOCK_ORDER, poll for the
# hook's line instead of sleeping a fixed time, so a slow host cannot let the
# mock end before an on-time hook; a hook that fires only after the harness
# ended still comes after `harness-done`.
linger() {
	[ -n "$MOCK_LINGER" ] || return 0
	if [ -z "$MOCK_ORDER" ]; then sleep "$MOCK_LINGER"; return 0; fi
	i=0
	while ! grep -q '^hook .* hold-start' "$MOCK_ORDER" 2>/dev/null && [ "$i" -lt $((MOCK_LINGER * 10)) ]; do
		sleep 0.1; i=$((i + 1))
	done
	echo harness-done >> "$MOCK_ORDER"
}
case $scen in
two-planes)
	mode=${MOCK_TP:-ok}
	[ "$src" = kernel-lease ] && mode=${MOCK_TP_LEASE:-$mode}
	if [ "$secs" = 600 ]; then
		[ -z "$MOCK_PIDFILE" ] || echo $$ > "$MOCK_PIDFILE"
		# Complete before the commit marker, and written atomically.
		wtrace() {
			[ -z "$tf" ] || { printf '%s\nCETRACE v=1 ev=commit seq=1 t=2 at=0 out=0 result=ok sub=1\nCETRACE v=1 ev=latched seq=2 t=3 at=0 out=0 sub=1\n' "$hdrline" > "$tf.tmp" && mv "$tf.tmp" "$tf"; }
			# --precompose: the commit was composed.
			case $pc in ok | blendrel) [ -z "$tf" ] || echo "CETRACE v=1 ev=compose seq=3 t=2 at=0 out=0 sub=1 dst=0 blended=1 pixels=518400" >> "$tf" ;; esac
		}
		case ${MOCK_HOLD:-ok} in
		termok|termfailverdict)
			# A harness that handles SIGTERM: it releases its buffers, prints
			# `resources` and a `VERDICT two-planes` and exits 0, never 143.
			# termok prints the PASS a stopped hold reports;
			# termfailverdict prints the FAIL of a stop that cut the checks
			# off, which a script judging only the exit status lets through.
			# The handler goes in BEFORE the commit record the script waits
			# for, so the signal always finds it, and the trace is written
			# before that record as elsewhere: a SIGKILL leg of the same row
			# then still leaves a trace file to parse.
			case $MOCK_HOLD in
			termok) rv='PASS 2 buffers on planes 50,51; stopped by SIGTERM or SIGINT during the hold, buffers released'
				[ -z "$pc" ] || rv="$rv; composed 1 (layer 1 into layer 0, 518400 pixels)" ;;
			*) rv='FAIL stopped by SIGTERM or SIGINT before the checks were made' ;;
			esac
			sleep 600 & spid=$!
			wtrace
			trap 'kill $spid 2>/dev/null
				[ -z "$tf" ] || { wtrace; echo "trace lines=$(grep -c "^CETRACE" "$tf") failed=0"; }
				echo "resources scenario=two-planes wall_ms=120 cpu_user_ms=0 cpu_sys_ms=10 cpu_pct=1.0 rss_kib=900 peak_rss_kib=900"
				echo "VERDICT two-planes $rv"
				exit 0' TERM
			echo "commit step=two-planes submission=1 validate_us=100 commit_us=200 latency_us=16700"
			wait $spid; wait $spid ;;
		nocommit) exec sleep 30 ;;
		*)
			# Signal handlers first: the commit line is the marker that
			# tells the script it may signal, so nothing may follow it.
			case ${MOCK_HOLD:-ok} in
			ignoreterm) trap '' TERM ;;
			termexit1) trap 'exit 1' TERM ;;
			esac
			# MOCK_KILLTRACE=short|more: the file holds one commit fewer or
			# more than the log (a SIGTERM rewrites it to match).
			wtrace
			case ${MOCK_KILLTRACE:-} in
			short) printf '%s\n' "$hdrline" > "$tf.tmp" && mv "$tf.tmp" "$tf" ;;
			more) printf '%s\nCETRACE v=1 ev=commit seq=1 t=2 at=0 out=0 result=ok sub=1\nCETRACE v=1 ev=latched seq=2 t=3 at=0 out=0 sub=1\nCETRACE v=1 ev=commit seq=3 t=4 at=0 out=0 result=ok sub=2\n' "$hdrline" > "$tf.tmp" && mv "$tf.tmp" "$tf" ;;
			esac
			echo "commit step=two-planes submission=1 validate_us=100 commit_us=200 latency_us=16700"
			# MOCK_KILLREC=N: a `trace lines=N` record in the run's log.
			[ -z "${MOCK_KILLREC:-}" ] || echo "trace lines=$MOCK_KILLREC failed=0" ;;
		esac
		case ${MOCK_HOLD:-ok} in
		ignoreterm|termexit1) while :; do sleep 0.2; done ;;
		termok|termfailverdict) : ;; # handled above, with its own handler
		*)
			# SIGTERM: rewrite a tweaked trace, report the trace like the
			# real harness (MOCK_HOLD=notracelines omits the record), exit 143.
			sleep 600 & spid=$!
			trap 'kill $spid 2>/dev/null; [ -z "$tf" ] || { wtrace; [ "${MOCK_HOLD:-}" = notracelines ] || echo "trace lines=$(grep -c "^CETRACE" "$tf") failed=0"; }; exit 143' TERM
			wait $spid; wait $spid ;;
		esac
	fi
	echo "assign step=two-planes layer=0 buffer=1 plane=50 kind=primary zpos=0"
	case $mode in
	ok) echo "commit step=two-planes submission=1 validate_us=100 commit_us=200 latency_us=16700" ;;
	nolatch) echo "commit step=two-planes submission=1 validate_us=100 commit_us=200" ;;
	exit1) echo "error scenario=two-planes message=\"not DRM master\""; verdict two-planes FAIL "not DRM master"; exit 1 ;;
	esac
	echo "hold step=two-planes seconds=$secs"
	# MOCK_REPL=dropped|busy|none, MOCK_CAPS=ok|none: the wrapper provokes.
	case $prov in
	replaced) echo "commit step=two-planes submission=2 validate_us=1 commit_us=1 latency_us=1"
		case ${MOCK_REPL:-dropped} in
		dropped) echo "provoke trigger=replaced outcome=dropped_replaced claim=harness-injected first=1 second=2 second_error=- wait_error=-" ;;
		busy) echo "provoke trigger=replaced outcome=commit_err_busy claim=harness-injected first=1 second=- second_error=Busy wait_error=-" ;;
		none) echo "provoke trigger=replaced outcome=dropped_replaced claim=harness-injected first=1 second=2 second_error=- wait_error=-" ;;
		esac ;;
	caps-changed) echo "provoke trigger=caps-changed outcome=caps_changed_seen origin=harness-injected sent=yes seen=1 relatched=yes present_error=-" ;;
	esac
	pcn=1
	verdict two-planes PASS "2 buffers on planes 50,51 (bottom,top)"
	;;
rotate)
	mode=${MOCK_ROT:-ok}
	frames=0; prev=
	for a; do [ "$prev" = --frames ] && frames=$a; prev=$a; done
	echo "step label=rotate frames=$frames buffers_per_plane=3 period_us=16666"
	linger
	pres=$frames; drop=0; rel=$((2 * (frames - 1)))
	[ "$mode" = drop ] && { drop=2; pres=$frames; rel=$((rel + 4)); }
	[ "$mode" = norelease ] && rel=0
	pcf=
	case $pc in
	'' | none) ;;
	*)
		# One plane per frame; the blended buffer is released at each
		# composed commit (presented or dropped).
		pcn=$((pres + drop)); br=$pcn
		[ "$pc" = blendrel ] && br=$((br - 1))
		rel=$((pres - 1 + drop + br))
		[ "$mode" = norelease ] && rel=0
		pcf=" composed=$pcn blend_releases=$br" ;;
	esac
	[ "$pc" = none ] && pcf=" composed=0 blend_releases=0"
	[ "$mode" = noresult ] || echo "rotate_result frames=$frames buffers_per_plane=3 presented=$pres dropped=$drop missed_vblanks=0 latch_timeouts=0 releases=$rel order_violations=0 refresh_mhz=60000$pcf"
	[ "$mode" = exit1 ] && { verdict rotate FAIL "late"; exit 1; }
	verdict rotate PASS "$frames frames"
	;;
revoke)
	mode=${MOCK_REV:-ok}
	echo "step label=revoke frames_before=60 buffers_per_plane=3"
	echo "progress frame=60 presented=60 dropped=0 releases=118 violations=0"
	echo "before_revoke frames=60 releases=118 on_screen=3,6"
	[ -z "$MOCK_HOLD" ] || echo "pre_revoke_hold ms=3000 frames=$MOCK_HOLD"
	[ "$mode" = commitafter ] && echo "commit step=revoke submission=61 validate_us=1 commit_us=1 latency_us=1"
	fa="Err(Backend(DeviceLost))"; lost=1; busy=-
	[ "$mode" = nolost ] && { fa="Ok(())"; lost=0; }
	[ "$mode" = busy ] && busy=3
	echo "lease_revoked lessee=1"
	echo "revoke_result first_attempt=$fa first_attempt_us=90 second_attempt=Err(Plan(UnknownOutput)) device_lost_events=$lost released=3,6 still_busy=$busy outputs_after=0 planes_after=0 events=DeviceLost"
	[ "$mode" = exit1 ] && { verdict revoke FAIL "x"; exit 1; }
	echo "hold step=revoke seconds=1"
	linger
	case ${MOCK_HOLD:-0} in *[!0-9]*) pcn=60 ;; *) pcn=$((60 + ${MOCK_HOLD:-0})) ;; esac
	verdict revoke PASS "60 frames, then revoked"
	;;
modeset)
	mode=${MOCK_MS:-ok}
	conn=${MOCK_CONN:-HDMI-A-1}
	case $mode in blocked|blockedexit0)
		echo "connector_modes connector=$conn current=800x480@60 count=1 modes=800x480@60"
		echo "resources scenario=modeset wall_ms=50 cpu_user_ms=0 cpu_sys_ms=0 cpu_pct=0.0 rss_kib=900 peak_rss_kib=900"
		verdict modeset BLOCKED "the connector offers only one mode (800x480@60, 1 listed)"
		[ "$mode" = blocked ] && exit 3
		exit 0
		;;
	esac
	if [ "$mode" = twomodes ]; then
		echo "connector_modes connector=$conn current=1920x1080@60 count=2 modes=1920x1080@60,1920x1080@50"
	else
		echo "connector_modes connector=$conn current=1920x1080@60 count=3 modes=1920x1080@60,1920x1080@50,1280x720@60"
	fi
	echo "mode_candidate index=1 mode=1920x1080@50 name=1920x1080 test_only=ok"
	echo "step label=modeset-before width=1920 height=1080 seconds=1"
	echo "commit step=modeset-before submission=1 validate_us=100 commit_us=30000 latency_us=30100"
	echo "commit step=modeset-before submission=2 validate_us=100 commit_us=200 latency_us=16700"
	if [ "$mode" = switchfail ]; then
		echo "modeset step=switch mode=1920x1080@50 mode_name=1920x1080 commit_us=90 result=\"Invalid argument (os error 22)\" crtc_mode=1920x1080@60"
		echo "modeset_result from=1920x1080@60 to=1920x1080@50 refused=- before_commits=2 before_latched=2 switch_us=- after_commits=0 after_latched=0 restored=-"
		verdict modeset FAIL "switch to 1920x1080@50: Invalid argument (os error 22)"
		exit 1
	fi
	echo "modeset step=switch mode=1920x1080@50 mode_name=1920x1080 commit_us=40000 result=ok crtc_mode=1920x1080@50"
	echo "replan width=1920 height=1080 refresh_mhz=50000"
	ac=2; al=2
	case $mode in
	noafter) ac=0; al=0 ;;
	nolatch)
		al=1
		echo "commit step=modeset-after submission=1 validate_us=100 commit_us=200 latency_us=20000"
		echo "commit step=modeset-after submission=2 validate_us=100 commit_us=200"
		;;
	*)
		echo "commit step=modeset-after submission=1 validate_us=100 commit_us=200 latency_us=20000"
		echo "commit step=modeset-after submission=2 validate_us=100 commit_us=200 latency_us=20000"
		;;
	esac
	echo "hold step=modeset-after seconds=$secs"
	restored=1920x1080@60
	[ "$mode" = norestore ] && restored=1920x1080@50
	echo "modeset step=restore mode=1920x1080@60 mode_name=1920x1080 commit_us=40000 result=ok crtc_mode=$restored"
	echo "modeset_result from=1920x1080@60 to=1920x1080@50 refused=- before_commits=2 before_latched=2 switch_us=40000 after_commits=$ac after_latched=$al restored=$restored"
	echo "resources scenario=modeset wall_ms=3000 cpu_user_ms=10 cpu_sys_ms=20 cpu_pct=1.0 rss_kib=1000 peak_rss_kib=1000"
	[ "$mode" = noverdict ] && exit 1
	[ "$mode" = exit1 ] && { verdict modeset FAIL "no latch after the switch to 1920x1080@50"; exit 1; }
	pcn=$((2 + ac))
	verdict modeset PASS "1920x1080@60 -> 1920x1080@50: 2 commits latched before, $al after the switch; 1920x1080@60 restored"
	;;
precompose-fill)
	# The stopped-producer row: one live frame, then F frames from filled
	# spares, then the hold.
	mode=${MOCK_FILL:-ok}
	ff=120; prev=
	for a; do [ "$prev" = --frames ] && ff=$a; prev=$a; done
	echo "step label=precompose-fill frames=$ff background=2 spares=3,4 expect=\"green\""
	echo "commit step=precompose-fill-live submission=1 destination_buffer=1 compositions=1 validate_us=1 commit_us=1 latency_us=16700"
	i=0
	while [ "$i" -lt "$ff" ]; do
		i=$((i + 1))
		[ -z "${MOCK_FILL_GAP:-}" ] || sleep "$MOCK_FILL_GAP"
		echo "fill spare=$((3 + i % 2)) background=2 pixels=2073600 fill_us=900 result=ok"
		echo "commit step=precompose-fill submission=$((i + 1)) destination_buffer=$((3 + i % 2)) compositions=1 validate_us=1 commit_us=1 latency_us=16700"
	done
	fl=$ff
	[ "$mode" = short ] && fl=$((ff - 1))
	co=$ff
	[ "$mode" = none ] && co=0
	echo "precompose-fill frames=$ff fills=$fl fill_pixels=$((fl * 2073600)) composed=$co compositions=$co planes_last=50"
	echo "hold step=precompose-fill seconds=$secs"
	[ "$mode" = exit1 ] && { verdict precompose-fill FAIL "frame 3: fill of buffer 3: x"; exit 1; }
	pcn=$((ff + 1))
	cv="; composed $co frames ($co compositions)"
	[ "$mode" != nocomposed ] || { pc=; cv=; }
	verdict precompose-fill PASS "stopped producer: $ff frames from filled spares 3,4 (background 2); fills $fl ($((fl * 2073600)) pixels)$cv"
	;;
recovery)
	# Records as the real harness prints them on vkms.
	mode=${MOCK_REC:-ok}
	lossm=master; prev=
	for a; do [ "$prev" = --loss ] && lossm=$a; prev=$a; done
	echo "hold step=recovery-before seconds=$secs"
	echo "step label=recovery-before width=1920 height=1080 seconds=$secs expect=\"blue full screen\""
	echo "commit step=recovery-before submission=1 validate_us=100 commit_us=30000 latency_us=30100"
	echo "commit step=recovery-before submission=2 validate_us=100 commit_us=200 latency_us=16700"
	echo "before_loss commits=2 latched=2 on_screen=7,8"
	echo "loss method=$lossm crtc=40 result=ok crtc_active=false"
	[ "$mode" = late ] && echo "commit step=recovery-before submission=3 validate_us=1 commit_us=1 latency_us=1"
	# Real post-loss output: the frames last shown stay scanning (still_busy
	# and last_shown) but none is held beyond them (not_released=-).
	first="error:validate:Backend(Platform(13))"; rep=true; busy=7,8; nr=-; rl=2; act=true
	case $mode in
	stall) first=silent; rep=false ;;
	fail|passbusy) nr=7,8 ;;
	norelatch) rl=0 ;;
	crtcoff) act=false ;;
	esac
	echo "loss_attempt step=after-loss report=$first after_ms=0 backend_failures=NotMaster{operation:Check,errno:13} device_lost=false pending_latch=false events=-"
	echo "master_back other_closed=true result=ok"
	echo "buffers_after_loss states=7:Scanning,8:Scanning,9:Ready busy=$busy"
	echo "hold step=recovery-after seconds=$secs"
	if [ "$rl" -gt 0 ]; then
		echo "commit step=recovery-after submission=1 validate_us=100 commit_us=17000 latency_us=17100"
		echo "commit step=recovery-after submission=2 validate_us=100 commit_us=200 latency_us=16700"
	fi
	echo "recovery_result loss=$lossm made=ok first=$first first_ms=0 reported=$rep second=error:commit:Backend(Rejected) still_busy=$busy last_shown=7,8 not_released=$nr master_back=ok relatched=$rl crtc_active_end=$act"
	echo "resources scenario=recovery wall_ms=2211 cpu_user_ms=0 cpu_sys_ms=140 cpu_pct=6.3 rss_kib=1060 peak_rss_kib=1080"
	case $mode in
	noverdict) exit 1 ;;
	fail) verdict recovery FAIL "buffers 7,8 still submitted or scanning after the loss was reported: the engine did not release them"; exit 1 ;;
	stall) verdict recovery FAIL "no error, DeviceLost or LatchTimeout within 2000 ms of the loss: the engine stalled silently"; exit 1 ;;
	esac
	pcn=$((2 + rl))
	verdict recovery PASS "$lossm loss reported as $first after 0 ms; no buffer held; a new run latched $rl commits"
	;;
esac
exit 0
}
# Every run is logged with its arguments for the --provoke cases.
[ -z "$MOCK_ARGLOG" ] || echo "$*" >> "$MOCK_ARGLOG"
if [ -z "$tf" ] || [ "$secs" = 600 ]; then body "$@"; exit $?; fi
# A --trace run: print what the scenario prints, then write the trace the
# real engine would have produced for those records.
( body "$@" ) > "$tf.mock"
rc=$?
cat "$tf.mock"
tm=${MOCK_TRACE:-ok}
if [ "$tm" != nofile ]; then
	{
		echo "$hdrline"
		pct=
		case $pc in ok | blendrel) pct=1 ;; esac
		awk -v prov="$prov" -v pc="$pct" '
		function ev(s) { n++; print "CETRACE v=1 ev=" s }
		function co() { if (pc) ev("compose seq=" n " t=1 at=0 out=0 sub=1 dst=0 blended=1 pixels=518400") }
		function kv(s, k,   i, v) { for (i = 2; i <= NF; i++) if (index($i, k "=") == 1) v = substr($i, length(k) + 2); return v }
		$1 == "commit" { co(); ev("commit seq=" n " t=1 at=0 out=0 result=ok sub=" kv($0, "submission"))
			if ($0 ~ /latency_us=/) ev("latched seq=" n " t=1 at=0 out=0 sub=" kv($0, "submission")) }
		$1 == "fill" && ENVIRON["MOCK_FILLTR"] != "none" { if (ENVIRON["MOCK_FILLTR"] == "short" && ++nf == 1) next; ev("fill seq=" n " t=1 at=0 spare=1 result=ok") }
		$1 == "rotate_result" { p = kv($0, "presented") + 0; dr = kv($0, "dropped") + 0; rel = kv($0, "releases") + 0
			for (i = 0; i < p; i++) { co(); ev("commit seq=" n " t=1 at=0 out=0 result=ok sub=1"); ev("latched seq=" n " t=1 at=0 out=0 sub=1") }
			for (i = 0; i < dr; i++) { co(); ev("dropped seq=" n " t=1 at=0 out=0 sub=1 reason=replaced") }
			for (i = 0; i < rel; i++) ev("released seq=" n " t=1 at=0 buf=1 sub=1") }
		$1 == "before_revoke" { f = kv($0, "frames") + 0
			for (i = 0; i < f; i++) { co(); ev("commit seq=" n " t=1 at=0 out=0 result=ok sub=1"); ev("latched seq=" n " t=1 at=0 out=0 sub=1") } }
		$1 == "pre_revoke_hold" { f = kv($0, "frames") + ENVIRON["MOCK_HOLD_SKEW"]
			for (i = 0; i < f; i++) { co(); ev("commit seq=" n " t=1 at=0 out=0 result=ok sub=1"); ev("latched seq=" n " t=1 at=0 out=0 sub=1") } }
		$1 == "before_revoke" && prov == "pending-loss" && ENVIRON["MOCK_PROV"] != "none" { ev("dropped seq=" n " t=1 at=0 out=0 sub=1 reason=device_lost") }
		$1 == "before_loss" && prov == "latch-timeout" && ENVIRON["MOCK_PROV"] != "none" { ev("latch_timeout seq=" n " t=1 at=0 out=0 sub=1") }
		$1 == "provoke" && kv($0, "trigger") == "replaced" && ENVIRON["MOCK_REPL"] != "none" {
			if (kv($0, "outcome") == "commit_err_busy") ev("commit seq=" n " t=1 at=0 out=0 result=backend.busy")
			else ev("dropped seq=" n " t=1 at=0 out=0 sub=1 reason=replaced") }
		$1 == "provoke" && kv($0, "trigger") == "caps-changed" && ENVIRON["MOCK_CAPS"] != "none" { ev("caps_changed seq=" n " t=1 at=0") }
		$1 == "revoke_result" && kv($0, "device_lost_events") == 1 { ev("device_lost seq=" n " t=1 at=0") }
		' "$tf.mock"
		case $tm in
		mismatch) echo "CETRACE v=1 ev=latched seq=99 t=1 at=0 out=0 sub=1" ;;
		malformed) echo "CETRACE v=1 ev=latched seq=99 t=abc at=0 out=0 sub=1" ;;
		esac
	} > "$tf.tmp" && mv "$tf.tmp" "$tf"
	[ "$tm" = norecord ] || echo "trace lines=$(grep -c '^CETRACE' "$tf") failed=0"
fi
exit $rc
EOF
chmod +x "$T/harness"

fails=0
n=0
ok() { n=$((n + 1)); }
bad() { fails=$((fails + 1)); echo "FAIL: $*" >&2; }

# t NAME ROW WANT_FIRST_LINE WANT_EXIT [script options...]  (MOCK_* from env)
t() {
	name=$1 row=$2 want=$3 wantrc=$4
	shift 4
	rm -rf "$T/out"
	# shellcheck disable=SC2086
	env $E sh "$script" --out "$T/out" --rows "$row" --seconds 0 --stop-wait "${SW:-30}" "$@" "$T/harness" > "$T/stdout" 2>&1
	rc=$?
	E=
	got=$(sed -n 1p "$T/out/$row/result.txt" 2>/dev/null)
	if [ "$got" = "$want" ] && [ "$rc" -eq "$wantrc" ]; then ok; else
		bad "$name: got '$got' rc=$rc, want '$want' rc=$wantrc"
		cat "$T/stdout" >&2
	fi
}
# has ROW TEXT: result.txt of the last run contains TEXT.
has() {
	if grep -q -- "$2" "$T/out/$1/result.txt" 2>/dev/null; then ok; else
		bad "result.txt of $1 lacks '$2'"; cat "$T/out/$1/result.txt" >&2
	fi
}

# ---- A1
t "A1 pass" A1 "SCENARIO startup PASS" 0
has A1 "commits=1 latched=1"
# A1 (bug 9): the kernel-lease run's `lease` record is evidence of the row,
# not only a check: result.txt carries the line the harness printed.
has A1 "kernel-lease: lease route=kernel device=/dev/dri/card0 lessee=1"
E="MOCK_TP=nolatch"; t "A1 no latch" A1 "SCENARIO startup FAIL" 1
E="MOCK_TP_LEASE=nolatch"; t "A1 lease no latch" A1 "SCENARIO startup FAIL" 1
has A1 "latched=0 differs from commits=1"
E="MOCK_TP=exit1"; t "A1 nonzero exit" A1 "SCENARIO startup FAIL" 1
has A1 "exit status 1"
E="MOCK_TP=nocommit"; t "A1 no commit" A1 "SCENARIO startup FAIL" 1

# ---- A2
t "A2 pass" A2 "SCENARIO steady-state PASS" 0 --hold 2 --fps 30
has A2 "hold=2s fps=30 (assumed) frames=60"
has A2 "presented=60 dropped=0 releases=118"
t "A2 default stated" A2 "SCENARIO steady-state PASS" 0 --frames 12
E="MOCK_ROT=drop"; t "A2 drops not allowed" A2 "SCENARIO steady-state FAIL" 1 --frames 12
E="MOCK_ROT=drop"; t "A2 drops allowed" A2 "SCENARIO steady-state PASS" 0 --frames 12 --allow-drops 2
E="MOCK_ROT=norelease"; t "A2 no releases" A2 "SCENARIO steady-state FAIL" 1 --frames 12
E="MOCK_ROT=noresult"; t "A2 no result" A2 "SCENARIO steady-state FAIL" 1 --frames 12
E="MOCK_ROT=exit1"; t "A2 nonzero" A2 "SCENARIO steady-state FAIL" 1 --frames 12

# ---- A3
t "A3 pass" A3 "SCENARIO stop-restart PASS" 0
has A3 "TERM: exit=143"
# A SIGTERM-stopped run without the harness's `trace lines=` record fails.
E="MOCK_HOLD=notracelines"; t "trace A3 TERM without trace lines" A3 "SCENARIO stop-restart FAIL" 1 --trace
has A3 "trace: no \`trace lines=\` record in the log of the SIGTERM-stopped run"
# KILL: the trace must hold at least the log's commits.
E="MOCK_KILLTRACE=short"; t "trace A3 KILL shortfall" A3 "SCENARIO stop-restart FAIL" 1 --trace
has A3 "trace: commit=0 below the log's 1 commit records after the SIGKILL"
E="MOCK_KILLTRACE=more"; t "trace A3 KILL more commits than log" A3 "SCENARIO stop-restart PASS" 0 --trace
has A3 "KILL: exit=137"
# A present `trace lines=` record: at most the parsed count (3 lines here).
E="MOCK_KILLREC=3"; t "trace A3 KILL record equal" A3 "SCENARIO stop-restart PASS" 0 --trace
E="MOCK_KILLREC=2"; t "trace A3 KILL record below parsed" A3 "SCENARIO stop-restart PASS" 0 --trace
E="MOCK_KILLREC=9"; t "trace A3 KILL record above parsed" A3 "SCENARIO stop-restart FAIL" 1 --trace
has A3 "trace: lines=3 below the log's trace lines=9 after the SIGKILL"
E="MOCK_HOLD=nocommit"; t "A3 no commit before signal" A3 "SCENARIO stop-restart FAIL" 1 --stop-wait 3
has A3 "TERM: no commit before the signal (polled 3s)"
E="MOCK_HOLD=nocommit BOARD_SCENARIOS_START_WAIT=1"; t "A3 start wait from the environment" A3 "SCENARIO stop-restart FAIL" 1
has A3 "TERM: no commit before the signal (polled 1s)"
# A short exit wait, but a generous wait for the first commit: the row must
# fail on the ignored TERM, not on a commit a loaded host printed late.
E="MOCK_HOLD=ignoreterm BOARD_SCENARIOS_START_WAIT=${SW:-30}"; t "A3 term ignored" A3 "SCENARIO stop-restart FAIL" 1 --stop-wait 3
has A3 "TERM: still running after 3s"
E="MOCK_HOLD=termexit1"; t "A3 term exit 1" A3 "SCENARIO stop-restart FAIL" 1
has A3 "unexpected exit status 1"
# A3 (bug 8): the exit status is not the whole story of a stopped run. A
# harness that handles SIGTERM exits 0 and prints a VERDICT, and that VERDICT
# is judged like every other row's: a FAIL there fails the row.
E="MOCK_HOLD=termfailverdict"; t "A3 TERM failing verdict" A3 "SCENARIO stop-restart FAIL" 1
has A3 "two-planes: VERDICT two-planes FAIL stopped by SIGTERM or SIGINT before the checks were made"
# the same run reporting the PASS a stopped hold reports stays a PASS; the
# `stopped by SIGTERM` tail is what tells it from the restart's own PASS line
E="MOCK_HOLD=termok"; t "A3 TERM passing verdict" A3 "SCENARIO stop-restart PASS" 0
has A3 "VERDICT two-planes PASS 2 buffers on planes 50,51; stopped by SIGTERM or SIGINT during the hold"
# An exit of 143 with no VERDICT at all is accepted: it comes from a harness
# with no SIGTERM handler, whose kernel-default disposition left it nothing to
# print. The row says so instead of failing.
t "A3 TERM exit 143 without a verdict" A3 "SCENARIO stop-restart PASS" 0
has A3 "TERM: no VERDICT line, exit 143: the harness has no SIGTERM handler"
E="MOCK_TP=nolatch"; t "A3 restart without latch" A3 "SCENARIO stop-restart FAIL" 1

# ---- A4
t "A4 pass" A4 "SCENARIO lease-loss PASS" 0
has A4 "device_lost_events=1"
E="MOCK_REV=commitafter"; t "A4 commit after revoke" A4 "SCENARIO lease-loss FAIL" 1
has A4 "commit records after the revocation"
E="MOCK_REV=nolost"; t "A4 no DeviceLost" A4 "SCENARIO lease-loss FAIL" 1
E="MOCK_REV=busy"; t "A4 buffer busy" A4 "SCENARIO lease-loss FAIL" 1
E="MOCK_REV=exit1"; t "A4 nonzero exit" A4 "SCENARIO lease-loss FAIL" 1

# ---- A5: the harness's modeset scenario
t "A5 pass" A5 "SCENARIO modeset PASS" 0
has A5 "VERDICT modeset PASS"
has A5 "from=1920x1080@60 to=1920x1080@50 restored=1920x1080@60"
has A5 "after the switch: commits=2 latched=2"
has A5 "connector=HDMI-A-1 current=1920x1080@60 modes listed=3"
grep -q -- '--source master --seconds 0 modeset' "$T/out/A5/modeset.log" && ok ||
	bad "A5 does not run modeset --source master with the given --seconds"
E="MOCK_MS=blocked"; t "A5 one mode" A5 "SCENARIO modeset BLOCKED" 3
has A5 "BLOCKED: the connector offers only one mode (800x480@60, 1 listed)"
E="MOCK_MS=blockedexit0"; t "A5 BLOCKED with exit 0" A5 "SCENARIO modeset FAIL" 1
has A5 "BLOCKED with exit status 0, expected 3"
E="MOCK_MS=switchfail"; t "A5 switch refused" A5 "SCENARIO modeset FAIL" 1
has A5 "Invalid argument"
E="MOCK_MS=exit1"; t "A5 harness FAIL" A5 "SCENARIO modeset FAIL" 1
has A5 "modeset: VERDICT modeset FAIL no latch after the switch"
E="MOCK_MS=noverdict"; t "A5 no VERDICT" A5 "SCENARIO modeset FAIL" 1
has A5 "modeset: no VERDICT line"
# The script's own checks hold even when the harness says PASS.
E="MOCK_MS=noafter"; t "A5 no commit after the switch" A5 "SCENARIO modeset FAIL" 1
has A5 "no latch after the switch"
E="MOCK_MS=nolatch"; t "A5 unlatched commit after the switch" A5 "SCENARIO modeset FAIL" 1
has A5 "latched=1 differs from commits=2"
E="MOCK_MS=norestore"; t "A5 mode not restored" A5 "SCENARIO modeset FAIL" 1
has A5 "original mode 1920x1080@60 not restored (restored=1920x1080@50)"
# The connector name is the harness's, whatever its spelling.
E="MOCK_CONN=HDMIA-1"; t "A5 harness connector name" A5 "SCENARIO modeset PASS" 0
has A5 "connector=HDMIA-1 current=1920x1080@60"
# --device and --connector reach the modeset run.
t "A5 passes device and connector" A5 "SCENARIO modeset PASS" 0 --device /dev/dri/card1 --connector DP-2
grep -q -- '--device /dev/dri/card1 --connector DP-2 --source master' "$T/out/A5/modeset.log" && ok ||
	bad "A5 lacks --device and --connector"

# ---- A6: the harness's recovery scenario
t "A6 pass" A6 "SCENARIO display-recovery PASS" 0
has A6 "VERDICT recovery PASS"
has A6 "loss=master made=ok crtc_active_after_loss=false"
has A6 "first=error:validate:Backend(Platform(13)) first_ms=0"
has A6 "reported=true still_busy=7,8 last_shown=7,8 not_released=- relatched=2 crtc_active_end=true"
has A6 "recovery-before: commits=2 latched=2"
has A6 "recovery-after: commits=2 latched=2"
grep -q -- '--source master --seconds 0 recovery' "$T/out/A6/recovery.log" && ok ||
	bad "A6 does not run recovery --source master with the given --seconds"
E="MOCK_REC=fail"; t "A6 harness FAIL" A6 "SCENARIO display-recovery FAIL" 1
has A6 "recovery: exit status 1"
has A6 "recovery: VERDICT recovery FAIL buffers 7,8 still submitted or scanning"
has A6 "buffers still held after the loss: 7,8"
E="MOCK_REC=noverdict"; t "A6 no VERDICT" A6 "SCENARIO display-recovery FAIL" 1
has A6 "recovery: no VERDICT line"
E="MOCK_REC=stall"; t "A6 silent stall" A6 "SCENARIO display-recovery FAIL" 1
has A6 "the engine did not report the loss (first=silent)"
# The script's own checks hold even when the harness says PASS.
E="MOCK_REC=passbusy"; t "A6 PASS with buffers held" A6 "SCENARIO display-recovery FAIL" 1
has A6 "buffers still held after the loss: 7,8"
E="MOCK_REC=norelatch"; t "A6 no latch after the recovery" A6 "SCENARIO display-recovery FAIL" 1
has A6 "the new run latched no commit"
has A6 "recovery-after: latched=0 of commits=0"
E="MOCK_REC=late"; t "A6 commit after the loss" A6 "SCENARIO display-recovery FAIL" 1
has A6 "1 commits of the first run after the loss"
E="MOCK_REC=crtcoff"; t "A6 CRTC left off" A6 "SCENARIO display-recovery FAIL" 1
has A6 "CRTC not on at the end (crtc_active_end=false)"
# --loss, --device and --connector reach the recovery run.
t "A6 loss disable" A6 "SCENARIO display-recovery PASS" 0 --loss disable --device /dev/dri/card1 --connector DP-2
grep -q -- '--device /dev/dri/card1 --connector DP-2 --source master --seconds 0 --loss disable recovery' \
	"$T/out/A6/recovery.log" && ok || bad "A6 lacks --device, --connector or --loss"
has A6 "loss=disable made=ok"
sh "$script" --loss unplug --rows A6 "$T/harness" > /dev/null 2>&1; [ $? -eq 2 ] && ok || bad "bad loss exit"

# ---- --trace: trace files, trace-check, count comparison
for row in A1 A2 A3 A4 A5 A6; do
	case $row in
	A1) nm=startup ;; A2) nm=steady-state ;; A3) nm=stop-restart ;;
	A4) nm=lease-loss ;; A5) nm=modeset ;; A6) nm=display-recovery ;;
	esac
	t "trace $row pass" "$row" "SCENARIO $nm PASS" 0 --trace --frames 12
	has "$row" "trace: commit="
	[ "$row" != A2 ] || has A2 "trace: commit=12 latched=12 released=22 dropped=0"
	[ "$row" != A4 ] || has A4 "device_lost=1"
	case $row in
	A1) tfiles="A1/master.trace A1/kernel-lease.trace" ;;
	A2) tfiles=A2/rotate.trace ;;
	A3) tfiles="A3/TERM.trace A3/KILL.trace A3/restart-after-TERM.trace" ;;
	A4) tfiles=A4/revoke.trace ;;
	A5) tfiles=A5/modeset.trace ;;
	A6) tfiles=A6/recovery.trace ;;
	esac
	for f in $tfiles; do
		[ -s "$T/out/$f" ] && grep -q '^CETRACE v=1 ev=hdr ' "$T/out/$f" && ok || bad "no trace file $f"
	done
	for f in "$T"/out/$row/*.log; do
		case $f in */KILL.log | */TERM.log) continue ;; esac
		grep -q -- "--trace ${f%.log}.trace" "$f" 2>/dev/null && ok ||
			bad "the run of ${f##*/} lacks --trace FILE"
	done
done
# Without --trace nothing is passed and no trace line is judged.
t "no trace without the option" A1 "SCENARIO startup PASS" 0
grep -q -- '--trace' "$T/out/A1/master.log" && bad "--trace passed without the option" || ok
# A count that differs from the harness's own record fails the row.
for row in A1 A2 A4 A5 A6; do
	case $row in
	A1) nm=startup ;; A2) nm=steady-state ;; A4) nm=lease-loss ;; A5) nm=modeset ;;
	A6) nm=display-recovery ;;
	esac
	E="MOCK_TRACE=mismatch"; t "trace $row count mismatch" "$row" "SCENARIO $nm FAIL" 1 --trace --frames 12
	[ "$row" != A1 ] || has A1 "trace: latched=2 but the harness's records say 1"
done
E="MOCK_TRACE=mismatch"; t "trace A2 mismatch text" A2 "SCENARIO steady-state FAIL" 1 --trace --frames 12
has A2 "trace: latched=13 but the harness's records say 12"
# A malformed trace line fails the row, with trace-check's reason.
E="MOCK_TRACE=malformed"; t "trace malformed" A5 "SCENARIO modeset FAIL" 1 --trace
has A5 "trace: trace-check exit 1: line 3: malformed trace line"
# No trace file, or no `trace` record in the log, fails; a mismatch on a
# TERM-stopped run only needs the file.
E="MOCK_TRACE=nofile"; t "trace file missing" A6 "SCENARIO display-recovery FAIL" 1 --trace
has A6 "trace: no trace file written"
E="MOCK_TRACE=norecord"; t "trace record missing" A4 "SCENARIO lease-loss FAIL" 1 --trace
has A4 "trace: no trace record in the log"
# A trace run keeps the other checks: a count match does not hide a failed row.
E="MOCK_REV=nolost"; t "trace with a failed row" A4 "SCENARIO lease-loss FAIL" 1 --trace
# The A3 hold writes its file at once; a SIGKILL run is only parsed.
t "trace A3 KILL parsed" A3 "SCENARIO stop-restart PASS" 0 --trace
has A3 "TERM: exit=143"

# ---- BLOCKED rows are trace-checked too; the row stays BLOCKED
E="MOCK_MS=blocked"; t "trace blocked good" A5 "SCENARIO modeset BLOCKED" 3 --trace
has A5 "BLOCKED: the connector offers only one mode"
has A5 "trace: commit=0 latched=0"
grep -q 'trace failure' "$T/out/A5/result.txt" && bad "good BLOCKED trace reported as failure" || ok
E="MOCK_MS=blocked MOCK_TRACE=nofile"; t "trace blocked none" A5 "SCENARIO modeset BLOCKED" 3 --trace
has A5 "trace: none (blocked)"
grep -q 'trace failure\|^failed:' "$T/out/A5/result.txt" && bad "no-trace BLOCKED row failed" || ok
E="MOCK_MS=blocked MOCK_TRACE=mismatch"; t "trace blocked mismatch" A5 "SCENARIO modeset BLOCKED" 3 --trace
has A5 "trace failure: trace: latched=1 but the harness's records say 0"
has A5 "BLOCKED: the connector offers only one mode"
grep -q 'A5 modeset trace failure: trace: latched=1' "$T/stdout" && ok || bad "blocked trace failure not in the summary"
E="MOCK_MS=blocked MOCK_TRACE=malformed"; t "trace blocked malformed" A5 "SCENARIO modeset BLOCKED" 3 --trace
has A5 "trace failure: trace: trace-check exit 1"
# A row that would PASS fails on a mismatched count.
E="MOCK_TRACE=mismatch"; t "trace mismatch turns PASS into FAIL" A1 "SCENARIO startup FAIL" 1 --trace
has A1 "failed: trace: latched="
E=; t "same row without mismatch passes" A1 "SCENARIO startup PASS" 0 --trace

# ---- picture hooks: ROW PHASE LABEL per call; A3 has post-stop and restart
# phases.
printf '#!/bin/sh\necho "$1 $2 ${3:--}" >> "%s/hook3.log"\n' "$T" > "$T/hook3"
chmod +x "$T/hook3"
hookrun() { # ROW NAME
	rm -f "$T/hook3.log"
	t "hooks $1" "$1" "SCENARIO $2 PASS" 0 --hook "$T/hook3"
}
hookrun A1 startup
[ "$(cat "$T/hook3.log")" = "A1 hold-start master
A1 hold-end master
A1 hold-start kernel-lease
A1 hold-end kernel-lease" ] && ok || { bad "A1 hook calls"; cat "$T/hook3.log" >&2; }
hookrun A3 stop-restart
[ "$(cat "$T/hook3.log")" = "A3 hold-start TERM
A3 hold-end TERM
A3 post-stop-start TERM
A3 post-stop-end TERM
A3 restart-start TERM
A3 restart-end TERM
A3 hold-start KILL
A3 hold-end KILL
A3 post-stop-start KILL
A3 post-stop-end KILL
A3 restart-start KILL
A3 restart-end KILL" ] && ok || { bad "A3 hook calls"; cat "$T/hook3.log" >&2; }
hookrun A4 lease-loss
[ "$(cat "$T/hook3.log")" = "A4 before-revoke -
A4 hold-start -
A4 hold-end -" ] && ok || { bad "A4 hook calls"; cat "$T/hook3.log" >&2; }
hookrun A5 modeset
[ "$(cat "$T/hook3.log")" = "A5 hold-start -
A5 hold-end -" ] && ok || { bad "A5 hook calls"; cat "$T/hook3.log" >&2; }
# A2 and A4 print no `commit` record: the hook must fire on their `step`
# record, while the harness still runs, not after --stop-wait.
printf '#!/bin/sh\necho "hook $1 $2" >> "%s/order.log"\n' "$T" > "$T/hookord"
chmod +x "$T/hookord"
for r in "A2 steady-state" "A4 lease-loss"; do
	set -- $r
	rm -f "$T/order.log"
	E="MOCK_LINGER=${SW:-30} MOCK_ORDER=$T/order.log"
	t "hook order $1" "$1" "SCENARIO $2 PASS" 0 --hook "$T/hookord"
	grep -v 'before-revoke' "$T/order.log" > "$T/order2.log"
	[ "$(sed -n 1p "$T/order2.log")" = "hook $1 hold-start" ] && [ "$(sed -n 2p "$T/order2.log")" = "harness-done" ] \
		&& ok || { bad "$1 hold-start hook fired after the harness ended"; cat "$T/order.log" >&2; }
done
# A4: the before-revoke hook fires before hold-start, and only on A4.
rm -f "$T/order.log"
E="MOCK_LINGER=${SW:-30} MOCK_ORDER=$T/order.log"
t "A4 before-revoke order" A4 "SCENARIO lease-loss PASS" 0 --hook "$T/hookord"
[ "$(sed -n 1p "$T/order.log")" = "hook A4 before-revoke" ] && [ "$(sed -n 2p "$T/order.log")" = "hook A4 hold-start" ] \
	&& ok || { bad "A4 before-revoke not first"; cat "$T/order.log" >&2; }
rm -f "$T/order.log"
E="MOCK_LINGER=${SW:-30} MOCK_ORDER=$T/order.log"
t "A2 has no before-revoke" A2 "SCENARIO steady-state PASS" 0 --hook "$T/hookord"
grep -q before-revoke "$T/order.log" && bad "A2 got before-revoke" || ok
# --modeset-compare: only row A5's hook calls get PICTURE_MODESET_COMPARE.
printf '#!/bin/sh\necho "$1 $2 [${PICTURE_MODESET_COMPARE:-}]" >> "%s/mc.log"\n' "$T" > "$T/hookmc"
chmod +x "$T/hookmc"
for pair in A1:startup A2:steady-state A3:stop-restart A4:lease-loss A5:modeset A6:display-recovery; do
	row=${pair%%:*}; nm=${pair#*:}
	rm -f "$T/mc.log"
	t "modeset-compare $row" "$row" "SCENARIO $nm PASS" 0 --hook "$T/hookmc" --modeset-compare drawing
	if [ "$row" = A5 ]; then
		[ -s "$T/mc.log" ] && ! grep -qv '^A5 .* \[drawing\]$' "$T/mc.log" && ok ||
			{ bad "A5 hook lacks PICTURE_MODESET_COMPARE=drawing"; cat "$T/mc.log" >&2; }
	else
		[ -s "$T/mc.log" ] && ! grep -v ' \[\]$' "$T/mc.log" | grep -q . && ok ||
			{ bad "$row hook got PICTURE_MODESET_COMPARE"; cat "$T/mc.log" >&2; }
	fi
done
rm -f "$T/mc.log"
t "modeset-compare unset" A5 "SCENARIO modeset PASS" 0 --hook "$T/hookmc"
grep -q '^A5 .* \[\]$' "$T/mc.log" && ! grep -v ' \[\]$' "$T/mc.log" | grep -q . && ok || bad "A5 hook got the variable without the option"
rm -f "$T/mc.log"
t "modeset-compare changed" A5 "SCENARIO modeset PASS" 0 --hook "$T/hookmc" --modeset-compare changed
grep -q '^A5 hold-start \[changed\]$' "$T/mc.log" && ok || bad "A5 changed not passed"
sh "$script" --out "$T/out" --rows A5 --modeset-compare bogus "$T/harness" >/dev/null 2>&1; [ $? -eq 2 ] && ok || bad "bad --modeset-compare accepted"

rm -f "$T/hook3.log"
hookrun A6 display-recovery
[ "$(cat "$T/hook3.log")" = "A6 hold-start -
A6 hold-end -
A6 hold-start -
A6 hold-end -" ] && ok || { bad "A6 hook calls"; cat "$T/hook3.log" >&2; }
rm -f "$T/hook3.log"
E="MOCK_REC=noverdict"; t "hooks A6 no VERDICT" A6 "SCENARIO display-recovery FAIL" 1 --hook "$T/hook3"
[ "$(wc -l < "$T/hook3.log")" -eq 4 ] && ok || { bad "A6 hook calls without VERDICT"; cat "$T/hook3.log" >&2; }
# Each A6 hold-start comes once its hold is under way: the first after a
# commit before the loss, the second after a commit of the new run.
printf '#!/bin/sh\n[ "$2" = hold-start ] && grep -c "^commit .*step=recovery-after" "%s/out/$1/recovery.log" >> "%s/hook6.log"\nexit 0\n' "$T" "$T" > "$T/hook6"
chmod +x "$T/hook6"; rm -f "$T/hook6.log"
t "A6 hold-start order" A6 "SCENARIO display-recovery PASS" 0 --hook "$T/hook6"
[ "$(sed -n 2p "$T/hook6.log")" -ge 1 ] 2>/dev/null && ok || bad "A6 second hold-start before the new run's commit"
rm -f "$T/hook3.log"
E="MOCK_MS=blocked"; t "hooks A5 blocked" A5 "SCENARIO modeset BLOCKED" 3 --hook "$T/hook3"
[ "$(cat "$T/hook3.log")" = "A5 hold-start -
A5 hold-end -" ] && ok || { bad "A5 blocked hook calls"; cat "$T/hook3.log" >&2; }
# A hook failure is only noted.
printf '#!/bin/sh\nexit 1\n' > "$T/hookfail"; chmod +x "$T/hookfail"
t "failing hook" A1 "SCENARIO startup PASS" 0 --hook "$T/hookfail"
has A1 "hook A1 hold-start master failed"
# A4 before-revoke: a failing hook is handled like one at hold-end (noted in
# result.txt as `hook ROW PHASE LABEL failed`, row verdict unchanged); a hook
# that exits 0 leaves no note.
printf '#!/bin/sh\n[ "$2" = before-revoke ] && exit 1\nexit 0\n' > "$T/hookbr1"; chmod +x "$T/hookbr1"
t "A4 before-revoke hook exit 1" A4 "SCENARIO lease-loss PASS" 0 --hook "$T/hookbr1"
has A4 "hook A4 before-revoke  failed"
! grep -q "hook A4 hold-start" "$T/out/A4/result.txt" && ! grep -q "hook A4 hold-end" "$T/out/A4/result.txt" && ok || bad "A4 other phases noted as failed"
printf '#!/bin/sh\n[ "$2" = hold-end ] && exit 1\nexit 0\n' > "$T/hookhe1"; chmod +x "$T/hookhe1"
t "A4 hold-end hook exit 1" A4 "SCENARIO lease-loss PASS" 0 --hook "$T/hookhe1"
has A4 "hook A4 hold-end  failed"
printf '#!/bin/sh\nexit 0\n' > "$T/hookbr0"; chmod +x "$T/hookbr0"
t "A4 before-revoke hook exit 0" A4 "SCENARIO lease-loss PASS" 0 --hook "$T/hookbr0"
! grep -q "hook A4 .* failed" "$T/out/A4/result.txt" && ok || bad "A4 hook exit 0 noted as failed"
# hold-start runs while the run is under way: its log already has a commit.
printf '#!/bin/sh\n[ "$2" = hold-start ] && grep -c "^commit" "%s/out/$1/modeset.log" >> "%s/hook4.log"\nexit 0\n' "$T" "$T" > "$T/hook4"
chmod +x "$T/hook4"; rm -f "$T/hook4.log"
t "hold-start after first commit" A5 "SCENARIO modeset PASS" 0 --hook "$T/hook4"
[ "$(sed -n 1p "$T/hook4.log")" -ge 1 ] 2>/dev/null && ok || bad "hold-start before the first commit"
# --seconds reaches the A5 modeset run, and the A3 post-stop hold lasts that long.
t "A5 modeset uses --seconds" A5 "SCENARIO modeset PASS" 0 --seconds 2
grep -q -- '--seconds 2 modeset' "$T/out/A5/modeset.log" && ok || bad "A5 modeset lacks --seconds 2"
printf '#!/bin/sh\ndate +%%s >> "%s/hook5.log"\n' "$T" > "$T/hook5"; chmod +x "$T/hook5"
rm -f "$T/hook5.log"
t "A3 holds last --seconds" A3 "SCENARIO stop-restart PASS" 0 --seconds 1 --hook "$T/hook5"
# calls: hold-start, hold-end, post-stop-start, post-stop-end, ...
a=$(sed -n 3p "$T/hook5.log"); b=$(sed -n 4p "$T/hook5.log")
[ $((b - a)) -ge 1 ] && ok || bad "post-stop hold shorter than --seconds ($a..$b)"

# A3 pause (bug 2): at post-stop-start the restart has not begun yet.
printf '#!/bin/sh\n[ "$2" = post-stop-start ] && { [ -e "%s/out/A3/restart-after-$3.log" ] && echo "$3 restarted" || echo "$3 not-restarted"; } >> "%s/hook7.log"\nexit 0\n' "$T" "$T" > "$T/hook7"
chmod +x "$T/hook7"; rm -f "$T/hook7.log"
t "A3 pause before restart" A3 "SCENARIO stop-restart PASS" 0 --seconds 1 --hook "$T/hook7"
[ "$(cat "$T/hook7.log")" = "TERM not-restarted
KILL not-restarted" ] && ok || { bad "A3 post-stop hook ran after the restart began"; cat "$T/hook7.log" >&2; }
# A3 order, by marker and not by timing: the mock writes its pid; at hold-start
# the harness is alive, at post-stop-start it is gone. A post-stop hook moved
# before the stop shows "alive" and fails this case.
cat > "$T/hook9" <<EOF
#!/bin/sh
if kill -0 "\$(cat "$T/pid")" 2>/dev/null; then s=alive; else s=gone; fi
echo "\$2 \$3 \$s" >> "$T/hook9.log"
exit 0
EOF
chmod +x "$T/hook9"; rm -f "$T/hook9.log" "$T/pid"
E="MOCK_PIDFILE=$T/pid"; t "A3 hook order" A3 "SCENARIO stop-restart PASS" 0 --seconds 1 --hook "$T/hook9"
[ "$(grep -E '^(hold-start|post-stop-start) ' "$T/hook9.log")" = "hold-start TERM alive
post-stop-start TERM gone
hold-start KILL alive
post-stop-start KILL gone" ] && ok || { bad "A3 hook order: post-stop hook must run after the stop"; cat "$T/hook9.log" >&2; }
# --pause sets the post-stop hold independently of --seconds.
rm -f "$T/hook8.log"
printf '#!/bin/sh\necho "$2 $(date +%%s)" >> "%s/hook8.log"\n' "$T" > "$T/hook8"
chmod +x "$T/hook8"
t "A3 --pause" A3 "SCENARIO stop-restart PASS" 0 --seconds 0 --pause 2 --hook "$T/hook8"
a=$(grep -m1 '^post-stop-start' "$T/hook8.log" | cut -d' ' -f2); b=$(grep -m1 '^post-stop-end' "$T/hook8.log" | cut -d' ' -f2)
[ $((b - a)) -ge 1 ] && ok || bad "--pause 2 not held ($a..$b)"
sh "$script" --pause x --out "$T/o2" "$T/harness" > /dev/null 2>&1; [ $? -eq 2 ] && ok || bad "--pause x accepted"
# A5 (bug 1): the harness's own connector spelling needs no sysfs lookup, and
# a BLOCKED row names the mode count from the harness.
E="MOCK_MS=blocked MOCK_CONN=HDMIA-1"; t "A5 blocked, harness connector name" A5 "SCENARIO modeset BLOCKED" 3
has A5 "connector=HDMIA-1 current=800x480@60 modes listed=1"
has A5 "1 listed"
# the A5 evidence carries the mode list and, when BLOCKED, the reason.
has A5 "^modes=1 800x480@60$"
has A5 "^reason=the connector offers only one mode (800x480@60, 1 listed)$"
[ "$(sed -n 1p "$T/out/A5/result.txt")" = "SCENARIO modeset BLOCKED" ] && ok || bad "A5 first line changed"
E="MOCK_MS=twomodes"; t "A5 two-mode evidence" A5 "SCENARIO modeset PASS" 0
has A5 "^modes=2 1920x1080@60 1920x1080@50$"
grep -q '^reason=' "$T/out/A5/result.txt" && bad "A5 PASS has a reason= line" || ok
t "A5 three-mode evidence" A5 "SCENARIO modeset PASS" 0
has A5 "^modes=3 1920x1080@60 1920x1080@50 1280x720@60$"

# ---- selection, summary, hook, usage
rm -rf "$T/out"
sh "$script" --out "$T/out" --rows A1,A4 --seconds 0 --stop-wait "${SW:-30}" "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || bad "A1,A4 rc=$rc"
grep -q '^A1 startup PASS host_start=' "$T/stdout" && grep -q '^A4 lease-loss PASS host_start=' "$T/stdout" &&
	grep -q '^A2 steady-state NOT-RUN host_start=' "$T/stdout" &&
	grep -q '^A6 display-recovery NOT-RUN host_start=' "$T/stdout" && ok || bad "summary lines"
[ "$(sed -n 1p "$T/out/A2/result.txt")" = "SCENARIO steady-state NOT-RUN" ] && ok || bad "A2 NOT-RUN file"

# ---- no --rows at all: every row A1-A6 runs, and nothing provoked
rm -rf "$T/out" "$T/args.log"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --seconds 0 --stop-wait "${SW:-30}" "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || bad "no --rows: rc=$rc"
for r in A1 A2 A3 A4 A5 A6; do
	first=$(sed -n 1p "$T/out/$r/result.txt" 2>/dev/null)
	case $first in
	'') bad "no --rows: no result.txt for $r" ;;
	*" NOT-RUN") bad "no --rows: $r is NOT-RUN" ;;
	"SCENARIO "*) ok ;;
	*) bad "no --rows: $r first line is '$first'" ;;
	esac
done
[ ! -e "$T/out/PROVOKE-pending-loss" ] && [ ! -e "$T/out/PROVOKE-latch-timeout" ] &&
	ok || bad "no --rows: a provoked run ran"
grep -q -- '--provoke' "$T/args.log" 2>/dev/null && bad "no --rows: --provoke reached the harness" || ok
# every row ran once: A1 (2), A2, A3 (2 signals and their restarts), A4, A5, A6
grep -c . "$T/args.log" | grep -q '^10$' && ok || bad "no --rows: harness runs are not A1-A6 (see $T/args.log)"
rm -f "$T/args.log"

printf '#!/bin/sh\necho "$1 $2" >> "%s/hook.log"\n' "$T" > "$T/hook"
chmod +x "$T/hook"
t "hook" A2 "SCENARIO steady-state PASS" 0 --frames 12 --hook "$T/hook"
[ "$(cat "$T/hook.log")" = "A2 hold-start
A2 hold-end" ] && ok || bad "hook calls"

sh "$script" > /dev/null 2>&1; [ $? -eq 2 ] && ok || bad "usage exit"
sh "$script" --rows A9 "$T/harness" > /dev/null 2>&1; [ $? -eq 2 ] && ok || bad "bad row exit"
sh "$script" "$T/nonexistent" > /dev/null 2>&1; [ $? -eq 2 ] && ok || bad "missing harness exit"

# ---- host time per row: all of A1-A6, also BLOCKED and FAIL rows
rm -rf "$T/out"
MOCK_MS=blocked MOCK_TP_LEASE=exit1 sh "$script" --out "$T/out" --seconds 0 --stop-wait "${SW:-30}" "$T/harness" > "$T/stdout" 2>&1
for r in A1 A2 A3 A4 A5 A6; do
	f=$T/out/$r/result.txt
	hs=$(sed -n 's/^host_start=//p' "$f"); he=$(sed -n 's/^host_end=//p' "$f")
	sec=$(sed -n 's/^host_seconds=//p' "$f")
	iso='^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9]Z$'
	want=$(python3 -I -c 'import sys,datetime as d
f=lambda x:d.datetime.strptime(x,"%Y-%m-%dT%H:%M:%SZ")
print(int((f(sys.argv[2])-f(sys.argv[1])).total_seconds()))' "$hs" "$he" 2>/dev/null)
	if printf '%s\n%s\n' "$hs" "$he" | grep -Evq "$iso"; then bad "$r host time not ISO: $hs $he"
	elif ! printf '%s' "$sec" | grep -Eq '^[0-9]+$'; then bad "$r host_seconds=$sec"
	elif [ "$sec" != "$want" ]; then bad "$r host_seconds=$sec, end-start=$want"
	elif ! grep -q "^$r .* host_start=$hs host_end=$he host_seconds=$sec\$" "$T/stdout"; then bad "$r summary lacks its host time"
	else ok; fi
done
grep -q '^A5 modeset BLOCKED ' "$T/stdout" && ok || bad "host-time case: A5 not BLOCKED"
grep -q '^A1 startup FAIL ' "$T/stdout" && ok || bad "host-time case: A1 not FAIL"

# ---- A4 trace count with a pre_revoke_hold record: latched = frames + hold frames
E="MOCK_HOLD=7"; t "A4 hold: matching trace count" A4 "SCENARIO lease-loss PASS" 0 --trace
E="MOCK_HOLD=7 MOCK_HOLD_SKEW=1"; t "A4 hold: off by one (more)" A4 "SCENARIO lease-loss FAIL" 1 --trace
has A4 "trace: latched=68 but the harness's records say 67"
E="MOCK_HOLD=7 MOCK_HOLD_SKEW=-1"; t "A4 hold: off by one (fewer)" A4 "SCENARIO lease-loss FAIL" 1 --trace
has A4 "trace: latched=66 but the harness's records say 67"
E=""; t "A4 without hold record unchanged" A4 "SCENARIO lease-loss PASS" 0 --trace

# ---- A4_PRE_REVOKE_MS: --pre-revoke-ms only with a hook
printf '#!/bin/sh\nexit 0\n' > "$T/hookpre"; chmod +x "$T/hookpre"
rm -rf "$T/out" "$T/args.log"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A4 --seconds 0 --hook "$T/hookpre" "$T/harness" > "$T/stdout" 2>&1
grep -q -- ' --pre-revoke-ms 3000 .*revoke$' "$T/args.log" && ok || bad "pre-revoke: hook set, default 3000"
rm -rf "$T/out" "$T/args.log"
A4_PRE_REVOKE_MS=500 MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A4 --seconds 0 --hook "$T/hookpre" "$T/harness" > "$T/stdout" 2>&1
grep -q -- ' --pre-revoke-ms 500 .*revoke$' "$T/args.log" && ok || bad "pre-revoke: A4_PRE_REVOKE_MS=500"
rm -rf "$T/out" "$T/args.log"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A4 --seconds 0 "$T/harness" > "$T/stdout" 2>&1
grep -q -- 'revoke$' "$T/args.log" && ! grep -q -- 'pre-revoke' "$T/args.log" && ok || bad "pre-revoke: option passed without a hook"
rm -rf "$T/out"
A4_PRE_REVOKE_MS=soon sh "$script" --out "$T/out" --rows A4 --seconds 0 --hook "$T/hookpre" "$T/harness" > "$T/stdout" 2>&1
[ $? -eq 2 ] && grep -q 'A4_PRE_REVOKE_MS' "$T/stdout" && ok || bad "pre-revoke: non-numeric accepted"

# ---- --provoke: opt-in extra runs
rm -rf "$T/out" "$T/args.log"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A1,A4,A6 --seconds 0 "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || bad "no flag: rc=$rc"
grep -q 'PROVOKE\|provoke' "$T/stdout" "$T/args.log" && bad "no flag: provoked output or arguments" || ok
[ ! -e "$T/out/PROVOKE-pending-loss" ] && ok || bad "no flag: extra run dir"
grep -c . "$T/args.log" | grep -q '^4$' && ok || bad "no flag: harness runs are not exactly A1 (2), A4 and A6"
cp "$T/stdout" "$T/stdout.noflag"

rm -rf "$T/out" "$T/args.log"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A4,A6 --seconds 0 --provoke "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || bad "provoke: rc=$rc"
grep -q -- '--source kernel-lease .*--provoke pending-loss --trace .* revoke$' "$T/args.log" && ok || bad "provoke: revoke arguments"
grep -q -- '--source master .*--provoke latch-timeout --trace .* recovery$' "$T/args.log" && ok || bad "provoke: recovery arguments"
grep -c -- '--provoke' "$T/args.log" | grep -q '^2$' && ok || bad "provoke: exactly two provoked runs"
grep -q '^PROVOKE pending-loss PASS host_start=.* host_end=.* host_seconds=[0-9]*$' "$T/stdout" && ok || bad "provoke: revoke summary"
grep -q '^PROVOKE latch-timeout PASS host_start=' "$T/stdout" && ok || bad "provoke: recovery summary"
grep -q '^VERDICT provoke-pending-loss PASS dropped_device_lost=1$' "$T/stdout" && ok || bad "provoke: revoke verdict line"
grep -q '^VERDICT provoke-latch-timeout PASS latch_timeout=1$' "$T/stdout" && ok || bad "provoke: recovery verdict line"
has PROVOKE-pending-loss "SCENARIO provoke-pending-loss PASS"
# the normal part of the output is the same as without the flag
rm -rf "$T/out"
sh "$script" --out "$T/out" --rows A4,A6 --seconds 0 "$T/harness" > "$T/stdout.plain" 2>&1
grep -v '^PROVOKE \|^VERDICT provoke-' "$T/stdout" | sed 's/host_.*//' > "$T/a"
sed 's/host_.*//' "$T/stdout.plain" > "$T/b"
cmp -s "$T/a" "$T/b" && ok || bad "provoke: normal rows output differs"

# a missing expected event fails the extra run and the script
rm -rf "$T/out"
MOCK_PROV=none sh "$script" --out "$T/out" --rows A4,A6 --seconds 0 --provoke "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 1 ] && ok || bad "provoke missing event: rc=$rc"
grep -q '^PROVOKE pending-loss FAIL ' "$T/stdout" && grep -q '^PROVOKE latch-timeout FAIL ' "$T/stdout" && ok || bad "provoke missing event: not FAIL"
grep -q '^VERDICT provoke-pending-loss FAIL .*no dropped_device_lost line' "$T/stdout" && ok || bad "provoke missing event: verdict reason"
grep -q '^A4 lease-loss PASS ' "$T/stdout" && ok || bad "provoke missing event: normal row changed"
# only the rows selected get their extra run
rm -rf "$T/out"
sh "$script" --out "$T/out" --rows A4 --seconds 0 --provoke "$T/harness" > "$T/stdout" 2>&1
grep -q '^PROVOKE pending-loss ' "$T/stdout" && ! grep -q '^PROVOKE latch-timeout ' "$T/stdout" && ok || bad "provoke: A4 only"

# ---- --provoke with --hook: hold phases, `after` for pending-loss
printf '#!/bin/sh\necho "$1 $2 ${3:--}" >> "%s/hookp.log"\n' "$T" > "$T/hookp"
chmod +x "$T/hookp"
rm -rf "$T/out" "$T/hookp.log" "$T/args.log"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A4,A6 --seconds 0 --provoke --hook "$T/hookp" "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || bad "provoke hook: rc=$rc"
grep '^provoke-' "$T/hookp.log" > "$T/hookp.prov"
[ "$(cat "$T/hookp.prov")" = "provoke-pending-loss hold-start -
provoke-pending-loss hold-end -
provoke-pending-loss after -
provoke-latch-timeout hold-start -
provoke-latch-timeout hold-end -" ] && ok || { bad "provoke hook calls"; cat "$T/hookp.prov" >&2; }
grep -q '^VERDICT provoke-pending-loss PASS ' "$T/stdout" && grep -q '^VERDICT provoke-latch-timeout PASS ' "$T/stdout" && ok || bad "provoke hook: verdicts"
grep -q 'note:' "$T/out/PROVOKE-pending-loss/result.txt" && bad "provoke hook: spurious note" || ok
# only rows selected: A6 alone calls no pending-loss phases
rm -rf "$T/out" "$T/hookp.log"
sh "$script" --out "$T/out" --rows A6 --seconds 0 --provoke --hook "$T/hookp" "$T/harness" > "$T/stdout" 2>&1
grep -q '^provoke-pending-loss' "$T/hookp.log" && bad "provoke hook: pending-loss phases without A4" || ok
# a failing hook is only noted: PASS stays, note lands in result.txt
printf '#!/bin/sh\nexit 1\n' > "$T/hookfail2"; chmod +x "$T/hookfail2"
rm -rf "$T/out"
sh "$script" --out "$T/out" --rows A4,A6 --seconds 0 --provoke --hook "$T/hookfail2" "$T/harness" > "$T/stdout" 2>&1
rc=$?
grep -q '^PROVOKE pending-loss PASS ' "$T/stdout" && grep -q '^PROVOKE latch-timeout PASS ' "$T/stdout" && ok || bad "provoke hook failing: not PASS"
grep -q 'note: hook provoke-pending-loss after  failed' "$T/out/PROVOKE-pending-loss/result.txt" && ok || { bad "provoke hook failing: no note"; cat "$T/out/PROVOKE-pending-loss/result.txt" >&2; }
grep -q 'note: hook provoke-latch-timeout hold-start  failed' "$T/out/PROVOKE-latch-timeout/result.txt" && ok || bad "provoke hook failing: no recovery note"
# no hook: the provoked runs call nothing and result.txt has no notes
rm -rf "$T/out" "$T/hookp.log"
sh "$script" --out "$T/out" --rows A4,A6 --seconds 0 --provoke "$T/harness" > "$T/stdout" 2>&1
[ ! -e "$T/hookp.log" ] && ! grep -q note: "$T"/out/PROVOKE-*/result.txt && ok || bad "provoke without hook: notes or calls"

# ---- --provoke-replaced / --provoke-caps-changed: wrapper-injected triggers
rm -rf "$T/out" "$T/args.log"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A1 --seconds 0 --provoke-replaced --provoke-caps-changed "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || { bad "wrapper provoke: rc=$rc"; cat "$T/stdout" >&2; }
grep -q -- '--source master .*--provoke replaced --trace .* two-planes$' "$T/args.log" && ok || bad "replaced: arguments"
grep -q -- '--source master .*--provoke caps-changed --trace .* two-planes$' "$T/args.log" && ok || bad "caps-changed: arguments"
grep -q '^VERDICT provoke-replaced PASS dropped_replaced=1$' "$T/stdout" && ok || bad "replaced produced: verdict"
grep -q '^VERDICT provoke-caps-changed PASS caps_changed=1$' "$T/stdout" && ok || bad "caps_changed produced: verdict"
grep -q '^PROVOKE replaced PASS host_start=' "$T/stdout" && grep -q '^PROVOKE caps-changed PASS host_start=' "$T/stdout" && ok || bad "wrapper provoke: summaries"
has PROVOKE-replaced "SCENARIO provoke-replaced PASS"
# only one switch: only that run; --provoke alone adds neither
rm -rf "$T/out" "$T/args.log"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A1,A4,A6 --seconds 0 --provoke "$T/harness" > "$T/stdout" 2>&1
grep -q 'provoke replaced\|provoke caps-changed' "$T/args.log" && bad "--provoke alone ran a wrapper provoke" || ok
rm -rf "$T/out"
sh "$script" --out "$T/out" --rows A4 --seconds 0 --provoke-replaced "$T/harness" > "$T/stdout" 2>&1
grep -q '^PROVOKE replaced' "$T/stdout" && bad "wrapper provoke without A1" || ok

# Busy instead of dropped(replaced): observed, not a FAIL
rm -rf "$T/out"
MOCK_REPL=busy sh "$script" --out "$T/out" --rows A1 --seconds 0 --provoke-replaced "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && grep -q '^VERDICT provoke-replaced PASS commit_err=1$' "$T/stdout" && ok || { bad "replaced busy: rc=$rc"; cat "$T/stdout" >&2; }
grep -q 'note: observed: commit_err Busy instead of dropped(replaced)' "$T/out/PROVOKE-replaced/result.txt" && ok || bad "replaced busy: not noted as observed"

# trace count mismatch: the trace lacks the event -> FAIL
rm -rf "$T/out"
MOCK_REPL=none MOCK_CAPS=none sh "$script" --out "$T/out" --rows A1 --seconds 0 --provoke-replaced --provoke-caps-changed "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 1 ] && ok || bad "provoke count mismatch: rc=$rc"
grep -q '^VERDICT provoke-replaced FAIL .*no dropped_replaced line' "$T/stdout" && grep -q '^VERDICT provoke-caps-changed FAIL .*no caps_changed line' "$T/stdout" && ok || bad "provoke count mismatch: reason"

# with --hook: hold-start and hold-end, no `after`
rm -f "$T/hookp.log"; rm -rf "$T/out"
sh "$script" --out "$T/out" --rows A1 --seconds 0 --provoke-replaced --provoke-caps-changed --hook "$T/hookp" "$T/harness" > "$T/stdout" 2>&1
grep '^provoke-' "$T/hookp.log" > "$T/hookp.prov"
[ "$(cat "$T/hookp.prov")" = "provoke-replaced hold-start -
provoke-replaced hold-end -
provoke-caps-changed hold-start -
provoke-caps-changed hold-end -" ] && ok || { bad "wrapper provoke hook calls"; cat "$T/hookp.prov" >&2; }

# ---- --provoke-only: provoked runs without rows A1-A6
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --provoke-only --provoke --provoke-replaced --provoke-caps-changed --seconds 0 "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || { bad "provoke-only: rc=$rc"; cat "$T/stdout" >&2; }
grep -q '^A[1-6] \|^ROW ' "$T/stdout" && bad "provoke-only: a row was reported" || ok
{ [ -d "$T/out/A1" ] || [ -d "$T/out/A4" ]; } && bad "provoke-only: a row directory exists" || ok
grep -c -- '--provoke' "$T/args.log" | grep -q '^4$' && ok || bad "provoke-only: not exactly four provoked runs"
grep -v -- '--provoke' "$T/args.log" | grep -q . && bad "provoke-only: a non-provoked harness run" || ok
for pn in pending-loss latch-timeout replaced caps-changed; do
	grep -q "^PROVOKE $pn PASS " "$T/stdout" && ok || bad "provoke-only: $pn did not run"
done

# only the asked-for runs
rm -f "$T/args.log"; rm -rf "$T/out"
sh "$script" --out "$T/out" --provoke-only --provoke-replaced --seconds 0 "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && grep -q '^PROVOKE replaced PASS ' "$T/stdout" && ! grep -q '^PROVOKE \(pending-loss\|latch-timeout\|caps-changed\) ' "$T/stdout" && ok || bad "provoke-only: only replaced: rc=$rc"

# a failing provoked run still fails the exit status
rm -rf "$T/out"
MOCK_REPL=none sh "$script" --out "$T/out" --provoke-only --provoke-replaced --seconds 0 "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 1 ] && ok || bad "provoke-only: failing run: rc=$rc"

# no provoked run selected: usage error, nothing runs
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --provoke-only "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 2 ] && grep -q 'provoke-only needs a provoked run' "$T/stdout" && ok || bad "provoke-only alone: rc=$rc"
[ -s "$T/args.log" ] && bad "provoke-only alone: the harness ran" || ok

# --palette reaches every harness call of every row and is recorded.
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --seconds 0 --stop-wait "${SW:-30}" --provoke --provoke-replaced --provoke-caps-changed --palette camera "$T/harness" > "$T/stdout" 2>&1
[ -s "$T/args.log" ] && ok || bad "palette: the harness did not run"
[ "$(cat "$T/out/palette" 2>/dev/null)" = camera ] && ok || bad "palette: OUT/palette is not camera"
[ "$(wc -l < "$T/out/palette")" -eq 1 ] && ok || bad "palette: OUT/palette is not one line"
nopal=$(grep -vc -- '--palette camera' "$T/args.log")
[ "$nopal" -eq 0 ] && ok || { bad "palette: $nopal harness calls without --palette camera"; grep -v -- '--palette camera' "$T/args.log" >&2; }
for s in two-planes rotate modeset recovery revoke; do
	grep -q -- "--palette camera .*$s\$" "$T/args.log" && ok || bad "palette: no $s call with --palette camera"
done
# Not given: OUT/palette says harness and the harness is called as before.
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --seconds 0 --stop-wait "${SW:-30}" "$T/harness" > "$T/stdout" 2>&1
[ "$(cat "$T/out/palette" 2>/dev/null)" = harness ] && ok || bad "palette: default OUT/palette is not harness"
grep -q -- '--palette' "$T/args.log" && bad "palette: passed without being asked" || ok
# A name with odd characters is a usage error; nothing runs.
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --palette 'a b' "$T/harness" > /dev/null 2>&1
[ $? -eq 2 ] && [ ! -s "$T/args.log" ] && ok || bad "palette: odd name accepted"

# ---- --precompose: the one-plane variants (docs/board-scenarios.md §6)
# Every row passes with composed VERDICTs, with and without --trace.
for r in A1 A2 A3 A4 A5 A6; do
	case $r in
	A1) nm=startup ;; A2) nm=steady-state ;; A3) nm=stop-restart ;;
	A4) nm=lease-loss ;; A5) nm=modeset ;; A6) nm=display-recovery ;;
	esac
	t "precompose $r" $r "SCENARIO $nm PASS" 0 --frames 12 --precompose
	has $r "precompose: composed="
	t "precompose $r trace" $r "SCENARIO $nm PASS" 0 --frames 12 --precompose --trace
	has $r "trace: compose="
done
t "precompose A1 evidence" A1 "SCENARIO startup PASS" 0 --precompose
has A1 "precompose: composed=1"
has A1 "VERDICT two-planes PASS 2 buffers on planes 50,51 (bottom,top); composed 1 (layer 1 into layer 0"
# A2: one plane, the blended buffer released at each composed commit.
t "precompose A2 releases" A2 "SCENARIO steady-state PASS" 0 --frames 12 --precompose --trace
has A2 "composed=12 blend_releases=12"
has A2 "releases=23"
has A2 "trace: compose=12"
E="MOCK_PC=blendrel"; t "precompose A2 blend release short" A2 "SCENARIO steady-state FAIL" 1 --frames 12 --precompose
has A2 "blend_releases=11, expected composed=12"
E="MOCK_ROT=drop"; t "precompose A2 drops allowed" A2 "SCENARIO steady-state PASS" 0 --frames 12 --allow-drops 2 --precompose
has A2 "composed=14 blend_releases=14"
# Nothing composed (an output with enough planes): FAIL "not composed".
E="MOCK_PC=none"; t "precompose A1 not composed" A1 "SCENARIO startup FAIL" 1 --precompose
has A1 "two-planes: not composed"
has A1 "precompose: composed=none"
E="MOCK_PC=none"; t "precompose A2 not composed" A2 "SCENARIO steady-state FAIL" 1 --frames 12 --precompose
has A2 "rotate: not composed"
E="MOCK_PC=none"; t "precompose A5 not composed" A5 "SCENARIO modeset FAIL" 1 --precompose
has A5 "modeset: not composed"
# The trace must hold one compose line per composed commit.
E="MOCK_PC=tracemiss"; t "precompose A1 trace without compose" A1 "SCENARIO startup FAIL" 1 --precompose --trace
has A1 "trace: compose=0 but the harness's records say 1"
E="MOCK_PC=tracemiss"; t "precompose A2 trace without compose" A2 "SCENARIO steady-state FAIL" 1 --frames 12 --precompose --trace
# A3: the TERM run that prints a VERDICT is judged for composed too; the
# 143 run without one and the SIGKILL run are not.
E="MOCK_HOLD=termok"; t "precompose A3 TERM verdict" A3 "SCENARIO stop-restart PASS" 0 --precompose --trace
has A3 "trace: compose=1"
E="MOCK_HOLD=termok MOCK_PC=none"; t "precompose A3 TERM not composed" A3 "SCENARIO stop-restart FAIL" 1 --precompose
# A5 BLOCKED stays BLOCKED (no composed check on a run that did not run).
E="MOCK_MS=blocked"; t "precompose A5 blocked" A5 "SCENARIO modeset BLOCKED" 3 --precompose
# --precompose reaches every row's harness call, and no provoked run.
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --seconds 0 --stop-wait "${SW:-30}" --frames 12 --precompose --provoke --provoke-replaced --provoke-caps-changed "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || { bad "precompose all rows and provoked runs: rc=$rc"; cat "$T/stdout" >&2; }
for sc in two-planes rotate modeset recovery revoke; do
	grep -q -- "--precompose .*$sc\$" "$T/args.log" && ok || bad "precompose: no $sc call with --precompose"
done
[ "$(grep -c -- '--precompose' "$T/args.log")" -eq 10 ] && ok || {
	bad "precompose: $(grep -c -- '--precompose' "$T/args.log") calls with --precompose, want 10 (A1 2, A2 1, A3 4, A4 1, A5 1, A6 1)"
	cat "$T/args.log" >&2
}
grep -- '--provoke' "$T/args.log" | grep -q -- '--precompose' && bad "precompose: passed to a provoked run" || ok
# Not given: no harness call has it (the default run above, line by line).
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --seconds 0 --stop-wait "${SW:-30}" --frames 12 "$T/harness" > "$T/stdout" 2>&1
grep -q -- '--precompose' "$T/args.log" && bad "precompose: passed without being asked" || ok
grep -q 'precompose' "$T/out"/A*/result.txt && bad "precompose: evidence without the option" || ok

# ---- --max-compositions: passed with --precompose, judged by its note
t "max-compositions A1" A1 "SCENARIO startup PASS" 0 --precompose --max-compositions 2
has A1 "precompose: max-compositions=2 one=1 two=0"
has A1 "max-compositions 2: 1 composition in 1 frames, 2 in 0 frames"
t "max-compositions A2" A2 "SCENARIO steady-state PASS" 0 --frames 12 --precompose --max-compositions 2 --trace
has A2 "precompose: max-compositions=2 one=12 two=0"
E="MOCK_MC=missing"; t "max-compositions note missing" A1 "SCENARIO startup FAIL" 1 --precompose --max-compositions 2
has A1 "two-planes: no \`max-compositions 2:\` note"
E="MOCK_PC=none"; t "max-compositions nothing composed" A1 "SCENARIO startup FAIL" 1 --precompose --max-compositions 2
has A1 "precompose: max-compositions=2 one=0 two=0"
t "max-compositions A5" A5 "SCENARIO modeset PASS" 0 --precompose --max-compositions 2
has A5 "precompose: max-compositions=2 one="
E="MOCK_MC=missing"; t "max-compositions A5 note missing" A5 "SCENARIO modeset FAIL" 1 --precompose --max-compositions 2
has A5 "modeset: no \`max-compositions 2:\` note"
t "max-compositions 1" A1 "SCENARIO startup PASS" 0 --precompose --max-compositions 1
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --seconds 0 --stop-wait "${SW:-30}" --frames 12 --precompose --max-compositions 2 --provoke "$T/harness" > "$T/stdout" 2>&1
rc=$?
[ "$rc" -eq 0 ] && ok || { bad "max-compositions all rows: rc=$rc"; cat "$T/stdout" >&2; }
[ "$(grep -c -- '--precompose --max-compositions 2 ' "$T/args.log")" -eq 10 ] && ok || {
	bad "max-compositions: $(grep -c -- '--max-compositions 2' "$T/args.log") calls, want the 10 --precompose ones"
	cat "$T/args.log" >&2
}
grep -- '--provoke' "$T/args.log" | grep -q -- '--max-compositions' && bad "max-compositions: passed to a provoked run" || ok
# Usage errors: no harness call is made.
for bad_args in "--max-compositions 2" "--precompose --max-compositions 3" \
	"--precompose --max-compositions x" "--precompose-fill --fill-frames 0" \
	"--fill-frames 5" "--precompose --fill-frames 5"; do
	rm -f "$T/args.log"
	# shellcheck disable=SC2086
	MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" $bad_args "$T/harness" > /dev/null 2>&1
	[ $? -eq 2 ] && [ ! -s "$T/args.log" ] && ok || bad "usage error not refused: $bad_args"
done

# ---- --precompose-fill: the stopped-producer row, reported as row FILL
# tfill NAME WANT_FIRST_LINE WANT_EXIT [script options...]: rows A1 and FILL.
tfill() {
	name=$1 want=$2 wantrc=$3
	shift 3
	rm -rf "$T/out"; rm -f "$T/args.log"
	# shellcheck disable=SC2086
	env $E MOCK_ARGLOG="$T/args.log" sh "$script" --out "$T/out" --rows A1 --seconds 0 --stop-wait "${SW:-30}" --precompose-fill "$@" "$T/harness" > "$T/stdout" 2>&1
	rc=$?
	E=
	got=$(sed -n 1p "$T/out/FILL/result.txt" 2>/dev/null)
	if [ "$got" = "$want" ] && [ "$rc" -eq "$wantrc" ]; then ok; else
		bad "$name: got '$got' rc=$rc, want '$want' rc=$wantrc"
		cat "$T/stdout" >&2
	fi
}
tfill "fill pass" "SCENARIO precompose-fill PASS" 0
has FILL "fill: frames=120 fills=120 composed=120 compositions=120"
has FILL "precompose: composed=121"
has FILL "commits=121 latched=121"
has FILL "host_seconds="
grep -q '^FILL precompose-fill PASS host_start=' "$T/stdout" && ok || bad "fill: no FILL summary line"
grep -q -- '--source master --seconds 0 precompose-fill$' "$T/args.log" && ok || { bad "fill: harness call"; cat "$T/args.log" >&2; }
# The A rows do not get --precompose from --precompose-fill.
grep -- 'two-planes$' "$T/args.log" | grep -q -- '--precompose' && bad "fill: --precompose given to A1" || ok
tfill "fill frames trace" "SCENARIO precompose-fill PASS" 0 --fill-frames 6 --trace
has FILL "fill: frames=6 fills=6"
has FILL "trace: fill=6"
has FILL "trace: compose=7"
grep -q -- '--frames 6 --trace .*precompose-fill$' "$T/args.log" && ok || { bad "fill: --frames/--trace not passed"; cat "$T/args.log" >&2; }
tfill "fill max-compositions" "SCENARIO precompose-fill PASS" 0 --fill-frames 4 --max-compositions 2
has FILL "precompose: max-compositions=2 one=5 two=0"
grep -q -- '--max-compositions 2 precompose-fill$' "$T/args.log" && ok || { bad "fill: --max-compositions not passed"; cat "$T/args.log" >&2; }
grep -- 'two-planes$' "$T/args.log" | grep -q -- '--max-compositions' && bad "fill: --max-compositions given to A1 without --precompose" || ok
E="MOCK_MC=missing"; tfill "fill max-compositions note missing" "SCENARIO precompose-fill FAIL" 1 --fill-frames 4 --max-compositions 2
E="MOCK_FILLTR=short"; tfill "fill trace count short" "SCENARIO precompose-fill FAIL" 1 --fill-frames 4 --trace
has FILL "trace: fill=3 but the harness's records say 4"
E="MOCK_FILLTR=none"; tfill "fill trace count none" "SCENARIO precompose-fill FAIL" 1 --fill-frames 4 --trace
has FILL "trace: fill=0 but the harness's records say 4"
E="MOCK_FILL=none"; tfill "fill not composed" "SCENARIO precompose-fill FAIL" 1 --fill-frames 4
has FILL "precompose-fill: not composed"
E="MOCK_FILL=short"; tfill "fill short" "SCENARIO precompose-fill FAIL" 1 --fill-frames 4
has FILL "fills=3, expected 4"
E="MOCK_FILL=exit1"; tfill "fill exit 1" "SCENARIO precompose-fill FAIL" 1 --fill-frames 4
has FILL "precompose-fill: exit status 1"
E="MOCK_PC=tracemiss"; tfill "fill trace without compose" "SCENARIO precompose-fill FAIL" 1 --fill-frames 4 --trace
has FILL "trace: compose=0 but the harness's records say 5"
# A VERDICT without `composed N`: the trace cross-check names the missing
# record instead of printing an empty value.
E="MOCK_FILL=nocomposed"; tfill "fill no composed record" "SCENARIO precompose-fill FAIL" 1 --fill-frames 4 --trace
has FILL "trace: compose=5 but the harness's records say no composed record"
grep -q "records say \$" "$T/out/FILL/result.txt" && bad "fill: empty value in the trace failure" || ok
has FILL "precompose-fill: not composed"
# The start wait counts silence: 6 frames 0.5 s apart take longer than a 1 s
# wait, but a record arrives in every second, so no timeout note.
E="MOCK_FILL_GAP=0.5 BOARD_SCENARIOS_START_WAIT=1"; tfill "fill slow frames" "SCENARIO precompose-fill PASS" 0 --fill-frames 6 --hook "$T/hookf"
grep -q "no start record" "$T/out/FILL/result.txt" && bad "fill: start wait timed out on a slow run" || ok
# A run that goes silent still times out, and the hook fires.
E="MOCK_FILL_GAP=3 BOARD_SCENARIOS_START_WAIT=1"; tfill "fill silent" "SCENARIO precompose-fill PASS" 0 --fill-frames 1
has FILL "FILL: no start record in 1s, hook hold-start fired on the timeout"
E=
# With --precompose as well: both the rows and FILL.
tfill "fill with precompose rows" "SCENARIO precompose-fill PASS" 0 --fill-frames 4 --precompose
grep -q '^SCENARIO startup PASS' "$T/out/A1/result.txt" && ok || bad "fill: A1 with --precompose"
# The hook: ROW FILL, hold-start then hold-end.
printf '#!/bin/sh\necho "hook $*" >> "%s"\n' "$T/hookf.log" > "$T/hookf"
chmod +x "$T/hookf"
rm -f "$T/hookf.log"
tfill "fill hook" "SCENARIO precompose-fill PASS" 0 --fill-frames 2 --hook "$T/hookf"
[ "$(grep '^hook FILL' "$T/hookf.log" | tr '\n' ' ')" = "hook FILL hold-start hook FILL hold-end " ] && ok || {
	bad "fill: hook calls"; cat "$T/hookf.log" >&2; }
# Not given: no FILL run, no FILL directory.
rm -f "$T/args.log"; rm -rf "$T/out"
MOCK_ARGLOG=$T/args.log sh "$script" --out "$T/out" --rows A1 --seconds 0 "$T/harness" > "$T/stdout" 2>&1
grep -q 'precompose-fill' "$T/args.log" && bad "fill: run without being asked" || ok
[ ! -e "$T/out/FILL" ] && ok || bad "fill: FILL directory without the option"

if [ "$fails" -eq 0 ]; then
	echo "board-scenarios.test.sh: $n checks passed"
	exit 0
fi
echo "board-scenarios.test.sh: $fails failed" >&2
exit 1
