#!/bin/sh
# Test for am62p-r5f-board-report-skeleton.py: golden files, bad arguments,
# the filled readiness skeleton against check-am62p-r5f-readiness-report.sh,
# tag checkers and secret patterns.  Everything is written into $TMPDIR.
# Run: sh scripts/am62p-r5f-board-report-skeleton.test.sh
command -v python3 >/dev/null 2>&1 || { echo "SKIP: python3 missing"; exit 0; }
here=$(cd "$(dirname "$0")" && pwd) || exit 2
gen="$here/am62p-r5f-board-report-skeleton.py"
gold="$here/testdata/am62p-r5f-board-report-skeleton"
date=2026-12-20
t=$(mktemp -d "${TMPDIR:-/tmp}/r5f-skel-test.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT HUP INT TERM
fails=0
ok() { echo "ok $1"; }
bad() { echo "FAIL $1"; shift; printf '%s\n' "$@"; fails=1; }

for k in readiness exit-paths linkprobe-repeat; do
	python3 -I "$gen" "$k" --date "$date" >"$t/$k.md" 2>"$t/$k.err"
	if [ "$?" = 0 ] && cmp -s "$t/$k.md" "$gold/$k.md"; then ok "golden $k"
	else bad "golden $k" "$(diff "$gold/$k.md" "$t/$k.md" | head -10)"; fi
	grep -q '<FILL:' "$t/$k.md" && ok "placeholders $k" || bad "placeholders $k"
	# the last non-empty line must not already claim TORIZON UP
	if grep -q '^TORIZON UP' "$t/$k.md"; then bad "no verdict claimed $k"; else ok "no verdict claimed $k"; fi
	sh "$here/check-doc-tags.sh" "$t/$k.md" >"$t/o" 2>&1 && ok "doc-tags $k" || bad "doc-tags $k" "$(cat "$t/o")"
	sh "$here/check-evidence-tags.sh" "$t/$k.md" >"$t/o" 2>&1 && ok "evidence-tags $k" || bad "evidence-tags $k" "$(cat "$t/o")"
	sh "$here/check-no-board-secrets.sh" -- "$t/$k.md" >"$t/o" 2>&1 && ok "secrets $k" || bad "secrets $k" "$(cat "$t/o")"
	sh "$here/check-no-farm-ids.sh" "$t/$k.md" >"$t/o" 2>&1 && ok "farm-ids $k" || bad "farm-ids $k" "$(cat "$t/o")"
done

# more runs: counts follow --runs
n=$(python3 -I "$gen" readiness --date "$date" --runs 5 | grep -c '^RESULT')
[ "$n" = 5 ] && ok "readiness --runs 5" || bad "readiness --runs 5" "RESULT lines $n"
n=$(python3 -I "$gen" linkprobe-repeat --date "$date" --runs 7 | grep -c '^| [0-9]')
[ "$n" = 7 ] && ok "linkprobe-repeat --runs 7" || bad "linkprobe-repeat --runs 7" "rows $n"

# each exit case is in the exit-paths skeleton
for w in 'Exit 4' 'Exit 129' 'Exit 130' 'Exit 143' 'Failed unbind' '`--timeout` expiry'; do
	grep -q "^## $w" "$t/exit-paths.md" && ok "exit-paths has $w" || bad "exit-paths has $w"
done

# bad arguments
for args in "" "readiness" "readiness --date 2026-13-45" "readiness --date 2026-12-2" \
	"bogus --date $date" "readiness --date $date --runs 2" "linkprobe-repeat --date $date --runs 4" \
	"exit-paths --date $date --runs 3" "readiness --date $date --runs x" "readiness --date $date --nope"; do
	# shellcheck disable=SC2086
	python3 -I "$gen" $args >/dev/null 2>&1
	rc=$?
	[ "$rc" != 0 ] && ok "bad args rejected: $args" || bad "bad args rejected: $args"
done

# readiness skeleton filled with fixture values passes the readiness checker
chk="$here/check-am62p-r5f-readiness-report.sh"
if [ -f "$chk" ]; then
	mkdir -p "$t/fill"
	f="$t/fill/am62p-r5f-readiness-$date.md"
	sed -e 's/^<FILL: TORIZON UP>$/TORIZON UP/' -e 's/<FILL: [^>]*>/1234/g' "$t/readiness.md" >"$f"
	out=$(sh "$chk" "$f" 2>&1) && ok "filled readiness passes the readiness checker" \
		|| bad "filled readiness passes the readiness checker" "$out"
	out=$(sh "$here/check-torizon-final.sh" "$f" 2>&1) && ok "filled readiness ends on TORIZON UP" \
		|| bad "filled readiness ends on TORIZON UP" "$out"
	# unfilled must not pass
	cp "$t/readiness.md" "$t/fill/unfilled.md"
	sh "$here/check-torizon-final.sh" "$t/fill/unfilled.md" >/dev/null 2>&1 \
		&& bad "unfilled skeleton must not pass the Torizon check" || ok "unfilled skeleton fails the Torizon check"
else
	echo "SKIP: $chk missing"
fi
for k in exit-paths linkprobe-repeat; do
	sed -e 's/^<FILL: TORIZON UP>$/TORIZON UP/' "$t/$k.md" >"$t/$k.filled"
	sh "$here/check-torizon-final.sh" "$t/$k.filled" >/dev/null 2>&1 && ok "$k with the verdict passes check-torizon-final" || bad "$k with the verdict passes check-torizon-final"
done

# nothing written under docs/
ls "$here"/../docs/fences/am62p-r5f-readiness-$date.md "$here"/../docs/am62p-r5f-exit-paths-run-report-$date.md >/dev/null 2>&1 \
	&& bad "no report written into docs" || ok "no report written into docs"

[ "$fails" = 0 ] && echo PASS || echo FAIL
exit "$fails"
