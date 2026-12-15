#!/bin/bash
# liftoff-report-lint.sh: lint board cross-check reports (markdown) for
# undated timings, private data and missing claims (dated pages). See scripts/liftoff-report-lint-README.md.
#
# Usage: liftoff-report-lint.sh FILE.md [FILE.md ...]
# Exit 0: clean. Exit 1: findings (file:line: message on stderr). Exit 2: usage.

set -u
LC_ALL=C
export LC_ALL

if [ $# -eq 0 ] || [ "$1" = -h ] || [ "$1" = --help ]; then
	sed -n '2,5p' "$0" >&2
	[ $# -eq 0 ] && exit 2
	exit 0
fi

private_re='([0-9]{1,3}\.){3}[0-9]{1,3}|/dev/tty(USB|ACM)|@[a-z0-9-]+\.(ts\.net|local)'
status=0

note_fail() { [ $status -eq 0 ] && status=1; return 0; }

for f in "$@"; do
	if [ ! -f "$f" ]; then
		echo "liftoff-report-lint: $f: not a file" >&2
		status=2
		continue
	fi

	# (b) private data
	if grep -nE -e "$private_re" "$f" | awk -v file="$f" '
		{ n = index($0, ":"); printf "%s:%s: private data (address, serial path or host): %s\n", file, substr($0, 1, n - 1), substr($0, n + 1) > "/dev/stderr"; found = 1 }
		END { exit !found }'; then
		note_fail
	fi

	# (a) undated timings
	awk -v file="$f" '
	function hasdate(s) { return s ~ /[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/ }
	BEGIN {
		timing = "(^|[^A-Za-z0-9_.])[0-9]+(\\.[0-9]+)? ?(us|\302\265s|ms|s)([^A-Za-z0-9_]|$)"
		heading_date = 0; header_date = 0; prev_table = 0; bad = 0
	}
	{
		line = $0
		is_heading = (line ~ /^#+[ \t]/)
		is_table = (line ~ /^[ \t]*\|/)
		if (is_heading) { heading_date = hasdate(line); header_date = 0 }
		if (is_table && !prev_table) header_date = hasdate(line)
		if (!is_table) header_date = 0
		prev_table = is_table
		if (line ~ timing) {
			if (hasdate(line) || (is_table && header_date) || heading_date) next
			if (tolower(line) ~ /not measured/) next
			printf "%s:%d: timing without a date (add YYYY-MM-DD on the line, table header or heading, or say not measured): %s\n", file, NR, line > "/dev/stderr"
			bad = 1
		}
	}
	END { exit bad }' "$f" || note_fail
	# (c) required claims, dated board pages and comparison notes only
	case "$(basename "$f")" in
	liftoff-board-comparison-*.md | liftoff-board-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]*.md)
		awk -v file="$f" '
		function wb(s, w) { return s ~ ("(^|[^a-z0-9_])(" w ")([^a-z0-9_]|$)") }
		BEGIN { phrase = 0; first = 0; bad = 0 }
		{
			low = tolower($0)
			if (low ~ /portability evidence/) phrase = 1
			if (!first && $0 ~ /^#+[ \t]/) {
				first = 1
				if ($0 !~ /[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/) {
					printf "%s:%d: first heading has no ISO date (YYYY-MM-DD): %s\n", file, NR, $0 > "/dev/stderr"; bad = 1
				}
			}
			if ($0 ~ /(^|[^A-Za-z0-9_])M[123]([^A-Za-z0-9_]|$)/ \
			    && (wb(low, "meets|passes|satisfies|achieves|demonstrates") || low ~ /evidence for|claimed for/) \
			    && !wb(low, "no|not|never|outside|without")) {
				printf "%s:%d: claims a hardware milestone (M1/M2/M3): %s\n", file, NR, $0 > "/dev/stderr"; bad = 1
			}
		}
		END {
			if (!phrase) { printf "%s:1: missing the phrase '"'"'portability evidence'"'"'\n", file > "/dev/stderr"; bad = 1 }
			if (!first) { printf "%s:1: no heading (first heading must carry an ISO date)\n", file > "/dev/stderr"; bad = 1 }
			exit bad
		}' "$f" || note_fail
		;;
	esac
done

exit $status
