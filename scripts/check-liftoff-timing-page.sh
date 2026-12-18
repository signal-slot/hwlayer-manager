#!/bin/bash
# check-liftoff-timing-page.sh - lint the dated board timing pages
# docs/liftoff-board-timing-<board>-YYYY-MM-DD.md and the Cluster AFBC pages
# docs/liftoff-board-nanopc-t6-cluster-afbc-YYYY-MM-DD.md.
# See check-liftoff-timing-page-README.md for the exact rules.
#
# Usage: check-liftoff-timing-page.sh [PAGE.md ...]
#   no argument: every existing page of those two patterns; SKIP if none.
# Output: "PASS|FAIL <page> (<check>) <text>"; exit 1 on any FAIL, 2 usage.
# Host only: it never opens a device.
set -u
LC_ALL=C
export LC_ALL
here=$(cd "$(dirname "$0")" && pwd) || exit 2
root=$(cd "$here/.." && pwd)
secrets="$here/check-no-board-secrets.sh"

case "${1:-}" in
-h | --help)
	sed -n '2,9p' "$0"
	exit 0
	;;
-*)
	echo "usage: $0 [PAGE.md ...]" >&2
	exit 2
	;;
esac

if [ $# -eq 0 ]; then
	for f in "$root"/docs/liftoff-board-timing-*-????-??-??.md \
		"$root"/docs/liftoff-board-nanopc-t6-cluster-afbc-????-??-??.md; do
		[ -f "$f" ] && set -- "$@" "$f"
	done
	if [ $# -eq 0 ]; then
		echo "SKIP check-liftoff-timing-page: no timing or Cluster AFBC pages yet"
		exit 0
	fi
fi

status=0
page=
pass() { printf 'PASS %s (%s) %s\n' "$page" "$1" "$2"; }
fail() { printf 'FAIL %s (%s) %s\n' "$page" "$1" "$2"; status=1; }
# verdict CHECK TEXT MSGFILE: PASS if MSGFILE empty, else FAIL with each line
verdict() {
	if [ -s "$3" ]; then
		while IFS= read -r l; do fail "$1" "$l"; done <"$3"
	else
		pass "$1" "$2"
	fi
}

tmp=$(mktemp "${TMPDIR:-/tmp}/timing-lint.XXXXXX") || exit 2
trap 'rm -f "$tmp"' EXIT

for page in "$@"; do
	if [ ! -f "$page" ]; then
		fail file "page not found"
		continue
	fi
	base=$(basename "$page")
	kind= board= date=
	if [[ $base =~ ^liftoff-board-timing-([a-z0-9][a-z0-9-]*)-([0-9]{4}-[0-9]{2}-[0-9]{2})\.md$ ]]; then
		kind=timing board=${BASH_REMATCH[1]} date=${BASH_REMATCH[2]}
	elif [[ $base =~ ^liftoff-board-nanopc-t6-cluster-afbc-([0-9]{4}-[0-9]{2}-[0-9]{2})\.md$ ]]; then
		kind=cluster board=nanopc-t6 date=${BASH_REMATCH[1]}
	else
		fail name "file name must be liftoff-board-timing-<board>-YYYY-MM-DD.md or liftoff-board-nanopc-t6-cluster-afbc-YYYY-MM-DD.md"
		continue
	fi
	tag="observed ($board, $date)"

	# (a) date of the file name in the title (first level-1 heading)
	title=$(grep -m1 -E '^# ' "$page")
	case $title in
	*"$date"*) pass a "title carries $date" ;;
	*) fail a "title (first '# ' heading) does not contain $date" ;;
	esac

	# (b) every line with a time figure is covered by the tag
	awk -v tag="$tag" '
	function covered(i,   k) {
		if (index($0, tag)) return 1
		for (k = 1; k <= depth; k++) if (index(hd[k], tag)) return 1
		return 0
	}
	function istable(s) { return s ~ /^[ \t]*\|/ }
	{ line[NR] = $0 }
	END {
		fence = 0
		for (i = 1; i <= NR; i++) {
			$0 = line[i]
			if ($0 ~ /^[ \t]*(```|~~~)/) { fence = !fence; cap[i] = ""; continue }
			if (!fence && $0 ~ /^#+[ \t]/) {
				match($0, /^#+/); lv = RLENGTH
				depth = lv; hd[lv] = $0
				for (k = lv + 1; k < 20; k++) hd[k] = ""
				continue
			}
			# caption of a table: nearest non-blank non-table line before or after the block
			cp = ""
			if (!fence && istable($0)) {
				j = i; while (j > 1 && istable(line[j])) j--
				while (j > 1 && line[j] ~ /^[ \t]*$/) j--
				if (!istable(line[j]) && line[j] !~ /^#/) cp = line[j]
				j = i; while (j < NR && istable(line[j])) j++
				while (j < NR && line[j] ~ /^[ \t]*$/) j++
				if (!istable(line[j]) && line[j] !~ /^#/) cp = cp " " line[j]
			}
			if ($0 ~ /[0-9]([.,][0-9]+)?[ \t]*(ms|µs|us|ns)([^A-Za-z]|$)/) {
				ok = covered(i) || (cp != "" && index(cp, tag))
				if (!ok) printf "line %d: time figure outside a section/table/line tagged \"%s\"\n", i, tag
			}
		}
	}' "$page" >"$tmp"
	verdict b "every time-figure line is tagged $tag" "$tmp"

	# (c) timing pages: governor before/after and RESTORE ok / not pinned
	if [ "$kind" = timing ]; then
		awk '
		{ line[NR] = tolower($0) }
		END {
			for (i = 1; i <= NR; i++) if (line[i] ~ /governor/) {
				g = 1; w = ""
				for (j = i - 2; j <= i + 2; j++) if (j >= 1 && j <= NR) w = w " " line[j]
				if (w ~ /before|as found/) b = 1
				if (w ~ /after|restored/) a = 1
			}
			if (!g) print "no line mentions the governor"
			else {
				if (!b) print "no governor line (+-2 lines) says before / as found"
				if (!a) print "no governor line (+-2 lines) says after / restored"
			}
		}' "$page" >"$tmp"
		grep -Eq 'RESTORE ok|[Nn]ot pinned' "$page" ||
			echo "neither 'RESTORE ok' nor an explicit 'not pinned' statement" >>"$tmp"
		verdict c "governor before/after and RESTORE ok / not pinned" "$tmp"
	else
		pass c "not a timing page; governor check not applicable"
	fi

	# (d) Weston / display-unit state at the end
	if grep -Eq 'Weston.*(active|restored|as found)|[Dd]isplay unit.*(active|restored|as found)' "$page"; then
		pass d "Weston/display-unit end state stated"
	else
		fail d "no line with Weston or 'display unit' plus active/restored/as found"
	fi

	# (e) forbidden wording; a line containing "no ... claim" is exempt
	awk '
	BEGIN {
		n = split("nanopc-t6-2 nanopc-t6 ok3572-c rpi5 reterminal stm32mp257f-dk am62p imx95", B, " ")
	}
	{
		l = tolower($0)
		if (l ~ /no .*claim/) next
		if (l ~ /faster than|slower than|x faster|times faster|advantage|outperform/)
			printf "line %d: forbidden comparison/advantage wording\n", NR
		if (l ~ /[0-9]([.,][0-9]+)?[ \t]*(ms|µs|us|ns)([^a-z]|$)/) {
			s = l; c = 0
			for (k = 1; k <= n; k++) {
				if (index(s, B[k])) { c++; while ((p = index(s, B[k])) > 0) s = substr(s, 1, p - 1) " " substr(s, p + length(B[k])) }
			}
			if (c > 1) printf "line %d: time figure on a line naming two different boards\n", NR
		}
	}' "$page" >"$tmp"
	verdict e "no forbidden wording, no two-board figure line" "$tmp"

	# (f) no board addresses: check-no-board-secrets.sh when present
	# .ts.net is not among its patterns, so that one is always checked here.
	if [ -f "$secrets" ]; then
		if sh "$secrets" "$page" >"$tmp" 2>&1; then
			pass f "check-no-board-secrets.sh clean"
		else
			sed 's/^/check-no-board-secrets: /' "$tmp" >"$tmp.2"; mv "$tmp.2" "$tmp"
			verdict f "" "$tmp"
		fi
		grep -nE '\.ts\.net' "$page" | sed 's/^/line /; s/$/: .ts.net host/' >"$tmp"
		verdict f ".ts.net: none" "$tmp"
	else
		grep -nE '([0-9]{1,3}\.){3}[0-9]{1,3}|([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}|\.ts\.net' "$page" |
			sed 's/^/line /' >"$tmp"
		verdict f "no IPv4/MAC/.ts.net (built-in fallback; check-no-board-secrets.sh absent)" "$tmp"
	fi
done

exit "$status"
