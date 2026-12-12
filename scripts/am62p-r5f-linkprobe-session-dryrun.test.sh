#!/bin/sh
# Host rehearsal of the link-probe repeat session: am62p-r5f-repeat-runs.sh,
# five runs, against a fake ssh/scp and a fake remoteproc sysfs root, then
# am62p-sweep-summary.py on the collected logs. Fixtures are synthetic (see
# testdata/am62p-r5f-linkprobe-session-dryrun/README.md). No device, no
# network; everything lives in a mktemp directory below $TMPDIR.
# usage: sh scripts/am62p-r5f-linkprobe-session-dryrun.test.sh
here=$(cd "$(dirname "$0")" && pwd)
fx=$here/testdata/am62p-r5f-linkprobe-session-dryrun
base=${TMPDIR:-}
[ -n "$base" ] && [ -d "$base" ] || { echo "TMPDIR must name a directory" >&2; exit 2; }
tmp=$(mktemp -d "$base/linkprobe-dryrun.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir "$tmp/bin" "$tmp/tmpdir" "$tmp/state"
# Fake ssh. Fake sysfs root: $FAKE_STATE/sys/class/remoteproc/remoteproc1/{name,state,firmware}
cat >"$tmp/bin/ssh" <<'SH'
#!/bin/sh
S=$FAKE_STATE
a="$*"
rp=$S/sys/class/remoteproc/remoteproc1
boots=$(cat "$S/boots")
case $a in
*"systemctl reboot"*)
	echo "REBOOT" >>"$S/events"
	echo $((boots + 1)) >"$S/boots"; echo offline >"$rp/state"; : >"$S/lag"
	rm -f "$S"/remote/*; exit 255 ;;
*"sudo -n sh /tmp/am62p-r5f-run.sh"*)
	n=$(( $(cat "$S/runs") + 1 )); echo "$n" >"$S/runs"
	echo "RUN $n" >>"$S/events"
	echo running >"$rp/state"
	cat "$FAKE_FIXTURES/run-$n.log"; exit 0 ;;
*sha256sum*)
	for f in $a; do case $f in /tmp/*) echo "$(sha256sum "$S/remote/${f#/tmp/}" | cut -d' ' -f1)  $f" ;; esac; done
	exit 0 ;;
esac
echo CHECK >>"$S/events"
if [ -f "$S/lag" ]; then rm -f "$S/lag"; boots=$((boots - 1)); fi
printf 'OS_ID torizon\nOS_NAME Torizon OS\nBOOT_ID boot-%s\nSYSTEMD running\n' "$boots"
for d in "$S"/sys/class/remoteproc/remoteproc*; do
	echo "REMOTEPROC ${d##*/} name $(cat "$d/name") state $(cat "$d/state") firmware $(cat "$d/firmware")"
done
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
TMPDIR=$tmp/tmpdir; export TMPDIR
FAKE_STATE=$tmp/state; FAKE_FIXTURES=$fx; export FAKE_STATE FAKE_FIXTURES
REPEAT_SLEEP=0 REPEAT_POLLS=3; export REPEAT_SLEEP REPEAT_POLLS
mkdir -p "$tmp/state/remote" "$tmp/state/sys/class/remoteproc/remoteproc1"
rpd=$tmp/state/sys/class/remoteproc/remoteproc1
echo m4f >"$rpd/name"; echo offline >"$rpd/state"; echo am62p-r5f-m3-03-link.elf >"$rpd/firmware"
echo 1 >"$tmp/state/boots"; echo 0 >"$tmp/state/runs"; : >"$tmp/state/events"
echo imagebytes >"$tmp/img.elf"

fail=0
ck() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: got '$2' want '$3'"; fail=1; fi; }

out=$(AM62P_SSH_DEST=board sh "$here/am62p-r5f-repeat-runs.sh" "$tmp/img.elf" 5 1 2>&1); rc=$?
ck "driver exit" "$rc" 0
res=$(ls -d "$tmp"/tmpdir/am62p-repeat.* 2>/dev/null | head -n 1)
[ -n "$res" ] || { echo "FAIL no results dir"; exit 1; }
ck "run logs collected" "$(ls "$res"/run-*.log | wc -l | tr -d ' ')" 5
ck "run exits" "$(cat "$res"/run-?.exit | tr '\n' ' ')" "0 0 0 0 0 "
for i in 1 2 3 4 5; do cmp -s "$res/run-$i.log" "$fx/run-$i.log" || { echo "FAIL run-$i.log differs from fixture"; fail=1; }; done
# event order: core offline at start, so no reboot before run 1; reboot before runs 2-5 and one final
ev=$(grep -v CHECK "$tmp/state/events" | tr '\n' ' ')
ck "event order" "$ev" "RUN 1 REBOOT RUN 2 REBOOT RUN 3 REBOOT RUN 4 REBOOT RUN 5 REBOOT "
# the last thing the driver did on the board was a Torizon check, after the last run
ck "last event is a check" "$(tail -n 1 "$tmp/state/events")" CHECK
ck "final-check verdict" "$(tail -n 1 "$res/final-check.log")" "TORIZON UP"
ck "driver ends on TORIZON UP" "$(printf '%s\n' "$out" | tail -n 2 | head -n 1)" "TORIZON UP"
ck "final check saw core offline" "$(grep -c 'state offline' "$res/final-check.log")" 1
ck "no dest in output" "$(printf '%s\n' "$out" | grep -c board)" 0
ck "no dest in files" "$(grep -rl board "$res" | wc -l | tr -d ' ')" 0

# summary of the collected logs
sum=$(python3 -I "$here/am62p-sweep-summary.py" "$res"/run-1.log "$res"/run-2.log "$res"/run-3.log "$res"/run-4.log "$res"/run-5.log 2>&1); src=$?
ck "summary exit" "$src" 0
row() { printf '%s\n' "$sum" | grep "^| run-$1.log " | sed 's/ *| */|/g'; }
ck "run 1 row" "$(row 1)" "|run-1.log|PASS (scenes 9-12, flush errors 0, vsyncs 3349)|24|0|24|-|"
ck "run 2 row" "$(row 2)" "|run-2.log|PASS (scenes 9-12, flush errors 0, vsyncs 3349)|24|1|23|15950|"
ck "run 3 row" "$(row 3)" "|run-3.log|PASS (scenes 9-12, flush errors 0, vsyncs 3349)|24|0|24|-|"
ck "run 4 row" "$(row 4)" "|run-4.log|PASS (scenes 9-12, flush errors 0, vsyncs 3349)|24|2|22|15930, 15950|"
ck "run 5 row" "$(row 5)" "|run-5.log|PASS (scenes 9-12, flush errors 0, vsyncs 3349)|24|0|24|-|"
ck "total row" "$(printf '%s\n' "$sum" | grep -F '**total**' | sed 's/ *| */|/g')" "|**total**|runs 5||mid-write frames 3||runs with mid-write 2|"
ck "histogram 15930" "$(printf '%s\n' "$sum" | grep -c '^| 15930 | 1 |')" 1
ck "histogram 15950" "$(printf '%s\n' "$sum" | grep -c '^| 15950 | 2 |')" 1
[ "$fail" = 0 ] && echo "ALL OK"
exit $fail
