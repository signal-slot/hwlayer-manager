#!/bin/sh
# Self-test for am62p-state-snapshot.sh (fixtures under $TMPDIR).
set -u
here=$(cd "$(dirname "$0")" && pwd)
S=$here/am62p-state-snapshot.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/snap.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

R=$T/root
mkdir -p "$R/sys/class/remoteproc/remoteproc0" "$R/sys/bus/platform/drivers/tidss" \
    "$R/sys/bus/platform/drivers/omap-rproc" "$R/sys/bus/platform/drivers/other" \
    "$R/sys/class/drm/card0-HDMI-A-1" "$R/proc" "$R/etc"
echo r5f >"$R/sys/class/remoteproc/remoteproc0/name"
echo offline >"$R/sys/class/remoteproc/remoteproc0/state"
echo fw.elf >"$R/sys/class/remoteproc/remoteproc0/firmware"
ln -s /x "$R/sys/bus/platform/drivers/tidss/30200000.dss"
ln -s /x "$R/sys/bus/platform/drivers/omap-rproc/78000000.r5f"
ln -s /x "$R/sys/bus/platform/drivers/other/11111111.foo"
echo connected >"$R/sys/class/drm/card0-HDMI-A-1/status"
echo "console=tty0 ostree=/ostree/boot.1/torizon/abc/0 root=x" >"$R/proc/cmdline"
printf 'ID=torizon\nVERSION_ID=7.0\nHOSTNAME=secret\n' >"$R/etc/os-release"
cat >"$T/sysctl" <<'X'
#!/bin/sh
echo "docker.service loaded active running Docker"
echo "weston.service loaded inactive dead Weston"
echo "sshd.service loaded active running SSH"
X
cat >"$T/dock" <<'X'
#!/bin/sh
echo portainer
X
chmod +x "$T/sysctl" "$T/dock"
export STATE_SYSTEMCTL=$T/sysctl STATE_DOCKER=$T/dock

sh "$S" --root "$R" snapshot "$T/a" || fail snapshot
sh "$S" --root "$R" snapshot "$T/b" || fail snapshot2
grep -q 'unit docker.service active' "$T/a" || fail unit
grep -q 'container portainer' "$T/a" || fail container
grep -q 'driver tidss bound dss' "$T/a" || fail driver
if grep -q 'sshd\|11111111\|secret\|30200000' "$T/a"; then fail "leak or unfiltered"; fi
out=$(sh "$S" compare "$T/a" "$T/b") || fail "identical pair"
[ "$out" = SAME ] || fail "expected SAME"

rm "$R/sys/bus/platform/drivers/tidss/30200000.dss"
sh "$S" --root "$R" snapshot "$T/c"
sh "$S" compare "$T/a" "$T/c" >"$T/out"; rc=$?
[ $rc -eq 1 ] || fail "diff exit $rc"
grep -q 'driver tidss bound' "$T/out" || fail "diff content"

# --- m4boot, firmware names and firmware files ---
mkdir -p "$T/bin" "$R/lib/firmware"
cat >"$T/bin/fw_printenv" <<'X'
#!/bin/sh
echo "m4boot=$(cat "$FAKE_M4BOOT")"
X
chmod +x "$T/bin/fw_printenv"
echo ';' >"$T/m4"; export FAKE_M4BOOT=$T/m4
echo blob >"$R/lib/firmware/other.bin"
snap() { PATH="$T/bin:$PATH" sh "$S" --root "$R" snapshot "$1" || fail "snapshot $1"; }
snap "$T/d1"; snap "$T/d2"
grep -q '^m4boot ;$' "$T/d1" || fail "m4boot not recorded"
grep -q '^remoteproc name=r5f state=offline firmware=fw.elf$' "$T/d1" || fail "rproc line"
if grep -q other.bin "$T/d1"; then fail "unrelated firmware file listed"; fi
[ "$(sh "$S" compare "$T/d1" "$T/d2")" = SAME ] || fail "case 1: identical"

echo 'run m4_start' >"$T/m4"; snap "$T/d3"
sh "$S" compare "$T/d1" "$T/d3" >/dev/null; [ $? -eq 1 ] || fail "case 2: m4boot change passed"
echo ';' >"$T/m4"

echo img >"$R/lib/firmware/am62p_r5f_test.elf"
snap "$T/d4"
grep -q '^fwfile /lib/firmware/am62p_r5f_test.elf 4 ' "$T/d4" || fail "fwfile line"
sh "$S" compare "$T/d1" "$T/d4" >/dev/null; [ $? -eq 1 ] || fail "case 3: left-behind file passed"
rm "$R/lib/firmware/am62p_r5f_test.elf"
echo changed >"$R/lib/firmware/other.bin"
snap "$T/d5"; [ "$(sh "$S" compare "$T/d1" "$T/d5")" = SAME ] || fail "unrelated file changed result"

echo other.elf >"$R/sys/class/remoteproc/remoteproc0/firmware"
snap "$T/d6"
sh "$S" compare "$T/d1" "$T/d6" >/dev/null; [ $? -eq 1 ] || fail "case 4: firmware name change passed"
echo fw.elf >"$R/sys/class/remoteproc/remoteproc0/firmware"

mkdir -p "$R/sys/module/firmware_class/parameters"
echo /tmp/x >"$R/sys/module/firmware_class/parameters/path"
snap "$T/d7"
sh "$S" compare "$T/d1" "$T/d7" >/dev/null; [ $? -eq 1 ] || fail "fwpath change passed"
rm -r "$R/sys/module"

STATE_FW_PRINTENV=no-such-fw-printenv sh "$S" --root "$R" snapshot "$T/u1" || fail "case 5: snapshot failed"
STATE_FW_PRINTENV=no-such-fw-printenv sh "$S" --root "$R" snapshot "$T/u2" || fail "case 5b"
grep -q '^m4boot unavailable$' "$T/u1" || fail "case 5: not unavailable"
[ "$(sh "$S" compare "$T/u1" "$T/u2")" = SAME ] || fail "case 5: unavailable pair"
if grep -q 'fw_set' "$S"; then fail "script mentions the env writer"; fi
echo PASS
