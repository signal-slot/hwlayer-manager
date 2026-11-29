#!/bin/sh
# Host check: every readiness/fence function declared in the C header is a
# defined global symbol of the thumbv7em composition-ffi static library.
#
# Usage: scripts/check-ffi-readiness-symbols.sh [--no-build] [--archive PATH]
#                                               [--header PATH]
#
# Without --no-build, builds the static library with the project's command
#   cargo build -p composition-ffi-staticlib --no-default-features \
#     --features panic-handler --target thumbv7em-none-eabihf --release
# With --no-build, uses the existing libcomposition_engine.a under
# target/thumbv7em-none-eabihf/release/ (or --archive PATH).
#
# Header functions: after C comments are removed, every `ce_...(` whose name
# contains "ready", "readiness" or "fence" and is not on a #define line. Struct members
# such as `(*set_readiness)` have no ce_ prefix and are not counted.
# nm: $NM if set, else llvm-nm, rust-nm, nm (first found).
# A symbol counts as present when nm shows it with an upper-case type other
# than U (a defined global symbol).
#
# Output: `ok <symbol>` or `MISSING <symbol>` per function, then a summary.
# Exit: 0 all present, 1 some missing or none declared, 2 usage, build or
# read error, or no nm found.
set -eu

usage() {
	echo "usage: $0 [--no-build] [--archive PATH] [--header PATH]" >&2
	exit 2
}

root=$(cd "$(dirname "$0")/.." && pwd)
target=thumbv7em-none-eabihf
build=1
archive=
header=$root/crates/composition-ffi/include/composition_engine.h
while [ $# -gt 0 ]; do
	case $1 in
	--no-build) build=0 ;;
	--archive)
		[ $# -ge 2 ] || usage
		archive=$2
		build=0
		shift
		;;
	--header)
		[ $# -ge 2 ] || usage
		header=$2
		shift
		;;
	*) usage ;;
	esac
	shift
done

nm=
if [ -n "${NM:-}" ]; then
	if command -v "$NM" >/dev/null 2>&1; then nm=$NM; fi
else
	for t in llvm-nm rust-nm nm; do
		if command -v "$t" >/dev/null 2>&1; then
			nm=$t
			break
		fi
	done
fi
if [ -z "$nm" ]; then
	echo "error: no nm found (tried llvm-nm, rust-nm, nm; set NM to override)" >&2
	exit 2
fi

if [ ! -r "$header" ]; then
	echo "error: cannot read header: $header" >&2
	exit 2
fi

if [ -z "$archive" ]; then
	archive=${CARGO_TARGET_DIR:-$root/target}/$target/release/libcomposition_engine.a
fi
if [ "$build" = 1 ]; then
	if ! (cd "$root" && cargo build -q -p composition-ffi-staticlib \
		--no-default-features --features panic-handler \
		--target "$target" --release) >&2; then
		echo "error: build for $target failed" >&2
		exit 2
	fi
fi
if [ ! -r "$archive" ]; then
	echo "error: cannot read archive: $archive (build it, or drop --no-build)" >&2
	exit 2
fi

# Names of the readiness/fence functions the header declares, sorted.
names=$(awk '
	{ buf = buf $0 "\n" }
	END {
		# remove /* ... */ comments
		while ((s = index(buf, "/*")) > 0) {
			rest = substr(buf, s + 2)
			e = index(rest, "*/")
			if (e == 0) { buf = substr(buf, 1, s - 1); break }
			buf = substr(buf, 1, s - 1) " " substr(rest, e + 2)
		}
		n = split(buf, lines, "\n")
		for (i = 1; i <= n; i++) {
			l = lines[i]
			sub(/\/\/.*/, "", l)
			if (l ~ /^[ \t]*#/) continue
			while (match(l, /ce_[A-Za-z0-9_]*\(/)) {
				name = substr(l, RSTART, RLENGTH - 1)
				l = substr(l, RSTART + RLENGTH)
				if (name ~ /ready/ || name ~ /readiness/ || name ~ /fence/) print name
			}
		}
	}' "$header" | sort -u)

if [ -z "$names" ]; then
	echo "error: no readiness/fence functions found in $header" >&2
	exit 1
fi

out=$("$nm" "$archive") || {
	echo "error: $nm failed on $archive" >&2
	exit 2
}
defined=$(printf '%s\n' "$out" | awk '
	NF >= 2 && $(NF - 1) ~ /^[A-TV-Z]$/ { print $NF }' | sort -u)

rc=0
total=0
missing=0
for n in $names; do
	total=$((total + 1))
	if printf '%s\n' "$defined" | grep -qx "$n"; then
		echo "ok $n"
	else
		echo "MISSING $n"
		missing=$((missing + 1))
		rc=1
	fi
done
echo "readiness symbols: $total declared, $missing missing"
exit $rc
