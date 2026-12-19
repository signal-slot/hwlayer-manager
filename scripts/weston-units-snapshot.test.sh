#!/bin/sh
# Self-test for weston-units-snapshot.sh (PATH stubs and a fixture root under $TMPDIR).
set -u
here=$(cd "$(dirname "$0")" && pwd)
S=$here/weston-units-snapshot.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/wus.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

R=$T/root
mkdir -p "$R/proc/100/fd" "$R/proc/200/fd" "$R/run/user/1000" "$T/bin" "$T/nobin"
echo weston >"$R/proc/100/comm"; echo weston >"$R/proc/200/comm"
ln -s /dev/dri/card0 "$R/proc/100/fd/5"
ln -s /dev/dri/renderD128 "$R/proc/200/fd/6"
ln -s /dev/null "$R/proc/200/fd/7"
touch "$R/run/user/1000/wayland-1" "$R/run/user/1000/wayland-1.lock" "$R/run/user/1000/bus"
# state file: one "unit prop value" per line; absent unit -> not-found
cat >"$T/state" <<'X'
weston ActiveState inactive
weston SubState dead
weston UnitFileState enabled
seatd-weston ActiveState inactive
seatd-weston SubState dead
seatd-weston UnitFileState static
X
cat >"$T/bin/systemctl" <<'X'
#!/bin/sh
case $1 in
get-default) echo graphical.target; exit 0 ;;
show)
    p=$3; u=$6
    if [ "$p" = LoadState ]; then
        grep -q "^$u " "$FAKE_STATE" && echo loaded || echo not-found
        exit 0
    fi
    sed -n "s/^$u $p //p" "$FAKE_STATE"
    ;;
*) exit 1 ;;
esac
X
chmod +x "$T/bin/systemctl"
export FAKE_STATE=$T/state
snap() { PATH="$T/bin:$PATH" sh "$S" --root "$R" snapshot "$@" || fail "snapshot $1"; }

snap "$T/a" weston seatd-weston greetd
snap "$T/b" weston seatd-weston greetd
grep -qx 'unit weston ActiveState inactive' "$T/a" || fail "active state"
grep -qx 'unit weston UnitFileState enabled' "$T/a" || fail "unit file state"
grep -qx 'unit greetd missing' "$T/a" || fail "missing unit"
grep -qx 'default-target graphical.target' "$T/a" || fail "default target"
grep -qx 'dri-holder weston' "$T/a" || fail "dri holder"
[ "$(grep -c '^dri-holder' "$T/a")" = 1 ] || fail "holders not de-duplicated"
grep -qx 'run-user wayland-1' "$T/a" || fail "wayland socket"
if grep -q '/\|1000\|bus\|[0-9]\{3\}' "$T/a"; then fail "path, pid or unrelated entry leaked"; fi
LC_ALL=C sort -c "$T/a" || fail "not sorted"
out=$(sh "$S" compare "$T/a" "$T/b") || fail "identical pair"
[ "$out" = SAME ] || fail "expected SAME"

# default unit list
snap "$T/d"
grep -qx 'unit weston-graphical-session missing' "$T/d" || fail "default units"

# changed unit state
sed 's/^weston ActiveState inactive/weston ActiveState active/' "$T/state" >"$T/state2"
FAKE_STATE=$T/state2 snap "$T/c" weston seatd-weston greetd
sh "$S" compare "$T/a" "$T/c" >"$T/out"; rc=$?
[ $rc -eq 1 ] || fail "changed state exit $rc"
grep -q 'ActiveState' "$T/out" || fail "diff content"

# missing unit appears/disappears
grep -v '^seatd-weston ' "$T/state" >"$T/state3"
FAKE_STATE=$T/state3 snap "$T/m" weston seatd-weston greetd
grep -qx 'unit seatd-weston missing' "$T/m" || fail "missing line"
sh "$S" compare "$T/a" "$T/m" >/dev/null; [ $? -eq 1 ] || fail "missing unit passed"

# left-over holder / socket
ln -s /dev/dri/card1 "$R/proc/100/fd/8"
mkdir -p "$R/proc/300/fd"; echo foot >"$R/proc/300/comm"; ln -s /dev/dri/card0 "$R/proc/300/fd/3"
snap "$T/h" weston seatd-weston greetd
sh "$S" compare "$T/a" "$T/h" >/dev/null; [ $? -eq 1 ] || fail "new holder passed"
rm -r "$R/proc/300"; rm "$R/proc/100/fd/8" "$R/run/user/1000/wayland-1"
snap "$T/s" weston seatd-weston greetd
sh "$S" compare "$T/a" "$T/s" >/dev/null; [ $? -eq 1 ] || fail "socket gone passed"

# systemctl missing: no failure, 'unavailable'
SH=$(command -v sh); mkdir -p "$T/sbin"
for t in sh sed grep tr sort readlink cat diff dirname; do
    p=$(command -v $t) && ln -sf "$p" "$T/sbin/$t"
done
PATH="$T/sbin" "$SH" "$S" --root "$R" snapshot "$T/u1" weston greetd || fail "no systemctl: snapshot failed"
PATH="$T/sbin" "$SH" "$S" --root "$R" snapshot "$T/u2" weston greetd || fail "no systemctl 2"
grep -qx 'unit weston unavailable' "$T/u1" || fail "unit unavailable"
grep -qx 'default-target unavailable' "$T/u1" || fail "target unavailable"
[ "$(sh "$S" compare "$T/u1" "$T/u2")" = SAME ] || fail "unavailable pair"
sh "$S" compare "$T/a" "$T/u1" >/dev/null; [ $? -eq 1 ] || fail "unavailable vs real passed"

# no root: proc/run absent
snap_nr() { PATH="$T/bin:$PATH" sh "$S" --root "$T/none" snapshot "$T/n" weston || fail "no root"; }
snap_nr
grep -qx 'dri-holder unavailable' "$T/n" || fail "dri unavailable"
grep -qx 'run-user unavailable' "$T/n" || fail "run unavailable"
echo PASS
