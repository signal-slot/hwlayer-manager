#!/bin/sh
# Check that docs and board-app READMEs name the Zephyr revision that
# prepare-zephyr.sh fetches.
#
# Usage: sh scripts/check-zephyr-pin.sh [--prepare FILE] [--root DIR] [FILE.md ...]
#
# The pin is the first ZEPHYR_TAG=, ZEPHYR_REV=, ZEPHYR_SHA= or ZEPHYR_COMMIT=
# assignment in prepare-zephyr.sh (default: next to this script), or in FILE
# given with --prepare. Quotes are stripped.
#
# Markdown files: the arguments, or by default, under --root (default: the
# repository root) those that exist of docs/zephyr-workspace.md,
# docs/imx95-*.md, docs/third-party-licences.md, tests/board/**/README.md and
# zephyr-drivers/**/README.md.
#
# A statement names a revision when a line mentions Zephyr (any case) and
# contains a tag 'v3.x.y'/'v4.x.y' (optional -rcN) or a 12-to-40-digit hex SHA
# with at least one digit and one letter. Other versions (SDK v0.x, Linux v6.x)
# are ignored. A SHA matches a SHA pin when one is a prefix of the other; a SHA
# never matches a tag pin (this script cannot resolve tags offline).
#
# Allowed: a line saying 'upstream main' or 'newer than our pin' (any case) is
# skipped, so documents may discuss later revisions.
#
# Drift is reported as 'file:line: names <rev>, prepare-zephyr.sh pins <pin>'.
# Exit: 0 all match, 1 drift, 2 usage error or no pin found. No network.
here=$(cd "$(dirname "$0")" && pwd)
prepare=$here/prepare-zephyr.sh
root=$here/..
while [ $# -gt 0 ]; do
	case $1 in
	--prepare) [ $# -ge 2 ] || { echo "error: --prepare needs FILE" >&2; exit 2; }; prepare=$2; shift 2 ;;
	--root) [ $# -ge 2 ] || { echo "error: --root needs DIR" >&2; exit 2; }; root=$2; shift 2 ;;
	-h|--help) sed -n '2,/^# Exit/p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
	--) shift; break ;;
	-*) echo "error: unknown option $1" >&2; exit 2 ;;
	*) break ;;
	esac
done
[ -r "$prepare" ] || { echo "error: cannot read $prepare" >&2; exit 2; }
pin=$(sed -n -E "s/^[[:space:]]*(export[[:space:]]+)?ZEPHYR_(TAG|REV|SHA|COMMIT)=[\"']?([A-Za-z0-9._-]+).*/\3/p" "$prepare" | head -n 1)
[ -n "$pin" ] || { echo "error: no Zephyr pin (ZEPHYR_TAG=/REV=/SHA=/COMMIT=) in $prepare" >&2; exit 2; }

if [ $# -eq 0 ]; then
	for f in "$root"/docs/zephyr-workspace.md "$root"/docs/imx95-*.md \
		"$root"/docs/third-party-licences.md "$root"/tests/board/*/README.md \
		"$root"/tests/board/*/*/README.md "$root"/zephyr-drivers/*/README.md \
		"$root"/zephyr-drivers/*/*/README.md; do
		[ -f "$f" ] && set -- "$@" "$f"
	done
fi

drift=0
for f in "$@"; do
	[ -r "$f" ] || { echo "error: cannot read $f" >&2; exit 2; }
	out=$(awk -v pin="$pin" -v file="${f#"$root"/}" '
	function report(rev) { printf "%s:%d: names %s, prepare-zephyr.sh pins %s\n", file, NR, rev, pin }
	{
		line = $0
		low = tolower(line)
		if (low !~ /zephyr/) next
		if (low ~ /upstream main|newer than our pin/) next
		s = line
		while (match(s, /v[34]\.[0-9]+\.[0-9]+(-rc[0-9]+)?/)) {
			rev = substr(s, RSTART, RLENGTH)
			pre = (RSTART > 1) ? substr(s, RSTART - 1, 1) : " "
			post = substr(s, RSTART + RLENGTH, 1)
			s = substr(s, RSTART + RLENGTH)
			if (pre ~ /[A-Za-z0-9]/ || post ~ /[0-9]/) continue
			if (rev != pin) report(rev)
		}
		s = line
		while (match(s, /[0-9A-Fa-f]+/)) {
			rev = substr(s, RSTART, RLENGTH)
			pre = (RSTART > 1) ? substr(s, RSTART - 1, 1) : " "
			post = substr(s, RSTART + RLENGTH, 1)
			s = substr(s, RSTART + RLENGTH)
			if (pre ~ /[A-Za-z0-9._]/ || post ~ /[A-Za-z0-9_]/) continue
			if (length(rev) < 12 || length(rev) > 40) continue
			if (rev !~ /[0-9]/ || rev !~ /[A-Fa-f]/) continue
			l = tolower(rev); p = tolower(pin)
			if (pin ~ /^[0-9A-Fa-f]+$/ && length(pin) >= 12 && (index(p, l) == 1 || index(l, p) == 1)) continue
			report(rev)
		}
	}' "$f")
	if [ -n "$out" ]; then
		printf '%s\n' "$out"
		drift=$((drift + $(printf '%s\n' "$out" | wc -l)))
	fi
done
if [ "$drift" -gt 0 ]; then
	echo "check-zephyr-pin: $drift drift line(s) against pin $pin" >&2
	exit 1
fi
echo "check-zephyr-pin: ok (pin $pin)"
