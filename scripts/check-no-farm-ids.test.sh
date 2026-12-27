#!/usr/bin/env bash
# Self-test for check-no-farm-ids.sh.
# Run: bash scripts/check-no-farm-ids.test.sh
# Each case builds a throwaway git repository under $TMPDIR holding a copy of
# the script plus one file, and never touches the real repository.  Fake values
# are assembled from pieces so this file itself stays clean.

# Re-exec under bash when started as `sh` (dash).
if [ -z "${BASH_VERSION:-}" ]; then exec bash "$0" "$@"; fi

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-no-farm-ids.sh
mkdir -p "${TMPDIR:-$PWD/.tmp}"
root=$(mktemp -d "${TMPDIR:-$PWD/.tmp}/nfi-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
repo=$root/r
fail=0

ip="10.1.2.3"
tsnet="board7.tail1234.ts"".net"
tsup=$(printf '%s' "$tsnet" | tr a-z A-Z)
tty="/dev/tty""USB0"
acm="/dev/tty""ACM1"
byid="/dev/serial/by-""id/usb-x"
ttys="/dev/tty""S2"
uh="root@""board7.corp"
sshuh="ssh -p 22 root@""board7"
mac="aa:bb:cc:dd:ee:""ff"
pw="pass""word=hunter2"
tk="to""ken: abc123"
db_pw="DB_PASS""WORD=hunter22"
api_tk="API_TO""KEN=abc123"

# frun NAME WANT FILE CONTENT [PATTERN-EXPECTED-IN-OUTPUT]
frun() {
    local name=$1 want=$2 file=$3 content=$4 pat=${5:-} got
    rm -rf "$repo"
    mkdir -p "$repo/scripts" "$repo/$(dirname "$file")"
    cp "$script" "$repo/scripts/"
    printf '%s\n' "$content" >>"$repo/$file"
    (cd "$repo" && git init -q . && git add . &&
        bash scripts/check-no-farm-ids.sh >"$root/out" 2>&1)
    got=$?
    if [ "$got" -eq "$want" ] && { [ -z "$pat" ] || grep -q -- "$pat" "$root/out"; }; then
        echo "ok   $name"
    else
        echo "FAIL $name: want $want ($pat) got $got"
        cat "$root/out"
        fail=1
    fi
}

frun allow-getty-unit 0 a.txt "getty@tty1.service is active"
frun allow-option-field 0 a.rs "    token: Option<OwnedFd>,"
frun allow-some-assign 0 a.rs "        slot.token = Some(duplicate);"
frun allow-int-field 0 a.rs "    next_token: u64,"
frun allow-ready-token 0 a.rs "let token = ReadyToken(77);"
frun allow-deref-assign 0 a.rs "*token = state.token().0;"
frun allow-ttyusb-placeholder 0 a.sh "# console is /dev/ttyUSB<n>"
frun real-ssh-still-flagged 1 a.txt "ssh deploy""@boardhost"
frun real-quoted-cred-still-flagged 1 a.rs "let tok""en = \"abc123xyz\";"
frun real-tty-digits-still-flagged 1 a.sh "# console is /dev/tty""USB3"
frun clean 0 a.txt "nothing to see; version 1.2.3" "check-no-farm-ids: clean"
frun ipv4 1 a.txt "board at $ip" "== IPv4 address =="
frun ipv4-location 1 d/a.txt "x
$ip" "d/a.txt:2:"
frun tsnet 1 a.txt "host $tsnet" "== .ts.net name =="
frun tsnet-case 1 a.txt "host $tsup"
frun serial-usb 1 a.txt "console $tty" "== serial/UART path =="
frun serial-acm 1 a.txt "console $acm"
frun serial-by-id 1 a.txt "console $byid"
frun serial-ttys-digits 1 a.txt "console $ttys" "== serial/UART path =="
frun serial-ttys-console 1 a.txt "console /dev/tty""S0"
# tty forms that name a slot, not a device: the placeholder forms board-result
# docs use.  A placeholder never hides a real device path on the same line.
frun tty-x-suffix 0 a.txt "console /dev/tty""USBX or ttyX"
frun tty-angle-name 0 a.txt 'console at <tty> (/dev/<tty>)'
frun tty-ttys-placeholder 0 a.txt 'console /dev/ttyS<N> or /dev/ttyS$N and /dev/ttyS${N}'
frun tty-x-not-hiding 1 a.txt "/dev/tty""USBX and $tty" "== serial/UART path =="
frun tty-ttys-placeholder-not-hiding 1 a.txt "/dev/ttyS<N> $ttys"
frun ssh-target 1 a.txt "$sshuh" "== user@host ssh target =="
frun user-at-fqdn 1 a.txt "mail $uh" "== user@host ssh target =="
frun mac 1 a.txt "eth $mac" "== MAC address =="
frun credential-password 1 a.txt "$pw" "== credential =="
frun credential-token 1 a.txt "$tk"
frun credential-quoted 1 a.txt "Pass""word = \"hunter2\""
# Environment-variable spellings and a bare prose credential: "_" before the
# keyword and the colon form must stay flagged.
frun credential-env-password 1 a.txt "$db_pw" "== credential =="
frun credential-env-token 1 a.txt "$api_tk" "== credential =="
frun credential-password-hunter 1 a.txt "pass""word: hunter" "== credential =="

# Allowlist: each allowed shape passes ...
frun loopback 0 a.txt "bind 127.0.0.1 and 0.0.0.0"
frun doc-range 0 a.txt "use 192.0.2.7 or 198.51.100.9 or 203.0.113.4"
frun version-like 0 a.txt "kernel 6.6.157 and BSP 7.8.0"
frun example-domain 0 a.txt "mail t@example.org"
frun noreply-trailer 0 a.txt "Co-Authored-By: N <noreply@anthropic.com>"
frun unit-instance 0 a.txt "systemd[1]: modprobe@drm.service: Deactivated"
frun unit-instance-getty 0 a.txt "systemctl is-active getty@tty1.service; getty@tty1.service active"
frun unit-instance-socket-target 0 a.txt "foo@bar1.socket and baz@qux.target"
frun unit-instance-not-hiding-ssh 1 a.txt "getty@tty1.service then ssh root@""board7"
frun unit-instance-fqdn-flagged 1 a.txt "mail $uh"
frun unit-instance-timer 0 a.txt "systemctl status foo@""a.b:c.timer"
frun unit-instance-sentence-end 0 a.txt "restart getty@tty1.service. Then continue"
frun unit-instance-dotted-host-flagged 1 a.txt "ssh root@""board7.service.consul" "== user@host ssh target =="
frun unit-instance-targets-host-flagged 1 a.txt "ssh admin@""node3.targets.lan" "== user@host ssh target =="
frun unit-instance-user-ip-flagged 1 a.txt "login user@""10.0.""0.1" "== IPv4 address =="
frun rust-option-token 0 a.rs '    token: Option<OwnedFd>,'
frun rust-some-token 0 a.rs '        slot.token = Some(duplicate);'
frun rust-token-literal-still-flagged 1 a.rs "let to""ken = abc123;"
frun mailing-list 0 a.txt "dri-devel@lists.freedesktop.org"
frun git-remote 0 a.txt "git@github.com:org/repo.git"
frun uses-line 0 .github/workflows/w.yml "        uses: actions/checkout@v4"
frun placeholder-cred 0 a.txt 'password=changeme token=null'
frun env-cred 0 a.txt 'token=$TOKEN password=<secret>'
frun rpmsg-tty 0 a.txt "cat /dev/ttyRPMSG0"
frun rust-ref-param 0 a.rs 'fn parse(token: &str) -> u8 {'
frun rust-ref-mut-param 0 a.rs 'fn parse(token: &mut Tok) {'
frun tty-placeholder-angle 0 a.txt "console /dev/ttyUSB<n> or /dev/ttyACM<n>"
frun tty-placeholder-var 0 a.txt 'console /dev/ttyACM$N and /dev/ttyUSB${N}'
frun tty-placeholder-not-hiding 1 a.txt "/dev/ttyUSB<n> and $tty" "== serial/UART path =="
frun tty-real-usb3 1 a.txt "console /dev/tty""USB3" "== serial/UART path =="
frun tty-real-usb3-after-placeholder 1 a.txt "/dev/ttyUSB<n> then /dev/tty""USB3" "== serial/UART path =="
frun tty-bare-name 1 a.txt "console /dev/tty""USB"
frun usage-name-hz 0 a.txt 'usage: --mode NAME@HZ'
frun lowercase-user-hz-flagged 1 a.txt "ssh root@""hz.corp"
frun systemd-getty-unit 0 a.txt 'getty@tty1.service is active'
frun systemd-socket-unit 0 a.txt "systemctl status foo""@bar.socket foo""@bar.timer"
frun systemd-unit-not-hiding 1 a.txt "getty""@tty1.service and ssh admin@""somehost" "== user@host ssh target =="
frun admin-at-host-flagged 1 a.txt "ssh admin@""somehost" "== user@host ssh target =="
# Prose naming ssh and a login shape is not an ssh command line: a middle
# word ending in sentence punctuation ends the command.  A
# real ssh command line stays flagged, also with an option and a key path.
frun ssh-prose-semicolon 0 a.txt '# Display-mode strings are not ssh targets; real user@host targets still are.'
frun ssh-prose-comma 0 a.txt 'ssh options, then the user@host shape in prose; no command here'
frun ssh-command-option-still 1 a.txt "ssh -i ~/.ssh/id_ed25519.pub root@""board7" "== user@host ssh target =="
frun ssh-command-port-forward 1 a.txt "ssh -L 8080:localhost:80 root@""board7" "== user@host ssh target =="
frun ssh-command-quoted-option 1 a.txt "ssh -o 'ProxyJump=gw' root@""board7" "== user@host ssh target =="
frun ssh-command-after-prose 1 a.txt "run ssh root@""board7 to reach the board" "== user@host ssh target =="
# Templated unit names and an Option-typed token field are not an ssh target
# and not a credential; a quoted literal assigned to token is one.
frun getty-unit-two-instances 0 a.txt "systemctl restart getty@tty1.service getty@tty2.service"
frun rust-token-option-generic 0 a.rs '    token: Option<Arc<RawFd>>,'
frun token-quoted-literal 1 a.rs 'tok''en = "hunter2-passwd"' "== credential =="
frun rust-token-option 0 a.rs '    token: Option<OwnedFd>,'
frun rust-token-some 0 a.rs '        slot.token = Some(duplicate);'
frun token-quoted-still-flagged 1 a.rs 'tok''en = "abc123"' "== credential =="
frun token-some-string-flagged 1 a.rs 'tok''en = Some("abc123");' "== credential =="
frun token-hex-long-flagged 1 a.rs 'let mut tok''en = 0x9f3a1b2c4d5e6f7a;' "== credential =="
frun token-some-not-hiding 1 a.rs 'slot.token = Some(x); tok''en = "abc123"' "== credential =="
frun quoted-example-size-of 0 a.md 'Code such as `let token = size_of::<T>();` is fine'
frun quoted-example-hex 0 a.md 'or `let mut token = 0xDEAD_BEEF;` is fine'
frun token-hex-short-ok 0 a.rs 'let mut token = 0x1234_5678;'
frun quoted-example-not-widened 1 a.rs 'let token = abc123' "== credential =="
# ... but never hides another identifier on the same line.
frun allow-not-hiding-ip 1 a.txt "bind 127.0.0.1 then $ip"
frun allow-not-hiding-ssh 1 a.txt "dri-devel@lists.freedesktop.org $sshuh"

# Placeholder-login allowlist: prose naming the placeholder login user@host
# (no domain) is not an ssh target, and a real login on the same line or a
# dotted host is still caught.
frun prose-user-at-host 0 a.txt '# Display-mode strings are not ssh targets; real user@host targets still are.'
frun user-at-host-bare 0 a.txt "connect with user@host and a password prompt"
frun prose-user-at-host-not-hiding 1 a.txt "user@host targets, then ssh root@""board7.corp" "== user@host ssh target =="

# Placeholder tailnet name: the literal board.ts.net is allowed; another
# tailnet name on the same line, or a subdomain of it, stays flagged.
frun tsnet-placeholder-literal 0 a.txt "Login root@board.t""s.net and more"
frun tsnet-placeholder-not-hiding 1 a.txt "root@board.t""s.net and $tsnet" "== .ts.net name =="
frun tsnet-subdomain-flagged 1 a.txt "host x.board.t""s.net" "== .ts.net name =="
frun user-at-host-dotted-flagged 1 a.txt "mail user@""host.example.org" "== user@host ssh target =="
frun planted-ssh-example-com 1 a.txt "ssh root@""board.example.com" "== user@host ssh target =="

# The 'secrets-ok' marker skips its own line only.
frun marker-ip 0 a.txt "board at $ip # secrets-ok"
frun marker-mac 0 a.txt "eth $mac # secrets-ok"
frun marker-cred 0 a.txt "$pw # secrets-ok"
frun marker-other-line 1 a.txt "ok # secrets-ok
board at $ip" "a.txt:2:"
# A reference-typed token parameter is allowed, an assignment is not.
frun token-ref-not-hiding 1 a.rs "fn f(token: &str) { let token = abc123; }"

# ReadyToken identifiers are code, not credentials; real credentials stay flagged.
frun rt-int-field 0 a.rs "    next_token: u64,"
frun rt-int-param 0 a.rs "fn pending(token: u64) -> u8 {"
frun rt-ptr-param 0 a.rs "    token: *mut u64,"
frun rt-ctor 0 a.rs "let token = ReadyToken(7);"
frun rt-ctor-self 0 a.rs "let token = ReadyToken(self.next_token);"
frun rt-suffix-literal 0 a.rs "let mut next_token = 100u64;"
frun rt-path 0 a.rs "assert_eq!(ReadyToken::default(), ReadyToken(0));"
frun rt-let-call 0 a.rs "let token = engine.backend_mut().import_fence(fence);"
frun rt-let-closure 0 a.rs "let token = |slot: usize| {"
frun rt-assign-semi 0 a.c "dc.refuse_token = 14;"
frun rt-deref 0 a.rs "*token = state.token().0;"
frun rt-prose 0 a.md '/* 0 means "no token: complete". */'
frun rt-real-eq 1 a.txt "to""ken = abcdef123" "== credential =="
frun rt-real-eq-prefix 1 a.txt "api_to""ken = abcdef123" "== credential =="
frun rt-real-pw 1 a.txt "pass""word: hunter22" "== credential =="

# Narrowed token rule: identifiers, calls, types, hex numbers and prose are not
# credentials; quoted or opaque mixed letter/digit literals still are.
frun tok-size-of 0 a.txt "let to""ken = size_of::<ReadyToken>();"
frun tok-hex 0 a.txt "let mut to""ken = 0xDEAD_BEEF;"
frun tok-hex-suffix 0 a.txt "let mut to""ken = 0xDEAD_BEEF_u64;"
frun tok-prose 0 a.txt "// Time-out is per to""ken: once one buffer waits"
frun tok-prose-failed 0 a.txt "/// A failed to""ken: the buffer is refused"
frun tok-self-field 0 a.txt "let to""ken = self.next;"
frun tok-quoted-real 1 a.txt "to""ken=\"abc123secret\"" "== credential =="
frun tok-single-quoted 1 a.txt "to""ken = 'abc123secret'" "== credential =="
frun tok-opaque 1 a.txt "api_to""ken: 9f8e7d6c5b" "== credential =="
frun pw-hunter2-yaml 1 a.txt "pass""word: hunter2" "== credential =="
frun tok-jwt 1 a.txt "to""ken: eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.sig123" "== credential =="
frun tok-dotted 1 a.txt "to""ken=abc123.secret" "== credential =="
frun tok-b64-plus 1 a.txt "to""ken: AbC+/9xyz" "== credential =="
frun tok-b64-slash 1 a.txt "to""ken=Abcdef/ghij" "== credential =="
frun tok-not-hiding 1 a.txt "to""ken: u64 and to""ken=abc123secret" "== credential =="

# Redaction fixtures: allowlisted per file and per text; the same text elsewhere
# or a different real-looking value in the same file stays flagged.
fxip="10.9.8"".7"
oip="10.20.30"".41"
omac="02:11:22:33:44:""55"
frun fx-bundle-scenarios 0 scripts/board-run-bundle-scenarios.test.sh "echo planted $fxip $mac"
frun fx-bundle-other-file 1 scripts/other.sh "echo planted $fxip" "== IPv4 address =="
frun fx-bundle-other-ip 1 scripts/board-run-bundle-scenarios.test.sh "echo board $oip" "== IPv4 address =="
frun fx-bundle-other-mac 1 scripts/board-run-bundle-scenarios.test.sh "echo mac $omac" "== MAC address =="
frun real-ip-doc 1 docs/a.md "board at $oip" "== IPv4 address =="
frun real-tty-doc 1 docs/a.md "console /dev/tty""USB3" "== serial/UART path =="
frun getty-unit 0 docs/a.md "getty@tty1.service is active"
frun getty-serial-ttys 0 docs/a.md "serial-getty@ttyS0.service is active"
frun getty-serial-ttyama 0 a.sh "# serial-getty@ttyAMA0.service is the console unit"
frun getty-not-hiding 1 docs/a.md "getty@tty1.service and root@""board7.corp" "target =="
frun getty-lookalike-host 1 docs/a.md "mail getty@""ttyS0.corp" "target =="
frun real-ssh-still 1 docs/a.md "ssh root@""board1.lan" "== user@host ssh target =="
frun rt-real-ghp 1 a.txt "to""ken: ghp_xxx1234"
frun rt-real-after-ctor 1 a.rs "let token = ReadyToken(7); to""ken = abcdef123;x"
frun rt-real-after-int 1 a.rs "next_token: u64, to""ken: ghp_abc123"
# A field typed as a standard generic is a type, not a secret; the allow
# entry never hides a second credential on the line.  The Option(fd) field
# assignment is a per-file fixture only: elsewhere it stays flagged.
frun rt-option-field 0 a.rs "    token: Option<OwnedFd>,"
frun rt-option-not-hiding 1 a.rs "token: Option<OwnedFd>, $tk"
frun getty-unit 0 a.txt "systemd[1]: getty@tty1.service: Deactivated."
frun getty-unit-not-hiding 1 a.txt "getty""@tty1.service $uh" "== user@host ssh target =="

# Fixtures are per file and per string.
frun fixture-other-file 1 a.txt "echo 192.168.""1.5"
frun fixture-own-file 0 scripts/check-zephyr-apps.test.sh "echo 192.168.""1.5"
frun fixture-wrong-string 1 scripts/check-zephyr-apps.test.sh "echo $ip"

# Exclusions: the lockfile is never scanned.
frun excluded-lockfile 0 Cargo.lock "version = \"1.2.3.4\""

# Several categories in one file: every category is reported, exit is 1.
frun multi 1 a.txt "$ip
$tty" "== serial/UART path =="
if grep -q '== IPv4 address ==' "$root/out"; then echo "ok   multi-ipv4"; else echo "FAIL multi-ipv4"; fail=1; fi

# Only tracked files are scanned.
rm -rf "$repo"
mkdir -p "$repo/scripts"
cp "$script" "$repo/scripts/"
echo "board at $ip" >"$repo/untracked.txt"
(cd "$repo" && git init -q . && git add scripts && bash scripts/check-no-farm-ids.sh >"$root/out" 2>&1)
if [ $? -eq 0 ]; then echo "ok   untracked-ignored"; else echo "FAIL untracked-ignored"; fail=1; fi

# Started as `sh` (dash) it must give the same result as under bash.
(cd "$repo" && sh scripts/check-no-farm-ids.sh >"$root/out" 2>&1)
if [ $? -eq 0 ] && ! grep -q 'Syntax error' "$root/out"; then echo "ok   run-via-sh-clean"; else echo "FAIL run-via-sh-clean"; cat "$root/out"; fail=1; fi
echo "board at $ip" >"$repo/bad.txt"
(cd "$repo" && git add bad.txt && sh scripts/check-no-farm-ids.sh >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q 'bad.txt:1' "$root/out"; then echo "ok   run-via-sh-flagged"; else echo "FAIL run-via-sh-flagged"; cat "$root/out"; fail=1; fi
(cd "$repo" && git rm -qf bad.txt)

# POSIX sh: the script parses under dash -n (when dash is installed).
if command -v dash >/dev/null 2>&1; then
    if dash -n "$script" 2>"$root/out"; then echo "ok   dash-parse"; else echo "FAIL dash-parse"; cat "$root/out"; fail=1; fi
fi

# Runs from a subdirectory of the repository.
(cd "$repo/scripts" && bash check-no-farm-ids.sh >"$root/out" 2>&1)
if [ $? -eq 0 ]; then echo "ok   from-subdir"; else echo "FAIL from-subdir"; fail=1; fi

# scripts/testdata/ is the one excluded directory; its fake values pass, the
# same text in a normal file (also under scripts/) is still reported.
frun testdata-fake 0 scripts/testdata/x/in.txt "board at $ip $tty $mac"
frun real-secret-normal-file 1 src/a.txt "board at $ip"
frun real-secret-scripts-dir 1 scripts/other.sh "board at $ip"
frun testdata-lookalike 1 xscripts/testdata/in.txt "board at $ip"

# Committed repository with no remote and no base ref (the scanner always
# scans every tracked file): a clean commit passes, a planted value fails.
full=$root/full
rm -rf "$full"
mkdir -p "$full/scripts"
cp "$script" "$full/scripts/"
fscan() { (cd "$full" && timeout 120 bash scripts/check-no-farm-ids.sh </dev/null >"$root/out" 2>&1); }
(cd "$full" && git init -q -b topic . && git config user.email t@example.invalid &&
    git config user.name t && printf '%s\n' "nothing to see" >a.txt &&
    git add . && git commit -q -m base </dev/null)
fscan
if [ $? -eq 0 ]; then echo "ok   fullscan-clean"; else echo "FAIL fullscan-clean"; cat "$root/out"; fail=1; fi
# Planted at run time. This scanner allowlists the documentation range, so
# the planted value is a credential assignment instead.
printf '%s=%s\n' "pass""word" "hunter""2" >"$full/b.txt"
(cd "$full" && git add b.txt && git commit -q -m plant </dev/null)
fscan
if [ $? -eq 1 ] && grep -q 'b.txt:1' "$root/out"; then echo "ok   fullscan-planted"; else echo "FAIL fullscan-planted"; cat "$root/out"; fail=1; fi

# Commit messages are not this scanner's subject (unlike
# check-no-board-secrets.sh, which scans them): a clean tree passes the
# repo-wide scan even when a commit message names the ttyS device class in
# prose, and the same device class carrying a number in a tracked file is
# still reported.
cm=$root/cmsg
rm -rf "$cm"
mkdir -p "$cm/scripts"
cp "$script" "$cm/scripts/"
(cd "$cm" && git init -q -b topic . && git config user.email t@example.invalid &&
    git config user.name t && printf '%s\n' "nothing to see" >a.txt &&
    git add . &&
    git commit -q -m "now including /dev/tty""S devices, which the serial scan" </dev/null)
(cd "$cm" && timeout 120 bash scripts/check-no-farm-ids.sh </dev/null >"$root/out" 2>&1)
if [ $? -eq 0 ]; then echo "ok   msg-prose-not-scanned"; else echo "FAIL msg-prose-not-scanned"; cat "$root/out"; fail=1; fi
printf '%s\n' "console /dev/tty""S2" >"$cm/b.txt"
(cd "$cm" && git add b.txt && bash scripts/check-no-farm-ids.sh </dev/null >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q '== serial/UART path ==' "$root/out"; then echo "ok   msg-prose-file-still-flagged"; else echo "FAIL msg-prose-file-still-flagged"; cat "$root/out"; fail=1; fi

# FILE... mode: scan only the named files.
fa=$root/fa
rm -rf "$fa"
mkdir -p "$fa/scripts" "$fa/sub"
cp "$script" "$fa/scripts/"
(cd "$fa" && git init -q . && printf '%s\n' "nothing here" >sub/clean.txt &&
    printf '%s\n' "board at $ip" >sub/bad.txt && git add scripts)
(cd "$fa" && bash scripts/check-no-farm-ids.sh sub/clean.txt >"$root/out" 2>&1)
if [ $? -eq 0 ] && grep -q 'clean' "$root/out"; then echo "ok   filearg-clean"; else echo "FAIL filearg-clean"; cat "$root/out"; fail=1; fi
(cd "$fa" && bash scripts/check-no-farm-ids.sh sub/bad.txt sub/clean.txt >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q '== IPv4 address ==' "$root/out" && grep -q '^sub/bad.txt:1:' "$root/out"; then echo "ok   filearg-dotted-quad"; else echo "FAIL filearg-dotted-quad"; cat "$root/out"; fail=1; fi
(cd "$fa/sub" && bash ../scripts/check-no-farm-ids.sh clean.txt bad.txt >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q '^sub/bad.txt:1:' "$root/out"; then echo "ok   filearg-from-subdir"; else echo "FAIL filearg-from-subdir"; cat "$root/out"; fail=1; fi
# A FILE name with spaces and a quote, run under sh.
printf '%s\n' "board at $ip" >"$fa/sub/it's bad.txt"
(cd "$fa" && sh scripts/check-no-farm-ids.sh "sub/it's bad.txt" >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q "^sub/it's bad.txt:1:" "$root/out"; then echo "ok   filearg-quoted-name-sh"; else echo "FAIL filearg-quoted-name-sh"; cat "$root/out"; fail=1; fi
rm -f "$fa/sub/it's bad.txt"
(cd "$fa" && bash scripts/check-no-farm-ids.sh sub/clean.txt >"$root/out" 2>&1)
if [ $? -eq 0 ]; then echo "ok   filearg-ignores-other-hits"; else echo "FAIL filearg-ignores-other-hits"; fail=1; fi
printf '%s\n' "board at $ip # secrets-ok" >"$fa/sub/marked.txt"
(cd "$fa" && bash scripts/check-no-farm-ids.sh sub/marked.txt >"$root/out" 2>&1)
if [ $? -eq 0 ]; then echo "ok   filearg-marker"; else echo "FAIL filearg-marker"; fail=1; fi
(cd "$fa" && bash scripts/check-no-farm-ids.sh sub/clean.txt sub/missing.txt >"$root/out" 2>&1)
if [ $? -eq 2 ]; then echo "ok   filearg-missing"; else echo "FAIL filearg-missing"; fail=1; fi
# Directory arguments: walked recursively, every regular file checked.
mkdir -p "$fa/d/clean/sub" "$fa/d/dirty/a/b" "$fa/d/empty"
printf '%s\n' "nothing here" >"$fa/d/clean/sub/ok.txt"
printf '\377\000\377 board at %s\n' "$ip" >"$fa/d/clean/sub/photo.jpg"
printf '%s\n' "nothing here" >"$fa/d/dirty/top.txt"
printf '%s\n' "board at $ip" >"$fa/d/dirty/a/b/deep.txt"
(cd "$fa" && sh scripts/check-no-farm-ids.sh d/clean >"$root/out" 2>&1)
if [ $? -eq 0 ] && grep -q 'clean' "$root/out"; then echo "ok   dirarg-clean-skips-binary"; else echo "FAIL dirarg-clean-skips-binary"; cat "$root/out"; fail=1; fi
(cd "$fa" && sh scripts/check-no-farm-ids.sh d/dirty >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q '^d/dirty/a/b/deep.txt:1:' "$root/out"; then echo "ok   dirarg-nested-planted"; else echo "FAIL dirarg-nested-planted"; cat "$root/out"; fail=1; fi
(cd "$fa" && sh scripts/check-no-farm-ids.sh d/clean d/dirty >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q '^d/dirty/a/b/deep.txt:1:' "$root/out"; then echo "ok   dirarg-mixed"; else echo "FAIL dirarg-mixed"; cat "$root/out"; fail=1; fi
(cd "$fa/d" && sh ../scripts/check-no-farm-ids.sh dirty/ >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q '^d/dirty/a/b/deep.txt:1:' "$root/out"; then echo "ok   dirarg-from-subdir"; else echo "FAIL dirarg-from-subdir"; cat "$root/out"; fail=1; fi
(cd "$fa" && sh scripts/check-no-farm-ids.sh d/empty >"$root/out" 2>&1)
if [ $? -eq 0 ] && grep -q 'clean' "$root/out"; then echo "ok   dirarg-empty-not-repowide"; else echo "FAIL dirarg-empty-not-repowide"; cat "$root/out"; fail=1; fi
(cd "$fa" && sh scripts/check-no-farm-ids.sh d/clean d/nonexistent >"$root/out" 2>&1)
if [ $? -eq 2 ]; then echo "ok   dirarg-missing"; else echo "FAIL dirarg-missing"; fail=1; fi
rm -rf "$fa/d"
# No-arg mode still scans every tracked file.
(cd "$fa" && git add sub/bad.txt && bash scripts/check-no-farm-ids.sh >"$root/out" 2>&1)
if [ $? -eq 1 ] && grep -q 'sub/bad.txt:1' "$root/out"; then echo "ok   noarg-unchanged"; else echo "FAIL noarg-unchanged"; cat "$root/out"; fail=1; fi

exit $fail
