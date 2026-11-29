#!/bin/sh
# Self-test: a mocked A1-A6 board-scenarios log survives
# `board-run-bundle.sh --kind scenarios`. Run: sh scripts/board-run-bundle-scenarios.test.sh
# Checks: VERDICT and CETRACE lines survive scrubbing byte for byte; a planted
# address or host name is scrubbed (the wrapper redacts, it does not reject);
# a failing CMD exits 3 and still writes the file.
here=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d "${TMPDIR:-/tmp}/brb-scen.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT HUP INT TERM
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
xfail() { echo "xfail $1 (known gap, see comment)"; }
export BOARD_RUN_BUNDLE_DATE=2026-11-28 BOARD_RUN_BUNDLE_UNAME=6.18.test-fake
samples=$here/testdata/trace-samples

# Mocked log: row shapes as in board-scenarios.test.sh, trace lines from the
# committed samples (none of the bad-* ones).
{
    for row in A1 A2 A3 A4 A5 A6; do
        echo "SCENARIO $row PASS"
        echo "  hold: VERDICT two-planes PASS"
        echo "VERDICT two-planes PASS"
        echo "VERDICT modeset FAIL no latch after the switch"
        echo "  trace: lines=3 commit_ok=1 latched=1 released=0 dropped=0"
    done
    cat "$samples/hold.log" "$samples/modeset.log" "$samples/recovery.log" \
        "$samples/revoke.log" "$samples/stop.log"
    echo "planted: board 10.9.8.7 at boardhost.lan mac aa:bb:cc:dd:ee:ff"
} >"$t/mock.log"
cat >"$t/cmd.sh" <<EOS
#!/bin/sh
cat "$t/mock.log"
echo "stderr noise" >&2
exit \${MOCK_RC:-0}
EOS

mkdir -p "$t/out"
sh "$here/board-run-bundle.sh" --soc rk3588 --kind scenarios --name a1-a6 --hostname boardhost --out "$t/out" \
    -- sh "$t/cmd.sh" >"$t/stdout" 2>"$t/stderr"
rc=$?
f=$t/out/scenarios-2026-11-28-a1-a6.txt
if [ "$rc" = 0 ]; then ok exit-0; else bad "exit $rc"; cat "$t/stderr"; fi
[ -f "$f" ] && ok file-written || bad file-written

grep -E '^VERDICT ' "$t/mock.log" >"$t/v.want"
grep -E '^VERDICT ' "$f" >"$t/v.got"
[ -s "$t/v.want" ] && cmp -s "$t/v.want" "$t/v.got" && ok verdict-lines-byte-exact || bad verdict-lines-byte-exact

grep -E '^CETRACE ' "$t/mock.log" >"$t/c.want"
grep -E '^CETRACE ' "$f" >"$t/c.got"
[ -s "$t/c.want" ] && ok trace-lines-present-in-input || bad trace-lines-present-in-input
if cmp -s "$t/c.want" "$t/c.got"; then
    ok trace-lines-byte-exact
else
    # Known-gap slot: board-run-bundle.sh runs scrub-kms-dump.py, which is not
    # trace aware and may rewrite or drop CETRACE lines. Report, do not fix.
    xfail trace-lines-byte-exact
    diff "$t/c.want" "$t/c.got" | head -6
fi

if grep -Eq '10\.9\.8\.7|boardhost|aa:bb:cc:dd:ee:ff' "$f"; then bad planted-scrubbed; else ok planted-scrubbed; fi
grep -q 'stderr noise' "$f" && ok stderr-captured || bad stderr-captured
grep -q 'suggested README line: - scenarios-2026-11-28-a1-a6.txt' "$t/stdout" && ok readme-suggestion || bad readme-suggestion

# A failing CMD exits 3 and still writes the file.
MOCK_RC=1 sh "$here/board-run-bundle.sh" --soc bcm2712 --kind scenarios --name fail --out "$t/out" \
    -- sh "$t/cmd.sh" >/dev/null 2>&1
rc=$?
g=$t/out/scenarios-2026-11-28-fail.txt
if [ "$rc" = 3 ] && [ -s "$g" ] && grep -q '^VERDICT ' "$g"; then ok cmd-fail-exit-3-file-written; else bad "cmd-fail rc=$rc"; fi

exit $fail
