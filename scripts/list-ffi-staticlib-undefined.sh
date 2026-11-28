#!/bin/sh
# Host check: undefined symbols of the thumbv7em composition-ffi static library.
#
# Usage: scripts/list-ffi-staticlib-undefined.sh [--archive PATH]
#
# Without --archive, builds the static library with the project's command
#   cargo build -p composition-ffi-staticlib --no-default-features \
#     --features panic-handler --target thumbv7em-none-eabihf --release
# and uses libcomposition_engine.a under target/thumbv7em-none-eabihf/release/.
#
# nm: $NM if set, else llvm-nm, arm-none-eabi-nm, nm (first found).
# Prints, sorted and unique, the symbols that are undefined (type U) in some
# member and defined in no member of the archive, then `UNDEFINED <n>`.
# The symbols are not classified or filtered. M3-05 input only.
#
# No nm found: prints `SKIP: no nm found`, exit 0.
# Target not installed (no --archive): `SKIP: target not installed`, exit 0.
# Exit: 0 ok or skipped, 2 usage, build or read error.
set -eu

usage() {
	echo "usage: $0 [--archive PATH]" >&2
	exit 2
}

archive=
while [ $# -gt 0 ]; do
	case $1 in
	--archive)
		[ $# -ge 2 ] || usage
		archive=$2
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
	for t in llvm-nm arm-none-eabi-nm nm; do
		if command -v "$t" >/dev/null 2>&1; then
			nm=$t
			break
		fi
	done
fi
if [ -z "$nm" ]; then
	echo "SKIP: no nm found"
	exit 0
fi

target=thumbv7em-none-eabihf
if [ -z "$archive" ]; then
	root=$(cd "$(dirname "$0")/.." && pwd)
	cd "$root"
	libdir=$(rustc --print target-libdir --target "$target" 2>/dev/null || true)
	if [ -z "$libdir" ] || ! ls "$libdir"/libcore-*.rlib >/dev/null 2>&1; then
		echo "SKIP: target not installed"
		exit 0
	fi
	if ! cargo build -q -p composition-ffi-staticlib --no-default-features \
		--features panic-handler --target "$target" --release >&2; then
		echo "build for $target failed" >&2
		exit 2
	fi
	archive=${CARGO_TARGET_DIR:-$root/target}/$target/release/libcomposition_engine.a
fi

if [ ! -f "$archive" ] || [ ! -r "$archive" ]; then
	echo "cannot read archive: $archive" >&2
	exit 2
fi

out=$("$nm" "$archive") || {
	echo "$nm failed on $archive" >&2
	exit 2
}

# nm lines: `[addr] type name`; member headers end in `:`; blank lines skipped.
list=$(printf '%s\n' "$out" | awk '
	NF < 2 { next }
	{
		name = $NF
		type = $(NF - 1)
		if (type == "U") und[name] = 1
		else def[name] = 1
	}
	END { for (n in und) if (!(n in def)) print n }
' | sort -u)

n=0
if [ -n "$list" ]; then
	printf '%s\n' "$list"
	n=$(printf '%s\n' "$list" | awk 'END { print NR }')
fi
echo "UNDEFINED $n"
