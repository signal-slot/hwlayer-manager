#!/bin/sh
# Self-test for wp0-later-summary.py. Fixtures are synthetic.
set -u
cd "$(dirname "$0")" || exit 1
D=testdata/wp0-later-summary
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
has() { printf '%s\n' "$out" | grep -qF -- "$1" && ok "$2" || bad "$2"; }
hasnt() { if printf '%s\n' "$out" | grep -qF -- "$1"; then bad "$2"; else ok "$2"; fi; }

python3 -I wp0-later-summary.py --self-test >/dev/null && ok "self-test" || bad "self-test"

out=$(python3 -I wp0-later-summary.py --camera video-ui=$D/camera-pass.txt \
    --camera priority-hold=$D/camera-fail.txt $D/synthetic-*.log 2>&1)
[ $? -eq 0 ] && ok "exit 0 with FAIL data" || bad "exit 0 with FAIL data"
has "| video-ui | PASS | PASS | NV12 placed on plane 71; TEST_ONLY=pass; committed for real" "video-ui row"
has "| priority-hold | PASS | FAIL | priority held for 4 frames; refused frame seen (1)" "priority row"
has "| producer-crash | FAIL | not measured | producer killed (SIGKILL); stale buffer: held-then-fallback; unsafe release: no; recovered after 3 frames" "crash row"
hasnt "192.0.2"".9" "IPv4 redacted"
hasnt "example.net" "host name redacted"
hasnt "root@" "user@host redacted"
hasnt "/dev/dri" "device path not printed"

out=$(python3 -I wp0-later-summary.py $D/synthetic-video-ui.log 2>&1)
has "| priority-hold | not measured | not measured | not measured |" "missing priority-hold not measured"
has "| producer-crash | not measured | not measured | not measured |" "missing producer-crash not measured"

out=$(python3 -I wp0-later-summary.py 2>&1); [ $? -eq 2 ] && ok "no log: exit 2" || bad "no log: exit 2"
out=$(python3 -I wp0-later-summary.py /nonexistent/x.log 2>&1); [ $? -eq 2 ] && ok "missing file: exit 2" || bad "missing file: exit 2"
out=$(python3 -I wp0-later-summary.py --camera bogus=x $D/synthetic-video-ui.log 2>&1)
[ $? -eq 2 ] && ok "bad camera scenario: exit 2" || bad "bad camera scenario: exit 2"

if [ "$fail" -eq 0 ]; then echo "wp0-later-summary.test: PASS"; else echo "wp0-later-summary.test: FAIL"; exit 1; fi
