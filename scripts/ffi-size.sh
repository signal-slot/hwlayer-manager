#!/bin/sh
# Host measurement: size of the C ABI static library on thumbv7em.
#
# Usage: scripts/ffi-size.sh
#
# Builds
#   cargo build -p composition-ffi-staticlib --no-default-features \
#     --features panic-handler --target thumbv7em-none-eabihf --release
# and prints the .text/.rodata/.data/.bss totals of the archive (section
# sizes summed over all members). Size tool: llvm-size, rust-size or size.
# If none is found, prints the archive's byte size and says so.
#
# Host build measurement, not a board measurement. Sections of an unlinked
# archive are an upper bound: the linker drops unused sections.
# Exit: 0 ok, 1 build/measure failed, 2 bad usage.
set -eu

[ $# -eq 0 ] || {
	echo "usage: $0" >&2
	exit 2
}

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
target=thumbv7em-none-eabihf

sizetool=
for t in llvm-size rust-size size; do
	if command -v "$t" >/dev/null 2>&1; then
		sizetool=$t
		break
	fi
done
if [ -z "$sizetool" ]; then
	for p in /usr/lib/llvm/*/bin/llvm-size /usr/lib/llvm-*/bin/llvm-size; do
		if [ -x "$p" ]; then sizetool=$p; fi
	done
fi

cargo build -q -p composition-ffi-staticlib --no-default-features \
	--features panic-handler --target "$target" --release >&2 || {
	echo "build for $target failed" >&2
	exit 1
}
lib=${CARGO_TARGET_DIR:-$root/target}/$target/release/libcomposition_engine.a
[ -f "$lib" ] || {
	echo "missing $lib" >&2
	exit 1
}

echo "## FFI staticlib size (host build measurement; not a board measurement)"
echo
echo "- date: $(date -u +%Y-%m-%d)"
echo "- rustc: $(rustc --version)"
echo "- target: $target"
if [ -z "$sizetool" ]; then
	echo "- size tool: none found; reporting archive byte size only"
	echo
	echo "| archive bytes |"
	echo "| ---: |"
	echo "| $(wc -c <"$lib" | tr -d ' ') |"
	exit 0
fi
echo "- size tool: $(basename "$sizetool")"
echo
echo "| .text | .rodata | .data | .bss |"
echo "| ---: | ---: | ---: | ---: |"
"$sizetool" -A "$lib" | awk '
	/^\.text/ { t += $2; next }
	/^\.rodata/ { r += $2; next }
	/^\.data/ { d += $2; next }
	/^\.bss/ { b += $2; next }
	END { printf "| %d | %d | %d | %d |\n", t, r, d, b }'
