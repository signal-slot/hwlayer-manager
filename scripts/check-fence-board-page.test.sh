#!/bin/sh
# Self-test of check-fence-board-page.sh. Run: sh scripts/check-fence-board-page.test.sh
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-fence-board-page.sh
work=$(mktemp -d "${TMPDIR:-.}/cfbp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0

# mkpage file [source] [skip-scenario] [hold-status]
mkpage() {
    src=${2:-sw_sync}
    {
        echo '# In-fence run, test board'
        echo 'Run observed 2026-12-11; portability evidence only.'
        echo "FENCE-SOURCE $src"
        echo 'A software timeline is not a producer.'
        for s in hold signal error badfd timeout; do
            [ "$s" = "$3" ] && continue
            if [ "$s" = hold ] && [ -n "$4" ]; then
                echo "VERDICT fence-hold $4 frame held"
            else
                echo "VERDICT fence-$s PASS ok"
            fi
        done
    } >"$1"
}
run() { out=$(sh "$chk" "$@" 2>&1); rc=$?; }
check() {
    if [ "$rc" -ne "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"; fails=$((fails + 1))
    else
        echo "ok   $1"
    fi
}
P=$work/in-fence-b1-2026-12-11.md

mkpage "$P"; run "$P"; check "good page" 0 '^ok$'
mkpage "$P" tester; run "$P"; check "good, non-sw_sync" 0 '^ok$'

mkpage "$P" sw_sync badfd; run "$P"; check "missing verdict" 1 'no VERDICT fence-badfd'
mkpage "$P"; echo 'VERDICT fence-hold PASS again' >>"$P"
run "$P"; check "duplicate verdict" 1 'duplicate VERDICT fence-hold'
mkpage "$P"; echo 'VERDICT fence-error PASS' >>"$P"; sed -i '/fence-error PASS ok/d' "$P"
run "$P"; check "empty reason" 1 'empty reason'
mkpage "$P"; sed -i 's/fence-signal PASS/fence-signal MAYBE/' "$P"
run "$P"; check "bad status" 1 'no PASS, FAIL or BLOCKED'
mkpage "$P"; sed -i '/FENCE-SOURCE/d' "$P"
run "$P"; check "no FENCE-SOURCE" 1 'no FENCE-SOURCE'
mkpage "$P"; sed -i 's/portability evidence only/evidence/' "$P"
run "$P"; check "no portability phrase" 1 'portability evidence only'
mkpage "$P"; sed -i 's/observed 2026-12-11/observed 2026-12-10/' "$P"
run "$P"; check "wrong date" 1 'does not appear as "observed 2026-12-11"'
mkpage "$P"; echo 'M2 reached on this board.' >>"$P"
run "$P"; check "milestone claim" 1 'milestone claimed as reached'
mkpage "$P"; sed -i '/not a producer/d' "$P"
run "$P"; check "sw_sync PASS without sentence" 1 'not a producer'
mkpage "$P" sw_sync "" BLOCKED; sed -i '/not a producer/d' "$P"
sed -i 's/fence-signal PASS/fence-signal FAIL/' "$P"
run "$P"; check "sw_sync no PASS needs no sentence" 0 '^ok$'

mkpage "$work/in-fence-b1-2026-12-11.md"
mkpage "$work/other.md"
run "$work/other.md"; check "bad file name" 1 'file name does not match'
run --bad; check "usage error" 2 ''
run "$work/missing.md"; check "unreadable" 2 ''
# default mode runs on a private tree so repository pages do not matter
mkdir -p "$work/tree/scripts" "$work/tree/docs/fences"
cp "$chk" "$work/tree/scripts/"
dchk=$work/tree/scripts/check-fence-board-page.sh
out=$(sh "$dchk" 2>&1); rc=$?; check "default, no pages" 0 'nothing to check'
mkpage "$work/tree/docs/fences/in-fence-b1-2026-12-11.md"
out=$(sh "$dchk" 2>&1); rc=$?; check "default, in-fence page" 0 '^ok$'

# ---- out-fence pages ----
OS=out-fence-b1-2026-12-11
O=$work/$OS.md
mkout() {
    rm -rf "$work/$OS"; mkdir -p "$work/$OS"
    : >"$work/$OS/fence-caps.txt"; : >"$work/$OS/out-fence-timing.txt"
    {
        echo '# Out-fence run, test board'
        echo 'Run observed 2026-12-11; portability evidence only.'
        echo "Raw output: [$OS/]($OS/)"
        echo 'VERDICT out-fence-timing PASS 5 of 5 commits signalled'
        echo 'VERDICT fence-chain PASS example ran to the end'
    } >"$O"
}
mkout; run "$O"; check "out good page" 0 '^ok$'
mkout; sed -i 's/(\(out-fence[^)]*\))/(`\1`)/;s/\[[^]]*\]//;s/(`/`/;s/`)/`/' "$O"
run "$O"; check "out link in backticks" 0 '^ok$'
mkout; sed -i '/out-fence-timing PASS/d' "$O"
run "$O"; check "out missing timing verdict" 1 'no VERDICT out-fence-timing'
mkout; echo 'VERDICT out-fence-timing FAIL again' >>"$O"
run "$O"; check "out duplicate timing verdict" 1 'duplicate VERDICT out-fence-timing'
mkout; sed -i 's/out-fence-timing PASS .*/out-fence-timing PASS/' "$O"
run "$O"; check "out empty reason" 1 'empty reason'
mkout; sed -i 's/out-fence-timing PASS/out-fence-timing MAYBE/' "$O"
run "$O"; check "out bad status" 1 'no PASS, FAIL or BLOCKED'
mkout; sed -i '/fence-chain/d' "$O"
run "$O"; check "out missing chain verdict" 1 'no VERDICT fence-chain'
mkout; sed -i 's/portability evidence only/evidence/' "$O"
run "$O"; check "out no portability phrase" 1 'portability evidence only'
mkout; sed -i 's/observed 2026-12-11/observed 2026-12-10/' "$O"
run "$O"; check "out wrong date" 1 'does not appear as "observed 2026-12-11"'
mkout; echo 'M3 passed on this board.' >>"$O"
run "$O"; check "out milestone claim" 1 'milestone claimed as reached'
mkout; sed -i '/Raw output/d' "$O"
run "$O"; check "out missing link" 1 'no link to the raw output directory'
mkout; rm -rf "$work/$OS"
run "$O"; check "out missing directory" 1 'does not exist'
mkout; rm "$work/$OS/fence-caps.txt"
run "$O"; check "out missing fence-caps.txt" 1 'fence-caps.txt is missing'
mkout; rm "$work/$OS/out-fence-timing.txt"
run "$O"; check "out missing out-fence-timing.txt" 1 'out-fence-timing.txt is missing'
mkout; run "$P" "$O"; check "in and out together" 0 '^ok$'
mkout; sed -i '/out-fence-timing PASS/d' "$O"; run "$P" "$O"; check "in ok, out fails" 1 'no VERDICT out-fence-timing'
rm -rf "$work/$OS" "$O"
mkout; mv "$O" "$work/tree/docs/fences/"; mv "$work/$OS" "$work/tree/docs/fences/"
out=$(sh "$dchk" 2>&1); rc=$?; check "default checks out-fence pages" 0 '^ok$'
sed -i '/fence-chain/d' "$work/tree/docs/fences/$OS.md"
out=$(sh "$dchk" 2>&1); rc=$?; check "default flags bad out-fence page" 1 'no VERDICT fence-chain'

[ "$fails" -eq 0 ] && echo "all passed" || { echo "$fails failed"; exit 1; }
