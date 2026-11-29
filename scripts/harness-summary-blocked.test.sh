#!/bin/sh
# harness-summary.py reports a BLOCKED verdict as BLOCKED with its reason, never as PASS or FAIL.
# The fixture is SYNTHETIC (records in the shape tools/drm-harness prints): one PASS, one FAIL, one
# BLOCKED scenario. POSIX sh.
set -u
cd "$(dirname "$0")" || exit 1
S=harness-summary.py
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT

cat >"$tmp/mixed.log" <<'EOF'
# SYNTHETIC records, not measurements.
harness version=0.1.0 scenario=move args="--scenario move"
session scenario=move source=master device=/dev/dri/card0 driver=vkms master=yes profile=generic producers=local
output index=0 id=40 connector=Virtual-1 width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes
VERDICT move PASS
harness version=0.1.0 scenario=rotate args="--scenario rotate"
session scenario=rotate source=master device=/dev/dri/card0 driver=vkms master=yes profile=generic producers=local
output index=0 id=40 connector=Virtual-1 width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes
VERDICT rotate FAIL 5 of 6 frames presented
harness version=0.1.0 scenario=modeset args="--scenario modeset"
session scenario=modeset source=master device=/dev/dri/card0 driver=vkms master=yes profile=generic producers=local
output index=0 id=40 connector=Virtual-1 width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes
VERDICT modeset BLOCKED the connector offers only one mode (1920x1080@60, 1 listed)
EOF

python3 -I $S "$tmp/mixed.log" --markdown >"$tmp/m" 2>"$tmp/me"; rc=$?
[ "$rc" -eq 0 ] && ok "markdown exit 0" || bad "markdown exit $rc"
[ -s "$tmp/me" ] && bad "markdown wrote to stderr"
grep -qF "| move | master | 1 | PASS |" "$tmp/m" && ok "move PASS row" || bad "move PASS row"
grep -qF "| rotate | master | 1 | FAIL |" "$tmp/m" && ok "rotate FAIL row" || bad "rotate FAIL row"
grep -qF "| modeset | master | 1 | BLOCKED |" "$tmp/m" && ok "modeset BLOCKED row" || bad "modeset BLOCKED row"
grep -qF "BLOCKED modeset: the connector offers only one mode (1920x1080@60, 1 listed)" "$tmp/m" &&
	ok "BLOCKED reason listed" || bad "BLOCKED reason listed"
grep -qF "FAIL modeset" "$tmp/m" && bad "BLOCKED listed as FAIL"
grep -qF "FAIL rotate: 5 of 6 frames presented" "$tmp/m" && ok "FAIL reason listed" || bad "FAIL reason listed"

python3 -I $S "$tmp/mixed.log" --json >"$tmp/j" 2>"$tmp/je"; rc=$?
[ "$rc" -eq 0 ] && ok "json exit 0" || bad "json exit $rc"
res=$(python3 -I -c '
import json, sys
g = {x["scenario"]: x for x in json.load(open(sys.argv[1]))["groups"]}
print(" ".join("%s=%s" % (k, g[k]["verdict"]) for k in ("move", "rotate", "modeset")))
m = g["modeset"]
print("blocked_runs=%s failed_runs=%s passed_runs=%s" % (m.get("runs_blocked"), m["runs_failed"], m["runs_passed"]))
' "$tmp/j" 2>&1)
case $res in
"move=PASS rotate=FAIL modeset=BLOCKED
blocked_runs=1 failed_runs=0 passed_runs=0") ok "json verdicts and run counts" ;;
*) bad "json verdicts (got: $res)" ;;
esac

# BLOCKED alone: exit 0, never PASS or FAIL.
grep -v 'rotate\|scenario=move\|VERDICT move' "$tmp/mixed.log" >"$tmp/only.log"
python3 -I $S "$tmp/only.log" --json >"$tmp/j"; rc=$?
[ "$rc" -eq 0 ] && ok "blocked-only exit 0" || bad "blocked-only exit $rc"
grep -q '"verdict": "BLOCKED"' "$tmp/j" && ok "blocked-only verdict BLOCKED" || bad "blocked-only verdict"
grep -Eq '"(verdict|result)": "(PASS|FAIL)"' "$tmp/j" && bad "blocked-only reported PASS/FAIL" || ok "blocked-only not PASS/FAIL"

[ "$fail" -eq 0 ] && echo "all passed" || echo "FAILED"
exit "$fail"
