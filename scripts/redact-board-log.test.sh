#!/bin/sh
# Test for redact-board-log.sh. Inputs are written inline under $TMPDIR.
# All addresses below are fake documentation values.
set -u
here=$(cd "$(dirname "$0")" && pwd)
red="$here/redact-board-log.sh"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/redact-test.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT INT TERM
fail=0

# check NAME INPUT EXPECTED
check() {
    printf '%s\n' "$2" >"$tmp/in"
    printf '%s\n' "$3" >"$tmp/want"
    sh "$red" <"$tmp/in" >"$tmp/got"
    if cmp -s "$tmp/got" "$tmp/want"; then
        echo "ok   $1"
    else
        echo "FAIL $1"
        sed 's/^/  got:  /' "$tmp/got"
        sed 's/^/  want: /' "$tmp/want"
        fail=1
    fi
}

check ipv4 'link 192.0.2.7 gw 198.51.100.1 5.6.7.8.' 'link <ip> gw <ip> <ip>.'
check ipv6 'a fe80::1 b 2001:db8:0:0:0:0:0:1 c ::1' 'a <ip6> b <ip6> c <ip6>'
check mac 'ether aa:bb:cc:dd:ee:ff 11-22-33-44-55-66' 'ether <mac> <mac>'
check tty 'console /dev/ttyUSB0 and /dev/serial/by-id/usb-Acme_X_1234-if00 ok' \
    'console <tty> and <tty> ok'
check serial 'Serial		: 10000000abcdef01' 'Serial		: <serial>'
check serial-number 'Serial Number: 12345678' 'Serial Number: <serial>'
check host-uname 'Linux myboard 6.1.0 #1 SMP aarch64' 'Linux <host> 6.1.0 #1 SMP aarch64'
check host-prompt 'root@myboard:~# ls' 'root@<host>:~# ls'
check prompt-pi 'pi@myboard:~$ ls' 'pi@<host>:~$ ls'
check prompt-root-space 'root@myname # id' 'root@<host> # id'
check userhost-space 'login alice@myboard now' 'login alice@<host> now'
# built at run time: a literal ssh target would match check-no-farm-ids.sh
check userhost-eol "ssh alice$(printf '\100')myboard" "ssh alice$(printf '\100')<host>"
check unit-getty 'Started getty@tty1.service' 'Started getty@tty1.service'
check unit-getty-bare 'systemctl status getty@tty1' 'systemctl status getty@tty1'
check unit-other 'a foo@bar1.socket b x@y.timer' 'a foo@bar1.socket b x@y.timer'
check unit-slice 'Created slice system-getty.slice user@1000.service' \
    'Created slice system-getty.slice user@1000.service'
check unit-serial-getty 'Started serial-getty@ttyAMA0.service.' \
    'Started serial-getty@<tty>.service.'
check unit-serial-getty-bare 'serial-getty@ttyS1 up' 'serial-getty@<tty> up'
check unit-then-host 'getty@tty1.service by root@myboard:~#' \
    'getty@tty1.service by root@<host>:~#'
check plain-text 'ok: 3 frames presented at 60 Hz, mode 1920x1080' \
    'ok: 3 frames presented at 60 Hz, mode 1920x1080'

# trace and VERDICT lines pass through byte-identical, even if address-like
cat >"$tmp/pass.txt" <<'EOF'
CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1000000000 at_unit=same build="1.2.3.4" board="aa:bb:cc:dd:ee:ff"
CETRACE v=1 ev=commit seq=1 at=0
VERDICT move PASS presented=3 fe80::1 /dev/ttyUSB0
EOF
sh "$red" <"$tmp/pass.txt" >"$tmp/pass.out"
if cmp -s "$tmp/pass.txt" "$tmp/pass.out"; then
    echo "ok   pass-through"
else
    echo "FAIL pass-through"
    fail=1
fi

# file argument gives the same result as stdin
printf 'ip 192.0.2.7\n' >"$tmp/arg.txt"
if [ "$(sh "$red" "$tmp/arg.txt")" = 'ip <ip>' ]; then
    echo "ok   file-arg"
else
    echo "FAIL file-arg"
    fail=1
fi

# the redacted output passes check-no-board-secrets.sh (full scan of a scratch repo)
cat >"$tmp/log.txt" <<'EOF'
Linux myboard 6.1.0 #1 SMP aarch64
Serial		: 10000000abcdef01
Serial Number: 12345678
root@myboard:~# ip a
    inet 192.0.2.7/24 brd 192.0.2.255
    inet6 fe80::1/64
    link/ether aa:bb:cc:dd:ee:ff
console /dev/ttyUSB0 /dev/serial/by-id/usb-Acme_X_1234-if00
CETRACE v=1 ev=commit seq=1 at=0
VERDICT move PASS ok
EOF
repo="$tmp/repo"
mkdir "$repo"
sh "$red" "$tmp/log.txt" >"$repo/log.txt"
if (
    cd "$repo" || exit 2
    git init -q . &&
        git add log.txt &&
        git -c user.name=t -c user.email=t@example.com commit -q -m "redacted log" &&
        sh "$here/check-no-board-secrets.sh" >"$tmp/chk.out" 2>&1
); then
    echo "ok   secrets-check"
else
    echo "FAIL secrets-check"
    sed 's/^/  /' "$tmp/chk.out" "$repo/log.txt" 2>/dev/null
    fail=1
fi

if [ "$fail" -eq 0 ]; then echo "all passed"; fi
exit "$fail"
