#!/bin/sh
# Self-test for presented-modes-vs-expectation.py. The logs and the small pages
# written here are SYNTHETIC, NOT BOARD RESULTS: every number is invented. Only
# the "committed page" checks read docs/drm-blender-modes-expectation.md.
set -u
cd "$(dirname "$0")" || exit 2
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/pmve.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
script=presented-modes-vs-expectation.py
committed=../docs/drm-blender-modes-expectation.md
run() { python3 -I "$script" "$@"; }
has() { if grep -qxF -- "$2" "$1"; then ok "$3"; else bad "$3"; cat "$1"; fi; }

# The committed page: every board and core, against a directory with no logs.
mkdir "$tmp/empty"
sed -n '/^## Predictions/,/^## The close/p' "$committed" |
	sed -n 's/^| \([^|]*, A[0-9]*\) |.*/\1/p' | uniq >"$tmp/boards"
: >"$tmp/all"
while IFS= read -r who; do
	run --refresh-us 16667 --board "${who%, *}" --core "${who##*, }" "$committed" "$tmp/empty" >>"$tmp/all" ||
		bad "committed page: $who"
done <"$tmp/boards"
rows=$(grep -c '| n/a | not measured |$' "$tmp/all")
if [ "$rows" = 50 ]; then ok "50 predictions, none measured"; else bad "50 predictions (got $rows)"; fi
has "$tmp/all" "| opinplace | 0 | 9 | none | n/a | 117.5 to 152.2 | n/a | not measured |" "committed row"
has "$tmp/all" "| pminplace | 0 | 8 | 9 | n/a | 123.8 to 132.7 | n/a | not measured |" "committed row with another count"

# A small page. Every set: 2 periods, 3 possible, blend 1.0 to 2.0 ms.
page() {
	echo '## Predictions'
	echo
	echo '| Board, core | Set | Predicted blend | Blend range | `outside` + blend | Periods | Could be | To one fewer | Until one more | Blend refuted outside |'
	echo '| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |'
	for board in "$@"; do
		for set in "in place, opaque" "direct, opaque" "in place, premultiplied" "S1, premultiplied" "S3, premultiplied"; do
			echo "| $board | $set | 1.50 | 1.50 to 1.60 | 12.00 | **2** | 2 or 3 | 1 | 1 | 1.0 to 2.0 |"
		done
	done
}
page "Test Board, A1" >"$tmp/page.md"

# log FILE MODE OVERLAY BLEND_US PERIODS [SEQ_EXTRA]; MODE - : no mode=,
# OVERLAY - : no overlay=. Period 10000 us. Submission 1 is a modeset with a
# blend of 99000 us; the three steady frames are PERIODS apart. SEQ_EXTRA is
# added to every flip sequence difference.
log() {
	f=
	[ "$2" = - ] || f=" mode=$2 path=$2"
	o=
	[ "$3" = - ] || o=" overlay=$3"
	{
		echo '# SYNTHETIC test log, not a board result'
		echo 'output index=0 id=1 connector=X-1 width=800 height=600 refresh_mhz=100000 selected=yes'
		echo "step label=rotate frames=4 expect=\"bars\"$o"
		sub=0
		while [ "$sub" -lt 4 ]; do
			sub=$((sub + 1))
			blend=$4
			[ "$sub" = 1 ] && blend=99000
			flip=$((100000 + (sub - 1) * $5 * 10000))
			echo "compose submission=$sub destination=0 destination_buffer=1 blended=1 pixels=4 blend_us=$blend result=ok$f"
			echo "frame_times step=rotate submission=$sub commit_start_ns=$((flip * 1000 - 5000000)) commit_us=$((blend + 500)) flip_clock=monotonic flip_ns=$((flip * 1000)) flip_sequence=$((flip / 10000 + sub * ${6:-0})) latency_us=-"
		done
		echo "rotate_result frames=4 presented=4 dropped=0 missed_vblanks=0"
	} >"$1"
}
compare() { run --refresh-us 10000 --board "Test Board" --core A1 "$tmp/page.md" "$@"; }

d=$tmp/raw
mkdir "$d"
for n in 1 2 3 4 5; do log "$d/opinplace-run$n.log" - - 1500 2; done
log "$d/opdirect-run1.log" direct opaque 2000 3     # other count, on the limit
log "$d/pminplace-run1.log" in-place premultiplied 1500 4 # periods refuted
log "$d/pmshadows1-run1.log" shadow-s1 premultiplied 2001 2 # blend refuted
echo junk >"$d/control-run1.log"
compare "$d" >"$tmp/out" || bad "exit"
has "$tmp/out" "| opinplace | 5 | 2 | 3 | 2 | 1.0 to 2.0 | 1.500 | as predicted |" "as predicted, modeset left out"
has "$tmp/out" "| opdirect | 1 | 2 | 3 | 3 | 1.0 to 2.0 | 2.000 | possible |" "possible"
has "$tmp/out" "| pminplace | 1 | 2 | 3 | 4 | 1.0 to 2.0 | 1.500 | refuted |" "refuted by periods"
has "$tmp/out" "| pmshadows1 | 1 | 2 | 3 | 2 | 1.0 to 2.0 | 2.001 | refuted |" "refuted by blend"
has "$tmp/out" "| pmshadows3 | 0 | 2 | 3 | n/a | 1.0 to 2.0 | n/a | not measured |" "not measured"
has "$tmp/out" "- opdirect: 1 runs, the page asks for at least 5." "few runs noted"
if grep -qF -- "- opinplace:" "$tmp/out"; then bad "no note for 5 runs"; else ok "no note for 5 runs"; fi

# A sequence that counts one too many per flip: periods come from the times.
mkdir "$tmp/off"
log "$tmp/off/opdirect-run1.log" direct - 1500 2 1
compare "$tmp/off" >"$tmp/out" || bad "offset exit"
has "$tmp/out" "| opdirect | 1 | 2 | 3 | 2 | 1.0 to 2.0 | 1.500 | as predicted |" "sequence offset of 1"

# Two cores: the tag is the core's name; untagged logs are not taken.
page "Test Board, A1" "Test Board, A2" >"$tmp/two.md"
mkdir "$tmp/tags"
log "$tmp/tags/opdirecta2-run1.log" direct - 1500 2
log "$tmp/tags/opdirect-run1.log" direct - 1500 3
two() { run --refresh-us 10000 --board "Test Board" "$@" "$tmp/two.md" "$tmp/tags"; }
two --core A2 >"$tmp/out" || bad "tag exit"
has "$tmp/out" "| opdirect | 1 | 2 | 3 | 2 | 1.0 to 2.0 | 1.500 | as predicted |" "tag of the core"
two --core A1 >"$tmp/out" || bad "other core exit"
has "$tmp/out" "| opdirect | 0 | 2 | 3 | n/a | 1.0 to 2.0 | n/a | not measured |" "untagged not taken for two cores"
has "$tmp/out" "- Set logs in the directory that were not read, by tag: none, \`a2\`." "unread tags named"
two --core A1 --tag "" >"$tmp/out" || bad "empty tag exit"
has "$tmp/out" "| opdirect | 1 | 2 | 3 | 3 | 1.0 to 2.0 | 1.500 | possible |" "--tag overrides"

# refused NAME TEXT PAGE DIR: exit 1, TEXT on stderr, no stdout.
refused() {
	run --refresh-us 10000 --board "Test Board" --core A1 "$3" "$4" >"$tmp/out" 2>"$tmp/err"
	got=$?
	if [ "$got" = 1 ] && [ ! -s "$tmp/out" ] && grep -qF -- "$2" "$tmp/err"; then
		ok "$1"
	else
		bad "$1 (exit $got)"
		cat "$tmp/err"
	fi
}
broken() {
	rm -rf "$tmp/x"
	mkdir "$tmp/x"
	log "$tmp/x/opdirect-run1.log" direct - 1500 2
}
broken; sed -i 's/flip_ns=[0-9]*/flip_ns=soon/' "$tmp/x/opdirect-run1.log"
refused "malformed log" "flip_ns=soon is not an unsigned integer" "$tmp/page.md" "$tmp/x"
broken; sed -i '/^rotate_result/d' "$tmp/x/opdirect-run1.log"
refused "cut log" "need exactly one" "$tmp/page.md" "$tmp/x"
broken; sed -i 's/flip_ns=[0-9]*/flip_ns=-/' "$tmp/x/opdirect-run1.log"
refused "no flip time" "flip time" "$tmp/page.md" "$tmp/x"
broken; log "$tmp/x/opdirect-run1.log" in-place - 1500 2
refused "set and mode differ" "needs mode=direct" "$tmp/page.md" "$tmp/x"

# changed NAME TEXT SED: the small page edited by SED is refused.
changed() {
	sed "$3" "$tmp/page.md" >"$tmp/changed.md"
	refused "$1" "$2" "$tmp/changed.md" "$d"
}
changed "renamed column" "need exactly one table" 's/Could be/May be/'
changed "renamed section" "need exactly one table" 's/^## Predictions/## Forecasts/'
changed "extra cell" "11 cells" 's/^| Test Board, A1 | direct, opaque |/| Test Board, A1 | direct, opaque | x |/'
changed "plain period" "is not \`**N**\`" 's/\*\*2\*\*/2/'
changed "other could-be form" "is not \`N\` or \`N or M\`" 's/2 or 3/2 to 3/'
changed "other limit form" "is not \`low to high\`" 's/1\.0 to 2\.0/1.0-2.0/'
changed "new set" "unknown set" 's/S3, premultiplied/S4, premultiplied/'
changed "missing row" "4 of the 5 sets" '/S3, premultiplied/d'
run --refresh-us 10000 --board Nobody --core A1 "$tmp/page.md" "$d" >"$tmp/out" 2>"$tmp/err"
got=$?
if [ "$got" = 1 ] && grep -qF "no prediction for" "$tmp/err"; then ok "unknown board"; else bad "unknown board"; fi

usage() {
	name=$1
	shift
	run "$@" >"$tmp/out" 2>/dev/null
	got=$?
	if [ "$got" = 2 ] && [ ! -s "$tmp/out" ]; then ok "$name"; else bad "$name (exit $got)"; fi
}
usage "no --board" --refresh-us 10000 --core A1 "$tmp/page.md" "$d"
usage "refresh 0" --refresh-us 0 --board B --core A1 "$tmp/page.md" "$d"
usage "no directory" --refresh-us 10000 --board B --core A1 "$tmp/page.md"
usage "missing directory" --refresh-us 10000 --board "Test Board" --core A1 "$tmp/page.md" "$tmp/none"
usage "missing page" --refresh-us 10000 --board B --core A1 "$tmp/none" "$d"

[ "$fail" -eq 0 ] && echo "presented-modes-vs-expectation.test.sh: all passed"
exit "$fail"
