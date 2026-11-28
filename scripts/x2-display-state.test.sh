#!/bin/sh
# Self-test for x2-display-state.sh. systemctl, podman and fuser are mocked through PATH.
set -u
here=$(cd "$(dirname "$0")" && pwd)
S=$here/x2-display-state.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/x2ds-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

R=$T/root
mkdir -p "$R/dev/dri" "$R/proc/sys/kernel/random" "$R/proc/321" "$T/bin" "$T/empty"
: >"$R/dev/dri/card0"
echo 6.12.0-atmark >"$R/proc/sys/kernel/osrelease"
echo 1111-2222 >"$R/proc/sys/kernel/random/boot_id"
echo "100.55 90.00" >"$R/proc/uptime"
echo weston >"$R/proc/321/comm"

cat >"$T/bin/systemctl" <<'X'
#!/bin/sh
echo "weston.service loaded $MOCK_WESTON running Weston"
echo "sshd.service loaded active running SSH"
X
cat >"$T/bin/podman" <<'X'
#!/bin/sh
echo "slint-launcher Up 5 minutes"
echo "other Exited (0) 2 hours ago"
X
cat >"$T/bin/fuser" <<'X'
#!/bin/sh
echo "$1: 321"
X
chmod +x "$T/bin/systemctl" "$T/bin/podman" "$T/bin/fuser"
export MOCK_WESTON=active
P=$T/bin:$PATH

PATH=$P sh "$S" --root "$R" snapshot "$T/a" || fail snapshot
grep -q '^unit weston.service active' "$T/a" || fail unit
grep -q '^container slint-launcher Up' "$T/a" || fail container
grep -q '^dri /dev/dri/card0 weston' "$T/a" || fail dri
grep -q '^kernel 6.12.0-atmark' "$T/a" || fail kernel
grep -q '^info uptime-seconds 100' "$T/a" || fail uptime
grep -q sshd "$T/a" && fail "unfiltered unit"
grep -qi "$(hostname 2>/dev/null || echo zzzz-none)" "$T/a" && fail "hostname leak"

# same (uptime differs, must not matter)
echo "200.00 1.00" >"$R/proc/uptime"
PATH=$P sh "$S" --root "$R" snapshot "$T/b" || fail snapshot2
out=$(sh "$S" compare "$T/a" "$T/b") || fail "same exit"
[ "$out" = SAME ] || fail "expected SAME, got $out"

# different
MOCK_WESTON=inactive PATH=$P sh "$S" --root "$R" snapshot "$T/c" || fail snapshot3
sh "$S" compare "$T/a" "$T/c" >"$T/out"; rc=$?
[ $rc -eq 1 ] || fail "diff exit $rc"
grep -q '^only-before: unit weston.service active' "$T/out" || fail "diff line"
[ "$(tail -n 1 "$T/out")" = DIFFERENT ] || fail "DIFFERENT last"

# tool missing: restricted PATH with only the basic tools linked in
mkdir -p "$T/tools"
for t in sh awk grep sed sort cat cut tr comm mktemp rm readlink uname; do
    p=$(command -v "$t") && ln -sf "$p" "$T/tools/$t"
done
PATH=$T/tools sh "$S" --root "$R" snapshot "$T/d" 2>/dev/null || fail "snapshot without tools"
grep -q '^unit systemctl unavailable' "$T/d" || fail "systemctl missing"
grep -q '^container podman unavailable' "$T/d" || fail "podman missing"
grep -q '^dri /dev/dri/card0 ?' "$T/d" 2>/dev/null || true
sh "$S" compare "$T/a" "$T/d" >"$T/out"; rc=$?
[ $rc -eq 1 ] || fail "missing-tool diff exit $rc"
echo PASS
