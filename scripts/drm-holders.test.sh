#!/bin/sh
# Test drm-holders.sh against a fake /proc tree. Never reads real /dev/dri.
set -u
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d) || exit 1
trap 'chmod -R u+rwx "$T" 2>/dev/null; rm -rf "$T"' EXIT
fail=0
check() { # name, text, pattern
    if ! printf '%s\n' "$2" | grep -Eq -e "$3"; then echo "FAIL: $1"; echo "$2"; fail=1; fi
}
nocheck() {
    if printf '%s\n' "$2" | grep -Eq -e "$3"; then echo "FAIL: $1"; echo "$2"; fail=1; fi
}

mkdir -p "$T/dev/dri" "$T/proc/100/fd" "$T/proc/200/fd" "$T/proc/300/fd" "$T/proc/abc"
echo weston > "$T/proc/100/comm"
echo cat > "$T/proc/200/comm"
echo other > "$T/proc/300/comm"
ln -s "$T/dev/dri/card0" "$T/proc/100/fd/5"
ln -s "$T/dev/dri/card0" "$T/proc/100/fd/6"
ln -s "$T/dev/dri/renderD128" "$T/proc/100/fd/7"
ln -s "$T/dev/null" "$T/proc/200/fd/3"
ln -s "$T/dev/dri/card1" "$T/proc/300/fd/4"
chmod 000 "$T/proc/300/fd"

out=$(sh "$here/drm-holders.sh" --proc "$T/proc" --debugfs "$T/nodebugfs")
check card0 "$out" '^HOLDER date=[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z node=card0 pid=100 comm=weston$'
check render "$out" '^HOLDER date=[^ ]+ node=renderD128 pid=100 comm=weston$'
[ "$(printf '%s\n' "$out" | grep -c 'node=card0 pid=100')" -eq 1 ] || { echo "FAIL: dedupe"; fail=1; }
nocheck nonholder "$out" 'pid=200'
nocheck none "$out" '^HOLDER none'
check debugfs-note "$out" '^# note: .*clients'
if [ "$(id -u)" -ne 0 ]; then
    check unreadable-note "$out" '^# note: 1 process'
    nocheck unreadable-holder "$out" 'pid=300'
fi
chmod 755 "$T/proc/300/fd"

# debugfs rows
mkdir -p "$T/dbg/0"
printf 'command   pid dev master a   uid   magic\n    weston   100   0   y    y     0       0\n' > "$T/dbg/0/clients"
out=$(sh "$here/drm-holders.sh" --proc "$T/proc" --debugfs "$T/dbg")
check client-row "$out" '^CLIENT dri=0 +weston +100 +0 +y '
nocheck nonote "$out" 'debugfs clients'

# nothing holds
mkdir -p "$T/p2/50/fd"
echo idle > "$T/p2/50/comm"
ln -s "$T/dev/null" "$T/p2/50/fd/0"
out=$(sh "$here/drm-holders.sh" --proc "$T/p2" --debugfs "$T/nodebugfs")
check none2 "$out" '^HOLDER none$'

# no signalling in the script
if grep -n 'kill' "$here/drm-holders.sh"; then echo "FAIL: signal word in script"; fail=1; fi

[ $fail -eq 0 ] && echo "drm-holders tests passed"
exit $fail
