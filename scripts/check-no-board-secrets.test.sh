#!/bin/sh
# Self-test for check-no-board-secrets.sh.
# Run: scripts/check-no-board-secrets.test.sh
# Builds a throwaway git repository under $TMPDIR (mktemp default directory
# if unset) and never touches the real repository.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-no-board-secrets.sh
root=$(mktemp -d "${TMPDIR:-.}/nbs-test.XXXXXX") || exit 2
case $root in /*) ;; *) root=$(cd "$root" && pwd) ;; esac
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
repo=$root/r

# Fake values are assembled from pieces so this file itself stays clean.
ip="10.1.2.""3"
mac="aa:bb:cc:dd:ee:""ff"
tty="/dev/tty""USB0"
byid="/dev/serial/by-""id/usb-x"
uh="root@""board7"
phuh="user@""host"
phh="user@""h"
hexuh="root@""dead"
macdash="aa-bb-cc-dd-ee-""ff"
key="-----BEGIN OPENSSH ""PRIVATE KEY-----"
pw="pass""word=hunter2"
tk="to""ken=abc123"

# run NAME EXPECTED_STATUS FILE CONTENT [COMMIT_MESSAGE]
run() {
    name=$1 want=$2 file=$3 content=$4 msg=${5:-change}
    rm -rf "$repo"
    mkdir -p "$repo"
    (
        cd "$repo" || exit 2
        git init -q -b main . &&
            git config user.email t@example.invalid &&
            git config user.name t &&
            echo base >README && git add README && git commit -q -m base &&
            git checkout -q -b topic &&
            mkdir -p "$(dirname "$file")" &&
            printf '%s\n' "$content" >"$file" &&
            git add . && git commit -q -m "$msg" &&
            sh "$script" main >"$root/out" 2>&1
    )
    got=$?
    if [ "$got" -eq "$want" ]; then
        echo "ok   $name"
    else
        echo "FAIL $name: want $want got $got"
        cat "$root/out" 2>/dev/null
        fail=1
    fi
}

run clean 0 a.txt "nothing to see; version 1.2.3"
run ipv4 1 a.txt "board at $ip"
# Source-citation tag @TDX is not a login; a real login next to it still is.
run tdx-citation 0 a.md 'read from source (`imx_rproc.c:661-663@TDX`, `:707-710@TDX`, file:line@TDX)'
run tdx-not-hiding 1 a.md "imx_rproc.c:661@TDX and ssh $uh" "== user@host =="
run tdx-other-suffix 0 a.md "foo.c:12@TDXX"
run tdx-other-suffix-ssh 1 a.md "ssh foo.c:12@TDXX"
run ipv4-loopback 0 a.txt "bind 127.0.0.1 and 0.0.0.0"
run ipv4-cargo-lock 0 Cargo.lock "version = \"1.2.3.4\""
run ipv4-vendor 0 vendor/x/a.txt "v 1.2.3.4"
run ipv4-marker 0 a.txt "example $ip secrets-ok"
run tty 1 a.txt "console $tty"
run serial-by-id 1 a.txt "console $byid"
run mac 1 a.txt "eth $mac"
run user-at-host 1 a.txt "ssh $uh"
run mode-wxh-hz 0 a.txt "modes use WxH@Hz notation"
run mode-concrete 0 a.txt "set 1920x1080@60 and 1280x720@59.94"
run mode-wxh-r 0 a.txt 'format `WxH@R`'
run mode-wxh-nnnhz 0 a.txt 'prints `WxH@N.NNNHz` per mode'
run mode-wxh-hzhz 0 a.txt 'line `MODE WxH@HZHz` and 1920x1080@59.94Hz'
run mode-hz-real 1 a.txt "ssh 1920x1080@""boardhost"
run mode-hz-user-real 1 a.txt "ssh root@""10.1.2.""3Hz"
run mode-name-hz 0 a.txt "usage: [--mode NAME@HZ]"
run mode-name-real 1 a.txt "ssh NAME@""boardhost"
run mode-real-root 1 a.txt "ssh root@""boardhost"
run mode-real-ip 1 a.txt "ssh user@""10.0.0.""1"
run mode-real-local 1 a.txt "ssh admin@""host.local"
run user-at-host-allowed 0 a.txt "clone git@github.com:org/repo.git"
run ssh-key 1 a.txt "$key"
run password 1 a.txt "$pw"
run token 1 a.txt "$tk"
run placeholder 0 a.txt 'token=$TOKEN password=<secret>'
run msg-ipv4 1 a.txt ok "subject

board $ip"
run msg-trailer 0 a.txt ok "subject

Co-Authored-By: Name <noreply@anthropic.com>"
# A concrete UART path in a commit message is reported even when the file
# content is clean, and printed as tty: commit:<12 sha digits>:<line>:.
run msg-ttyusb 1 a.txt "ok" "console $tty"
if grep -Eq '^tty: commit:[0-9a-f]{12}:1: ' "$root/out"; then echo "ok   msg-ttyusb-reported"; else echo "FAIL msg-ttyusb-reported"; cat "$root/out"; fail=1; fi
# The Rust ReadyToken allowance of the secret scan applies to commit messages
# too: prose about the readiness type (as an old commit message of this
# repository spells it) is not a credential there either.
run msg-readytoken 0 a.txt "ok" "allow ReadyToken Rust code (token: ReadyToken, ReadyToken = ReadyToken(n), had_token = self)"

# False-positive rules: each allowed shape passes, and the nearest real
# pattern is still flagged. Hosts are placeholders (example.invalid).
run uses-line 0 w.yml "        uses: actions/checkout@v4"
run uses-list-item 0 w.yml "      - uses: owner/repo/sub@0123abcd  # pin"
run uses-prose-ref 0 a.txt "the job uses actions/checkout@v4 only"
run run-line-flagged 1 w.yml "        run: ssh $uh true"
run uses-text-in-run-flagged 1 w.yml "        run: echo uses: x/y@v1 && ssh $uh"
run placeholder-user-host 0 a.txt "use ssh $phuh for the board"
# The placeholder login truncated at a word boundary, exactly as a
# scan-report quote spells it in prose, passes in file content and in a
# commit message; a domain after the truncated form, and a longer host name
# that merely starts with the placeholder spelling, stay flagged.
run placeholder-truncated 0 a.txt "words to '$phh'.  A narrow allowlist entry blanks the bare"
run msg-placeholder-truncated 0 a.txt ok "subject

words to '$phh'.  A narrow allowlist entry blanks the bare"
run placeholder-truncated-dotted 1 a.txt "ssh user@""h.internal"
run placeholder-truncated-longer-host 1 a.txt "ssh user@""hostname.internal"
run placeholder-line-at-tag 0 a.md "cite file:line@""tag, read from source"
run placeholder-line-at-tag-dotted 1 a.md "ssh line@""tag.example.org"
run placeholder-line-at-tag-longer 1 a.md "ssh line@""tagged"
run placeholder-realish-admin-board 1 a.md "ssh admin@""board7"
run placeholder-host-word 0 a.txt 'ssh alice@'""'host'
run placeholder-HOST-word 0 a.txt 'ssh root@'""'HOST'
run placeholder-hostname-word 0 a.txt 'ssh alice@'""'hostname'
run placeholder-HOSTNAME-word 0 a.txt 'scp f root@'""'HOSTNAME:/tmp'
run placeholder-angle 0 a.txt 'ssh root@'""'<board-address>'
run placeholder-brace 0 a.txt 'ssh root@'""'${BOARD}'
run placeholder-var 0 a.txt 'ssh root@'""'$TARGET'
run placeholder-not-real-verdin 1 a.txt 'ssh root@'""'verdin-imx95'
run placeholder-not-real-myboard 1 a.txt 'ssh alice@'""'myboard'
run placeholder-not-host1 1 a.txt 'ssh root@'""'host1'
run placeholder-not-host-dotted 1 a.txt 'ssh root@'""'host.corp'
run placeholder-not-myhost 1 a.txt 'ssh root@'""'myhost'
run placeholder-not-hiding 1 a.txt "ssh alice@""host then ssh $uh"
run placeholder-example 0 a.txt "mail t@example.invalid"
run commit-pin 0 a.txt "read from source (imx-sm@af1e3702)."
run dt-unit-address 0 a.txt "node port@0/1 and phy@c and channel@N"
run systemd-instance 0 a.txt "getty@tty1 serial-getty@ttyAMA10 modprobe@drm"
# Any systemd unit instance with its unit suffix, also on an ssh line (as in
# check-no-farm-ids.test.sh); a host on the same line is still reported.
run systemd-unit-suffix 0 a.txt "foo@bar1.socket and baz@qux.target, x@y.timer"
run systemd-unit-on-ssh-line 0 a.txt "getty@tty1.service then ssh root@\"\"board7"
run systemd-unit-ssh-host-flagged 1 a.txt "getty@tty1.service then ssh $uh"
run systemd-unit-dotted-host 1 a.txt "ssh root@""board7.lan.service"
run systemd-unit-services-tld 1 a.txt "mail ops@""example7.services"
run systemd-unit-no-suffix-ssh 1 a.txt "ssh admin@""tty1"
run lore-message-id 0 a.txt "see https://lore.kernel.org/list/AbCd1234@some-host/t/"
run hex-host-after-ssh-flagged 1 a.txt "ssh $hexuh true"
run hex-host-with-domain-flagged 1 a.txt "login $hexuh.corp"
run ml-freedesktop 0 a.txt "mail dri-devel@lists.freedesktop.org today"
run ml-mail-archive 0 a.txt "https://www.mail-archive.com/dri-devel@lists.freedesktop.org/msg1.html"
run ml-vger-end 0 a.txt "linux-kernel@vger.kernel.org."
run ml-subdomain-flagged 1 a.txt "root@""lists.freedesktop.org.corp"
run ml-lookalike-flagged 1 a.txt "root@""vger.kernel.org.evil"
run ml-private-flagged 1 a.txt "root@""lists.board7.corp"
run ml-ssh-flagged 1 a.txt "ssh dri-devel@lists.freedesktop.org true"
run ml-ip-still-flagged 1 a.txt "dri-devel@lists.freedesktop.org $ip"
run ml-agl 0 a.txt "agl-dev-community@lists.automotivelinux.org is the list"
run dt-unit-placeholder-nn 0 a.txt "DT firmware/scmi/protocol@NN nodes"
run readytoken-const 0 a.rs "const T: ReadyToken = ReadyToken(40);"
run readytoken-let 0 a.rs "let token = ReadyToken(7);"
run readytoken-had 0 a.rs "let had_token = self.presentation.readiness(b).is_some();"
run readytoken-if 0 a.rs "let token = if reuse {"
run readytoken-counter 0 a.rs "let mut next_token = 100u64;"
run readytoken-plus-real 1 a.rs "let token = ReadyToken(7); $tk"
run readytoken-const-typed 0 a.rs "    const U: ReadyToken = ReadyToken(8);"
run token-int-c 0 a.c "uint64_t token = 0, submission = 0;"
run token-int-field 0 a.c "dc->tokens[i].token = 0;"
run token-int-refuse 0 a.c "dc.refuse_token = 14;"
run token-call-result 0 a.rs "let token = engine.backend_mut().import_fence(f);"
run token-deref-call 0 a.rs "*token = state.token().0;"
run token-int-plus-real 1 a.c "uint64_t token = 0; $pw"
run token-assign-flagged 1 a.sh "$tk;"
run token-digits-flagged 1 a.sh "to""ken=12345678"
# An identifier on the right of a spaced "=" is code, not a literal value.
run readiness-log-ok 0 a.md "ce: readiness case=ready present submission=2 token=3 held=1 writes=0"
run readiness-log-end-ok 0 a.md "ce: readiness case=ready dma_done token=3"
run readiness-log-real-secret 1 a.md "ce: readiness case=ready present token=3 $tk"
run readiness-log-token-alnum 1 a.md "ce: readiness case=ready present to""ken=abc123"
run readiness-log-not-prefix 1 a.md "other line token=3 held=1"
run replaced-gate-log-ok 0 a.md "replaced_gate route=timeout outcome=dropped_replaced to""ken=harness sub=2 buffer=2"
run replaced-gate-log-quoted-ok 0 a.md "\`replaced_gate route=timeout|failed outcome=dropped_replaced to""ken=harness"
run replaced-gate-log-real-secret 1 a.md "replaced_gate route=timeout to""ken=harness $tk"
run replaced-gate-log-other-token 1 a.md "replaced_gate route=timeout to""ken=abc123"
run replaced-gate-not-prefix 1 a.md "other line to""ken=harness"
run token-identifier-ok 0 a.rs "let to""ken = abc123;"
run token-sizeof-ok 0 a.rs "let to""ken = size_of::<ReadyToken>();"
run token-hex-literal-ok 0 a.rs "let mut to""ken = 0xDEAD_BEEF_u64;"
run token-c-field-ok 0 a.c "dc->tokens[i].to""ken = token;"
run token-quoted-flagged 1 a.rs "let to""ken = \"abcd1234efgh\";"
run password-quoted-flagged 1 a.py "pass""word = 'hunter2x'"
run password-bare-spaced-flagged 1 a.md "pass""word = hunter2"
run password-hunter2-flagged 1 a.md "$pw"
run password-hunter2-commit-flagged 1 a.txt "ok" "set $pw"
# Environment-variable spellings: "_" before the credential word does not
# hide it, an env-style assignment to DB_PASSWORD or API_TOKEN with a literal
# value must stay flagged (fake values assembled from pieces below).
run password-env-flagged 1 a.sh "DB_PASS""WORD=hunter22"
run token-env-flagged 1 a.sh "API_TO""KEN=abc123"
run password-env-spaced-flagged 1 a.md "DB_PASS""WORD = hunter22"
run password-env-placeholder-ok 0 a.sh "db_password = \$DB_PASSWORD"
# VT paths /dev/ttyN are allowed; USB, ACM, by-id and by-path stay rejected.
run vt-path-ok 0 a.md "TTYPath=/dev/tty7 and chvt on /dev/tty1."
run vt-plus-usb-flagged 1 a.md "/dev/tty7 then /dev/tty""USB0"
run tty-usb-doc-flagged 1 a.md "console on /dev/tty""USB0"
run tty-acm-doc-flagged 1 a.md "console on /dev/tty""ACM0"
run tty-byid-doc-flagged 1 a.md "console on $byid"
run tty-bypath-doc-flagged 1 a.md "console on /dev/serial/by-""id/usb-0"
# Not user@host: DT node, digest pin, public list address. Real ones fail.
run dt-node-ok 0 a.md "node protocol@""12 and protocol@NN"
run digest-pin-ok 0 a.md "image debian:trixie-slim@sha256:<digest>"
run public-list-ok 0 a.md "post to devel@lists.freedesktop.org"
run root-somehost-flagged 1 a.md "ssh root@""somehost"
run root-somehost-doc-bare-prose 0 a.md "log in as root@""somehost"
# Real-looking LAN IP and MAC in a doc still fail.
run lan-ip-doc-flagged 1 a.md "device at 192.168.""1.20"
run mac-doc-flagged 1 a.md "eth0 $mac"
# FIXTURES: named files are allowed; the same text elsewhere is not.
run fixture-redact-test 0 scripts/redact-board-log.test.sh "board at $ip $mac $tty"
run fixture-redact-other-name 1 scripts/redact-board-log2.test.sh "board at $ip"
run fixture-hostname-readme 0 scripts/scrub-kms-dump-README.md "verdin-imx95-12345""678"
run hostname-elsewhere-flagged 1 docs/a.md "verdin-imx95-12345""678"
# FIXTURES: the farm-id test's placeholder tailnet login (spelled split) is
# allowed in that file only, and only that login.
run fixture-farmids-tsnet 0 scripts/check-no-farm-ids.test.sh 'frun x 0 a.txt "Login root@board.t""s.net and more"'
run fixture-farmids-tsnet-elsewhere 1 a.txt "Login root@board.t""s.net and more"
run fixture-farmids-tsnet-other-login 1 scripts/check-no-farm-ids.test.sh 'frun x 0 a.txt "ssh root@'""'verdinhost and more"'
# FIXTURES also carries documented display-mode format strings; the same
# format string in any other file is still a user@host hit.
run fixture-mode-gaps 0 docs/m2scene-metric-gaps.md '  `WxH@N.NNNHz`. read from source: m2scene.rs:375-383.'
# The generic display-mode rule allows these placeholders anywhere (see
# mode-wxh-nnnhz / mode-wxh-hzhz); a real host in the same place is flagged.
run fixture-mode-gaps-elsewhere 0 a.txt 'mode format WxH@N.NNNHz in prose'
run fixture-mode-gaps-near-miss 1 a.txt 'ssh WxH@''N1host and WxH@N.NNNHzhost'
run fixture-recompute-readme 0 scripts/recompute-board-metrics-README.md 'the `MODE WxH@HZHz` line; with neither.'
run fixture-recompute-readme-elsewhere 0 a.txt 'mode WxH@HZHz in prose'
# Display-mode strings are not ssh targets; real ssh login targets still are.
run mode-1920x1080-60hz 0 a.txt "mode 1920x1080@60Hz and WxH@60Hz"
run mode-string-beside-real-target 1 a.txt "WxH@60Hz then ssh $uh"
run real-user-host-fqdn 1 a.txt "ssh user@""host.example.org"
run scp-dotted-unit-to-board 1 a.txt "scp a.service root@""board7.lan:a.service"
run fixture-recompute-readme-near-miss 1 a.txt 'ssh root@''HZHzhost'
run mac-time-range 0 a.txt "19:44:22-19:45:12 UTC"
run mac-dash 1 a.txt "eth $macdash"
run tty-rpmsg 0 a.txt "cat /dev/ttyRPMSG0"
# AM62P session identifiers (serial number, MAC, ssh destination, UART path).
sn="1234""5678"
run serial-number 1 a.txt "Serial Number: $sn"
run serial-lower 1 a.txt "serial=$sn"
run serial-devicetree 1 a.txt "/proc/device-tree/serial-number shows serial $sn"
run serial-placeholder 0 a.txt "Serial Number: <serial> and serial=\$SERIAL"
run serial-short-number 0 a.txt "serial 12345 and serial port 115200"
run serial-dt-unit-address 0 a.txt 'lpuart3 is serial@42570000'
run serial-long-digits 0 a.txt "serial 1234567890123"
run hostname-full 1 a.txt "prompt root@""verdin-imx95-""$sn"
run hostname-bare-full 1 a.txt "host Verdin-IMX95-""$sn up"
run hostname-colibri 1 a.txt "colibri-imx8x-""$sn"
run hostname-family-soc 0 a.txt "verdin-imx95"
run hostname-family-soc-board 0 a.txt "the verdin-imx95 board"
run hostname-placeholder 0 a.txt "ssh torizon@<host>"
run hostname-short-digits 0 a.txt "verdin-am62p-01 and verdin-imx95-1234567"
run hostname-commit-msg 1 a.txt ok "subject

board verdin-imx95-$sn"
run mac-sysfs 1 a.txt "cat /sys/class/net/eth0/address: $mac"
run ssh-torizon-host 1 a.txt "ssh tori""zon@verdin-am62p-0""1 true"
run ssh-torizon-ip 1 a.txt "ssh tori""zon@192.168.""7.9"
run ssh-lease-placeholder 0 a.txt 'ssh torizon@<lease dest> true'
run ssh-env-placeholder 0 a.txt 'ssh "$AM62P_SSH_DEST" true; ssh torizon@$AM62P_HOST true'
run tty-usb 1 a.txt "console /dev/tty""USB1"
run tty-acm 1 a.txt "console /dev/tty""ACM0"
run tty-acm-end 1 a.txt "console /dev/tty""ACM"
run tty-placeholder-angle 0 a.txt "console /dev/<uart> or /dev/ttyUSB<n> or /dev/ttyACM<n>"
run tty-placeholder-var 0 a.txt 'console /dev/ttyACM$N and /dev/ttyUSB${N}'
run tty-placeholder-plus-real 1 a.txt "/dev/ttyUSB<n> and $tty"
run sysfs-remoteproc-generic 0 a.txt "cat /sys/class/remoteproc/remoteproc2/state; echo start > /sys/class/remoteproc/remoteprocN/state"
run tty-fixture-elsewhere-flagged 1 scripts/other.test.sh "echo $tty"
run fixture-zephyr-allowed 0 scripts/check-zephyr-apps.test.sh "echo $tty"
run fixture-mode-test-own-file 0 crates/composition-drm/examples/mode_test.rs 'args("--mode x@'"fast\")"
run fixture-mode-test-other-file 0 a.txt 'args("--mode x@'"fast\")"

# Hits are reported as file:line.
run line 1 d/a.txt "x
$ip"
if grep -q 'd/a.txt:2' "$root/out"; then echo "ok   file:line"; else echo "FAIL file:line"; cat "$root/out"; fail=1; fi

# Unknown base is a usage error.
(cd "$repo" && sh "$script" nosuchref >/dev/null 2>&1)
if [ $? -eq 2 ]; then echo "ok   bad-base"; else echo "FAIL bad-base"; fail=1; fi

# No-argument base selection. Throwaway repos; the topic branch has no
# origin/main. MAINREF=main creates a local main, anything else none.
nrun() {
    name=$1 want=$2 mainref=$3 content=$4 grepfor=$5
    rm -rf "$repo"
    mkdir -p "$repo"
    (
        cd "$repo" || exit 2
        git init -q -b trunk . &&
            git config user.email t@example.invalid &&
            git config user.name t &&
            echo base >README && git add README && git commit -q -m base &&
            if [ "$mainref" = main ]; then git branch main; fi &&
            git checkout -q -b topic &&
            printf '%s\n' "$content" >a.txt &&
            git add . && git commit -q -m change &&
            timeout 120 sh "$script" >"$root/out" 2>&1 </dev/null
    )
    got=$?
    if [ "$got" -eq "$want" ] && grep -q "$grepfor" "$root/out"; then
        echo "ok   $name"
    else
        echo "FAIL $name: want $want ($grepfor) got $got"
        cat "$root/out" 2>/dev/null
        fail=1
    fi
}
nrun noarg-local-main 0 main "nothing to see" "using base main"
nrun noarg-local-main-hit 1 main "board at $ip" "ipv4: a.txt:1"
nrun noarg-full-scan-clean 0 none "nothing to see" "full scan of HEAD"
nrun noarg-full-scan-hit 1 none "board at $ip" "ipv4: a.txt:1"
# Full scan also covers content that predates the branch.
(
    cd "$repo" && echo "console $tty" >old.txt && git add . && git commit -q -m old &&
        sh "$script" >"$root/out" 2>&1
)
if [ $? -eq 1 ] && grep -q 'tty: old.txt:1' "$root/out"; then echo "ok   full-scan-old-line"; else echo "FAIL full-scan-old-line"; cat "$root/out"; fail=1; fi

# A full scan with no base ref scans commit messages the same way: with a
# clean tree, a concrete UART path in a commit message still fails.
rm -rf "$repo"
mkdir -p "$repo"
(
    cd "$repo" || exit 2
    git init -q -b topic . &&
        git config user.email t@example.invalid &&
        git config user.name t &&
        echo "nothing to see" >a.txt &&
        git add . && git commit -q -m "console $tty" &&
        timeout 120 sh "$script" >"$root/out" 2>&1 </dev/null
)
if [ $? -eq 1 ] && grep -Eq '^tty: commit:[0-9a-f]{12}:1: ' "$root/out"; then
    echo "ok   fullscan-msg-ttyusb"
else
    echo "FAIL fullscan-msg-ttyusb"; cat "$root/out"; fail=1
fi

# --c7 mode: reproduces the plan's c7 grep over added lines of git diff BASE.
c7run() {
    name=$1 want=$2 content=$3 grepfor=$4
    rm -rf "$repo"
    mkdir -p "$repo/tests/board"
    (
        cd "$repo" || exit 2
        git init -q -b main . &&
            git config user.email t@example.invalid &&
            git config user.name t &&
            echo base >README.md && git add . && git commit -q -m base &&
            printf '%s\n' "$content" >tests/board/a.txt &&
            git add . && git commit -q -m change &&
            sh "$script" --c7 HEAD~1 >"$root/out" 2>&1
    )
    got=$?
    if [ "$got" -eq "$want" ] && grep -q "$grepfor" "$root/out"; then
        echo "ok   c7-$name"
    else
        echo "FAIL c7-$name: want $want ($grepfor) got $got"
        cat "$root/out" 2>/dev/null
        fail=1
    fi
}
c7run clean 0 "nothing to see; version 1.2.3" '^ok$'
c7run ip 1 "board at $ip" '^fail tests/board/a.txt: board at'
c7run tty 1 "console $tty" '^fail tests/board/a.txt: console'
c7run email 1 "mail root@""corp.example" '^fail tests/board/a.txt: mail'
c7run password-ci 1 "Pass""Word here" '^fail '
(cd "$repo" && sh "$script" --c7 >/dev/null 2>&1)
if [ $? -eq 2 ]; then echo "ok   c7-usage"; else echo "FAIL c7-usage"; fail=1; fi
(cd "$repo" && sh "$script" --c7 nosuchref >/dev/null 2>&1)
if [ $? -eq 2 ]; then echo "ok   c7-bad-base"; else echo "FAIL c7-bad-base"; fail=1; fi
# Explicit PATH limits the scan; a hit outside it is ignored.
(cd "$repo" && printf '%s\n' "board at $ip" >tests/board/a.txt && git commit -qam x &&
    sh "$script" --c7 HEAD~2 README.md >"$root/out" 2>&1)
if [ $? -eq 0 ] && grep -q '^ok$' "$root/out"; then echo "ok   c7-path-limit"; else echo "FAIL c7-path-limit"; fail=1; fi

# check-no-farm-ids.sh: it scans tracked files, so each case builds a
# throwaway repository holding a copy of the script plus one file.
farm=$here/check-no-farm-ids.sh
frun() {
    name=$1 want=$2 file=$3 content=$4
    rm -rf "$repo"
    mkdir -p "$repo/scripts" "$repo/$(dirname "$file")"
    cp "$farm" "$repo/scripts/"
    printf '%s\n' "$content" >>"$repo/$file"
    (
        cd "$repo" || exit 2
        git init -q . && git add . && bash scripts/check-no-farm-ids.sh >"$root/out" 2>&1
    )
    got=$?
    if [ "$got" -eq "$want" ]; then
        echo "ok   farm-$name"
    else
        echo "FAIL farm-$name: want $want got $got"
        cat "$root/out" 2>/dev/null
        fail=1
    fi
}
uh2="root@""board7.example.invalid"
frun clean 0 a.txt "nothing to see; version 1.2.3"
frun uses-line 0 .github/workflows/w.yml "        uses: actions/checkout@v4"
frun ssh-target 1 a.txt "ssh $uh2"
frun ipv4 1 a.txt "board at $ip"
frun serial 1 a.txt "console $tty"
frun mac 1 a.txt "eth $mac"
frun credential 1 a.txt "$pw"
frun loopback 0 a.txt "bind 127.0.0.1"
frun noreply-trailer 0 a.txt "Co-Authored-By: N <noreply@anthropic.com>"
frun unit-instance 0 a.txt "systemd[1]: modprobe@drm.service: Deactivated"
# A fixture allowance is per file: the same text elsewhere is still reported.
frun fixture-other-file 1 a.txt "echo 192.168.""1.5"
frun fixture-own-file 0 scripts/check-zephyr-apps.test.sh "echo 192.168.""1.5"

# Bare run (no argument) with no base ref: full scan of HEAD. A repository
# whose only branch is "topic" has no origin/main, main or origin/HEAD.
# bare NAME WANT FILE CONTENT
bare() {
    name=$1 want=$2 file=$3 content=$4
    rm -rf "$repo"
    mkdir -p "$repo"
    (
        cd "$repo" || exit 2
        git init -q -b topic . &&
            git config user.email t@example.invalid &&
            git config user.name t &&
            mkdir -p "$(dirname "$file")" &&
            printf '%s\n' "$content" >"$file" &&
            git add . && git commit -q -m base &&
            timeout 120 sh "$script" >"$root/out" 2>&1 </dev/null
    )
    got=$?
    if [ "$got" -eq "$want" ]; then
        echo "ok   $name"
    else
        echo "FAIL $name: want $want got $got"
        cat "$root/out" 2>/dev/null
        fail=1
    fi
}
bare bare-clean 0 a.txt "nothing to see"
bare bare-real-secret 1 src/a.txt "board at $ip"
bare bare-real-secret-pw 1 docs/a.md "$pw"
# scripts/testdata/ is the one excluded directory; scripts/ elsewhere is not.
bare bare-testdata-fake 0 scripts/testdata/x/in.txt "board at $ip $tty $mac"
bare bare-scripts-not-excluded 1 scripts/other.sh "board at $ip"
bare bare-testdata-lookalike 1 xscripts/testdata/in.txt "board at $ip"
# A documentation-range (RFC 5737) address is a placeholder and is allowed.
doc="192.0.""2.55"
bare bare-doc-range-allowed 0 src/b.txt "board at $doc"

# Placeholder allow-list and the opt-out marker: one fixture file per case in
# testdata/check-no-board-secrets. pos-*.txt must be flagged, neg-*.txt not.
fixdir=$here/testdata/check-no-board-secrets
for f in "$fixdir"/pos-*.txt "$fixdir"/neg-*.txt; do
    b=$(basename "$f" .txt)
    case $b in pos-*) want=1 ;; *) want=0 ;; esac
    run "fixture-$b" "$want" a.txt "$(cat "$f")"
done

# Commit messages are keyed by the full sha: the "commit:4ae432f" FIXTURES
# entry must hold whatever abbreviation length git uses, and a hit is
# printed with exactly 12 sha digits.
abbrev_env() { GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.abbrev GIT_CONFIG_VALUE_0=$1; export GIT_CONFIG_COUNT GIT_CONFIG_KEY_0 GIT_CONFIG_VALUE_0; }
top=$(git -C "$here" rev-parse --show-toplevel 2>/dev/null)
fx=4ae432f1e5499e47650cbde4ac5edc3e95836fef
if [ -n "$top" ] && git -C "$top" cat-file -e "$fx^{commit}" 2>/dev/null &&
    git -C "$top" cat-file -e "$fx^^{commit}" 2>/dev/null; then
    clone=$root/c
    git clone -q --shared --no-checkout "$top" "$clone" &&
        git -C "$clone" checkout -q "$fx" &&
        git -C "$clone" config user.email t@example.invalid &&
        git -C "$clone" config user.name t
    for ab in 7 8 12 40; do
        (cd "$clone" && abbrev_env "$ab" && sh "$script" "$fx^" >"$root/out" 2>&1)
        if [ $? -eq 0 ]; then echo "ok   commit-fixture-abbrev-$ab"; else
            echo "FAIL commit-fixture-abbrev-$ab"; cat "$root/out"; fail=1; fi
    done
    # Near miss: the same text in another commit message is still reported.
    (
        cd "$clone" && git commit -q --allow-empty -m "subject

names /dev/tty""S devices" && abbrev_env 8 && sh "$script" "$fx^" >"$root/out" 2>&1
    )
    if [ $? -eq 1 ] && grep -Eq '^tty: commit:[0-9a-f]{12}:3: ' "$root/out" &&
        ! grep -q "commit:${fx%"${fx#???????}"}" "$root/out"; then
        echo "ok   commit-fixture-other-commit-flagged"
    else
        echo "FAIL commit-fixture-other-commit-flagged"; cat "$root/out"; fail=1
    fi
else
    echo "skip commit-fixture-*: commit $fx (or its parent) not in this clone"
fi
# The "commit:561e91b" entry covers that one message and nothing else.
fx2=561e91bc326bf47dc52e7b2d644e13aff3f11084
if [ -n "$top" ] && git -C "$top" cat-file -e "$fx2^{commit}" 2>/dev/null &&
    git -C "$top" cat-file -e "$fx2^^{commit}" 2>/dev/null; then
    clone2=$root/c2
    git clone -q --shared --no-checkout "$top" "$clone2" &&
        git -C "$clone2" checkout -q "$fx2"
    (cd "$clone2" && sh "$script" "$fx2^" >"$root/out" 2>&1)
    if [ $? -eq 0 ]; then echo "ok   commit-fixture-561e91b"; else
        echo "FAIL commit-fixture-561e91b"; cat "$root/out"; fail=1; fi
else
    echo "skip commit-fixture-561e91b: commit not in this clone"
fi
# The "commit:5bfd504" entry allows exactly one old commit message that
# quotes the source-citation placeholder (file:line, an at sign, the word
# tag) as prose, which the ssh-target rule reads as a login. The entry
# passes on that message; the same placeholder text in another commit
# message is still reported, and a real-looking ssh target in a commit
# message (placeholder host spelling, as in root-somehost-flagged) is
# never hidden while the allowed message passes.
fx3=5bfd5047017574bbf5ba0710a84819cff92b2e25
if [ -n "$top" ] && git -C "$top" cat-file -e "$fx3^{commit}" 2>/dev/null &&
    git -C "$top" cat-file -e "$fx3^^{commit}" 2>/dev/null; then
    clone3=$root/c3
    git clone -q --shared --no-checkout "$top" "$clone3" &&
        git -C "$clone3" checkout -q "$fx3" &&
        git -C "$clone3" config user.email t@example.invalid &&
        git -C "$clone3" config user.name t
    (cd "$clone3" && sh "$script" "$fx3^" >"$root/out" 2>&1)
    if [ $? -eq 0 ]; then echo "ok   commit-fixture-5bfd504"; else
        echo "FAIL commit-fixture-5bfd504"; cat "$root/out"; fail=1; fi
    # A dotted ssh target in another commit message: still reported,
    # and the allowed commit never appears in the report.
    (
        cd "$clone3" && git commit -q --allow-empty -m "subject

ssh line@""tag.example.org, read from source 2026-12-08." &&
            sh "$script" "$fx3^" >"$root/out" 2>&1
    )
    if [ $? -eq 1 ] && grep -Eq '^user@host: commit:[0-9a-f]{12}:3: ' "$root/out" &&
        ! grep -q 'commit:5bfd50470175' "$root/out"; then
        echo "ok   commit-fixture-5bfd504-other-flagged"
    else
        echo "FAIL commit-fixture-5bfd504-other-flagged"; cat "$root/out"; fail=1
    fi
    # A real-looking login in a commit message is flagged while the
    # placeholder message passes.
    (
        cd "$clone3" && git reset -q --hard "$fx3" &&
            git commit -q --allow-empty -m "subject

ssh root@""somehost now" &&
            sh "$script" "$fx3^" >"$root/out" 2>&1
    )
    if [ $? -eq 1 ] && grep -q "ssh root@""somehost now" "$root/out" &&
        ! grep -q 'commit:5bfd50470175' "$root/out"; then
        echo "ok   commit-fixture-5bfd504-real-login-flagged"
    else
        echo "FAIL commit-fixture-5bfd504-real-login-flagged"; cat "$root/out"; fail=1
    fi
else
    echo "skip commit-fixture-5bfd504: commit not in this clone"
fi
# The "commit:104b18a51006" entry (2026-12-13) allows the text root@board-1
# in that one commit message. The sha cannot be forced, so the entry's sha is
# swapped for a throwaway commit's sha in a copy of the script. Full scan: the
# throwaway repository has no origin/main, main or origin/HEAD.
fxr=$root/fx104
rm -rf "$fxr"; mkdir -p "$fxr"
(
    cd "$fxr" && git init -q && git config user.email t@example.invalid &&
        git config user.name t && echo x >a.txt && git add a.txt &&
        git commit -q -m "subject

The has-host fixture 'ssh root@""board-1' is replaced by a placeholder."
)
fxsha=$(git -C "$fxr" rev-parse HEAD)
(cd "$fxr" && sh "$script" >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q "^user@host: commit:$(printf %s "$fxsha" | cut -c1-12):" "$root/out"; then
    echo "ok   commit-fixture-104b18a-other-sha-flagged"
else echo "FAIL commit-fixture-104b18a-other-sha-flagged"; cat "$root/out"; fail=1; fi
sed "s/^commit:104b18a51006|/commit:$(printf %s "$fxsha" | cut -c1-12)|/" "$script" >"$root/s.sh"
(cd "$fxr" && sh "$root/s.sh" >"$root/out" 2>&1)
if [ $? -eq 0 ]; then echo "ok   commit-fixture-104b18a-exempt-full-scan"; else
    echo "FAIL commit-fixture-104b18a-exempt-full-scan"; cat "$root/out"; fail=1; fi
# Output sha length does not follow core.abbrev.
for ab in 7 40; do
    rm -rf "$repo"
    (
        mkdir -p "$repo" && cd "$repo" && git init -q -b main . &&
            git config user.email t@example.invalid && git config user.name t &&
            echo base >README && git add README && git commit -q -m base &&
            git commit -q --allow-empty -m "board $ip" &&
            abbrev_env "$ab" && sh "$script" main~1 >"$root/out" 2>&1
    )
    if [ $? -eq 1 ] && grep -Eq '^ipv4: commit:[0-9a-f]{12}:1: ' "$root/out"; then
        echo "ok   commit-sha-12-abbrev-$ab"
    else
        echo "FAIL commit-sha-12-abbrev-$ab"; cat "$root/out"; fail=1
    fi
done
# Bare word@word in prose is not a login; a dotted host, an IPv4 address or an
# ssh-line target still is.
run prose-bare-at-word 0 a.md 'overlay reg = <0x88000000 0x500000>, cite file:line@tag, read at we@'"c8d00e2"' and pin@'"mux4"
run prose-bare-at-word-long 0 a.md 'the node reg@'"address note and pad@"'func are only prose'
run prose-user-host-tld 1 a.md 'contact ops@'"build.example.com"
run ssh-bare-host 1 a.md 'ssh admin@'"somehost"

# commit-message allowlist (MSG_ALLOW): a copy of the script with a throwaway
# repo's commit shas swapped in for the real entry. The placeholder text is
# built at runtime.
ph="ops""@build.example.com"
al=$root/al
rm -rf "$al"; mkdir -p "$al"
(
    cd "$al" && git init -q -b main . &&
        git config user.email t@example.invalid && git config user.name t &&
        echo base >README && git add README && git commit -q -m base &&
        git checkout -q -b topic &&
        git commit -q --allow-empty -m "cite $ph one" &&
        git commit -q --allow-empty -m "cite $ph two"
)
sha1=$(git -C "$al" rev-parse HEAD~1)
sha2=$(git -C "$al" rev-parse HEAD)
real=5bfd5047017574bbf5ba0710a84819cff92b2e25
# Nothing allowlisted: both placeholder messages are flagged.
(cd "$al" && sh "$script" main >"$root/out" 2>&1)
if [ $? -eq 1 ] && [ "$(grep -c 'user@host: commit:' "$root/out")" -eq 2 ]; then echo "ok   msg-allow-none-flagged"; else echo "FAIL msg-allow-none-flagged"; cat "$root/out"; fail=1; fi
# Allowlisted commit skipped; the other commit with the same text still fails.
sed "s/^$real\$/$sha1/" "$script" >"$root/s.sh"
(cd "$al" && sh "$root/s.sh" main >"$root/out" 2>&1)
if [ $? -eq 1 ] && [ "$(grep -c 'user@host: commit:' "$root/out")" -eq 1 ] &&
    grep -q "commit:$(printf %s "$sha2" | cut -c1-12)" "$root/out"; then
    echo "ok   msg-allow-skips-listed-only"
else echo "FAIL msg-allow-skips-listed-only"; cat "$root/out"; fail=1; fi
# Allowlisting both passes; a file content hit still fails.
sed "s/^$real\$/$sha1\n$sha2/" "$script" >"$root/s.sh"
(cd "$al" && sh "$root/s.sh" main >"$root/out" 2>&1)
if [ $? -eq 0 ]; then echo "ok   msg-allow-both-clean"; else echo "FAIL msg-allow-both-clean"; cat "$root/out"; fail=1; fi
(cd "$al" && echo "board at $ip" >g.txt && git add g.txt && git commit -q -m "add g" && sh "$root/s.sh" main >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q "^ipv4: g.txt:1:" "$root/out"; then echo "ok   msg-allow-file-hit-still-fails"; else echo "FAIL msg-allow-file-hit-still-fails"; cat "$root/out"; fail=1; fi

# Compressed and binary files. Every .gz is made here from the fake values.
# zrun NAME WANT DIR ARGS...: run the script in DIR, output in $root/out.
zrun() {
    name=$1 want=$2 dir=$3
    shift 3
    (cd "$dir" && sh "$script" "$@" >"$root/out" 2>&1)
    got=$?
    if [ "$got" -eq "$want" ]; then
        echo "ok   $name"
    else
        echo "FAIL $name: want $want got $got"
        cat "$root/out" 2>/dev/null
        fail=1
    fi
}
# out_has NAME REGEX / out_lacks NAME REGEX: check the output of the last run.
out_has() {
    if grep -aEq -e "$2" "$root/out"; then echo "ok   $1"; else
        echo "FAIL $1: no match for $2"; cat "$root/out"; fail=1; fi
}
out_lacks() {
    if grep -aEq -e "$2" "$root/out"; then
        echo "FAIL $1: unexpected match for $2"; cat "$root/out"; fail=1
    else echo "ok   $1"; fi
}
# newrepo DIR: a repository on branch topic with one base commit on main.
newrepo() {
    rm -rf "$1"
    mkdir -p "$1"
    (
        cd "$1" && git init -q -b main . &&
            git config user.email t@example.invalid && git config user.name t &&
            echo base >README && git add README && git commit -q -m base &&
            git checkout -q -b topic
    )
}
commit_all() { git -C "$1" add . && git -C "$1" commit -q -m "${2:-change}"; }
png() { printf '\211PNG\r\n\032\n\000\000\000\015IHDR\000\000\000\001'; }

z=$root/z
zr=$root/zr
rm -rf "$z"
mkdir -p "$z/clean" "$z/hit" "$z/bad" "$z/bin"
printf 'nothing to see\n' | gzip >"$z/clean/a.log.gz"
printf 'first\nboard at %s\n' "$ip" | gzip >"$z/hit/a.log.gz"
printf 'not gzip data\n' >"$z/bad/c.log.gz"
png >"$z/bin/p.png"
printf '\377\330\377\340\000\020JFIF\000' >"$z/bin/q.jpg"
png | gzip >"$z/bin/r.png.gz"

zrun gz-path-clean 0 "$z" clean
out_has gz-path-clean-message 'clean \(files\)'
zrun gz-path-hit 1 "$z" hit
out_has gz-path-hit-line '^ipv4: hit/a\.log\.gz:2: board at '
zrun gz-path-corrupt 3 "$z" bad
out_has gz-path-corrupt-reason 'cannot scan bad/c\.log\.gz: .*gzip'
out_lacks gz-path-corrupt-not-clean 'clean \('
zrun gz-path-corrupt-and-hit 3 "$z" bad hit
out_has gz-path-corrupt-and-hit-line '^ipv4: hit/a\.log\.gz:2: '
: >"$z/bad/c.log.gz"
zrun gz-path-empty 3 "$z" bad
{ printf 'x\n' | gzip; printf 'junk'; } >"$z/bad/c.log.gz"
zrun gz-path-trailing-garbage 3 "$z" bad
zrun binary-path 0 "$z" bin
out_has binary-path-png '^not scanned \(binary\): bin/p\.png$'
out_has binary-path-jpg '^not scanned \(binary\): bin/q\.jpg$'
out_has binary-path-png-gz '^not scanned \(binary\): bin/r\.png\.gz$'
# The line goes to stderr, not stdout.
(cd "$z" && sh "$script" bin/p.png >"$root/out" 2>/dev/null)
out_lacks binary-path-stderr 'not scanned'

# Text is scanned although it holds a NUL or a byte that is not UTF-8.
printf 'x\000y\nboard at %s\n' "$ip" >"$z/nul.txt"
zrun nul-text-path 1 "$z" nul.txt
out_has nul-text-path-line '^ipv4: nul\.txt:2: '
printf 'x\000y\nboard at %s\n' "$ip" >"$z/nul.unknown"
zrun nul-unknown-ext-path 1 "$z" nul.unknown
printf 'caf\351 %s\n' "$ip" >"$z/latin.txt"
(cd "$z" && LC_ALL=C.UTF-8 sh "$script" latin.txt >"$root/out" 2>&1)
if [ $? -eq 1 ]; then echo "ok   non-utf8-text"; else echo "FAIL non-utf8-text"; cat "$root/out"; fail=1; fi

# A NUL inside a value and UTF-16 text, in both forms. utf16 adds a NUL after
# every byte of its ASCII argument, behind a byte order mark.
utf16() {
    printf '\377\376'
    printf 'board at %s\n' "$1" | od -An -v -to1 |
        while read -r octets; do
            for o in $octets; do printf "\\$o\\000"; done
        done
}
split_ip() { printf 'board at %s\000%s\n' "${ip%.*}" ".${ip##*.}"; }
nz=$root/nz
rm -rf "$nz"
mkdir -p "$nz"
split_ip >"$nz/split.txt"
split_ip | gzip >"$nz/split.log.gz"
utf16 "$ip" >"$nz/wide.txt"
utf16 "$ip" >"$nz/wide.unknown"
printf 'x\000verdin-imx95-%s\n' 12345678 >"$nz/after.txt"
for f in split.txt split.log.gz wide.txt wide.unknown; do
    zrun "nul-path-$f" 1 "$nz" "$f"
    out_has "nul-path-$f-line" "^ipv4: $f:1: "
    newrepo "$zr"
    cp "$nz/$f" "$zr/$f"
    commit_all "$zr"
    zrun "nul-diff-$f" 1 "$zr" main
    out_has "nul-diff-$f-line" "^ipv4: $f:1: "
done
# A value right after a NUL keeps its boundary.
zrun nul-before-value-path 1 "$nz" after.txt
out_has nul-before-value-path-line '^hostname: after\.txt:1: '
newrepo "$zr"
cp "$nz/after.txt" "$zr/after.txt"
commit_all "$zr"
zrun nul-before-value-diff 1 "$zr" main
out_has nul-before-value-diff-line '^hostname: after\.txt:1: '

# Without a gzip program a .gz must not pass. PATH holds the other tools only.
nogz=$root/nogz
mkdir -p "$nogz"
for t in git grep sed mktemp rm mv wc tr cat find sort; do
    ln -s "$(command -v "$t")" "$nogz/$t"
done
shbin=$(command -v sh)
(cd "$z" && PATH=$nogz "$shbin" "$script" clean >"$root/out" 2>&1)
if [ $? -eq 3 ]; then echo "ok   gz-no-gzip"; else echo "FAIL gz-no-gzip"; cat "$root/out"; fail=1; fi
out_has gz-no-gzip-reason 'cannot scan clean/a\.log\.gz: gzip program not found'

# Diff form.
newrepo "$zr"
printf 'nothing to see\n' | gzip >"$zr/a.log.gz"
commit_all "$zr"
zrun gz-diff-clean 0 "$zr" main
newrepo "$zr"
mkdir -p "$zr/d/sub dir"
printf 'first\nboard at %s\n' "$ip" | gzip >"$zr/d/sub dir/a b.log.gz"
commit_all "$zr"
zrun gz-diff-hit 1 "$zr" main
out_has gz-diff-hit-line '^ipv4: d/sub dir/a b\.log\.gz:2: board at '
# From a subdirectory the paths are still the repository's.
zrun gz-diff-subdir 1 "$zr/d" main
# The content comes from HEAD, not from the working tree.
printf 'clean now\n' | gzip >"$zr/d/sub dir/a b.log.gz"
zrun gz-diff-reads-head 1 "$zr" main
# A modified .gz is scanned; one unchanged since the base is not.
git -C "$zr" checkout -q -- . && git -C "$zr" branch -f main HEAD
zrun gz-diff-unchanged 0 "$zr" main
printf 'now %s\n' "$mac" | gzip >"$zr/d/sub dir/a b.log.gz"
commit_all "$zr"
zrun gz-diff-modified 1 "$zr" main
out_has gz-diff-modified-line '^mac: d/sub dir/a b\.log\.gz:1: '
# A deleted .gz is not read.
git -C "$zr" branch -f main HEAD && git -C "$zr" rm -q -r d && git -C "$zr" commit -q -m del
zrun gz-diff-deleted 0 "$zr" main

newrepo "$zr"
printf 'not gzip data\n' >"$zr/c.log.gz"
commit_all "$zr"
zrun gz-diff-corrupt 3 "$zr" main
out_has gz-diff-corrupt-reason 'cannot scan c\.log\.gz: '

newrepo "$zr"
png >"$zr/p.png"
printf 'x\000y\nboard at %s\n' "$ip" >"$zr/nul.txt"
printf 'see %s\n' "$mac" >"$zr/t.txt"
commit_all "$zr"
zrun binary-diff 1 "$zr" main
out_has binary-diff-png '^not scanned \(binary\): p\.png$'
out_has binary-diff-nul-text '^ipv4: nul\.txt:2: '
out_has binary-diff-other-text '^mac: t\.txt:1: '
newrepo "$zr"
png >"$zr/p.png"
commit_all "$zr"
zrun binary-diff-only 0 "$zr" main
out_has binary-diff-only-listed '^not scanned \(binary\): p\.png$'

# Full scan (no base ref) reads tracked .gz files and lists binaries too.
newrepo "$zr"
printf 'board at %s\n' "$ip" | gzip >"$zr/a.log.gz"
png >"$zr/p.png"
commit_all "$zr"
git -C "$zr" branch -q -D main
zrun gz-fullscan 1 "$zr"
out_has gz-fullscan-line '^ipv4: a\.log\.gz:1: '
out_has gz-fullscan-binary '^not scanned \(binary\): p\.png$'

exit $fail
