#!/bin/sh
# Offline self-test for stm32mp257-state-snapshot.sh (ssh stub, no board).
set -u
here=$(cd "$(dirname "$0")" && pwd)
S=$here/stm32mp257-state-snapshot.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/stm32snap.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

# Stub ssh: logs the remote command, answers per command, honours STUB_MODE.
cat >"$T/ssh" <<'X'
#!/bin/sh
shift
echo "$1" >>"$STUB_LOG"
case $1 in
'uname -r') echo 6.6.78-stub ;;
*debug/dri*)
    if [ "${STUB_MODE:-}" = nodebugfs ]; then echo "# debugfs state not readable"; exit 1; fi
    echo "== dri/0/state"; echo "plane[34]: stub" ;;
*"modetest -c"*) echo "connector 32 DSI-1" ;;
*"modetest -p"*) echo "plane 34" ;;
*/sys/class/drm*) echo "card0-DSI-1 connected" ;;
systemctl*) echo active; echo active ;;
dmesg*) echo "[1.0] stm32-ltdc stub" ;;
*) echo "?"; exit 1 ;;
esac
X
chmod +x "$T/ssh"
export STUB_LOG=$T/log STM32MP257_SSH=$T/ssh STM32MP257_SSH_TARGET=stubuser@stubhost

sh "$S" "$T/o1" || fail "snapshot"
for f in host-utc uname drm-debugfs modetest-connectors modetest-planes connectors services dmesg; do
    [ -s "$T/o1/$f.txt" ] || fail "missing section $f"
done
grep -q 6.6.78-stub "$T/o1/uname.txt" || fail uname
grep -q 'plane\[34\]' "$T/o1/drm-debugfs.txt" || fail debugfs
grep -q 'ltdc' "$T/o1/dmesg.txt" || fail dmesg
grep -Eq '^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z$' "$T/o1/host-utc.txt" || fail utc
[ "$(grep -c active "$T/o1/services.txt")" = 2 ] || fail services
[ "$(wc -l <"$T/log")" = 7 ] || fail "expected 7 ssh calls"

# Read-only: no remote command may stop, write or load anything.
if grep -Eq 'systemctl +(stop|start|restart|disable|enable|mask|kill)|rm |mv |tee|modprobe|insmod|reboot|mount |chmod|kill|crc/data' "$T/log"; then
    fail "mutating remote command"
fi
grep -q 'systemctl is-active weston-graphical-session seatd-weston' "$T/log" || fail "is-active command"
if grep -rq 'stubhost\|stubuser' "$T/o1"; then fail "target leaked"; fi

# Degraded: debugfs unreadable -> marker, exit 1, other sections kept.
STUB_MODE=nodebugfs sh "$S" "$T/o2"; rc=$?
[ $rc -eq 1 ] || fail "degraded rc=$rc"
grep -q 'unavailable' "$T/o2/drm-debugfs.txt" || fail "unavailable marker"
[ -s "$T/o2/uname.txt" ] || fail "other sections kept"

# Usage errors.
sh "$S" 2>/dev/null; [ $? -eq 2 ] || fail "no args"
(unset STM32MP257_SSH_TARGET; sh "$S" "$T/o3" 2>/dev/null; [ $? -eq 2 ]) || fail "no target"
echo PASS
