#!/usr/bin/env bash
# Build a static aarch64 Linux C program (the A53 producer of M3-03).
#
#   am62p-aarch64-cc.sh [--print-cc] -o OUT SRC... [CFLAGS]
#
# Compiler: aarch64-linux-gnu-gcc from PATH if present, else the official Arm
# GNU Toolchain (aarch64-none-linux-gnu, x86_64 Linux host), pinned version and
# sha256, fetched once into
#   ${CONNECTED_DEPS_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/hwlayer-manager}/arm-gnu-aarch64
# and reused. Builds with -static -O2 -Wall -Wextra -Werror. --print-cc prints
# the compiler path on stdout and exits (it may fetch the toolchain).
# Writes only into that cache and to OUT; refuses a cache under /tmp, /var/tmp
# or the repository. HWL_AARCH64_CC_FORCE_ARM=1 skips the PATH lookup.
set -euo pipefail

ver=14.3.rel1
name=arm-gnu-toolchain-$ver-x86_64-aarch64-none-linux-gnu
sha256=ddeaff1ea60d4135acba271b0143d9f5add02b68ab9e9be39672d1965c12e82f
url=https://developer.arm.com/-/media/Files/downloads/gnu/$ver/binrel/$name.tar.xz

die() { echo "am62p-aarch64-cc: $*" >&2; exit 1; }

print_cc=0
if [ "${1:-}" = --print-cc ]; then print_cc=1; shift; fi

out=""
srcs=()
flags=()
while [ $# -gt 0 ]; do
    case $1 in
        -o) [ $# -ge 2 ] || die "-o needs an argument"; out=$2; shift 2 ;;
        -*) flags+=("$1"); shift ;;
        *) srcs+=("$1"); shift ;;
    esac
done

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cache=${CONNECTED_DEPS_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/hwlayer-manager}/arm-gnu-aarch64

find_cc() {
    if [ "${HWL_AARCH64_CC_FORCE_ARM:-0}" != 1 ] && command -v aarch64-linux-gnu-gcc 2>/dev/null; then
        return 0
    fi
    local cc=$cache/$ver/$name/bin/aarch64-none-linux-gnu-gcc
    if [ ! -x "$cc" ]; then
        fetch || return 1
    fi
    echo "$cc"
}

fetch() {
    case $cache in
        /tmp|/tmp/*|/var/tmp|/var/tmp/*) die "cache $cache is under /tmp; set CONNECTED_DEPS_DIR elsewhere" ;;
        "$root"|"$root"/*) die "cache $cache is inside the repository; set CONNECTED_DEPS_DIR elsewhere" ;;
    esac
    [ "$(uname -m)" = x86_64 ] && [ "$(uname -s)" = Linux ] || die "no aarch64 gcc on PATH and the Arm toolchain needs an x86_64 Linux host"
    mkdir -p "$cache"
    local work
    work=$(mktemp -d "$cache/.fetch.XXXXXX")
    trap 'rm -rf "$work"' EXIT
    echo "am62p-aarch64-cc: fetching $name ($ver)" >&2
    if command -v curl >/dev/null; then
        curl -fsSL -o "$work/tc.tar.xz" "$url" >&2 || die "download failed"
    elif command -v wget >/dev/null; then
        wget -q -O "$work/tc.tar.xz" "$url" >&2 || die "download failed"
    else
        die "need curl or wget"
    fi
    echo "$sha256  $work/tc.tar.xz" | sha256sum -c - >&2 || die "sha256 mismatch for $url"
    mkdir "$work/x"
    tar -xJf "$work/tc.tar.xz" -C "$work/x" || die "extract failed"
    [ -x "$work/x/$name/bin/aarch64-none-linux-gnu-gcc" ] || die "unexpected archive layout"
    rm -rf "$cache/$ver"
    mkdir -p "$cache/$ver.new"
    mv "$work/x/$name" "$cache/$ver.new/$name"
    mv "$cache/$ver.new" "$cache/$ver"
    rm -rf "$work"
    trap - EXIT
}

cc=$(find_cc) || exit 1
if [ "$print_cc" = 1 ]; then echo "$cc"; exit 0; fi

[ -n "$out" ] || die "usage: am62p-aarch64-cc.sh [--print-cc] -o OUT SRC... [CFLAGS]"
[ ${#srcs[@]} -gt 0 ] || die "no source files"
echo "am62p-aarch64-cc: cc=$cc" >&2
"$cc" -static -O2 -Wall -Wextra -Werror "${flags[@]+"${flags[@]}"}" -o "$out" "${srcs[@]}"
echo "$out"
