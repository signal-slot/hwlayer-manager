#!/bin/sh
# Print the section sizes of composition-core and composition-ffi-staticlib
# built for thumbv7em-none-eabihf (release), as stable key=value lines:
#
#   core.text=N  core.rodata=N  core.data=N  core.bss=N
#   staticlib.text=N  staticlib.rodata=N  staticlib.data=N  staticlib.bss=N
#
# These are host cross-build sizes of the object code, not a hardware
# measurement. Sizes sum the input sections of every archive member by
# section-name prefix (.text*, .rodata*, .data*, .bss*); the unlinked rlib
# keeps one section per function, so the numbers are before garbage
# collection by a final link.
#
# Needs `size` (binutils), `llvm-size` (cargo-binutils, LLVM) or
# `arm-none-eabi-size` on PATH; the tool must read the ARM archives with -A.
# Without one the script exits 2 with a message; it does not guess sizes.
#
# Environment (for tests):
#   CORE_SIZE_TOOL         size program to use (default: first of size,
#                          llvm-size, arm-none-eabi-size on PATH)
#   CORE_SIZE_NO_BUILD=1   skip cargo; read the artifacts from
#   CORE_SIZE_RELEASE_DIR  the directory holding libcomposition_core.rlib and
#                          libcomposition_engine.a
# Run: scripts/core-size.sh
set -eu

target=thumbv7em-none-eabihf
root=$(cd "$(dirname "$0")/.." && pwd)

tool=${CORE_SIZE_TOOL:-}
if [ -z "$tool" ]; then
    for t in size llvm-size arm-none-eabi-size; do
        if command -v "$t" >/dev/null 2>&1; then
            tool=$t
            break
        fi
    done
fi
if [ -z "$tool" ]; then
    echo "core-size: no size tool found (install binutils, cargo-binutils or arm-none-eabi-size, or set CORE_SIZE_TOOL)" >&2
    exit 2
fi

if [ "${CORE_SIZE_NO_BUILD:-}" = 1 ]; then
    rel=${CORE_SIZE_RELEASE_DIR:?CORE_SIZE_RELEASE_DIR is required with CORE_SIZE_NO_BUILD=1}
else
    cd "$root"
    cargo build --locked -q -p composition-core --release --target "$target" >&2
    cargo build --locked -q -p composition-ffi-staticlib --no-default-features \
        --features panic-handler --release --target "$target" >&2
    tdir=${CARGO_TARGET_DIR:-$root/target}
    rel=$tdir/$target/release
fi

# measure PREFIX ARCHIVE
measure() {
    prefix=$1 archive=$2
    if [ ! -f "$archive" ]; then
        echo "core-size: missing artifact $archive" >&2
        exit 2
    fi
    sections=$("$tool" -A "$archive") || {
        echo "core-size: $tool -A failed on $archive" >&2
        exit 2
    }
    printf '%s\n' "$sections" | awk -v p="$prefix" '
        BEGIN { t = 0; r = 0; d = 0; b = 0 }
        $1 ~ /^\.text(\.|$)/   { t += $(NF-1); next }
        $1 ~ /^\.rodata(\.|$)/ { r += $(NF-1); next }
        $1 ~ /^\.data(\.|$)/   { d += $(NF-1); next }
        $1 ~ /^\.bss(\.|$)/    { b += $(NF-1); next }
        END {
            printf "%s.text=%d\n%s.rodata=%d\n%s.data=%d\n%s.bss=%d\n", p, t, p, r, p, d, p, b
        }'
}

measure core "$rel/libcomposition_core.rlib"
measure staticlib "$rel/libcomposition_engine.a"
