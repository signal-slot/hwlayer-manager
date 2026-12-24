#!/bin/sh
# Board-side helper for the Q7 kill-during-hold run on galcore (Armadillo-X2,
# imx-drm, one-layer frames). Adapted from
# docs/fences/kill-recovery-ok3572-c-2026-12-24/kill-run.sh: the X2 kernel has
# no debugfs, so no plane state is polled; the CRTC is judged from /proc
# (state, wchan, stack) and from a second commit from a fresh process.
#   sh kill-run.sh W HOLD_MS KILL_AFTER_MS
# Run detached (setsid, output to a file): it does not wait for the second
# commit, which may block in the kernel until the orphaned fence is released.
# Starts `drm-harness --fence-source galcore --frame-layers 1 --hold-ms HOLD_MS
# fence-hold` in the background with setsid (log W/holder.log), checks the
# pid from $! with /proc/<pid>/comm, waits for label=fence-hold-start, then
# for the file W/go or KILL_AFTER_MS ms (by /proc/uptime), whichever comes
# first, saves the holder's fds and state and sends kill -9 to that pid only.
# 0.5 s and 2.5 s later it saves the killed pid's state, wchan and stack and
# every D-state task with its stack. Then it starts the second commit (fresh
# process, one-layer fence-hold with its own 1 s galcore fence, under
# timeout 300, log W/second.log) and 20 s later saves its state and the
# D-state tasks again. Times are /proc/uptime seconds.
W=$1; H=$2; K=$3
cd "$W" || exit 2
L=$W/run.log
D=/dev/dri/card1; C=HDMI-A-1
up() { cut -d' ' -f1 /proc/uptime; }
pstate() { # pid label
	echo "== $2 pid=$1 uptime=$(up)"
	if [ -d "/proc/$1" ]; then
		echo "comm=$(cat /proc/$1/comm 2>/dev/null)"
		grep -E '^(State|Threads):' /proc/$1/status 2>/dev/null
		echo "wchan=$(cat /proc/$1/wchan 2>/dev/null)"
		echo "-- stack"; cat /proc/$1/stack 2>/dev/null
		echo "-- fd"; ls -l /proc/$1/fd 2>/dev/null | sed 's/^.* \([0-9]*\) -> /\1 -> /'
	else
		echo "gone"
	fi
}
dtasks() {
	echo "== D-state tasks uptime=$(up)"
	for s in /proc/[0-9]*/stat; do
		p=${s#/proc/}; p=${p%/stat}
		st=$(sed 's/^.*) //' "$s" 2>/dev/null | cut -d' ' -f1)
		[ "$st" = D ] || continue
		echo "-- pid=$p comm=$(cat /proc/$p/comm 2>/dev/null) wchan=$(cat /proc/$p/wchan 2>/dev/null)"
		cat /proc/$p/stack 2>/dev/null
	done
	echo "== end"
}
echo "# date -u $(date -u '+%Y-%m-%dT%H:%M:%SZ') uptime=$(up)" > "$L"
setsid ./drm-harness --device $D --connector $C --profile generic \
	--fence-source galcore --frame-layers 1 --hold-ms "$H" fence-hold \
	> "$W/holder.log" 2>&1 < /dev/null &
pid=$!
echo "holder pid=$pid comm=$(cat /proc/$pid/comm 2>/dev/null) uptime=$(up)" >> "$L"
while ! grep -q "label=fence-hold-start" "$W/holder.log"; do
	kill -0 "$pid" 2>/dev/null || { echo "holder ended before the hold uptime=$(up)" >> "$L"; exit 1; }
	sleep 0.005
done
echo "hold-start seen uptime=$(up)" >> "$L"
pstate "$pid" holder-in-hold > "$W/holder-in-hold.txt" 2>&1
t0=$(up); i=0
while [ ! -e "$W/go" ] && awk -v a="$(up)" -v b="$t0" -v k="$K" 'BEGIN{exit !((a-b)*1000 < k)}'; do
	sleep 0.01; i=$((i+1))
done
c=$(cat /proc/$pid/comm 2>/dev/null)
[ "$c" = drm-harness ] || { echo "pid $pid comm=$c is not drm-harness, no kill uptime=$(up)" >> "$L"; exit 1; }
echo "kill-9 pid=$pid comm=$c uptime=$(up) date=$(date -u +%H:%M:%S) waited_ticks=$i go=$([ -e "$W/go" ] && echo yes || echo no)" >> "$L"
kill -9 "$pid"; echo "kill_rc=$? uptime=$(up)" >> "$L"
sleep 0.5
{ pstate "$pid" killed-after-0.5s; dtasks; } > "$W/kill-0.5s.txt" 2>&1
sleep 2
{ pstate "$pid" killed-after-2.5s; dtasks; } > "$W/kill-2.5s.txt" 2>&1
echo "second start uptime=$(up) date=$(date -u +%H:%M:%S)" >> "$L"
setsid timeout 300 ./drm-harness --device $D --connector $C --profile generic \
	--fence-source galcore --frame-layers 1 --hold-ms 1000 fence-hold \
	> "$W/second.log" 2>&1 < /dev/null &
tpid=$!
echo "second timeout pid=$tpid uptime=$(up)" >> "$L"
sleep 20
spid=$(pgrep -P "$tpid" 2>/dev/null | head -1)
{ pstate "$tpid" second-timeout-after-20s; pstate "${spid:-0}" second-harness-after-20s; pstate "$pid" killed-after-20s; dtasks; } > "$W/second-20s.txt" 2>&1
echo "second harness pid=${spid:-none} checked uptime=$(up) date=$(date -u +%H:%M:%S)" >> "$L"
echo "done uptime=$(up)" >> "$L"
