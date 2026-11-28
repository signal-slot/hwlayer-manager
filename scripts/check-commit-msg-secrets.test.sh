#!/bin/sh
# Self-test of check-commit-msg-secrets.sh. Fixtures are fake documentation
# values assembled at run time, so this file holds no address literal.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-commit-msg-secrets.sh
t=$(mktemp -d "${TMPDIR:-$HOME/.cache}/cmst.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT HUP INT TERM
fails=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }

d=.
ip4=192${d}0${d}2${d}7
ip6=2001:db8::7
c=:
m=00${c}00${c}5e${c}00${c}53${c}11
tty=/dev/tty"USB0"
dom=example"."ts".net"
ssh_t=root"@"$dom
ts=host1"."$dom
us=user"@"host
pw=pass"word=hunter2x"
tk=tok"en=abcd1234"

cd "$t" || exit 2
git init -q . || exit 2
git config user.email t@example.com
git config user.name t
git config commit.gpgsign false
n=0
mk() { n=$((n + 1)); echo $n >f; git add f; git commit -q -m "$1"; }

mk "clean: tune the planner"
tp=/dev/tty"USB<n>"
pp=pass"word"='$PW'
mk "placeholders: ssh $us, <board-ip>, $tp, $pp

Co-Authored-By: Claude <noreply@anthropic.com>"
base=$(git rev-parse HEAD)

out=$(sh "$chk" "HEAD~1..HEAD"); rc=$?
if [ $rc -eq 0 ] && [ "$out" = PASS ]; then ok "placeholder-only commit passes"; else bad "placeholder commit rc=$rc"; fi
out=$(sh "$chk" HEAD); rc=$?
if [ $rc -eq 0 ]; then ok "clean plus placeholder passes"; else bad "clean range rc=$rc"; fi

check_class() { # name text
    mk "board run $2"
    out=$(sh "$chk" "HEAD~1..HEAD"); rc=$?
    if [ $rc -eq 1 ]; then ok "$1 exit 1"; else bad "$1 exit $rc"; fi
    case $out in *"FAIL "*" $1"*) ok "$1 named";; *) bad "$1 not named";; esac
    case $out in *"$2"*) bad "$1 leaks raw value";; *) ok "$1 redacted";; esac
    if [ "$(echo "$out" | tail -1)" = FAIL ]; then ok "$1 final FAIL"; else bad "$1 final line"; fi
}
check_class ipv4 "$ip4"
check_class ipv6 "$ip6"
check_class mac "$m"
check_class tty "$tty"
check_class user@host "$ssh_t"
check_class tsnet "$ts"
check_class secret "$pw"
check_class secret "$tk"

out=$(sh "$chk" "$base..HEAD"); rc=$?
if [ $rc -eq 1 ]; then ok "range with hits exits 1"; else bad "range rc=$rc"; fi
for raw in "$ip4" "$ip6" "$m" "$tty" "$ssh_t" "$ts" "$pw" "$tk"; do
    case $out in *"$raw"*) bad "range leaks a raw value";; esac
done

sh "$chk" >/dev/null; rc=$?
if [ $rc -eq 1 ]; then ok "default range exit 1"; else bad "default range rc=$rc"; fi

sh "$chk" no-such-ref..HEAD >/dev/null 2>&1; rc=$?
if [ $rc -eq 2 ]; then ok "bad range exit 2"; else bad "bad range rc=$rc"; fi
mkdir "$t/plain" && cd "$t/plain" || exit 2
GIT_CEILING_DIRECTORIES=$t sh "$chk" >/dev/null 2>&1; rc=$?
if [ $rc -eq 2 ]; then ok "not a repo exit 2"; else bad "not a repo rc=$rc"; fi

if [ $fails -eq 0 ]; then echo "all passed"; else echo "$fails failed"; fi
[ $fails -eq 0 ]
