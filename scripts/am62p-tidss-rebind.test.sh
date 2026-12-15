#!/bin/sh
# Host test for am62p-tidss-rebind.sh with a stub ssh on PATH. No board.
here=$(cd "$(dirname "$0")" && pwd)
script=$here/am62p-tidss-rebind.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/tidss-rebind-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM
mkdir "$T/bin"
# stub ssh: logs the remote command, answers by content
cat > "$T/bin/ssh" <<'EOS'
#!/bin/sh
for a; do last=$a; done
printf '%s\n----\n' "$last" >> "$STUB_LOG"
case $last in
*'drivers/tidss/'\**) echo "fake-dss-device" ;;
*'wc -l'*) echo 10 ;;
*"> /sys/bus/platform/drivers/tidss/unbind"*) exit "${STUB_UNBIND_RC:-0}" ;;
*"> /sys/bus/platform/drivers/tidss/bind"*) exit "${STUB_BIND_RC:-0}" ;;
*'tail -n +'*) echo "tidss: fake line" ;;
*'for d in /sys/class/drm'*'echo "${d##*/} '*|*'echo "\${d##*/} '*) echo "card0-HDMI-A-1 connected"; echo "card0-DSI-1 disconnected" ;;
esac
exit 0
EOS
chmod +x "$T/bin/ssh"
export STUB_LOG=$T/log PATH=$T/bin:$PATH
unset SSH AM62P_SSH_DEST
fails=0
check() { d=$1; shift; if "$@"; then echo "ok   $d"; else echo "FAIL $d"; fails=$((fails + 1)); fi; }
run() { : > "$STUB_LOG"; sh "$script" "$@" > "$T/out" 2> "$T/err"; rc=$?; }
has() { grep -q -e "$1" "$T/out"; }
nolog() { [ ! -s "$STUB_LOG" ]; }

run --dry-run
check "dry-run exit 0" [ $rc -eq 0 ]
check "dry-run prints unbind" has 'DRYRUN \[unbind\].*drivers/tidss/unbind'
check "dry-run prints bind" has 'DRYRUN \[bind\].*drivers/tidss/bind'
check "dry-run runs nothing" nolog
check "dry-run no stop by default" sh -c "! grep -q 'systemctl' '$T/out'"
run --dry-run --stop-unit weston.service --stop-unit x@y.service -o "$T/none"
check "dry-run stop units" sh -c "grep -c 'systemctl stop' '$T/out' | grep -qx 2"
check "dry-run creates no dir" [ ! -e "$T/none" ]
for bad in "--bogus" "--timeout 0" "--timeout x" "--wait" "-o" "--stop-unit" "a b"; do
	run --dry-run $bad
	check "usage: $bad" [ $rc -eq 2 ]
done
run --stop-unit 'a;b' --dry-run
check "unit name injection refused" [ $rc -eq 2 ]
run
check "no destination: usage" [ $rc -eq 2 ]
check "no destination: no ssh" nolog

AM62P_SSH_DEST=secret-dest-xyz run -o "$T/o"
check "real run exit 0" [ $rc -eq 0 ]
check "UNBIND ok" has '^REBIND UNBIND ok$'
check "BIND ok" has '^REBIND BIND ok$'
check "connector line" has '^REBIND CONNECTOR HDMI-A-1 connected$'
check "second connector" has '^REBIND CONNECTOR DSI-1 disconnected$'
check "device name used" grep -q "echo 'fake-dss-device'" "$STUB_LOG"
check "raw dir saved" [ -s "$T/o/state-before.txt" ]
check "dest never printed" sh -c "! grep -q secret-dest-xyz '$T/out' '$T/err' '$T/o'/*"
check "no reboot/modprobe/boot in cmds" sh -c "! grep -Eq 'reboot|modprobe|rmmod|insmod|fw_setenv|ostree|bootctl' '$STUB_LOG'"
STUB_UNBIND_RC=124 AM62P_SSH_DEST=d run
check "unbind fail" has '^REBIND UNBIND FAIL$'
check "bind still tried" has '^REBIND BIND ok$'
check "fail exit 1" [ $rc -eq 1 ]
STUB_BIND_RC=1 AM62P_SSH_DEST=d run
check "bind fail" has '^REBIND BIND FAIL$'
AM62P_SSH_DEST=d run --stop-unit w.service
check "stop unit runs" grep -q 'systemctl stop w.service' "$STUB_LOG"
[ "$fails" -eq 0 ] && echo "all ok" || { echo "$fails failed"; exit 1; }
