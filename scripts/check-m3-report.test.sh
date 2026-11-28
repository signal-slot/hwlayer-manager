#!/bin/sh
# Self-test of check-m3-report.sh: the good fixture passes, every failing case
# (a mutation of the good fixture) fails with its message.
# Fixtures: scripts/testdata/m3-report/.
set -u
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-m3-report.sh
td=$here/testdata/m3-report
tmp=$(mktemp -d "${TMPDIR:-.}/m3rt.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir "$tmp/photos" || exit 2
cp "$td"/../am62p-photo-manifest/photos/scene[1-8].png "$tmp/photos/"
# the good report, with its photograph links pointing at the copies in $tmp
sed 's|\.\./am62p-photo-manifest/photos/|photos/|' "$td/good.md" >"$tmp/good.md"
rc=0
bad() {
    echo "FAIL: $*" >&2
    rc=1
}

sh "$chk" "$tmp/good.md" >/dev/null 2>&1 || bad "good fixture rejected"
out=$(sh "$chk" "$tmp/nope.md" 2>&1) || bad "missing report must exit 0"
case $out in
*"no report yet"*) ;;
*) bad "missing report message" ;;
esac

# case_ NAME SED-EXPR EXPECTED-MESSAGE
case_() {
    sed -e "$2" "$tmp/good.md" >"$tmp/$1.md"
    out=$(sh "$chk" "$tmp/$1.md" 2>&1) && bad "$1 accepted"
    case $out in
    *"$3"*) ;;
    *) bad "$1: message lacks '$3': $out" ;;
    esac
}
case_ nodate 's/2026-12-01/some day/g' 'no date'
case_ noscene 's/^SCENE 5 /SCENE X /' "missing console line 'SCENE 5"
case_ noresult 's/^RESULT PASS/DONE/' "RESULT"
case_ nolink 's|photos/scene1.png|photos/gone.png|' 'does not exist: photos/gone.png'
case_ missingphoto 's|photos/scene4.png|photos/scene4.jpg|' 'photograph does not exist: photos/scene4.jpg'
case_ toofewlinks 's|^!\[scene [78]\](.*)$|scene image omitted|' 'only 6 photograph image links'
case_ plainphoto 's|^!\[scene \([1-8]\)\](\(.*\))$|Photo \1: \2|' 'only 0 photograph image links'
case_ noimgverdict '/^- Scene 6: camera-check/d' 'photograph photos/scene6.png (line'
case_ noverdict 's/^- Scene 3: camera-check PASS/- Scene 3: looked fine/' 'scene 3 has no camera-check'
case_ nopanel 's/^- Panel:.*//' "no 'panel'"
case_ nokernel 's/^- Kernel:.*//' "no 'kernel'"
case_ nobsp 's/^- BSP:.*//' "no 'bsp'"
case_ noboard 's/^- Board:.*//; s/^## Board, /## /' "no 'board'"
case_ notorizon 's/^## Restore and Torizon confirmation/## Cleanup/' 'no restore'
case_ restoredate 's/confirmed 2026-12-01/confirmed/' 'restore / Torizon section has no date'
# Secret-like values are assembled at run time so that no line of this file
# matches the secret / farm-id scanners.
ip=$(printf '%s.%s.%s.%s' 192 0 2 1)
v6=$(printf '%s:%s:%s:%s:%s:%s:%s:%s' fe80 0 0 0 1 2 3 4)
mac=$(printf '%s:%s:%s:%s:%s:%s' 02 00 00 00 00 01)
tty=$(printf '\\/dev\\/%s%s' ttyUSB 0)
uh=$(printf '%s@%s' root verdinhost)
case_ ipv4 "s/^- Board: .*/- Board: Verdin AM62P at $ip/" 'ipv4'
case_ ipv6 "s/^- Board: .*/- Board: $v6/" 'ipv6'
case_ mac "s/^- Board: .*/- Board: $mac/" 'mac'
case_ tty "s/^- Board: .*/- Board: console on $tty/" 'tty'
case_ userhost "s/^- Board: .*/- Board: $uh/" 'user@host'

[ "$rc" = 0 ] && echo "check-m3-report.test: ok"
exit "$rc"
