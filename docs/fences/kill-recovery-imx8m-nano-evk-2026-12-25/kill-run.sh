#!/bin/sh
# Board-side helper for the Q7 kill-during-hold run on galcore (i.MX 8M Nano
# EVK, imx-drm, one plane, one-layer frames). Adapted from
# docs/fences/kill-recovery-armadillo-x2-2026-12-24/kill-run.sh. Same steps;
# added: this kernel has debugfs, so the DRM state (dri/1/state and
# dri/1/framebuffer) is read at every capture point. drm_state_info takes
# drm_modeset_lock_all, so each read runs in the background into its own file
# (dbg-<label>-state.txt) and appends "read-done uptime=" when it returns; a
# read that blocks behind a stuck commit stays without that line.
#   sh kill-run.sh W HOLD_MS KILL_AFTER_MS
# Run detached (setsid, output to a file): it does not wait for the second
# commit, which may block in the kernel until the orphaned fence is released.
W=$1; H=$2; K=$3
cd "$W" || exit 2
L=$W/run.log
D=/dev/dri/card1; C=HDMI-A-1
G=/sys/kernel/debug/dri/1
up() { cut -d' ' -f1 /proc/uptime; }
dbg() { # label: background debugfs reads
	( echo "# state read start uptime=$(up)"; cat $G/state 2>&1; echo "read-done uptime=$(up)" ) > "$W/dbg-$1-state.txt" 2>&1 &
	( echo "# framebuffer read start uptime=$(up)"; cat $G/framebuffer 2>&1; echo "read-done uptime=$(up)" ) > "$W/dbg-$1-framebuffer.txt" 2>&1 &
}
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
dbg 0-before-hold; sleep 1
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
sleep 1; dbg 1-in-hold; sleep 1
echo "in-hold debugfs read started uptime=$(up)" >> "$L"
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
dbg 2-after-kill-0.5s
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
{ pstate "$tpid" second-after-20s; pstate "${spid:-0}" second-child-after-20s; pstate "$pid" killed-after-20s; dtasks; } > "$W/second-20s.txt" 2>&1
dbg 3-second-after-20s
echo "second checked pid=$tpid child=${spid:-none} uptime=$(up) date=$(date -u +%H:%M:%S)" >> "$L"
echo "done uptime=$(up)" >> "$L"
