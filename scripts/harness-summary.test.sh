#!/usr/bin/env bash
# Host test pinning the current behaviour of harness-summary.py on an existing
# synthetic fixture (testdata/harness-summary/). No hardware involved.
set -u
cd "$(dirname "$0")"
F=testdata/harness-summary/synthetic-move-master.log
T="python3 -I harness-summary.py"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/hsum.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
has() { grep -qF -- "$2" "$1" && ok "$3" || bad "$3"; }

# (1) happy path, markdown (default) and json
$T $F >"$tmp/md.txt" 2>"$tmp/md.err"
rc=$?
[ $rc -eq 0 ] && ok "happy exit 0" || bad "happy exit 0 (got $rc)"
has "$tmp/md.txt" "# harness-summary" "markdown title"
has "$tmp/md.txt" "| move | master | 1 | PASS |" "run context row"
has "$tmp/md.txt" "16900/16900/17100/17100 (n=2, mean 17000)" "commit->latch stats"
has "$tmp/md.txt" "layer 0 -> 86(primary); layer 1 -> 143(overlay)" "plane assignments"
has "$tmp/md.txt" "not measured" "unmeasured values say so"

$T --json $F >"$tmp/js.txt" 2>/dev/null
rc=$?
[ $rc -eq 0 ] && ok "json exit 0" || bad "json exit 0 (got $rc)"
python3 -I - "$tmp/js.txt" <<'EOF' && ok "json fields" || bad "json fields"
import json, sys
d = json.load(open(sys.argv[1]))
g = d["groups"][0]
assert d["tool"] == "harness-summary.py" and d["schema"] == 1
assert (g["scenario"], g["source"], g["runs"], g["verdict"]) == ("move", "master", 1, "PASS")
EOF

# (2) error cases: both documented as exit 2 (usage or input error)
$T /nonexistent >"$tmp/o1" 2>"$tmp/e1"
rc=$?
[ $rc -eq 2 ] && ok "missing file exit 2" || bad "missing file exit 2 (got $rc)"
has "$tmp/e1" "error: cannot read /nonexistent" "missing file message"

: >"$tmp/empty.log"
$T "$tmp/empty.log" >"$tmp/o2" 2>"$tmp/e2"
rc=$?
echo "note: empty input today: exit $rc, stdout $(wc -c <"$tmp/o2") bytes, stderr: $(head -n1 "$tmp/e2")"
# Pinned to what the script does now; see the handoff if this looks wrong.
[ $rc -eq 2 ] && ok "empty input exit 2" || bad "empty input exit 2 (got $rc)"

exit $fail
