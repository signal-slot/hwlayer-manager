#!/usr/bin/env bash
# Self-test for liftoff-sweep-at-bound.py. Every input is a synthetic fixture
# under testdata/liftoff-sweep-at-bound/; no board took part in any of it.
set -u
cd "$(dirname "$0")"
D=testdata/liftoff-sweep-at-bound
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
has() { grep -qF -- "$1" <<<"$2" && ok "$3" || bad "$3"; }
no() { grep -qF -- "$1" <<<"$2" && bad "$3" || ok "$3"; }
run() { python3 -I liftoff-sweep-at-bound.py "$@"; }

# --- B = 50 ms over the two-bound fixture tree -----------------------------
out=$(run --bound-ns 50000000 "$D/tree-a") || bad "exit code at B=50 ms"
has "3 result.txt file(s), 13 frames" "$out" "file and frame count"
has "Recorded bound(s): 100000000 ns (2 file(s)), 50000000 ns (1 file(s))" "$out" \
	"two recorded bounds of one tree"
has "| total | 13 | 2 | 1 | 1 | 2 | 6 | 1 |" "$out" "recorded class totals"
has "| total | 13 | 6 | 1 | 2 | 3 | 1 |" "$out" "at-bound class totals"
has "### Frames below the bound, counted apart (0)" "$out" "nothing below the bound at B=50 ms"
has "inferred, not observed" "$out" "the inferred, not observed statement"
has "Portability evidence only" "$out" "no milestone claim"
has "| run-y/chunk.00/result.txt | rand.0000 | rand | advise-more-planes | 60000000 | liftoff-timeout |" \
	"$out" "per-frame row: apply at the bound becomes liftoff-timeout"
has "| run-x/chunk.00/result.txt | fmt.0000 | fmt | not-compared(liftoff-skipped) | - | not-compared(liftoff-skipped) | kept: the frame has no liftoff_apply_ns |" \
	"$out" "per-frame row: a frame with no apply time keeps its class"
has "| run-x/chunk.00/result.txt | rand.0000 | rand | unclassified |" "$out" \
	"a frame line with no class= counts as unclassified"

# --- B = 100 ms: the 50 ms chunk's timeouts are unknown at 100 ms ----------
out=$(run --bound-ns 100000000 --summary "$D/tree-a") || bad "exit code at B=100 ms"
has "| 13 | 4 | 4 | 1 |" "$out" "four timeouts, one below the bound"
has "liftoff-timeout (below bound, unknown at B)" "$out" "the below-bound class is a column"
has "Per-frame rows: not printed (--summary)" "$out" "--summary leaves out the frame rows"
no "## Every frame" "$out" "--summary prints no per-frame table"

# --- B = 1 s: every recorded bound is below B ------------------------------
out=$(run --bound-ns 1000000000 "$D/tree-a") || bad "exit code at B=1 s"
has "| 13 | 5 | 0 | 5 |" "$out" "no timeout at 1 s, five frames unknown"
has "recorded class is already liftoff-timeout and the recorded bound is below B" "$out" \
	"a recorded liftoff-timeout below B stays unknown at B"
no "| 13 | 6 | 1 | 2 | 3 | 1 |" "$out" "the B=50 ms at-bound totals are gone at 1 s"

# --- one result.txt as a path, not a directory -----------------------------
out=$(run --bound-ns 50000000 --summary "$D/tree-a/run-y/chunk.00/result.txt") || bad "single file"
has "1 result.txt file(s), 3 frames" "$out" "a single result.txt path"

# --- bounds that are not recorded, and the driver default ------------------
out=$(run --bound-ns 1000000000 --summary "$D/tree-b/no-header") || bad "no header.txt"
has "Recorded bound(s): not recorded (1 file(s))" "$out" "a missing header.txt is reported"
has "| 2 | 1 | 1 | 0 |" "$out" "an apply time at or above B is a timeout without a recorded bound"
out=$(run --bound-ns 1000000000 --summary "$D/tree-b/default-bound") || bad "default bound"
has "Recorded bound(s): driver default (60000000000 ns) (1 file(s))" "$out" "timeout_ns=default"
has "| 2 | 2 | 2 | 0 |" "$out" "the driver default counts as a recorded bound above B"

# --- input errors ----------------------------------------------------------
run --bound-ns 1 "$D/nope" >/dev/null 2>&1
[ $? -eq 2 ] && ok "missing path exit 2" || bad "missing path exit 2"
mkdir -p "$T/empty"
run --bound-ns 1 "$T/empty" >/dev/null 2>&1
[ $? -eq 2 ] && ok "directory without result.txt exit 2" || bad "directory without result.txt exit 2"
run --bound-ns 1 "$D/tree-a/run-x/chunk.00/header.txt" >/dev/null 2>&1
[ $? -eq 2 ] && ok "a file that is not result.txt exit 2" || bad "a file that is not result.txt exit 2"
run --bound-ns 0 "$D/tree-a" >/dev/null 2>&1
[ $? -eq 2 ] && ok "bound 0 exit 2" || bad "bound 0 exit 2"
run --bound-ns -5 "$D/tree-a" >/dev/null 2>&1
[ $? -eq 2 ] && ok "negative bound exit 2" || bad "negative bound exit 2"
sed 's/^done frames=7$/done frames=6/' "$D/tree-a/run-x/chunk.00/result.txt" > "$T/truncated.txt"
mkdir -p "$T/truncdir" && cp "$T/truncated.txt" "$T/truncdir/result.txt"
cp "$D/tree-a/run-x/chunk.00/header.txt" "$T/truncdir/"
run --bound-ns 1 "$T/truncdir" >/dev/null 2>&1
[ $? -eq 2 ] && ok "truncated result.txt exit 2" || bad "truncated result.txt exit 2"
run --bound-ns 1 "$D/tree-c/bad-bound" >/dev/null 2>&1
[ $? -eq 2 ] && ok "a timeout_ns that is neither a number nor default exit 2" || bad "a timeout_ns that is neither a number nor default exit 2"
run >/dev/null 2>&1
[ $? -eq 2 ] && ok "no --bound-ns exit 2" || bad "no --bound-ns exit 2"

exit $fail