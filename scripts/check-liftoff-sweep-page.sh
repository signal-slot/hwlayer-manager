#!/bin/bash
# check-liftoff-sweep-page.sh - validate the dated board sweep pages
# docs/liftoff-board-sweep-<board>-YYYY-MM-DD.md. See check-liftoff-sweep-page-README.md.
#
# Usage: check-liftoff-sweep-page.sh [PAGE.md ...]
#   no argument: every docs/liftoff-board-sweep-*-????-??-??.md except *-comparison-*
# Exit 0: clean (or no pages yet). Exit 1: findings (file:line: message). Exit 2: usage.
# Host only: it never opens a device.
set -u
LC_ALL=C
export LC_ALL
here=$(cd "$(dirname "$0")" && pwd) || exit 2
root=$(cd "$here/.." && pwd)
lint="$here/liftoff-report-lint.sh"

case "${1:-}" in
-h | --help)
	sed -n '2,7p' "$0"
	exit 0
	;;
-*)
	echo "usage: $0 [PAGE.md ...]" >&2
	exit 2
	;;
esac

if [ $# -eq 0 ]; then
	for f in "$root"/docs/liftoff-board-sweep-*-????-??-??.md; do
		[ -f "$f" ] || continue
		case $(basename "$f") in *-comparison-*) continue ;; esac
		set -- "$@" "$f"
	done
	if [ $# -eq 0 ]; then
		echo "check-liftoff-sweep-page: no sweep pages yet (docs/liftoff-board-sweep-<board>-YYYY-MM-DD.md); nothing to check"
		exit 0
	fi
fi

status=0
page=
# The raw directories of the pages dated 2026-12-21 and earlier were removed
# from the repository on that day (commit 3ec4792b holds them).
raw_removed_until=20261221
# page_date_num FILE: the last YYYY-MM-DD of the file name, digits only
page_date_num() {
	basename "$1" | grep -oE '[0-9]{4}-[0-9]{2}-[0-9]{2}' | tail -n 1 | tr -d -
}
fail() { # LINE MESSAGE
	printf '%s:%s: %s\n' "$page" "$1" "$2"
	status=1
}

# section PATTERN: body of the first heading whose lower-cased text matches
# PATTERN, up to the next heading of the same or higher level; lines are
# printed as "LINENO:text".
section() {
	awk -v pat="$1" '
		/^#+[ \t]/ {
			match($0, /^#+/); lvl = RLENGTH
			if (on && lvl <= olvl) exit
			if (!on && tolower($0) ~ pat) { on = 1; olvl = lvl }
			next
		}
		on { print NR ":" $0 }
	' "$page"
}
heading_line() { # PATTERN -> line number of first matching heading
	awk -v pat="$1" '/^#+[ \t]/ && tolower($0) ~ pat { print NR; exit }' "$page"
}

for page in "$@"; do
	if [ ! -f "$page" ]; then
		echo "$page:0: page not found"
		status=1
		continue
	fi
	base=$(basename "$page")
	dir=$(dirname "$page")

	# (1) file name: liftoff-board-sweep-<board>-YYYY-MM-DD.md
	if ! printf '%s\n' "$base" | grep -Eq '^liftoff-board-sweep-[a-z0-9][a-z0-9-]*-[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])\.md$'; then
		fail 1 "file name must be liftoff-board-sweep-<board>-YYYY-MM-DD.md, got $base"
		board=
	else
		board=${base#liftoff-board-sweep-}
		board=${board%-????-??-??.md}
	fi
	rawdir="$dir/${base%.md}"

	# (2) class-count table: a heading containing 'class' and a markdown table under it
	h=$(heading_line 'class')
	if [ -z "$h" ]; then
		fail 1 "no heading containing 'class' (class-count table)"
	elif ! section 'class' | grep -Eq '^[0-9]+:[ \t]*\|.*\|[ \t]*$' ||
		! section 'class' | grep -Eq '^[0-9]+:[ \t]*\|?[ \t]*:?-+:?[ \t]*(\|[ \t]*:?-+:?[ \t]*)*\|?[ \t]*$'; then
		fail "$h" "class heading has no markdown table (header row and separator row)"
	fi

	# (3) kernel refusals of each planner's final request
	h=$(heading_line 'refus')
	if [ -z "$h" ]; then
		fail 1 "no heading containing 'refus' (kernel refusals of each planner's final request)"
	else
		body=$(section 'refus' | sed 's/^[0-9]*://')
		printf '%s\n' "$body" | grep -Eiq 'real|rust' ||
			fail "$h" "refusals section does not cover the Rust planners (real)"
		printf '%s\n' "$body" | grep -Eiq 'liftoff' ||
			fail "$h" "refusals section does not cover libliftoff (driver_real)"
		printf '%s\n' "$body" | grep -Eiq 'final request|final commit|final atomic|last request' ||
			fail "$h" "refusals section does not say it is about each planner's final request"
	fi

	# (4) link to an existing 35-frame page of the same board
	linked=0
	while IFS= read -r tgt; do
		[ -n "$tgt" ] || continue
		tgt=${tgt%%#*}
		tb=$(basename "$tgt")
		case $tb in liftoff-board-sweep-*) continue ;; esac
		case $tb in
		liftoff-board-*.md | liftoff-*real*.md) ;;
		*) continue ;;
		esac
		[ -n "$board" ] && case $tb in *"$board"*) ;; *) continue ;; esac
		[ -f "$dir/$tgt" ] && linked=1 && break
	done < <(grep -oE '\]\([^)[:space:]]+\.md(#[^)[:space:]]*)?\)' "$page" | sed 's/^](//; s/)$//')
	[ "$linked" -eq 1 ] ||
		fail 1 "no link to an existing 35-frame page of board '${board:-?}' (docs/liftoff-board-<board>-*.md or liftoff-*real*.md)"

	# (5) sibling raw directory, unless the page is old enough for its raw
	# directory to have been removed (2026-12-21 and earlier)
	pdate=$(page_date_num "$page")
	[ -d "$rawdir" ] || { [ -n "$pdate" ] && [ "$pdate" -le "$raw_removed_until" ]; } ||
		fail 1 "sibling raw directory $(basename "$rawdir")/ does not exist"

	# (6) restore verdict: 'restore: ok', or 'restore: <reason>', in the page or the raw directory
	rline=$(
		{
			grep -hE '^[ \t>*`-]*restore:[ \t]*[^ \t]' "$page"
			[ -d "$rawdir" ] && grep -rhE '^[ \t>*`-]*restore:[ \t]*[^ \t]' "$rawdir" 2>/dev/null
		} | head -n 1
	)
	if [ -z "$rline" ]; then
		fail 1 "no 'restore: ok' line (or a 'restore:' line giving the reason) in the page or $(basename "$rawdir")/"
	elif ! printf '%s\n' "$rline" | grep -Eq 'restore:[ \t]*ok([^A-Za-z0-9]|$)' &&
		[ "$(printf '%s\n' "${rline#*restore:}" | wc -w)" -lt 3 ]; then
		fail 1 "restore line '$rline' is neither 'restore: ok' nor an explanation (at least three words)"
	fi

	# (7) claim tags
	if ! grep -Eq 'observed \([^)]*[0-9]{4}-[0-9]{2}-[0-9]{2}' "$page" &&
		! grep -Eiq 'read from source' "$page"; then
		fail 1 "no claim tags: need 'observed (<board>, YYYY-MM-DD)' and/or 'read from source'"
	fi
	grep -nE 'observed \(' "$page" | grep -Ev 'observed \([^)]*[0-9]{4}-[0-9]{2}-[0-9]{2}' |
		while IFS=: read -r n _; do printf '%s:%s: observed tag without a date\n' "$page" "$n"; done | grep . &&
		status=1

	# (8) no M1/M2/M3 claim: a paragraph naming a milestone must disclaim it
	# (wording rule of check-non-milestone.sh)
	awk -v file="$page" '
	function flush(   p, l) {
		if (para == "") return
		p = para; gsub(/[ \t\r\n]+/, " ", p); l = tolower(p)
		if (p ~ (w "M[123]" e) && !(l ~ /non-milestone|outside the milestones|says? nothing about|no (hardware )?milestone is claimed|never claimed for a milestone/)) {
			printf "%s:%d: M1/M2/M3 named without a non-milestone statement (no milestone claim allowed)\n", file, start
			bad = 1
		}
		para = ""
	}
	BEGIN { w = "(^|[^A-Za-z0-9_])"; e = "([^A-Za-z0-9_]|$)" }
	/^[ \t]*$/ { flush(); next }
	{ if (para == "") start = NR; para = para " " $0 }
	END { flush(); exit bad ? 1 : 0 }
	' "$page" || status=1

	# (9) liftoff-report-lint.sh
	if [ -f "$lint" ]; then
		bash "$lint" "$page" 2>&1 || status=1
	else
		fail 1 "scripts/liftoff-report-lint.sh not found"
	fi
done

[ "$status" -eq 0 ] && echo "check-liftoff-sweep-page: ok ($# page(s))"
exit "$status"
