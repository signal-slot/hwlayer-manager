#!/bin/sh
# board-log-privacy.test.sh - a redacted board log passes the privacy checkers.
# Builds a synthetic board-scenarios log (documentation-range addresses and
# made-up names only), then checks:
#   1. check-no-board-secrets.sh and check-no-farm-ids.sh flag the raw log
#      (they scan a git tree, so the log is committed to a scratch repo);
#   2. after redact-board-log.sh both pass;
#   3. the trace lines still parse (drm-harness trace-check if built,
#      else trace-events.sh).
# Usage: sh scripts/board-log-privacy.test.sh      POSIX sh, busybox-ok.
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
T=$(mktemp -d "${TMPDIR:-.}/blp.XXXXXX") || exit 2
trap 'rm -rf "$T"' EXIT INT TERM
fail=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*"; fail=1; }

raw=$T/raw.log
red=$T/red.log
tty=/dev/tty
tty=${tty}USB0
{
    echo '# row A1 two-planes' # secrets-ok
    echo 'Linux fakeboard-imx95-00000000 6.6.0 #1 SMP aarch64' # secrets-ok
    echo 'Serial Number: 00000042' # secrets-ok
    echo "login on $tty as root@fakeboard-imx95-00000000:~#" # secrets-ok
    echo 'ssh to 192.0.2.17 ok, peer 2001:db8::17' # secrets-ok
    echo 'link eth0 addr 00:00:5e:00:53:2a up' # secrets-ok
    echo 'CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1000000000 at_unit=same build="sample" board="sample"'
    echo 'CETRACE v=1 ev=commit seq=1 t=1000300000 at=0 out=0 result=ok sub=1 dur=80000'
    echo 'CETRACE v=1 ev=latched seq=2 t=1016900000 at=0 out=0 sub=1 tev=1016667000'
    echo 'VERDICT two-planes PASS 2 buffers on planes 31,35 (bottom,top)'
} >"$raw"

# scan FILE: commit FILE alone to a scratch repo (branch "work", so the
# checkers do a full scan) and run both checkers there.
# Return: bit 1 = board-secrets hit, bit 2 = farm-ids hit, 16 = no repo.
scan() {
    rm -rf "$T/repo"
    mkdir -p "$T/repo"
    cp "$1" "$T/repo/board.log"
    (
        cd "$T/repo" &&
            git init -q -b work . &&
            git add board.log &&
            git -c user.name=t -c user.email=t@example.invalid commit -q -m scan
    ) >/dev/null 2>&1 || return 16
    s=0
    (cd "$T/repo" && sh "$root/scripts/check-no-board-secrets.sh" >"$T/sec.out" 2>&1) || s=$((s | 1))
    (cd "$T/repo" && bash "$root/scripts/check-no-farm-ids.sh" >"$T/farm.out" 2>&1) || s=$((s | 2))
    return $s
}

scan "$raw"
r=$?
if [ "$r" -eq 16 ]; then
    echo "NOTE: scratch git repo unavailable; raw-log flag check skipped"
else
    if [ $((r & 1)) -ne 0 ]; then ok "board-secrets flags the raw log"
    else echo "NOTE: check-no-board-secrets.sh does not flag the lone raw file"; fi
    if [ $((r & 2)) -ne 0 ]; then ok "farm-ids flags the raw log"
    else echo "NOTE: check-no-farm-ids.sh does not flag the lone raw file"; fi
    [ "$r" -ne 0 ] || bad "neither checker flags the raw log: test proves nothing"
fi

sh "$here/redact-board-log.sh" "$raw" >"$red" || bad "redact-board-log.sh failed"

scan "$red"
r=$?
if [ "$r" -eq 0 ]; then ok "redacted log passes both checkers"
elif [ "$r" -eq 16 ]; then echo "NOTE: scratch git repo unavailable; redacted-log check skipped"
else
    bad "redacted log still flagged (rc=$r)"
    cat "$T/sec.out" "$T/farm.out"
fi
for p in 192.0.2.17 2001:db8 00:00:5e fakeboard 00000042 USB0; do # secrets-ok
    ! grep -q "$p" "$red" || bad "leftover $p in redacted log"
done
grep -E '^(CETRACE|VERDICT) ' "$raw" >"$T/a"
grep -E '^(CETRACE|VERDICT) ' "$red" >"$T/b"
if cmp -s "$T/a" "$T/b"; then ok "trace and VERDICT lines unchanged"; else bad "trace lines altered"; fi

hb=
for c in "$root/target/release/drm-harness" "$root/target/debug/drm-harness"; do
    if [ -x "$c" ]; then hb=$c; break; fi
done
if [ -n "$hb" ] && "$hb" trace-check "$red" >"$T/tc.out" 2>&1; then
    ok "trace-check parses the redacted log"
elif [ -n "$hb" ]; then
    bad "trace-check rejects the redacted log"
    cat "$T/tc.out"
elif sh "$here/trace-events.sh" --require commit,latched "$red" >"$T/te.out" 2>&1; then
    ok "trace-events.sh sees commit and latched (drm-harness not built)"
else
    bad "trace-events.sh failed on the redacted log"
    cat "$T/te.out"
fi

if [ "$fail" -eq 0 ]; then echo PASS; else echo FAILED; fi
exit "$fail"
