#!/bin/sh
# Test scripts/am62p-matrix-facts.py on synthetic session directories.
set -u
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-matrix-facts.py
fill=$here/am62p-matrix-fill.py
data=$here/testdata/am62p-matrix-facts
real=$here/../docs/am62p-imx95-matrix.md
tmp=$(mktemp -d "${TMPDIR:-.}/mfacts.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0
fail() {
    echo "FAIL: $1" >&2
    fails=$((fails + 1))
}
py() { python3 -I "$tool" "$@"; }
has() { grep -qF -- "$2" "$1" || fail "missing in $1: $2"; }

# (a) full fixture: facts file content and no warning about rows it can fill
cp "$real" "$tmp/matrix.md"
py "$data/full" --matrix "$tmp/matrix.md" >"$tmp/facts.txt" 2>"$tmp/err"
rc=$?
[ $rc -eq 0 ] || fail "full fixture: exit $rc"
has "$tmp/facts.txt" "Planes (count, type) = two planes used"
has "$tmp/facts.txt" "Planes and overlay = two-plane composition accepted: scene 2 app-under-safety"
has "$tmp/facts.txt" "camera-check scene 2 PASS"
has "$tmp/facts.txt" "Commit / latch model = after scene 8 commits 7, latched 7; commits equal latched in 8 of 8"
has "$tmp/facts.txt" "released per scene 1:0, 2:1, 3:1, 4:1, 5:1, 6:0, 7:0, 8:0"
has "$tmp/facts.txt" "refused: scene 6 refused-no-safety status -16 latched +0, scene 7"
has "$tmp/facts.txt" "VSYNC reporting = the board test's vsync callback counted 61 vsyncs"
has "$tmp/facts.txt" "\`latched_count\` follows = commits in 8 of 8"
has "$tmp/facts.txt" "Board test = R5F board test run"
[ "$(grep -c ' | observed$' "$tmp/facts.txt")" -eq 6 ] || fail "expected 6 observed rows"
grep -q 'left out' "$tmp/err" && fail "full fixture: a row was left out: $(cat "$tmp/err")"
grep -q 'Synthetic' "$tmp/facts.txt" && fail "board info text reached the facts file"

# (b) the fill tool accepts it on a copy of the matrix and changes the cells
python3 -I "$fill" "$tmp/matrix.md" "$tmp/facts.txt" --date 2026-01-01 >"$tmp/out.md" 2>"$tmp/fillerr"
[ $? -eq 0 ] || fail "am62p-matrix-fill rejected the facts file: $(cat "$tmp/fillerr")"
grep -qF "observed (2026-01-01)" "$tmp/out.md" || fail "fill output holds no observed cell"
cmp -s "$tmp/matrix.md" "$real" || fail "the matrix copy differs from the real matrix"

# (c) missing files: warnings naming the rows, exit 0
py "$data/partial" --matrix "$tmp/matrix.md" >"$tmp/pfacts.txt" 2>"$tmp/perr"
[ $? -eq 0 ] || fail "partial fixture: nonzero exit"
has "$tmp/perr" "left out"
has "$tmp/perr" "VSYNC reporting"
has "$tmp/perr" "Board test"
has "$tmp/perr" "no camera-check verdicts"
has "$tmp/pfacts.txt" "Planes (count, type)"
grep -q '^VSYNC reporting' "$tmp/pfacts.txt" && fail "VSYNC row written without a RESULT line"
mkdir "$tmp/empty"
py "$tmp/empty" --matrix "$tmp/matrix.md" >"$tmp/efacts.txt" 2>"$tmp/eerr"
[ $? -eq 0 ] || fail "empty directory: nonzero exit"
has "$tmp/eerr" "no trace file"
[ "$(grep -vc '^#' "$tmp/efacts.txt")" -eq 0 ] || fail "empty directory wrote rows"
python3 -I "$fill" "$tmp/matrix.md" "$tmp/efacts.txt" --check || fail "empty facts changed the matrix"

# (d) a line with an IPv4 address (built here, not stored) is dropped, not copied
ip=10.$((1 + 1)).3.4
mkdir -p "$tmp/ip/verdicts"
cp "$data/full/trace.txt" "$tmp/ip/trace.txt"
echo "[trace] link up at $ip" >>"$tmp/ip/trace.txt"
printf '| host name | verdin-am62p-%s |\n| address | %s |\n| model | Synthetic |\n' 12345678 "$ip" >"$tmp/ip/board-info.md"
printf 'Planes and overlay = seen at %s | inferred\n' "$ip" >"$tmp/ip/facts-extra.txt"
py "$tmp/ip" --matrix "$tmp/matrix.md" >"$tmp/ipfacts.txt" 2>"$tmp/iperr"
[ $? -eq 0 ] || fail "ip fixture: nonzero exit"
grep -qF "$ip" "$tmp/ipfacts.txt" && fail "the address is in the facts file"
grep -q 12345678 "$tmp/ipfacts.txt" && fail "the serial-shaped number is in the facts file"
has "$tmp/iperr" "dropped"
grep -qF "$ip" "$tmp/iperr" && fail "the address is in the warnings"
[ "$(grep -c '^Planes and overlay' "$tmp/ipfacts.txt")" -eq 1 ] || fail "extra row with an address was not dropped"

# a label in more than one AM62P table is refused unless written label@N
py "$data/ext" --matrix "$tmp/matrix.md" >/dev/null 2>"$tmp/aerr"
[ $? -eq 2 ] || fail "ambiguous label: expected exit 2"
has "$tmp/aerr" "ambiguous"
printf '# synthetic\nEngine backend@2 = synthetic text | inferred\n' >"$tmp/ext-facts"
mkdir "$tmp/ext2"
cp "$data/ext/trace.txt" "$tmp/ext2/trace.txt"
cp "$tmp/ext-facts" "$tmp/ext2/facts-extra.txt"
py "$tmp/ext2" --matrix "$tmp/matrix.md" >"$tmp/a2facts.txt" 2>/dev/null
[ $? -eq 0 ] || fail "label@N: nonzero exit"
has "$tmp/a2facts.txt" "Engine backend@2 = synthetic text | inferred"
python3 -I "$fill" "$tmp/matrix.md" "$tmp/a2facts.txt" --date 2026-01-01 >/dev/null || fail "fill rejected label@N"

# usage errors
py "$tmp/does-not-exist" >/dev/null 2>&1
[ $? -eq 2 ] || fail "missing directory: expected exit 2"

if [ $fails -ne 0 ]; then
    echo "am62p-matrix-facts.test.sh: $fails failure(s)" >&2
    exit 1
fi
echo "am62p-matrix-facts.test.sh: ok"
