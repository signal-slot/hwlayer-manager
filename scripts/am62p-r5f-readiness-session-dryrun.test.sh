#!/bin/sh
# Host rehearsal of the readiness-run board session (plan #420, item readiness-run).
# No board, no network. Steps:
#   1. scripts/am62p-r5f-repeat-runs.sh, 3 runs, against a fake ssh and scp that
#      replay a SYNTHETIC readiness console per run
#      (testdata/am62p-r5f-readiness-session-dryrun/console-<i>.log)
#   2. the driver ran am62p-torizon-check.sh after the last run (reboot, then a
#      check call, then final-check.log ends on TORIZON UP)
#   3. am62p-r5f-board-report-skeleton.py readiness, placeholders filled from
#      the collected logs, in a mktemp directory
#   4. check-am62p-r5f-readiness-report.sh and check-torizon-final.sh on it
# Everything here is a host result on made-up data; no figure is a board
# observation. All scratch files live in one mktemp directory below $TMPDIR.
# usage: sh scripts/am62p-r5f-readiness-session-dryrun.test.sh
here=$(cd "$(dirname "$0")" && pwd)
fx=$here/testdata/am62p-r5f-readiness-session-dryrun
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || { echo "TMPDIR must name a directory" >&2; exit 2; }
tmp=$(mktemp -d "$base/readiness-dryrun.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
DATE=2026-12-20
fail=0
ck() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: got '$2' want '$3'"; fail=1; fi; }

mkdir "$tmp/bin" "$tmp/state" "$tmp/state/remote" "$tmp/tmpdir"
cat >"$tmp/bin/ssh" <<'SH'
#!/bin/sh
S=$FAKE_STATE
a="$*"
boots=$(cat "$S/boots"); core=$(cat "$S/core")
case $a in
*"systemctl reboot"*)
	echo REBOOT >>"$S/seq"
	echo $((boots + 1)) >"$S/boots"; echo offline >"$S/core"; : >"$S/lag"
	rm -f "$S"/remote/*; exit 255 ;;
*"sudo -n sh /tmp/am62p-r5f-run.sh"*)
	echo RUN >>"$S/seq"
	n=$(($(cat "$S/runs") + 1)); echo "$n" >"$S/runs"
	echo running >"$S/core"
	cat "$FAKE_FIXTURES/console-$n.log"; exit 0 ;;
*sha256sum*)
	for f in $a; do case $f in /tmp/*) echo "$(sha256sum "$S/remote/${f#/tmp/}" | cut -d' ' -f1)  $f" ;; esac; done
	exit 0 ;;
esac
echo CHECK >>"$S/seq"
if [ -f "$S/lag" ]; then rm -f "$S/lag"; boots=$((boots - 1)); fi
printf 'OS_ID torizon\nOS_NAME Torizon OS\nBOOT_ID boot-%s\nSYSTEMD running\n' "$boots"
echo "REMOTEPROC remoteproc1 name r5f state $core firmware fw"
echo END
SH
cat >"$tmp/bin/scp" <<'SH'
#!/bin/sh
for l; do :; done
src=
for x; do case $x in -*|BatchMode=yes) ;; *) [ -z "$src" ] && src=$x ;; esac; done
dst=${l#*:}
cp "$src" "$FAKE_STATE/remote/${dst#/tmp/}"
SH
chmod +x "$tmp/bin/ssh" "$tmp/bin/scp"
PATH=$tmp/bin:$PATH; export PATH
FAKE_STATE=$tmp/state FAKE_FIXTURES=$fx; export FAKE_STATE FAKE_FIXTURES
TMPDIR=$tmp/tmpdir; export TMPDIR
REPEAT_SLEEP=0 REPEAT_POLLS=3; export REPEAT_SLEEP REPEAT_POLLS
echo 1 >"$tmp/state/boots"; echo offline >"$tmp/state/core"; echo 0 >"$tmp/state/runs"; : >"$tmp/state/seq"
echo "synthetic image" >"$tmp/readiness.elf"

# 1. the driver, three runs
out=$(AM62P_SSH_DEST=board sh "$here/am62p-r5f-repeat-runs.sh" "$tmp/readiness.elf" 3 1 -- --run-secs 60 2>&1); rc=$?
ck "driver exit" "$rc" 0
res=$(echo "$tmp"/tmpdir/am62p-repeat.*)
for i in 1 2 3; do
	ck "run $i exit" "$(cat "$res/run-$i.exit" 2>/dev/null)" 0
	ck "run $i log is the replayed console" "$(cmp -s "$res/run-$i.log" "$fx/console-$i.log" && echo same)" same
done
ck "runs executed" "$(cat "$tmp/state/runs")" 3

# 2. torizon check after the last run: ... RUN, REBOOT, CHECK..., end of sequence
last=$(grep -n '^RUN$' "$tmp/state/seq" | tail -n 1 | cut -d: -f1)
after=$(tail -n +"$((last + 1))" "$tmp/state/seq" | uniq | tr '\n' ' ')
ck "after the last run: check, reboot, check" "$after" "CHECK REBOOT CHECK "
ck "final-check.log ends on TORIZON UP" "$(tail -n 1 "$res/final-check.log")" "TORIZON UP"
ck "driver printed TORIZON UP last" "$(printf '%s\n' "$out" | grep -v '^DONE' | tail -n 1)" "TORIZON UP"
ck "no board name in output" "$(printf '%s\n' "$out" | grep -c board)" 0

# 3. skeleton, filled from the collected logs
rep=$tmp/am62p-r5f-readiness-$DATE.md
python3 -I "$here/am62p-r5f-board-report-skeleton.py" readiness --date "$DATE" --runs 3 >"$tmp/skeleton.md"
ck "skeleton generated" "$?" 0
logs="$res/run-1.log $res/run-2.log $res/run-3.log"
# cycle means: set-to-wake of ready-isr and failed-isr, present-to-dropped of timeout
awk -v logs="$logs" '
BEGIN { n = split(logs, L, " ") }
function load(k,   line, f) {
	while ((getline line < L[k]) > 0) {
		if (line ~ /^SCENE 2 /) { sub(/^SCENE 2 /, "", line); sc[k, "ready"] = line }
		if (line ~ /^SCENE 4 /) { sub(/^SCENE 4 /, "", line); sc[k, "failed"] = line }
		if (line ~ /^SCENE 6 /) { sub(/^SCENE 6 /, "", line); sc[k, "timeout"] = line }
		if (line ~ /^RESULT /) { res[k] = line; sub(/^RESULT /, "", res[k]) }
		if (line ~ /^TIME 2 ready-isr set-to-wake:/) cy[k, "ready"] = mean(line)
		if (line ~ /^TIME 4 failed-isr set-to-wake:/) cy[k, "failed"] = mean(line)
		if (line ~ /^TIME 6 timeout present-to-dropped:/) cy[k, "timeout"] = mean(line)
	}
	close(L[k])
}
function mean(l,   a) { split(l, a, " "); for (j = 1; j < length(a); j++) if (a[j] == "mean") return a[j + 1]; return "" }
BEGIN { for (k = 1; k <= n; k++) load(k) }
/^Every figure of this report is tagged/ { skip = 1 }
skip { if ($0 ~ /^run the checkers named/) skip = 0; next }
/^## Run [0-9]+$/ { run = $3 }
/^SCENE (ready|failed|timeout): <FILL/ { split($2, w, ":"); print "SCENE " w[1] ": " sc[run, w[1]]; next }
/^RESULT <FILL/ { print "RESULT " res[run]; next }
/^\| (ready|failed|timeout) \| <FILL: n> cycles/ { sub(/<FILL: n>/, cy[run, $2]); print; next }
/^- ready: min <FILL/ {
	mn = mx = cy[1, "ready"]
	for (k = 2; k <= n; k++) { if (cy[k, "ready"] + 0 < mn + 0) mn = cy[k, "ready"]; if (cy[k, "ready"] + 0 > mx + 0) mx = cy[k, "ready"] }
	print "- ready: min " mn " cycles, max " mx " cycles over 3 runs, observed 2026-12-20"; next }
/^- Reading: <FILL/ { print "- Reading: nothing (inferred)"; next }
/^- Image: .*<FILL/ { sub(/<FILL[^>]*>/, "synthetic rehearsal, no build"); print; next }
/^- Run through .*<FILL/ { sub(/<FILL[^>]*>/, "0, 0, 0"); print; next }
/^- Cycle counter: .*<FILL/ { sub(/<FILL[^>]*>/, "800 MHz"); print; next }
/^- Flag set from: <FILL/ { print "- Flag set from: timer ISR and second thread"; next }
/^<FILL: TORIZON UP>$/ { while ((getline t < FIN) > 0) { if (t ~ /^BOOT_ID /) t = "BOOT_ID <omitted>"; print t }; next }
{ print }' FIN="$res/final-check.log" "$tmp/skeleton.md" >"$rep"
ck "no placeholder left" "$(grep -c '<FILL' "$rep")" 0
ck "filled ready cycles run 2" "$(grep -c '^| ready | 1337 cycles | observed' "$rep")" 1

# 4. the checkers
o=$(sh "$here/check-am62p-r5f-readiness-report.sh" "$rep" 2>&1); ck "readiness report check: $o" "$o" ok
o=$(sh "$here/check-torizon-final.sh" "$rep" 2>&1); ck "torizon final check" "${o%% *}" ok
o=$(sh "$here/check-torizon-final.sh" "$tmp/skeleton.md" 2>&1); ck "unfilled skeleton fails torizon check" "${o%% *}" fail
# the replayed logs pass the app's own log check
for i in 1 2 3; do
	sh "$here/../tests/board/am62p_r5f_readiness/host/check-readiness-log.sh" "$fx/console-$i.log" >/dev/null 2>&1
	ck "console-$i.log passes check-readiness-log.sh" "$?" 0
done
exit $fail
