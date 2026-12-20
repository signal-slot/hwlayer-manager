#!/bin/sh
# Self-test for weston-debug-planes-parse.py. Host only; every fixture under
# weston-debug-planes-parse-fixtures/ is synthetic (see the README).
d=$(cd "$(dirname "$0")" && pwd)
P="python3 -I $d/weston-debug-planes-parse.py"
F=$d/weston-debug-planes-parse-fixtures
fail=0

# Scratch for the captured stderr and stdout of three checks.  Under
# ${TMPDIR:-.} as
# scripts/run-script-tests.sh does, never a hard-coded /tmp; the runner
# exports a per-run TMPDIR, and run alone the fallback is the caller's cwd.
scratch=$(mktemp -d "${TMPDIR:-.}/weston-debug-planes-parse.XXXXXX") || {
    echo "FAIL cannot create a scratch directory under ${TMPDIR:-.}"
    exit 2
}
case $scratch in
    /*) ;;
    *) scratch=$(cd "$scratch" && pwd) || exit 2 ;;
esac
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

ck() {
    if [ "$2" = "$3" ]; then
        echo "ok   $1"
    else
        echo "FAIL $1"
        echo "  got  [$2]"
        echo "  want [$3]"
        fail=1
    fi
}

# Read one field out of the JSON document, so the assertions read what the
# parser printed rather than a second implementation of it.
jf() {
    python3 -I -c "
import json, sys
d = json.load(sys.stdin)
print($1)
"
}

# --- plain text --------------------------------------------------------------
ck planes-only-text "$($P $F/planes-only.log)" "$(cat $F/expected-planes-only.txt)"
$P $F/planes-only.log >/dev/null 2>&1
ck planes-only-exit $? 0

ck plane-places "$($P $F/planes-only.log | grep -c 'plane 7[89] (')" 2
ck renderer-places "$($P $F/planes-only.log | grep -c ': renderer$')" 1
ck reason-line \
   "$($P $F/planes-only.log | grep -c 'reason (line 9): not-assigning: on multiple outputs')" 1
ck summary "$($P $F/planes-only.log | tail -1)" \
   "summary: outputs=1 repaints=1 views=3 plane=2 renderer=1 not-placed=0"

# --- two outputs, and --last -------------------------------------------------
ck two-outputs-last "$($P --last $F/two-outputs.log 2>/dev/null)" \
   "$(cat $F/expected-two-outputs-last.txt)"
# Without --last all five repaints are shown, including the trailing one that
# has no final placement line and so is not complete.
ck all-repaints "$($P $F/two-outputs.log 2>/dev/null | grep -c '^output ')" 5
ck last-one-per-output "$($P --last $F/two-outputs.log 2>/dev/null | grep -c '^output ')" 2
# The trailing incomplete repaint is dropped by --last but kept without it.
ck incomplete-kept "$($P $F/two-outputs.log 2>/dev/null | grep -c ': not-placed$')" 4
ck incomplete-dropped "$($P --last $F/two-outputs.log 2>/dev/null | grep -c ': not-placed$')" 0
ck test-failed-reason "$($P $F/two-outputs.log 2>/dev/null | grep -c 'test-failed: plane 81')" 1
ck ignoring-reason "$($P $F/two-outputs.log 2>/dev/null | grep -c 'ignoring: ')" 1

# --- unrecognised and unparsed lines are not fatal ---------------------------
$P $F/two-outputs.log >/dev/null 2>"$scratch/err.txt"
ck unknown-exit $? 0
ck unknown-counted "$(grep -c '1 unrecognised line' "$scratch/err.txt")" 1
ck unknown-on-stderr "$(grep -c 'unrecognised line(s)' "$scratch/err.txt")" 1
ck unparsed-noted "$(grep -c 'may differ from 12.0.5' "$scratch/err.txt")" 1
# The report goes to stderr only; stdout still carries the parse.
ck stdout-clean "$($P $F/two-outputs.log 2>/dev/null | grep -c 'unrecognised')" 0

# --- exit statuses -----------------------------------------------------------
$P $F/no-drm-backend-lines.log >/dev/null 2>&1
ck no-lines-exit $? 1
$P $F/no-drm-backend-lines.log 2>&1 >/dev/null | grep -q 'no drm-backend line recognised'
ck no-lines-message $? 0
$P /nonexistent/weston-log 2>/dev/null
ck missing-file-exit $? 2

# --- stdin -------------------------------------------------------------------
ck stdin-same "$($P < $F/planes-only.log)" "$($P $F/planes-only.log)"
ck stdin-dash "$($P - < $F/planes-only.log)" "$($P $F/planes-only.log)"

# --- JSON --------------------------------------------------------------------
J=$($P --json $F/planes-only.log 2>/dev/null)
ck json-unknown "$(echo "$J" | jf 'd["unknown_lines"]')" 0
ck json-outputs "$(echo "$J" | jf 'len(d["outputs"])')" 1
ck json-name "$(echo "$J" | jf 'd["outputs"][0]["name"]')" HDMI-A-1
ck json-id "$(echo "$J" | jf 'd["outputs"][0]["id"]')" 82
ck json-repaints "$(echo "$J" | jf 'len(d["outputs"][0]["repaints"])')" 1
ck json-complete "$(echo "$J" | jf 'd["outputs"][0]["repaints"][0]["complete"]')" True
ck json-comp "$(echo "$J" | jf 'd["outputs"][0]["repaints"][0]["composition"]')" planes-only
ck json-views "$(echo "$J" | jf 'len(d["outputs"][0]["repaints"][0]["views"])')" 3
ck json-placements \
   "$(echo "$J" | jf '" ".join(v["placement"] for v in d["outputs"][0]["repaints"][0]["views"])')" \
   "plane plane renderer"
ck json-plane-id "$(echo "$J" | jf 'd["outputs"][0]["repaints"][0]["views"][0]["plane_id"]')" 79
ck json-plane-type "$(echo "$J" | jf 'd["outputs"][0]["repaints"][0]["views"][0]["plane_type"]')" overlay
ck json-zpos "$(echo "$J" | jf 'd["outputs"][0]["repaints"][0]["views"][0]["computed_zpos"]')" 30
ck json-reason-kind "$(echo "$J" | jf 'd["outputs"][0]["repaints"][0]["views"][2]["reasons"][0]["kind"]')" not-assigning
ck json-reason-detail \
   "$(echo "$J" | jf 'd["outputs"][0]["repaints"][0]["views"][2]["reasons"][0]["detail"]')" \
   "on multiple outputs"
ck json-strategy \
   "$(echo "$J" | jf '" ".join(s["kind"] for s in d["outputs"][0]["repaints"][0]["strategy"])')" \
   "repaint-preparing repaint-planes-only repaint-using"
ck json-atomic-kind \
   "$(echo "$J" | jf 'd["outputs"][0]["repaints"][0]["atomic"][0]["kind"]')" testing

# --last in JSON keeps one repaint per output and marks it complete.
JL=$($P --json --last $F/two-outputs.log 2>/dev/null)
ck json-last-flag "$(echo "$JL" | jf 'd["last_repaint_per_output"]')" True
ck json-last-outputs "$(echo "$JL" | jf 'len(d["outputs"])')" 2
ck json-last-index "$(echo "$JL" | jf '[r["index"] for o in d["outputs"] for r in o["repaints"]]')" "[2, 2]"
ck json-last-complete \
   "$(echo "$JL" | jf 'all(r["complete"] for o in d["outputs"] for r in o["repaints"])')" True

# The failed atomic test is recorded on the view, not only in the text.
JD=$($P --json $F/two-outputs.log 2>/dev/null)
ck json-test-failed \
   "$(echo "$JD" | jf 'd["outputs"][1]["repaints"][0]["views"][1]["test_failed"]')" True
ck json-provisional \
   "$(echo "$JD" | jf 'd["outputs"][1]["repaints"][0]["views"][1]["provisional_plane_id"]')" 81
# The no-tear commit variant is told apart from a plain commit.
ck json-no-tear "$(echo "$JD" | jf 'd["outputs"][0]["repaints"][1]["atomic"][1]["kind"]')" commit-no-tear
# Counts separate the two ways a line can go unread.
ck json-unknown-count "$(echo "$JD" | jf 'd["unknown_lines"]')" 1
ck json-unparsed-count "$(echo "$JD" | jf 'd["unparsed_tag_lines"]')" 1

# Startup lines and the scene graph: the graph is counted, never parsed.
JS=$($P --json $F/startup-and-scene-graph.log 2>/dev/null)
ck json-startup "$(echo "$JS" | jf 'len(d["startup"])')" 4
ck json-startup-kinds \
   "$(echo "$JS" | jf '" ".join(s["kind"] for s in d["startup"])')" \
   "zpos-prop-missing plane-caps plane-caps plane-caps"
ck json-scenograph \
   "$(echo "$JS" | jf 'sum(v for k, v in d["counts"].items() if k.startswith("scene-graph-"))')" 6
ck json-kernel "$(echo "$JS" | jf 'len(d["outputs"][0]["repaints"][0]["kernel"])')" 6
ck json-commit-failed \
   "$(echo "$JS" | jf '[k["text"] for k in d["outputs"][0]["repaints"][0]["kernel"] if k["kind"] == "commit-failed"][0]')" \
   "atomic: couldn't commit new state: Invalid argument"
ck json-preamble "$(echo "$JS" | jf 'd["preamble_lines"]')" 0
# A repaint with no final line is not complete.
ck json-incomplete \
   "$(echo "$JD" | jf 'd["outputs"][1]["repaints"][2]["complete"]')" False

# --- leading indentation and a prefixed line ---------------------------------
printf '\t[repaint] preparing state for output HDMI-A-2 (83)\n[repaint] trying planes-only build state\n[repaint] Using planes-only composition\n' \
    | $P >"$scratch/indent.txt" 2>&1
ck indent-tolerated "$(grep -c 'output HDMI-A-2 (id 83)' "$scratch/indent.txt")" 1
printf '2026-01-01T00:00:00 [repaint] preparing state for output HDMI-A-3 (84)\n[repaint] Using planes-only composition\n' \
    | $P >"$scratch/prefix.txt" 2>&1
ck prefix-tolerated "$(grep -c 'output HDMI-A-3 (id 84)' "$scratch/prefix.txt")" 1

# --- Weston 14.0.2 lines (synthetic fixtures, built from state-propose.c) ----
ck w14-underlay-text "$($P $F/weston14-underlay.log 2>/dev/null)" \
   "$(cat $F/expected-weston14-underlay.txt)"
ck w14-hole-text "$($P $F/weston14-hole-refused.log 2>/dev/null)" \
   "$(cat $F/expected-weston14-hole-refused.txt)"
ck w14-underlay-plane "$($P $F/weston14-underlay.log 2>/dev/null | grep -c 'plane 80 (underlay)')" 1
# Only the '#' header of the fixture is unrecognised: no unparsed tag line.
$P $F/weston14-underlay.log >/dev/null 2>"$scratch/w14.txt"
ck w14-underlay-exit $? 0
ck w14-no-unparsed "$(grep -c 'match no documented' "$scratch/w14.txt")" 0
$P $F/weston14-hole-refused.log >/dev/null 2>"$scratch/w14h.txt"
ck w14-hole-no-unparsed "$(grep -c 'match no documented' "$scratch/w14h.txt")" 0
JU=$($P --json $F/weston14-underlay.log 2>/dev/null)
ck w14-json-underlay-type \
   "$(echo "$JU" | jf 'd["outputs"][0]["repaints"][0]["views"][1]["plane_type"]')" underlay
ck w14-json-underlay-placed \
   "$(echo "$JU" | jf 'd["outputs"][0]["repaints"][0]["views"][1]["placed_type"]')" underlay
ck w14-json-underlay-zpos \
   "$(echo "$JU" | jf 'd["outputs"][0]["repaints"][0]["views"][1]["computed_zpos"]')" 0
ck w14-json-underlay-search \
   "$(echo "$JU" | jf 'd["outputs"][0]["repaints"][0]["views"][1]["reasons"][0]["kind"]')" underlay-search
ck w14-json-next-zpos \
   "$(echo "$JU" | jf '[n["detail"] for n in d["outputs"][0]["repaints"][0]["plane_notes"] if n["kind"] == "plane-next-zpos-split"][-1]')" \
   "overlay 3 underlay 0"
JH=$($P --json $F/weston14-hole-refused.log 2>/dev/null)
ck w14-json-hole-placement \
   "$(echo "$JH" | jf 'd["outputs"][0]["repaints"][0]["views"][0]["placement"]')" renderer
ck w14-json-hole-kinds \
   "$(echo "$JH" | jf '" ".join(r["kind"] for r in d["outputs"][0]["repaints"][0]["views"][0]["reasons"])')" \
   "underlay-search hole-refused renderer-fallback"
ck w14-json-hole-reason \
   "$(echo "$JH" | jf '[r["detail"] for r in d["outputs"][0]["repaints"][0]["views"][0]["reasons"] if r["kind"] == "hole-refused"][0].endswith("hole on primary plane will not work")')" True
ck w14-json-hole-plane-note \
   "$(echo "$JH" | jf '[n["kind"] for n in d["outputs"][0]["repaints"][0]["plane_notes"]]')" \
   "['plane-underlay-search', 'plane-hole-refused']"
ck w14-json-occluded \
   "$(echo "$JH" | jf 'd["outputs"][0]["repaints"][0]["views"][1]["reasons"][0]["detail"]')" \
   "occluded by renderer views, current lowest zpos change to 1"
ck w14-json-renderer-only \
   "$(echo "$JH" | jf 'd["outputs"][0]["repaints"][1]["views"][0]["reasons"][0]["detail"]')" \
   "renderer-only mode"
# 12.0.5 fixtures never produce a 14.0.2 reason kind.
ck w12-no-w14-kinds \
   "$(cat $F/two-outputs.log $F/planes-only.log | $P --json 2>/dev/null | grep -c 'underlay\|hole-refused')" 0

echo ""
if [ $fail = 0 ]; then
    echo "weston-debug-planes-parse tests: PASS"
else
    echo "weston-debug-planes-parse tests: FAIL"
fi
exit $fail