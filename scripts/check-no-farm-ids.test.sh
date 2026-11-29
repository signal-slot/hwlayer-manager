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

# Allowlist: each allowed shape passes ...
frun loopback 0 a.txt "bind 127.0.0.1 and 0.0.0.0"
frun doc-range 0 a.txt "use 192.0.2.7 or 198.51.100.9 or 203.0.113.4"
frun version-like 0 a.txt "kernel 6.6.157 and BSP 7.8.0"
frun example-domain 0 a.txt "mail t@example.org"
frun noreply-trailer 0 a.txt "Co-Authored-By: N <noreply@anthropic.com>"
frun unit-instance 0 a.txt "systemd[1]: modprobe@drm.service: Deactivated"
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
frun tty-bare-name 1 a.txt "console /dev/tty""USB"
frun usage-name-hz 0 a.txt 'usage: --mode NAME@HZ'
frun lowercase-user-hz-flagged 1 a.txt "ssh root@""hz.corp"
# ... but never hides another identifier on the same line.
frun allow-not-hiding-ip 1 a.txt "bind 127.0.0.1 then $ip"
frun allow-not-hiding-ssh 1 a.txt "dri-devel@lists.freedesktop.org $sshuh"

# The 'secrets-ok' marker skips its own line only.
frun marker-ip 0 a.txt "board at $ip # secrets-ok"
frun marker-mac 0 a.txt "eth $mac # secrets-ok"
frun marker-cred 0 a.txt "$pw # secrets-ok"
frun marker-other-line 1 a.txt "ok # secrets-ok
board at $ip" "a.txt:2:"
# A reference-typed token parameter is allowed, an assignment is not.
frun token-ref-not-hiding 1 a.rs "fn f(token: &str) { let token = abc123; }"

# Rust/C token identifiers (farm-id-fixtures-retry): each shape passes ...
frun id-ready-token 0 a.rs 'let token = ReadyToken(77);'
frun id-next-token 0 a.rs '    next_token: u64,'
frun id-token-param 0 a.rs 'fn f(engine: *mut E, token: u64) -> i32 {'
frun id-token-outparam 0 a.rs '    token: *mut u64,'
frun id-token-deref 0 a.rs '        *token = state.token().0;'
frun id-token-call 0 a.rs 'let token = table.import_fence(fd);'
frun id-c-field 0 a.c 'dc->last_set_token = token;'
frun id-c-slot 0 a.c 'dc->tokens[i].token = token;'
frun id-c-refuse 0 a.c 'dc.refuse_token = 14;'
frun id-c-uint64 0 a.c 'uint64_t token = 55;'
frun id-ready-path 0 a.rs 'assert_eq!(ReadyToken::default(), ReadyToken(0));'
# ... but a quoted literal, or an identifier next to a real one, still fails.
frun id-quoted-literal 1 a.rs "let tok""en = \"hunter2\";" "== credential =="
frun id-quoted-literal-short 1 a.rs "tok""en = \"abc12\";"
frun id-token-not-hiding-pw 1 a.rs "token: u64, $pw" "== credential =="
frun id-token-bare-literal 1 a.c "dc->tok""en = abc123;"
frun id-tty-digits-still-fails 1 a.sh "# console $tty" "== serial/UART path =="
frun id-tty-placeholder-not-hiding 1 a.sh "# /dev/ttyUSB<n> $tty"
# Fixture lines pass only in their own file.
frun fx-sow-risks-ip 0 scripts/check-sow-risks.test.sh "echo 'board at 192.168.""1.20 here'"
frun fx-sow-risks-ip-elsewhere 1 a.sh "echo 'board at 192.168.""1.20 here'"
frun fx-prose-comment 0 crates/composition-fake/tests/readiness_trace.rs "// The same frame without a tok""en: identical trace."
frun fx-prose-elsewhere 1 a.rs "// The same frame without a tok""en: identical trace."
frun fx-ttyusb-placeholder 0 scripts/check-no-board-secrets.test.sh '# placeholder /dev/ttyUSB<n>'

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

exit $fail
