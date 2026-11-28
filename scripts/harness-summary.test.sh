#!/bin/sh
# Self-test for harness-summary.py. Fixtures are synthetic.
# POSIX sh, so both `sh` and `bash` run it.
set -u
cd "$(dirname "$0")" || exit 1
D=testdata/harness-summary
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
has() { printf '%s\n' "$out" | grep -qF -- "$1" && ok "$2" || bad "$2"; }

# Single run, markdown only.
out=$(python3 -I harness-summary.py --markdown $D/synthetic-move-master.log 2>&1)
rc=$?
[ "$rc" -eq 0 ] && ok "move exit 0" || bad "move exit 0"
has "| move | master | 1 | PASS |" "move verdict row"
has "16900/16900/17100/17100 (n=2, mean 17000)" "latency stats"
has "layer 0 -> 86(primary); layer 1 -> 143(overlay)" "plane assignments"
has "not measured" "unmeasured fields stay not measured"
if printf '%s\n' "$out" | grep -qF '"schema"'; then bad "--markdown has no JSON"; else ok "--markdown has no JSON"; fi

# All fixtures together: a FAIL verdict inside records is data, exit 0.
out=$(python3 -I harness-summary.py --markdown $D/*.log 2>&1)
rc=$?
[ "$rc" -eq 0 ] && ok "all fixtures exit 0" || bad "all fixtures exit 0"
has "| rotate | kernel-lease | 2 | FAIL |" "rotate runs merged, FAIL verdict"
has "| zorder-alpha | dlm | 1 | PASS |" "dlm group"
has "| combos | master | 1 | PASS |" "combos group"
has "| revoke | master | 1 | FAIL |" "revoke group"
has "revoke needs --source kernel-lease" "revoke error listed"

# JSON mode.
python3 -I harness-summary.py --json $D/*.log | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
assert d["schema"] == 1
g = {(x["scenario"], x["source"]): x for x in d["groups"]}
assert g[("rotate", "kernel-lease")]["runs"] == 2
assert g[("move", "master")]["metrics"]["latency"]["median"] == 16900
assert g[("move", "master")]["metrics"]["commit"] == "not measured"
' && ok json || bad json

# The script's own self-test.
python3 -I harness-summary.py --self-test >/dev/null 2>&1 && ok "--self-test" || bad "--self-test"

# Error paths: exit 2.
python3 -I harness-summary.py "$tmp/missing.log" >/dev/null 2>&1
rc=$?
[ "$rc" -eq 2 ] && ok "missing file exit 2" || bad "missing file exit 2"
python3 -I harness-summary.py >/dev/null 2>&1
rc=$?
[ "$rc" -eq 2 ] && ok "no argument exit 2" || bad "no argument exit 2"
python3 -I harness-summary.py --bogus $D/synthetic-move-master.log >/dev/null 2>&1
rc=$?
[ "$rc" -eq 2 ] && ok "unknown option exit 2" || bad "unknown option exit 2"
echo "not a record at all" > "$tmp/junk.log"
err=$(python3 -I harness-summary.py "$tmp/junk.log" 2>&1 >/dev/null)
rc=$?
[ "$rc" -eq 2 ] && ok "junk input exit 2" || bad "junk input exit 2"
printf '%s\n' "$err" | grep -q "^error:" && ok "error message" || bad "error message"
exit $fail
