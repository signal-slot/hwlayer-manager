#!/bin/sh
# Offline host tests for scripts/build-libseat-aarch64.sh: sh -n, pins,
# argument errors, no network.  PATH holds only stubs, so nothing can fetch.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
script=$here/build-libseat-aarch64.sh
base=${TMPDIR:-$root/target}
mkdir -p "$base"
tmp=$(mktemp -d "$base/libseat-build-test.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

fails=0
ok() { echo "pass: $1"; }
bad() { echo "FAIL: $1"; fails=$((fails + 1)); }

sh -n "$script" && ok "sh -n" || bad "sh -n"
grep -Eq '^LIBSEAT_COMMIT=\$\{LIBSEAT_COMMIT:-[0-9a-f]{40}\}' "$script" && ok "pinned 40-hex commit" || bad "no pinned commit"
if grep -Eq 'fetch[^|]*(origin|\$url)[^|]* (v?[0-9]+\.[0-9]+(\.[0-9]+)?|master|main)( |$)' "$script"; then
    bad "a tag or branch name is fetched"
else
    ok "no tag or branch name fetched"
fi
grep -q -- '-Dlibseat-builtin=enabled' "$script" && grep -q -- '-Dlibseat-logind=disabled' "$script" &&
    grep -q -- '-Dserver=enabled' "$script" && grep -q -- '-Dlibseat-seatd=enabled' "$script" &&
    ok "meson options" || bad "meson options missing"
if grep -E '^BUILD=' "$script" | grep -q '/tmp'; then bad "build default under /tmp"; else ok "no build default under /tmp"; fi

# Minimal PATH of symlinks; no git, curl, python3, clang: no network possible.
bin=$tmp/bin
mkdir -p "$bin"
for t in dirname realpath cat mkdir rm ls grep sed head; do
    p=$(command -v "$t") && ln -s "$p" "$bin/$t"
done
good=0123456789abcdef0123456789abcdef01234567
rc=0
out=
run() { # NAME=VALUE... -- ARGS...
    envs=
    while [ "$1" != "--" ]; do envs="$envs $1"; shift; done
    shift
    rc=0
    # shellcheck disable=SC2086
    out=$(env -i PATH="$bin" $envs "$SH" "$script" "$@" 2>&1) || rc=$?
}
expect() { # LABEL RC REGEX
    if [ "$rc" = "$2" ] && printf '%s\n' "$out" | grep -Eq -- "$3"; then ok "$1"
    else bad "$1 (wanted rc=$2 /$3/, got rc=$rc: $out)"; fi
}
SH=$(command -v sh)
deps=$tmp/deps
run CONNECTED_DEPS_DIR="$deps" LIBSEAT_COMMIT=0.9.3 -- "$tmp/p"
expect "tag name as pin refused" 1 "LIBSEAT_COMMIT must be a full 40-hex"
run CONNECTED_DEPS_DIR="$deps" LIBSEAT_COMMIT=${good%?} -- "$tmp/p"
expect "39-hex pin refused" 1 "LIBSEAT_COMMIT must be a full 40-hex"
run CONNECTED_DEPS_DIR="$deps" LIBSEAT_COMMIT=0123456789ABCDEF0123456789ABCDEF01234567 -- "$tmp/p"
expect "uppercase pin refused" 1 "LIBSEAT_COMMIT must be a full 40-hex"
run CONNECTED_DEPS_DIR="$deps" --
expect "no prefix argument" 1 "usage: .*PREFIX"
run CONNECTED_DEPS_DIR="$deps" -- "$tmp/p" extra
expect "two arguments refused" 1 "usage: .*PREFIX"
run CONNECTED_DEPS_DIR="$deps" -- ""
expect "empty prefix refused" 1 "usage: .*PREFIX"
run -- "$tmp/p"
expect "no source directory" 1 "no source directory"
run CONNECTED_DEPS_DIR="$deps" -- /tmp/libseat-prefix
expect "prefix under /tmp refused" 1 "prefix must not be under /tmp"
run CONNECTED_DEPS_DIR="$deps" -- /var/tmp/x/../libseat-prefix
expect "prefix under /var/tmp refused" 1 "prefix must not be under /tmp"
run CONNECTED_DEPS_DIR=/tmp/d -- "$tmp/p"
expect "deps under /tmp refused" 1 "source directory must not be under /tmp"
run CONNECTED_DEPS_DIR="$deps" BUILD_DIR=/tmp/lsb -- "$tmp/p"
expect "BUILD_DIR under /tmp refused" 1 "build directory must not be under /tmp"
run CONNECTED_DEPS_DIR="$deps" TMPDIR=/tmp -- "$tmp/p"
expect "default build dir follows TMPDIR=/tmp and is refused" 1 "build directory must not be under /tmp"
run CONNECTED_DEPS_DIR="$deps" TMPDIR="$tmp/t" -- "$tmp/p"
expect "no toolchain: exit 2" 2 "no usable aarch64 glibc cross toolchain"
if [ -e "$deps" ] || [ -e "$tmp/p" ]; then bad "no toolchain created directories"; else ok "nothing created without a toolchain"; fi

# Pin in the script is named in docs/libseat-aarch64.md.
h=$(sed -n 's/^LIBSEAT_COMMIT=.*:-\([0-9a-f]\{40\}\)}.*/\1/p' "$script")
if [ -n "$h" ] && grep -q "\`$h\`" "$root/docs/libseat-aarch64.md"; then ok "pin named in docs/libseat-aarch64.md"
else bad "pin not in docs/libseat-aarch64.md"; fi

[ "$fails" = 0 ] || { echo "$fails failure(s)"; exit 1; }
echo "all passed"
