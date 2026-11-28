#!/bin/sh
# Check that the three readers of docs/trace-format.md logs agree on the
# shared samples in scripts/testdata/trace-samples/:
#   - drm-harness 'trace-check FILE' (strict parse, prints TRACE <type> <n>)
#   - scripts/trace-events.sh        (event-kind counts, no validation)
#   - scripts/check-trace-log.sh     (header rules only: CETRACE v=1, '# date:'
#                                     and the not-a-hardware-result comment)
# Usage: sh scripts/trace-tools-agree.test.sh
# Scratch files go under TMPDIR only. Exit 0 if no unexpected check fails.
#
# Real disagreements found (kept as XFAIL, tools not fixed here):
#   * hold.log: trace-check rejects the unknown key future_field=1 (UnknownKey)
#     though docs/trace-format.md 3.1 says unknown keys are ignored within a
#     known version.
#   * bad-missing-latch.log, bad-released-exceeds-commits.log: trace-check
#     accepts them; the samples README (relations R1/R2) expects a reject.
#     trace-check has no cross-line relation checks.
#
# Documented differences (asserted, not equality):
#   * check-trace-log.sh checks headers only. The synthetic samples carry no
#     '# date: YYYY-MM-DD' line, so it rejects every good sample for exactly
#     that reason; for the bad samples only bad-unknown-version.log is a header
#     rule (version) it must also catch. Its verdict on the other bad samples
#     is recorded ('info' lines) but not asserted, because it never parses
#     event bodies.
#   * trace-events.sh and trace-check count commit/latched/released/dropped
#     the same way (all commits, all dropped reasons), so they must be equal.

here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
samples=$here/testdata/trace-samples

tmp=$(mktemp -d "${TMPDIR:-/tmp}/trace-agree.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT INT TERM

pass=0
fail=0
xfail=0
ok() { pass=$((pass + 1)); echo "ok   $1"; }
bad() { fail=$((fail + 1)); echo "FAIL $1"; }
expected_fail() { xfail=$((xfail + 1)); echo "XFAIL $1"; }

(cd "$root" && cargo build -p composition-drm-harness) >"$tmp/build.log" 2>&1 || {
    cat "$tmp/build.log"
    echo "cargo build failed" >&2
    exit 1
}
tdir=${CARGO_TARGET_DIR:-$root/target}
case $tdir in /*) ;; *) tdir=$root/$tdir ;; esac
bin=$tdir/debug/drm-harness
[ -x "$bin" ] || { echo "harness binary not found: $bin" >&2; exit 1; }

for f in "$samples"/*.log; do
    n=$(basename "$f")
    "$bin" trace-check "$f" >"$tmp/tc.out" 2>"$tmp/tc.err"
    tc=$?
    sh "$here/check-trace-log.sh" "$f" >"$tmp/ct.out" 2>/dev/null
    ctl=$?
    echo "info $n: check-trace-log.sh exit=$ctl"

    case $n in
    bad-*)
        if [ $tc -ne 0 ]; then
            ok "$n: trace-check rejects (exit $tc)"
        else
            case $n in
            bad-missing-latch.log | bad-released-exceeds-commits.log)
                expected_fail "$n: trace-check accepted; samples README expects reject (relation R1/R2 not checked)" ;;
            *) bad "$n: trace-check accepted a bad sample" ;;
            esac
        fi
        if [ "$n" = bad-unknown-version.log ]; then
            if [ $ctl -ne 0 ] && grep -q 'version' "$tmp/ct.out"; then
                ok "$n: check-trace-log.sh also rejects (version)"
            else
                bad "$n: check-trace-log.sh did not reject the version"
            fi
        fi
        ;;
    *)
        if [ $tc -eq 0 ]; then
            ok "$n: trace-check accepts"
        elif [ "$n" = hold.log ]; then
            expected_fail "$n: trace-check rejected a good sample: $(cat "$tmp/tc.err")"
        else
            bad "$n: trace-check rejected a good sample: $(cat "$tmp/tc.err")"
        fi
        sh "$here/trace-events.sh" "$f" >"$tmp/te.out" 2>&1
        line=$(head -1 "$tmp/te.out")
        for k in commit latched released dropped; do
            a=$(awk -v k="$k" '$1 == "TRACE" && $2 == k { print $3 }' "$tmp/tc.out")
            b=$(printf '%s\n' "$line" | tr ' ' '\n' | sed -n "s/^$k=//p")
            if [ -n "$a" ] && [ "$a" = "$b" ]; then
                ok "$n: $k count $a agrees"
            elif [ -z "$a" ] && [ "$n" = hold.log ]; then
                expected_fail "$n: $k: no trace-check count (file rejected); trace-events.sh says '$b'"
            else
                bad "$n: $k trace-check='$a' trace-events.sh='$b'"
            fi
        done
        if [ $ctl -ne 0 ] && grep -q 'no "# date' "$tmp/ct.out"; then
            ok "$n: check-trace-log.sh rejects for the missing date only (headers-only checker)"
        else
            bad "$n: check-trace-log.sh verdict unexpected: $(head -1 "$tmp/ct.out")"
        fi
        ;;
    esac
done

echo "passed=$pass failed=$fail expected_failures=$xfail"
[ $fail -eq 0 ]
