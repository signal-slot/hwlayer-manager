#!/bin/bash
# Tests for check-imx8mp-x2-docs.sh using fixture docs in a temporary directory.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-imx8mp-x2-docs.sh
tmp=$(mktemp -d "${TMPDIR:-$here}/x2docs.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

expect() { # name want_rc pattern args...
    local name=$1 want=$2 pat=$3 out rc
    shift 3
    out=$(bash "$script" "$@" 2>&1); rc=$?
    if [ "$rc" -ne "$want" ] || ! printf '%s\n' "$out" | grep -qE -- "$pat"; then
        echo "FAIL $name (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "pass $name"
    fi
}

scen() { # file extra-line ; writes a scenarios doc with six good rows plus extra
    {
        echo '# Scenarios'
        echo '| id | result |'
        echo '| A1 | observed 2026-12-01: harness exit 0 |'
        echo '| A2 | not runnable: needs two planes on one CRTC |'
        echo '| **A3** | observed 2026-12-01: plane released |'
        echo '| A4 | not runnable: no overlay plane to remove |'
        echo '| A5 | observed 2026-12-01: fallback picture ok |'
        echo '| A6 | not runnable: no scaling (ERANGE) |'
        [ -n "${2:-}" ] && echo "$2"
    } > "$1"
}

board_good='# Board
Scope: SoW §5.3 only. It counts toward none of M1, M2 or M3.
Planes: observed 2026-11-28 (see observed/dir/README.md).
Wrapped tag: observed
2026-11-28.
Nothing was not observed here.
Implementation: DriverProfile landed.'

mkdir -p "$tmp/ok" "$tmp/miss" "$tmp/undated" "$tmp/noreason" "$tmp/plain" "$tmp/d"
# The checks follow the file name, as in the default doc set.
printf '%s\n' "$board_good" > "$tmp/ok/imx8mp-x2-board.md"
scen "$tmp/ok/imx8mp-x2-board-scenarios.md"
board=$tmp/ok/imx8mp-x2-board.md
expect pass 0 '^ok$' "$board" "$tmp/ok/imx8mp-x2-board-scenarios.md"
expect pass-after-profile 0 '^ok$' --after-profile "$board" "$tmp/ok/imx8mp-x2-board-scenarios.md"

# (a) observed tag without a date
printf '%s\nSize: observed on the board.\n' "$board_good" > "$tmp/a.md"
expect undated-tag 1 'a.md:[0-9]+: observed tag without a date' "$tmp/a.md"
printf '%s\nSize: observed 26-11-28.\n' "$board_good" > "$tmp/a2.md"
expect badly-dated-tag 1 'a2.md:[0-9]+: observed tag without a date' "$tmp/a2.md"

# (b) scenarios rows
sc=x2-board-scenarios.md
grep -v '^| A4 ' "$tmp/ok/imx8mp-x2-board-scenarios.md" > "$tmp/miss/$sc"
expect missing-row 1 'no row for A4' "$tmp/miss/$sc"
scen "$tmp/undated/$sc"
sed -i 's/^| A1 | observed 2026-12-01/| A1 | observed/' "$tmp/undated/$sc"
expect undated-row 1 'A1 is neither|observed tag without a date' "$tmp/undated/$sc"
scen "$tmp/noreason/$sc"
sed -i 's/^| A2 | not runnable.*/| A2 | not runnable |/' "$tmp/noreason/$sc"
expect no-reason 1 'A2 is neither' "$tmp/noreason/$sc"
scen "$tmp/plain/$sc"
sed -i 's/^| A6 | .*/| A6 | passed |/' "$tmp/plain/$sc"
expect plain-row 1 'A6 is neither' "$tmp/plain/$sc"
# a board doc is not required to have A-rows
expect board-needs-no-rows 0 '^ok$' "$board"

# (c) milestone claims
for claim in 'M1 is met by this run.' 'The i.MX8M Plus result achieved M2.' 'This closes M3 for §5.3.'; do
    printf '%s\n%s\n' "$board_good" "$claim" > "$tmp/c.md"
    expect "claim: $claim" 1 'c.md:[0-9]+: claims a milestone' "$tmp/c.md"
done
printf '%s\nSoW §5.3 is outside M1-M3 and is never claimed for a milestone.\n' "$board_good" > "$tmp/c2.md"
expect outside-mention 0 '^ok$' "$tmp/c2.md"
printf '%s\nRoute 3 is not an M1 deliverable; M1 is not met by it.\n' "$board_good" > "$tmp/c3.md"
expect negated-mention 0 '^ok$' "$tmp/c3.md"

# (d) Not started, only with --after-profile
printf '%s\nImplementation: Not started.\n' "$board_good" > "$tmp/d/imx8mp-x2-board.md"
expect not-started-before 0 '^ok$' "$tmp/d/imx8mp-x2-board.md"
expect not-started-after 1 'board.md:[0-9]+: still says .Not started' --after-profile "$tmp/d/imx8mp-x2-board.md"

# (e) addresses and tty paths
ip_fixture="192.0.2.$((3 + 4))"
printf '%s\nHost: %s answers.\n' "$board_good" "$ip_fixture" > "$tmp/e.md"
expect ipv4 1 'e.md:[0-9]+: looks like an IPv4' "$tmp/e.md"
tty_fixture="/dev/tty""USB0"
printf '%s\nConsole on %s.\n' "$board_good" "$tty_fixture" > "$tmp/e2.md"
expect tty 1 'e2.md:[0-9]+: names a /dev/tty' "$tmp/e2.md"
printf '%s\nKernel 6.12.3 and version 1.2.3.\n' "$board_good" > "$tmp/e3.md"
expect version-not-ip 0 '^ok$' "$tmp/e3.md"

# argument handling and the default tree
expect missing-arg 2 'not a file' "$tmp/nope.md"
expect bad-flag 2 'usage' --nope
# The scenarios doc is written now; before it was, the default run printed a skip line.
expect default-tree 0 '^(ok|skip docs/imx8mp-x2-board-scenarios.md: not written yet)$'

# sh and bash agree on status and output, for a pass, a finding and an error
for case_args in "$board" "$tmp/a.md" "$tmp/nope.md" --nope ""; do
    # shellcheck disable=SC2086
    sh_out=$(sh "$script" $case_args 2>&1); sh_rc=$?
    # shellcheck disable=SC2086
    bash_out=$(bash "$script" $case_args 2>&1); bash_rc=$?
    if [ "$sh_rc" -ne "$bash_rc" ] || [ "$sh_out" != "$bash_out" ] || [ "$sh_rc" -eq 127 ]; then
        echo "FAIL sh-vs-bash '$case_args' (sh=$sh_rc bash=$bash_rc)"
        fails=$((fails + 1))
    else
        echo "pass sh-vs-bash '$case_args' (rc=$sh_rc)"
    fi
done

if [ "$fails" -ne 0 ]; then
    echo "$fails failed"
    exit 1
fi
echo "all passed"
