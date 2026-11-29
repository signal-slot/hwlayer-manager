#!/bin/sh
# Host test of the board-results pipeline, no board and no DRM device:
#   board-scenarios.sh --trace (rows A1-A6, mocked drm-harness)
#     -> scenario-report.py -> check-board-results.sh
# The mocked harness is the one of scripts/board-scenarios.test.sh, taken
# from its here-document at run time so both tests drive the same mock. A
# wrapper around it corrupts the trace of one scenario (one latched event
# too many, MOCK_TRACE=mismatch) when CORRUPT_SCENARIO names it.
#
# Asserts, on the good run: every row A1-A6 is in the report with its verdict
# and host_start/host_end/host_seconds; each row's board log (result.txt)
# carries its `trace:` count line, and so does the report once
# scenario-report.py carries them; check-board-results.sh exits 0.
# On the run with row A2's trace count corrupted: board-scenarios.sh exits 1,
# A2 is FAIL with a `trace:` failure, and the pipeline gate (no FAIL row and
# check-board-results.sh exit 0) fails. check-board-results.sh is structural
# only and accepts a FAIL row, so it alone does not catch the corruption.
# Every step runs under `timeout 120`.

here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-/tmp}/board-pipeline-test.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
trap 'exit 1' INT TERM

fails=0
n=0
ok() { n=$((n + 1)); }
bad() { fails=$((fails + 1)); echo "FAIL: $*" >&2; }
step() { timeout 120 "$@"; }

# The mock: the body of `cat > "$T/harness" <<'EOF'` ... `EOF`.
sed -n '/^cat > "\$T\/harness" <<.EOF.$/,/^EOF$/p' "$here/board-scenarios.test.sh" |
	sed '1d;$d' > "$T/mock-harness"
if ! grep -q '^if \[ "\$1" = trace-check \]' "$T/mock-harness"; then
	echo "FAIL: could not take the mocked harness from board-scenarios.test.sh" >&2
	exit 1
fi
chmod +x "$T/mock-harness"
cat > "$T/harness" <<EOF
#!/bin/sh
# The scenario is the last argument (a trace-check call ends with the file).
for a; do last=\$a; done
if [ -n "\$CORRUPT_SCENARIO" ] && [ "\$last" = "\$CORRUPT_SCENARIO" ]; then
	MOCK_TRACE=mismatch; export MOCK_TRACE
fi
exec "$T/mock-harness" "\$@"
EOF
chmod +x "$T/harness"

ROWS="A1 A2 A3 A4 A5 A6"

# pipeline NAME: board-scenarios.sh into $T/NAME, then report and check.
# Sets brc, src (scenario-report) and crc (check-board-results).
pipeline() {
	d=$T/$1
	# A3's stop_run polls its log before the background job has created it
	# (awk fails, `[ "" -eq 0 ]` ends the wait: "no commit before the
	# signal"); empty logs made in advance keep that race out of this test.
	mkdir -p "$d/out/A3" && : > "$d/out/A3/TERM.log" && : > "$d/out/A3/KILL.log"
	step sh "$here/board-scenarios.sh" --out "$d/out" --rows A1,A2,A3,A4,A5,A6 \
		--seconds 0 --stop-wait 10 --frames 12 --trace "$T/harness" \
		> "$d/board.log" 2> "$d/board.err"
	brc=$?
	# One board log: every row's result.txt, then the summary lines.
	{ for r in $ROWS; do cat "$d/out/$r/result.txt" 2>/dev/null; done
	  cat "$d/board.log"; } > "$d/full.log"
	step python3 "$here/scenario-report.py" --board mock-board --disclaimer \
		"$d/full.log" > "$d/report.md" 2> "$d/report.err"
	src=$?
	step sh "$here/check-board-results.sh" "$d/report.md" > "$d/check.out" 2>&1
	crc=$?
}

# row_line NAME ROW: the report's table line of ROW.
row_line() { grep "^| $2 |" "$T/$1/report.md"; }

# gate NAME: what a results run accepts: report written, no FAIL row and
# check-board-results.sh exit 0.
gate() {
	[ "$src" -eq 0 ] && [ "$crc" -eq 0 ] && ! grep -q '^| A[1-6] | FAIL |' "$T/$1/report.md"
}

dump() {
	for f in board.log board.err report.md report.err check.out; do
		echo "--- $1/$f" >&2; cat "$T/$1/$f" >&2
	done
}

# ---- good run
CORRUPT_SCENARIO= pipeline good
[ "$brc" -eq 0 ] && ok || { bad "good: board-scenarios.sh exit $brc, want 0"; dump good; }
[ "$src" -eq 0 ] && ok || bad "good: scenario-report.py exit $src, want 0"
[ "$crc" -eq 0 ] && ok || { bad "good: check-board-results.sh exit $crc, want 0"; dump good; }
iso='[0-9]\{4\}-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9]Z'
for r in $ROWS; do
	l=$(row_line good "$r")
	case $l in
	"| $r | PASS | "*) ok ;;
	*) bad "good: row $r not PASS in the report: '$l'" ;;
	esac
	if printf '%s\n' "$l" | grep -q "host_start=$iso host_end=$iso host_seconds=[0-9][0-9]*"; then ok; else
		bad "good: row $r lacks host_start/host_end/host_seconds: '$l'"
	fi
	# Every row ran the harness with --trace, so each emitted a trace.
	if grep -q '^trace: commit=[0-9]* latched=[0-9]* released=[0-9]* dropped=[0-9]* device_lost=[0-9]* lines=[0-9]' \
		"$T/good/out/$r/result.txt" 2>/dev/null; then ok; else
		bad "good: $r/result.txt has no trace: count line"
	fi
	ls "$T/good/out/$r/"*.trace > /dev/null 2>&1 && ok || bad "good: row $r wrote no trace file"
done
# The report carries trace: evidence only once scenario-report.py does
# (item report-trace-lines); then every traced row must have it.
if grep -q 'trace:' "$T/good/report.md"; then
	for r in $ROWS; do
		row_line good "$r" | grep -q 'trace:' && ok || bad "good: report row $r lacks its trace: line"
	done
fi
gate good && ok || bad "good: pipeline gate failed"

# ---- one row's trace count corrupted (A2: rotate)
CORRUPT_SCENARIO=rotate pipeline corrupt
[ "$brc" -eq 1 ] && ok || { bad "corrupt: board-scenarios.sh exit $brc, want 1"; dump corrupt; }
case $(row_line corrupt A2) in
"| A2 | FAIL | "*) ok ;;
*) bad "corrupt: A2 not FAIL in the report: '$(row_line corrupt A2)'" ;;
esac
grep -q '^failed: trace: latched=' "$T/corrupt/out/A2/result.txt" 2>/dev/null && ok ||
	bad "corrupt: A2/result.txt lacks the trace: latched mismatch"
for r in A1 A3 A4 A5 A6; do
	case $(row_line corrupt "$r") in
	"| $r | PASS | "*) ok ;;
	*) bad "corrupt: row $r should stay PASS: '$(row_line corrupt "$r")'" ;;
	esac
done
if gate corrupt; then bad "corrupt: pipeline gate passed a corrupted trace count"; dump corrupt; else ok; fi
# check-board-results.sh only checks structure; a FAIL row is valid there.
[ "$crc" -eq 0 ] && ok || bad "corrupt: check-board-results.sh exit $crc on a well-formed report"

echo "board-pipeline: $n passed, $fails failed"
[ "$fails" -eq 0 ]
