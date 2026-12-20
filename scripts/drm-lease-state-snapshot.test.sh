#!/bin/sh
# Host test for drm-lease-state-snapshot.sh on a synthetic fake root.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-/tmp}/dlmsnap.XXXXXX")
trap 'rm -rf "$T"' EXIT
R=$T/root
mkdir -p "$R/sys/class/drm/card0-DSI-1" "$R/sys/class/drm/card0-HDMI-A-1" \
    "$R/sys/kernel/debug/dri/0" "$R/proc/100/fd" "$R/proc/200/fd" \
    "$R/proc/300/fd" "$R/run/dlm"
echo connected > "$R/sys/class/drm/card0-DSI-1/status"
echo enabled > "$R/sys/class/drm/card0-DSI-1/enabled"
echo connected > "$R/sys/class/drm/card0-HDMI-A-1/status"
echo disabled > "$R/sys/class/drm/card0-HDMI-A-1/enabled"
cat > "$R/sys/kernel/debug/dri/0/state" <<'X'
plane[59]: Esmart0-win0
	crtc=video_port0
	fb=6554
		allocated by = weston
	crtc-pos=1844x1080+38+0
	rotation=1
crtc[94]: video_port0
	enable=1
	active=1
	self_refresh_active=0
X
cat > "$R/sys/kernel/debug/dri/0/clients" <<'X'
             command  tgid dev master a   uid      magic
              weston   100   0   y    y     0          0
X
printf weston > "$R/proc/100/comm"; printf '/usr/bin/weston\0--x\0' > "$R/proc/100/cmdline"
printf drm-lease-manag > "$R/proc/200/comm"; printf 'drm-lease-manager\0' > "$R/proc/200/cmdline"
printf sshd > "$R/proc/300/comm"; printf 'sshd\0' > "$R/proc/300/cmdline"
ln -s /dev/dri/card0 "$R/proc/100/fd/7"
ln -s /dev/null "$R/proc/300/fd/3"
python3 -c "import socket;s=socket.socket(socket.AF_UNIX);s.bind('$R/run/dlm/dlm.sock')" 2>/dev/null || : > "$R/run/dlm/dlm.sock"

before=$(find "$T" | sort | wc -l)
out=$(DLM_RUNTIME_PATH=/run/dlm sh "$HERE/drm-lease-state-snapshot.sh" "$R")
after=$(find "$T" | sort | wc -l)
[ "$before" = "$after" ] || { echo "FAIL: wrote files"; exit 1; }

fail=0
chk() { printf '%s\n' "$out" | grep -Fq -- "$1" || { echo "FAIL: missing: $1"; fail=1; }; }
nochk() { ! printf '%s\n' "$out" | grep -Fq -- "$1" || { echo "FAIL: unexpected: $1"; fail=1; }; }
for h in date processes connectors "debugfs state" clients holders "dlm sockets"; do chk "=== $h"; done
chk "pid=100 comm=weston"
chk "pid=200 comm=drm-lease-manag"
nochk "comm=sshd"
chk "card0-DSI-1 status=connected enabled=enabled"
chk "card0-HDMI-A-1 status=connected enabled=disabled"
chk "plane[59]: Esmart0-win0"
chk "fb=6554"
chk "crtc-pos=1844x1080+38+0"
chk "allocated by = weston"
chk "enable=1"
nochk "rotation"
nochk "self_refresh"
chk "              weston   100   0   y    y     0          0"
chk "HOLDER pid=100 comm=weston fd=7"
nochk "HOLDER pid=300"
chk "path=/run/dlm"
chk "socket dlm.sock"
# empty root degrades without error
e=$(sh "$HERE/drm-lease-state-snapshot.sh" "$T/empty") || { echo "FAIL: empty root"; fail=1; }
printf '%s\n' "$e" | grep -Fq "unavailable" || { echo "FAIL: empty root unavailable"; fail=1; }
[ $fail = 0 ] && echo "PASS"
exit $fail
