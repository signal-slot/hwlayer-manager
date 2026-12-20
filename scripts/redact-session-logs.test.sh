#!/bin/sh
# Self-test of redact-session-logs.sh. Fixtures are generated under $TMPDIR
# from documentation-reserved addresses and invented names; the identifiers
# are assembled from pieces so this file holds no scanner-visible literal.
# Run: sh scripts/redact-session-logs.test.sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
red=$here/redact-session-logs.sh
w=$(mktemp -d "${TMPDIR:-.}/redact-test.XXXXXX") || exit 2
trap 'rm -rf "$w"' EXIT HUP INT TERM
# User-name redaction defaults to $USER; clear it so the calls below that do
# not ask for user redaction stay deterministic whatever the environment
# carries.  Section 5 sets USER per call.
USER=
fails=0
ok() { printf 'ok   %s\n' "$1"; }
bad() { printf 'FAIL %s\n' "$1"; fails=$((fails + 1)); }
has() { grep -qF -e "$2" "$1"; }
check() { # name file text: file contains text
    if has "$2" "$3"; then ok "$1"; else bad "$1 (missing: $3)"; fi
}

# --- identifiers (pieces) ---
dot=. c=: at=@ sl=/
net=192${dot}0${dot}2
ip1=${net}${dot}17
ip2=${net}${dot}99
v6=2001${c}db8${c}${c}5
mac=02${c}00${c}5e${c}10${c}00${c}07
tty1=${sl}dev${sl}ttyUSB7
tty2=${sl}dev${sl}ttyACM2
by=${sl}dev${sl}serial${sl}by-id${sl}usb-fake_0
user=ops
tgt=${user}${at}lab-bench-3
login=alice
bh=vexbench9
tdx=verdin-imx95-$((8765 * 10000 + 4321))
sn=$((7000 * 10000 + 1234))
key=pass
pw=${key}word

# --- fixture ---
mkdir -p "$w/in/sub"
{
    echo "SCENE 1 name=full-frame layers=2 mode=1920x1080@60"
    echo "RESULT 1 commits=3 latched=3 releases=3 refused=0 verdict=pass"
    echo "SCENE 2 name=mmc${at}fa10000 refused=reason"
    echo "RESULT 7 commits=0 latched=0 verdict=refused"
} >"$w/in/clean.log"
{
    echo "SCENE 4 board=$ip1 verdict=ok"
    echo "RESULT 4 uplink=$v6 mac=$mac"
    echo "RESULT 5 host=$bh console=$tty1"
    echo "SCENE 6 user=$tgt"
} >"$w/in/sub/trace.log"
{
    echo "[    0.000000] Machine model: Fake Board"
    echo "[    1.000000] serial8250: ttyS2 at MMIO 0x2800000 is a 8250"
    echo "[    1.100000] Serial Number: $sn"
    echo "[    1.200000] eth0: link up $mac peer $ip2"
    echo "[    1.300000] hostname $tdx"
    echo "[    1.400000] console ${tty2} by-id $by/x"
    echo "[    1.500000] 1280x720@59.94 gpio${at}600000 getty${at}tty1"
    echo "[    1.600000] ${pw}=hunter-two"
} >"$w/in/dmesg.txt"
echo "$sn" >"$w/in/serial-number"
{
    echo "Warning: added '$ip1' to known hosts"
    echo "ssh $tgt uname -a"
    echo "connected to $bh"
} >"$w/in/ssh.out"
printf '\000\001\002binary\000' >"$w/bin.dat"
cp -R "$w/in" "$w/orig"
secrets="$ip1 $ip2 $v6 $mac $tty1 $tty2 $by $tdx $sn $bh $tgt hunter-two"

# --- 1: --out leaves the input alone, redacts the copy ---
sh "$red" --host "$bh" --out "$w/out" "$w/in" 2>/dev/null
rc=$?
[ $rc -eq 0 ] && ok "directory run exits 0" || bad "directory run exit $rc"
diff -r "$w/in" "$w/orig" >/dev/null && ok "--out leaves inputs untouched" || bad "--out modified inputs"
for f in clean.log sub/trace.log dmesg.txt serial-number ssh.out; do
    [ -f "$w/out/$f" ] && ok "out/$f written (layout kept)" || bad "out/$f missing"
done
all=$w/all.txt
cat "$w/out/clean.log" "$w/out/sub/trace.log" "$w/out/dmesg.txt" "$w/out/serial-number" "$w/out/ssh.out" >"$all"
for s in $secrets; do
    if has "$all" "$s"; then bad "secret left: $s"; else ok "removed $s"; fi
done
for p in '<ip>' '<mac>' '<host>' '<uart>' '<serial>' '<secret>'; do check "placeholder $p present" "$all" "$p"; done

# --- 2: SCENE/RESULT lines and benign shapes ---
cmp -s "$w/in/clean.log" "$w/out/clean.log" && ok "clean SCENE/RESULT file byte-identical" || bad "clean.log changed"
check "token line keeps its shape" "$w/out/sub/trace.log" "SCENE 4 board=<ip> verdict=ok"
check "mode string and DT unit address survive" "$w/out/dmesg.txt" "1280x720@59.94 gpio${at}600000"
check "systemd instance survives" "$w/out/dmesg.txt" "getty${at}tty1"
check "serial8250 driver name survives" "$w/out/dmesg.txt" "serial8250: <uart> at MMIO"
check "serial line" "$w/out/dmesg.txt" "Serial Number: <serial>"
check "bare serial-number file" "$w/out/serial-number" "<serial>"
check "ssh target" "$w/out/ssh.out" "ssh <host> uname -a"
check "ipv6" "$w/out/sub/trace.log" "uplink=<ip>"
check "toradex host name" "$w/out/dmesg.txt" "hostname <host>"

# --- 3: --host, REDACT_HOSTS, in place, stdin, idempotence, errors ---
cp "$w/orig/ssh.out" "$w/h1"
REDACT_HOSTS="$bh" sh "$red" "$w/h1"
if has "$w/h1" "$bh"; then bad "REDACT_HOSTS not applied"; else ok "REDACT_HOSTS in place"; fi
printf 'a %s.lan b\n' "$bh" | sh "$red" --host "$bh" >"$w/h2"
check "--host before a domain suffix" "$w/h2" "a <host>.lan b"
printf 'x%sy\n' "$bh" | sh "$red" --host "$bh" >"$w/h3"
check "--host needs a whole name" "$w/h3" "x${bh}y"
sh "$red" --out "$w/again" "$w/out/dmesg.txt" 2>/dev/null
cmp -s "$w/out/dmesg.txt" "$w/again/dmesg.txt" && ok "idempotent" || bad "second pass changed output"
sh "$red" --out "$w/binout" "$w/bin.dat" 2>/dev/null
[ $? -eq 3 ] && ok "binary file skipped with exit 3" || bad "binary exit code"
[ -e "$w/binout/bin.dat" ] && bad "binary written" || ok "binary not written"
sh "$red" "$w/nonexistent" 2>/dev/null
[ $? -eq 2 ] && ok "missing path exits 2" || bad "missing path exit code"

# --- 4: the two scanners ---
if command -v git >/dev/null 2>&1; then
    g() { git -C "$w/repo" -c user.name=t -c user.email=t@example.com "$@"; }
    git init -q "$w/repo" && g commit -q --allow-empty -m base
    base=$(g rev-parse HEAD)
    cp -R "$w/out" "$w/repo/session"
    g add -A && g commit -q -m "redacted session"
    (cd "$w/repo" && sh "$here/check-no-board-secrets.sh" "$base" >/dev/null 2>&1)
    [ $? -eq 0 ] && ok "check-no-board-secrets passes on redacted output" || bad "check-no-board-secrets flags redacted output"
    (cd "$w/repo" && sh "$here/check-no-farm-ids.sh" >/dev/null 2>&1)
    [ $? -eq 0 ] && ok "check-no-farm-ids passes on redacted output" || bad "check-no-farm-ids flags redacted output"
    # negative control: the raw fixture must trip both
    g rm -q -r session && cp -R "$w/orig" "$w/repo/session"
    g add -A && g commit -q -m "raw session"
    (cd "$w/repo" && sh "$here/check-no-board-secrets.sh" "$base" >/dev/null 2>&1)
    [ $? -eq 1 ] && ok "control: raw fixture trips check-no-board-secrets" || bad "control: board-secrets did not flag raw fixture"
    (cd "$w/repo" && sh "$here/check-no-farm-ids.sh" >/dev/null 2>&1)
    [ $? -eq 1 ] && ok "control: raw fixture trips check-no-farm-ids" || bad "control: farm-ids did not flag raw fixture"
else
    echo "skip scanner checks: no git"
fi

# --- 5: user-name redaction (--user, $USER default, /home prefix, whole word) ---
mkdir -p "$w/u"
{
    echo "[    3.000000] weston: session opened for $login"
    echo "[    3.100000] weston: config ${sl}home${sl}$login${sl}.config${sl}weston.ini"
    echo "[    3.200000] weston: x${login}y and alicia are not $login"
} >"$w/u/weston.log"
sh "$red" --user "$login" --out "$w/u/out" "$w/u/weston.log" 2>/dev/null
check "user name in a Weston log line" "$w/u/out/weston.log" "weston: session opened for <user>"
check "home path prefix" "$w/u/out/weston.log" "/home/<user>/.config/weston.ini"
check "longer words keep the name" "$w/u/out/weston.log" "x${login}y and alicia are not <user>"
sh "$red" --user "$login" --out "$w/u/out2" "$w/u/out/weston.log" 2>/dev/null
cmp -s "$w/u/out/weston.log" "$w/u/out2/weston.log" && ok "user redaction idempotent" || bad "second user pass changed output"
printf 'a %s b\n' "$login" | USER=other sh "$red" --user "$login" >"$w/u1"
check "--user overrides USER" "$w/u1" "a <user> b"
printf 'a %s b\n' "$login" | USER="$login" sh "$red" >"$w/u2"
check "default user name comes from USER" "$w/u2" "a <user> b"
printf 'a %s b\n' "$login" >"$w/u3exp"
printf 'a %s b\n' "$login" | USER= sh "$red" >"$w/u3"
rc=$?
[ $rc -eq 0 ] && ok "no user set: exit 0" || bad "no user set: exit $rc"
cmp -s "$w/u3exp" "$w/u3" && ok "no user set: text left alone" || bad "no user set: text changed"
printf 'a %s b\n' "$login" | sh "$red" --user >/dev/null 2>&1
[ $? -eq 2 ] && ok "--user without a value exits 2" || bad "--user missing value exit code"

if [ "$fails" -eq 0 ]; then
    echo "redact-session-logs.test: all passed"
    exit 0
fi
echo "redact-session-logs.test: $fails failure(s)"
exit 1
