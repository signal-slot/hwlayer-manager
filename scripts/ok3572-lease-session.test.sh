#!/bin/sh
# Host test for ok3572-lease-session.sh: up, snapshot and down against stub
# binaries, a fake /etc/init.d/S49weston and a fake /proc and /sys under a
# temporary root (the ROOT variable). Nothing real is touched: no /etc, no
# /dev/dri, no debugfs, no board. The stubs are shell scripts that record their
# command line and environment and then exec sleep, so they answer SIGTERM.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
DRV=$HERE/ok3572-lease-session.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/ok3572sess.XXXXXX")
R=$T/root
P=$T/prefix
W=$T/run
kill_stubs() {
	for f in "$W"/*.pid; do
		[ -f "$f" ] && kill -KILL "$(cat "$f")" 2>/dev/null
	done
	return 0
}
trap 'kill_stubs; rm -rf "$T"' EXIT

mkdir -p "$R/etc/init.d" "$R/proc" "$R/sys/kernel/debug/dri/0" \
	"$R/sys/kernel/debug/dri/1" "$P/bin" "$P/lib" "$W/dlm" "$W/xdg"

# --- staged session directory (what the runbook stages before 'up') ---------
cat > "$W/dlm.toml" <<'X'
# stub lease config for the host test; the real one is the runbook's
[[lease]]
name = "hdmi"
connectors = ["HDMI-A-1"]
X
cat > "$W/weston-lease.ini" <<'X'
# stub Weston config for the host test
[core]
backend=drm-backend.so
X

# --- stub binaries ----------------------------------------------------------
# One socket per lease name, standing in for the drm-lease-manager sockets.
cat > "$T/mksocks" <<'X'
#!/bin/sh
python3 - "$1" <<'PY' 2>/dev/null && exit 0
import os
import socket
import sys
d = sys.argv[1]
for n in ("hdmi", "dsi"):
    s = socket.socket(socket.AF_UNIX)
    s.bind(os.path.join(d, n))
PY
: > "$1/hdmi"
: > "$1/dsi"
X
cat > "$P/bin/weston" <<X
#!/bin/sh
{
  echo "argv: \$*"
  echo "LD_LIBRARY_PATH: \${LD_LIBRARY_PATH:-unset}"
  echo "XDG_RUNTIME_DIR: \${XDG_RUNTIME_DIR:-unset}"
  echo "DLM_RUNTIME_PATH: \${DLM_RUNTIME_PATH:-unset}"
} >> "$T/weston-args.txt"
for a in "\$@"; do
  case "\$a" in --log=*) : > "\${a#--log=}";; esac
done
exec sleep 300
X
cat > "$W/drm-lease-manager" <<X
#!/bin/sh
{
  echo "argv: \$*"
  echo "DLM_RUNTIME_PATH: \${DLM_RUNTIME_PATH:-unset}"
} >> "$T/dlm-args.txt"
sh "$T/mksocks" "\$DLM_RUNTIME_PATH"
exec sleep 300
X
cat > "$W/drm-harness" <<X
#!/bin/sh
{
  echo "argv: \$*"
  echo "DLM_RUNTIME_PATH: \${DLM_RUNTIME_PATH:-unset}"
} >> "$T/harness-args.txt"
exec sleep 300
X
chmod +x "$P/bin/weston" "$T/mksocks" "$W/drm-lease-manager" "$W/drm-harness"

# --- fake factory Weston init script ----------------------------------------
# Its process is a fake /proc entry, because the driver reads /proc under ROOT.
cat > "$R/etc/init.d/S49weston" <<X
#!/bin/sh
echo "\$1" >> "$T/initd.log"
case "\$1" in
stop) rm -f "$R/proc/4242/comm" ;;
start) mkdir -p "$R/proc/4242"; echo weston > "$R/proc/4242/comm" ;;
esac
exit 0
X
chmod +x "$R/etc/init.d/S49weston"

# debugfs of a fake VOP2 card directory, for 'snapshot'
cat > "$R/sys/kernel/debug/dri/0/clients" <<'X'
             command  tgid dev master a   uid      magic
              weston   4242   0   y    y     0          0
X
echo "crtc[94]: video_port0" > "$R/sys/kernel/debug/dri/0/state"
echo "videop0@rk3572-vop2" > "$R/sys/kernel/debug/dri/1/name"
cat > "$R/sys/kernel/debug/dri/1/clients" <<'X'
             command  tgid dev master a   uid      magic
          drm-lease-manag   999   1   y    y     0          0
X

# the factory Weston is "running": the driver must see it stop
mkdir -p "$R/proc/4242"
echo weston > "$R/proc/4242/comm"

fail=0
chk() { printf '%s\n' "$1" | grep -Fq -- "$2" || { echo "FAIL: missing: $2"; fail=1; }; }

# run_drv ARGS...: the driver with the stub binaries and a short set of waits.
run_drv() {
	ROOT=$R START_WAIT=2 STOP_WAIT=3 RESTORE_WAIT=3 \
		DLM_BIN=$W/drm-lease-manager HARNESS_BIN=$W/drm-harness WESTON_BIN=$P/bin/weston \
		sh "$DRV" "$@"
}

# --- 1. up refuses to kill a weston it cannot be sure about -----------------
# A second weston entry the init script does not remove: under ROOT the driver
# must report it and stop, and never kill a pid of a fake root.
mkdir -p "$R/proc/4243"
echo weston > "$R/proc/4243/comm"
out=$(ROOT=$R START_WAIT=2 STOP_WAIT=2 RESTORE_WAIT=2 \
	DLM_BIN=$W/drm-lease-manager HARNESS_BIN=$W/drm-harness WESTON_BIN=$P/bin/weston \
	sh "$DRV" up "$P" "$W" 2>&1) && rc=0 || rc=$?
[ "$rc" = 1 ] || { echo "FAIL: leftover up exit $rc, wanted 1"; fail=1; }
chk "$out" "UP-FAILED factory-weston"
chk "$out" "not killing a pid found under ROOT"
[ ! -f "$W/dlm.pid" ] || { echo "FAIL: started dlm after a failed stop"; fail=1; }
[ ! -f "$W/weston.out" ] || { echo "FAIL: started weston after a failed stop"; fail=1; }
rm -f "$R/proc/4243/comm"
rm -f "$T/initd.log"
# the factory Weston is back for the real run (the fake stop removed it)
echo weston > "$R/proc/4242/comm"

# --- 2. up ------------------------------------------------------------------
out=$(run_drv up "$P" "$W" 2>&1) && rc=0 || rc=$?
[ "$rc" = 0 ] || { echo "FAIL: up exit $rc"; echo "$out"; fail=1; }
chk "$out" "STOP $R/etc/init.d/S49weston stop"
chk "$out" "STOPPED factory-weston"
chk "$out" "START dlm pid="
chk "$out" "START weston pid="
chk "$out" "START harness pid="
chk "$out" "DLM-SOCKETS dsi hdmi"
chk "$out" "UP-OK"
[ "$(cat "$T/initd.log")" = stop ] || { echo "FAIL: init script calls: $(cat "$T/initd.log")"; fail=1; }
[ ! -e "$R/proc/4242/comm" ] || { echo "FAIL: the factory weston entry survived the stop"; fail=1; }
for n in dlm weston harness; do
	[ -f "$W/$n.pid" ] || { echo "FAIL: no pid file for $n"; fail=1; continue; }
	p=$(cat "$W/$n.pid")
	kill -0 "$p" 2>/dev/null || { echo "FAIL: $n pid $p is not running"; fail=1; }
done
chk "$(cat "$T/dlm-args.txt")" "argv: --config $W/dlm.toml -v -u 1 /dev/dri/card0"
chk "$(cat "$T/dlm-args.txt")" "DLM_RUNTIME_PATH: $W/dlm"
chk "$(cat "$T/weston-args.txt")" "argv: --drm-lease=dsi --config=$W/weston-lease.ini --renderer=pixman --log=$W/weston-lease.log"
chk "$(cat "$T/weston-args.txt")" "LD_LIBRARY_PATH: $P/lib:$P/lib/libweston-15"
chk "$(cat "$T/weston-args.txt")" "XDG_RUNTIME_DIR: $W/xdg"
chk "$(cat "$T/weston-args.txt")" "DLM_RUNTIME_PATH: $W/dlm"
chk "$(cat "$T/harness-args.txt")" "argv: --source dlm --lease hdmi --seconds 600 two-planes"
chk "$(cat "$T/harness-args.txt")" "DLM_RUNTIME_PATH: $W/dlm"
for f in dlm.log weston.out harness.log; do
	[ -f "$W/$f" ] || { echo "FAIL: no $f"; fail=1; }
done

# --- 3. snapshot, with the snapshot script and with the inline fallback -----
out=$(ROOT=$R sh "$DRV" snapshot "$W" 2>&1) && rc=0 || rc=$?
[ "$rc" = 0 ] || { echo "FAIL: snapshot exit $rc"; echo "$out"; fail=1; }
snap=$(printf '%s\n' "$out" | sed -n 's|^SNAPSHOT ||p')
[ -f "$snap" ] || { echo "FAIL: snapshot file $snap not written"; fail=1; }
body=$(cat "$snap")
chk "$body" "=== snapshot script"
chk "$body" "=== clients"
chk "$body" "weston   4242"
chk "$body" "=== drm cards"
chk "$body" "name=videop0@rk3572-vop2"
chk "$body" "drm-lease-manag"
chk "$body" "=== dlm entries"
chk "$body" "entry hdmi"

out=$(ROOT=$R SNAPSHOT_SH=$T/no-such-script.sh sh "$DRV" snapshot "$W" 2>&1) && rc=0 || rc=$?
[ "$rc" = 0 ] || { echo "FAIL: inline snapshot exit $rc"; echo "$out"; fail=1; }
snap2=$(printf '%s\n' "$out" | sed -n 's|^SNAPSHOT ||p')
[ "$snap2" != "$snap" ] || { echo "FAIL: the second snapshot overwrote the first"; fail=1; }
body2=$(cat "$snap2")
chk "$body2" "no snapshot script at $T/no-such-script.sh"
chk "$body2" "=== drm cards"
chk "$body2" "name=videop0@rk3572-vop2"
chk "$body2" "drm-lease-manag"
chk "$body2" "=== dlm entries"
chk "$body2" "entry dsi"

# --- 4. down ----------------------------------------------------------------
out=$(run_drv down "$W" 2>&1) && rc=0 || rc=$?
echo "--- stubbed down"
printf '%s\n' "$out"
[ "$rc" = 0 ] || { echo "FAIL: down exit $rc"; echo "$out"; fail=1; }
chk "$out" "STOPPED harness pid="
chk "$out" "STOPPED weston pid="
chk "$out" "STOPPED dlm pid="
chk "$out" "HOLDERS 0"
last=$(printf '%s\n' "$out" | tail -n 1)
[ "$last" = "DOWN-OK" ] || { echo "FAIL: last line is '$last', wanted DOWN-OK"; fail=1; }
printf '%s\n' "$out" | grep -Fq "RESTORE-OK" || { echo "FAIL: no RESTORE-OK"; fail=1; }
calls=$(tr '\n' ' ' < "$T/initd.log" | sed 's/ *$//')
[ "$calls" = "stop start" ] || { echo "FAIL: init script calls: $calls"; fail=1; }
[ -e "$R/proc/4242/comm" ] || { echo "FAIL: the fake init script did not start weston"; fail=1; }
for n in dlm weston harness; do
	[ ! -f "$W/$n.pid" ] || { echo "FAIL: $n.pid left behind"; fail=1; }
	p=$(printf '%s\n' "$out" | sed -n "s|^STOPPED $n pid=||p")
	[ -n "$p" ] && ! kill -0 "$p" 2>/dev/null ||
		{ echo "FAIL: $n (pid $p) still runs after down"; fail=1; }
done
for f in dlm.log weston.out harness.log weston-lease.log; do
	[ ! -e "$W/$f" ] || { echo "FAIL: $f left behind"; fail=1; }
done
[ ! -e "$W/snapshot-"*.txt ] || { echo "FAIL: a snapshot was left behind"; fail=1; }
[ -f "$W/dlm.toml" ] || { echo "FAIL: the staged dlm.toml was removed"; fail=1; }
[ -f "$W/weston-lease.ini" ] || { echo "FAIL: the staged weston-lease.ini was removed"; fail=1; }
[ -x "$W/drm-lease-manager" ] || { echo "FAIL: the staged drm-lease-manager was removed"; fail=1; }
[ -x "$P/bin/weston" ] || { echo "FAIL: the prefix weston was removed"; fail=1; }

# --- 5. down with nothing running still restores ----------------------------
out=$(run_drv down "$W" 2>&1) && rc=0 || rc=$?
[ "$rc" = 0 ] || { echo "FAIL: second down exit $rc"; echo "$out"; fail=1; }
chk "$out" "SKIP harness (no pid file)"
chk "$out" "RESTORE-OK"

[ $fail = 0 ] && echo PASS
exit $fail