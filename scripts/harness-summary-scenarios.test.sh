#!/bin/sh
# harness-summary.py on the modeset and recovery scenarios' records.
#
# Fixtures (scripts/testdata/harness-summary-scenarios/*.log) are SYNTHETIC records in the shape
# tools/drm-harness prints for the modeset and recovery scenarios (source lines are named in each
# fixture's header comment). The test checks, for each fixture, with `--json` and `--markdown`:
#   - exit status 0 (documented: a summary was printed; a FAIL verdict is data), 2 for a missing file;
#   - the scenario name is in the output;
#   - values no record carries print as `not measured` (frames, presented, frame loss, frame
#     interval, lease, combos), never a guessed number;
#   - the verdict matches the fixture.
# Known mishandling is kept as an expected failure (XFAIL), not hidden: see the BLOCKED cases.
# POSIX sh. Does not change harness-summary.py.
set -u
cd "$(dirname "$0")" || exit 1
D=testdata/harness-summary-scenarios
S=harness-summary.py
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
xfail() { echo "xfail (known): $1"; }
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT

# check NAME FIXTURE-STEM SCENARIO VERDICT
check() {
	name=$1; f=$D/$2.log; scen=$3; want=$4
	python3 -I $S "$f" --json >"$tmp/j" 2>"$tmp/je"; rj=$?
	python3 -I $S "$f" --markdown >"$tmp/m" 2>"$tmp/me"; rm_=$?
	[ "$rj" -eq 0 ] && ok "$name --json exit 0" || bad "$name --json exit $rj"
	[ "$rm_" -eq 0 ] && ok "$name --markdown exit 0" || bad "$name --markdown exit $rm_"
	[ -s "$tmp/je" ] && bad "$name --json wrote to stderr"
	[ -s "$tmp/me" ] && bad "$name --markdown wrote to stderr"
	grep -qF "| $scen | master |" "$tmp/m" && ok "$name markdown names $scen" || bad "$name markdown names $scen"
	grep -qF "not measured" "$tmp/m" && ok "$name markdown has not measured" || bad "$name markdown has not measured"
	res=$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
g = d["groups"]
out = ["groups=%d" % len(g)]
g = g[0]
NM = "not measured"
out.append("scenario=%s" % g["scenario"])
out.append("source=%s" % g["source"])
out.append("verdict=%s" % g["verdict"])
fr = g["frames"]
unmeasured = all(fr[k] == NM for k in ("planned", "presented", "dropped",
                                       "missed_vblanks", "latch_timeouts", "frame_loss"))
out.append("frames_nm=%s" % unmeasured)
out.append("interval_nm=%s" % (g["metrics"]["interval"] == NM))
out.append("combos_nm=%s" % (g["combos"] == NM))
out.append("lease_nm=%s" % (g["lease_routes"] == [] and g["lease_lessees"] == []))
print(" ".join(out))
' "$tmp/j" 2>&1) || { bad "$name json parse: $res"; return; }
	for want_kv in "groups=1" "scenario=$scen" "source=master" "frames_nm=True" \
		"interval_nm=True" "combos_nm=True" "lease_nm=True"; do
		case " $res " in
		*" $want_kv "*) ok "$name json $want_kv" ;;
		*) bad "$name json $want_kv (got: $res)" ;;
		esac
	done
	case " $res " in
	*" verdict=$want "*) ok "$name verdict $want" ;;
	*)
		case $want in
		BLOCKED)
			# harness-summary.py knows only PASS|FAIL (VERDICT_RE, parse_line): a BLOCKED
			# verdict becomes FAIL with the whole VERDICT line as the reason. Wanted: BLOCKED,
			# or `not measured`, not FAIL. Known; do not change the script here.
			case " $res " in
			*" verdict=FAIL "*) xfail "$name BLOCKED verdict is reported as FAIL (got: $res)" ;;
			*" verdict=not measured "*) ok "$name BLOCKED verdict reported as not measured (XPASS: promote)"; fail=1 ;;
			*) bad "$name verdict (got: $res)" ;;
			esac ;;
		*) bad "$name verdict $want (got: $res)" ;;
		esac ;;
	esac
}

check modeset-pass modeset-pass modeset PASS
check modeset-fail modeset-fail modeset FAIL
check modeset-blocked modeset-blocked modeset BLOCKED
check recovery-pass recovery-pass recovery PASS
check recovery-fail recovery-fail recovery FAIL
check recovery-blocked recovery-blocked recovery BLOCKED

# A BLOCKED verdict must not be a quiet pass either: wanted verdict is never PASS.
python3 -I $S "$D/modeset-blocked.log" --json | grep -q '"result": "PASS"' &&
	bad "BLOCKED run reported as PASS" || ok "BLOCKED run is not reported as PASS"

# Values that records do carry are reported, not replaced by `not measured`.
python3 -I $S "$D/recovery-pass.log" --json >"$tmp/j" || bad "recovery-pass json"
grep -q '"count": 4' "$tmp/j" && ok "commit-to-latch samples counted from commit records" ||
	bad "commit-to-latch samples counted from commit records"
python3 -I $S "$D/modeset-pass.log" --markdown >"$tmp/m" || bad "modeset-pass markdown"
grep -qF "1920x1080" "$tmp/m" && ok "modeset resolution reported" || bad "modeset resolution reported"
# The failure reason is carried into the errors list.
python3 -I $S "$D/recovery-fail.log" --markdown >"$tmp/m"
grep -qF "the engine did not release them" "$tmp/m" && ok "recovery FAIL reason in errors" ||
	bad "recovery FAIL reason in errors"
python3 -I $S "$D/modeset-fail.log" --markdown >"$tmp/m"
grep -qF "Invalid argument (os error 22)" "$tmp/m" && ok "modeset FAIL reason in errors" ||
	bad "modeset FAIL reason in errors"

# All six together: still exit 0, and one group per scenario/source.
python3 -I $S "$D"/*.log --json >"$tmp/j"; rc=$?
[ "$rc" -eq 0 ] && ok "all fixtures exit 0" || bad "all fixtures exit $rc"
python3 -I -c '
import json, sys
g = json.load(open(sys.argv[1]))["groups"]
got = sorted((x["scenario"], x["source"], x["runs"]) for x in g)
sys.exit(0 if got == [("modeset", "master", 3), ("recovery", "master", 3)] else 1)
' "$tmp/j" && ok "all fixtures: modeset x3 and recovery x3 groups" || bad "all fixtures grouping"

# Documented usage/input error: exit 2.
python3 -I $S "$D/no-such-file.log" --json >/dev/null 2>&1; rc=$?
[ "$rc" -eq 2 ] && ok "missing file exits 2" || bad "missing file exit $rc (want 2)"

[ "$fail" -eq 0 ] && echo "all passed" || echo "FAILED"
exit "$fail"
