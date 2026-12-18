#!/bin/bash
# Self-test of scripts/check-liftoff-timing-page.sh (synthetic pages, host only).
# Uses bash features ($'..'); re-exec under bash when started with sh.
[ -n "${BASH_VERSION:-}" ] || exec bash "$0" "$@"
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-liftoff-timing-page.sh"
[ -n "${TMPDIR:-}" ] || { echo "TMPDIR not set" >&2; exit 2; }
d=$(mktemp -d "$TMPDIR/timing-page.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT
fail=0
B=nanopc-t6
D=2026-12-20
P="$d/liftoff-board-timing-$B-$D.md"

good() {
	cat >"$1" <<PAGE
# Board timing, $B, $D

## Method

The CPU governor before the run was schedutil; after the run it was restored.
RESTORE ok. Weston was active again at the end (restored).

## Apply medians, observed ($B, $D)

| frame | apply median |
| --- | --- |
| 1 | 1.2 ms |
| 2 | 900 us |

Caption: observed ($B, $D) spread over 20 applies.

Frames 14-16: 3.4 ms, observed ($B, $D).

No cross-board claim: faster than nothing is said here.
PAGE
}

# expect NAME WANT-EXIT REASON-GREP PAGE...
expect() {
	local name=$1 want=$2 reason=$3
	shift 3
	"$chk" "$@" >"$d/out" 2>&1
	local got=$?
	if [ "$got" -ne "$want" ]; then
		echo "FAIL: $name (exit $got, want $want)"; cat "$d/out"; fail=1
	elif [ -n "$reason" ] && ! grep -q -- "$reason" "$d/out"; then
		echo "FAIL: $name (reason '$reason' missing)"; cat "$d/out"; fail=1
	else
		echo "ok: $name"
	fi
}
# variant NAME REASON SED-SCRIPT: good page edited, must FAIL with REASON
variant() {
	good "$P"; sed -i "$3" "$P"
	expect "$1" 1 "$2" "$P"
}
append() { # NAME REASON TEXT
	good "$P"; printf '\n%s\n' "$3" >>"$P"
	expect "$1" 1 "$2" "$P"
}

# Hermetic no-page case: a copy of the lint in a scratch tree whose docs/ is
# empty, so the result does not depend on the pages merged in the real docs/.
mkdir -p "$d/none/docs" "$d/none/scripts"
cp "$chk" "$d/none/scripts/"
good "$P"; expect "good timing page" 0 "PASS .*(f)" "$P"
real_chk=$chk; chk="$d/none/scripts/check-liftoff-timing-page.sh"
expect "no page found: SKIP" 0 "^SKIP"
chk=$real_chk
expect "unknown option" 2 "" --bogus
expect "missing page" 1 "page not found" "$d/nothing.md"
cp "$P" "$d/notes.md"; expect "bad file name" 1 "file name must be" "$d/notes.md"

# cluster page: no governor requirement
C="$d/liftoff-board-nanopc-t6-cluster-afbc-$D.md"
good "$C"; sed -i '/overnor/d; /RESTORE/d' "$C"
printf '\nWeston active as found.\n' >>"$C"
expect "cluster page needs no governor" 0 "not a timing page" "$C"
T2="$d/liftoff-board-timing-nanopc-t6-2-$D.md"
good "$T2"; sed -i 's/nanopc-t6,/nanopc-t6-2,/g' "$T2"
expect "board nanopc-t6-2 parsed" 0 "" "$T2"

variant "(a) date missing from title" "(a)" '1s/, 2026-12-20//'
variant "(b) wrong date in tag" "(b)" "s/observed (nanopc-t6, 2026-12-20)/observed (nanopc-t6, 2026-12-19)/g"
variant "(b) wrong board in tag" "(b)" "s/observed (nanopc-t6, 2026-12-20)/observed (ok3572-c, 2026-12-20)/g"
append "(b) figure under untagged section" "(b)" $'## Notes\n\nA slow frame took 7 ms.'
append "(b) ns and µs units" "(b)" $'## More\n\nOne call took 40 ns and another 12 µs.'
good "$P"; printf '\n## Notes\n\nA slow frame took 7 ms (observed (%s, %s)).\n' "$B" "$D" >>"$P"
expect "(b) line carrying its own tag passes" 0 "" "$P"
good "$P"; printf '\n## Notes\n\nSmall table.\n\n| a | b |\n| - | - |\n| 1 | 5 ms |\n\nobserved (%s, %s) medians\n' "$B" "$D" >>"$P"
expect "(b) table caption after the table passes" 0 "" "$P"
variant "(c) no governor mention" "(c)" '/overnor/d'
variant "(c) no before" "(c)" 's/before the run/earlier in the run/; s/schedutil;/schedutil;/'
variant "(c) no after/restored" "(c)" 's/; after the run it was restored//; s/(restored)/(active)/'
variant "(c) no RESTORE ok" "RESTORE ok" 's/RESTORE ok\.//'
good "$P"; sed -i 's/RESTORE ok\./Governor not pinned./' "$P"; expect "(c) 'not pinned' accepted" 0 "" "$P"
variant "(d) no Weston state" "(d)" '/Weston/d'
good "$P"; sed -i 's/Weston was active again at the end (restored)/The display unit is as found/' "$P"; expect "(d) display unit accepted" 0 "" "$P"
append "(e) faster than" "forbidden" "This board is faster than the other."
append "(e) x faster" "forbidden" "It is 2x faster."
append "(e) times faster" "forbidden" "Three times faster."
append "(e) slower than" "forbidden" "Slower than before."
append "(e) advantage" "forbidden" "An advantage."
append "(e) outperform" "forbidden" "It will outperform."
append "(e) two boards one figure" "two different boards" "$B 3 ms and ok3572-c 4 ms observed ($B, $D)."
append "(e) nanopc-t6-2 is its own board" "two different boards" "$B 3 ms and nanopc-t6-2 4 ms observed ($B, $D)."
good "$P"; printf '\nNo speed claim: %s 3 ms and ok3572-c 4 ms, observed (%s, %s).\n' "$B" "$B" "$D" >>"$P"
expect "(e) exemption with no ... claim" 0 "" "$P"
append "(f) IPv4" "(f)" "Board at 10.20.30"".40 here."
append "(f) .ts.net" "(f)" "Host board1.tail1234.ts"".net here."
append "(f) MAC" "(f)" "MAC aa:bb:cc:dd:ee:""ff here."

exit "$fail"
