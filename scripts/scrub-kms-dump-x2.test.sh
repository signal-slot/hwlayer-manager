#!/bin/sh
# Self-test of scrub-kms-dump.py for Armadillo-X2 dumps. Run:
#   sh scripts/scrub-kms-dump-x2.test.sh
# (a) every text file of every docs/platform-capabilities.md (i.MX8M Plus section)*/ directory passes
#     the scrubber unchanged (scrubbing is idempotent, nothing left to scrub)
#     and passes check-no-board-secrets.sh;
# (b) synthetic identifiers an X2 dump can carry are scrubbed. All values are
#     made up (RFC 5737/3849 addresses, 00:00:5e:00:53:xx) and the lines that
#     spell them carry the "secrets-ok" marker.
# The scrubber and the dumps are never edited here.
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
py=$here/scrub-kms-dump.py
work=$(mktemp -d "${TMPDIR:-.}/scrub-x2-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

scrub() { python3 "$py" "$@" 2>/dev/null; }

# --- (a) recorded dumps, every dated X2 directory ---
n=0
dirs=0
for d in "$root"/docs/observed/imx8mp-x2-*/; do
    [ -d "$d" ] || continue
    dirs=$((dirs + 1))
    dn=$(basename "$d")
    mkdir -p "$work/repo/docs/observed/$dn"
    for f in "$d"*; do
        [ -f "$f" ] || continue
        grep -Iq '' "$f" || continue # skip binary files (the JPEG)
        n=$((n + 1))
        b=$(basename "$f")
        if scrub "$f" | cmp -s - "$f"; then ok "unchanged by scrub: $dn/$b"; else bad "scrub changes $dn/$b"; fi
        scrub "$f" >"$work/once"
        if scrub "$work/once" | cmp -s - "$work/once"; then :; else bad "scrub not idempotent: $dn/$b"; fi
        cp "$f" "$work/repo/docs/observed/$dn/$b"
    done
done
if [ "$n" -gt 0 ]; then ok "$n text dumps in $dirs directories checked"; else bad "no X2 text dumps found"; fi

# check-no-board-secrets.sh only scans added lines of a git history, so commit
# the dumps into a scratch repository (full-scan fallback, no base ref).
(
    cd "$work/repo" &&
    git init -q . &&
    git add -A &&
    git -c user.name=t -c user.email=t@example.invalid commit -q -m "x2 dumps" &&
    sh "$here/check-no-board-secrets.sh"
) >"$work/nbs.out" 2>&1
if [ $? -eq 0 ]; then ok "check-no-board-secrets.sh passes on the dumps"; else bad "check-no-board-secrets.sh: $(cat "$work/nbs.out")"; fi

# --- (b) synthetic identifiers ---
# scrubbed NAME 'input line' 'text that must not survive' [scrub args...]
scrubbed() {
    name=$1; line=$2; secret=$3; shift 3
    printf '%s\n' "$line" >"$work/in"
    scrub "$@" "$work/in" >"$work/out"
    if grep -qF -e "$secret" "$work/out"; then bad "$name leaks: $(cat "$work/out")"; else ok "$name scrubbed"; fi
}
# MAC address
scrubbed mac 'link/ether 00:00:5e:00:53:01 brd ff:ff:ff:ff:ff:ff' '00:00:5e:00:53:01' # secrets-ok
scrubbed mac-dash 'HWaddr 00-00-5e-00-53-02' '00-00-5e-00-53-02' # secrets-ok
# IPv4 / IPv6
scrubbed ipv4 'inet 192.0.2.10/24 scope global eth0' '192.0.2.10' # secrets-ok
scrubbed ipv6 'inet6 2001:db8::1/64 scope global' '2001:db8::1' # secrets-ok
scrubbed ipv6-link-local 'inet6 fe80::200:5eff:fe00:5301/64 scope link' 'fe80::200:5eff:fe00:5301' # secrets-ok
# user@host prompt, with and without a default Atmark host name
scrubbed prompt 'root@armadillo:~# id' 'root@armadillo' # secrets-ok
scrubbed prompt-suffixed 'atmark@armadillo-1a2b:~$ ls' 'atmark@armadillo-1a2b' # secrets-ok
# serial number (/proc/device-tree/serial-number, "Serial Number:" lines)
scrubbed dt-serial '/proc/device-tree/serial-number: 0000000012345678' '0000000012345678' # secrets-ok
scrubbed serial-number 'Serial Number: 12345678' '12345678' # secrets-ok
scrubbed serial-alnum 'serial-number = ABCD1234' 'ABCD1234' # secrets-ok
# Atmark default host name: scrubbed with --hostname (the way the board
# sessions call the scrubber) ...
scrubbed hostname-armadillo 'Nov 28 10:00:00 armadillo systemd[1]: Started Weston.' 'armadillo ' --hostname armadillo,armadillo-1a2b
scrubbed hostname-armadillo-xxxx 'Linux armadillo-1a2b 6.12.0 #1 SMP PREEMPT aarch64' 'armadillo-1a2b' --hostname armadillo,armadillo-1a2b
# ... and by default (no --hostname) for the Atmark default names.
scrubbed hostname-armadillo-default 'Nov 28 10:00:00 armadillo systemd[1]: Started Weston.' 'armadillo systemd'
scrubbed hostname-armadillo-xxxx-default 'Linux armadillo-1a2b 6.12.0 #1 SMP PREEMPT aarch64' 'armadillo-1a2b'
scrubbed hostname-armadillo-x2-default 'Linux armadillo-x2-1a2b 6.12.0' 'armadillo-x2-1a2b'
scrubbed hostname-armadillo-login 'armadillo login:' 'armadillo login'
# soc_uid / unique id read from /sys/devices/soc0
scrubbed soc-uid 'soc_uid: 0123456789ABCDEF' '0123456789ABCDEF' # secrets-ok
scrubbed soc-id-unique 'soc_id: 0123456789ABCDEF' '0123456789ABCDEF' # secrets-ok
scrubbed soc-uid-backtick-value 'soc_uid: `0123456789ABCDEF`' '0123456789ABCDEF' # secrets-ok

# fixture pair: scripts/testdata/scrub-x2/soc-uid.{input,expected}
scrub "$here/testdata/scrub-x2/soc-uid.input" >"$work/fx"
if cmp -s "$work/fx" "$here/testdata/scrub-x2/soc-uid.expected"; then ok "soc_uid fixture matches expected"; else bad "soc_uid fixture differs from expected"; fi
if grep -qE '0123456789abcdef|00aa11bb22cc33dd' "$work/fx"; then bad "soc_uid fixture leaks"; fi

# Non-identifiers of the same shape stay (false positives would hurt the dumps).
printf '%s\n' 'soc_id: i.MX8MP' 'SoC family: i.MX8M Plus' 'Atmark Armadillo-X2' 'uid=0(root)' >"$work/keep"
if scrub "$work/keep" | cmp -s - "$work/keep"; then ok "soc_id: i.MX8MP kept"; else bad "soc_id family name changed"; fi

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
