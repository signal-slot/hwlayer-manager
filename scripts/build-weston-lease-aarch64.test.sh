#!/bin/sh
# Host tests for scripts/build-weston-lease-aarch64.sh.  Offline: no network,
# no toolchain; the script is stopped by its own argument and host-tool checks,
# all of which run before anything is fetched or created.  Tools on PATH are
# stubs in a temp dir under $TMPDIR (else <repo>/target).
# POSIX sh.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
script=$here/build-weston-lease-aarch64.sh
base=${TMPDIR:-$root/target}
mkdir -p "$base"
tmp=$(mktemp -d "$base/weston-lease-build-test.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
SH=$(command -v sh)

# Minimal PATH: only what the script's early stages use, plus stubs.
bin=$tmp/bin
mkdir -p "$bin"
for t in dirname realpath cat mkdir rm cp ls grep sed head; do
  p=$(command -v "$t") && ln -s "$p" "$bin/$t"
done

fails=0
rc=0
out=
# run [NAME=VALUE...] -- ARGS...: sets $out and $rc
run() {
  envs=
  while [ "$1" != "--" ]; do envs="$envs $1"; shift; done
  shift
  rc=0
  # shellcheck disable=SC2086 # $envs is a list of NAME=VALUE words without spaces
  out=$(env -i PATH="$bin" $envs "$SH" "$script" "$@" 2>&1) || rc=$?
}
# expect LABEL RC REGEX
expect() {
  if [ "$rc" = "$2" ] && printf '%s\n' "$out" | grep -Eq -- "$3"; then
    echo "pass: $1"
  else
    echo "FAIL: $1 (wanted rc=$2 /$3/, got rc=$rc: $out)"
    fails=$((fails + 1))
  fi
}

deps=$tmp/deps
short=0123456789abcdef0123456789abcdef0123456

# ---- static checks on the script itself ----
if "$SH" -n "$script"; then echo "pass: sh -n"; else echo "FAIL: sh -n"; fails=$((fails + 1)); fi
pinned=$(sed -n 's/^PINNED="\(.*\)"$/\1/p' "$script")
n_pinned=0
for n in $pinned; do
  n_pinned=$((n_pinned + 1))
  if grep -Eq "^${n}_COMMIT=\\\$\\{${n}_COMMIT:-[0-9a-f]{40}\\}" "$script" &&
     grep -Eq "^${n}_URL=\\\$\\{${n}_URL:-https://" "$script"; then
    :
  else
    echo "FAIL: $n has no 40-hex default pin or https default URL"; fails=$((fails + 1))
  fi
done
n_fetch=$(grep -c '^fetch [a-z]' "$script")
if [ "$n_pinned" -gt 0 ] && [ "$n_pinned" = "$n_fetch" ]; then
  echo "pass: every one of the $n_pinned fetched sources has a 40-hex default pin"
else
  echo "FAIL: PINNED lists $n_pinned names, script fetches $n_fetch sources"; fails=$((fails + 1))
fi

# ---- pins ----
run WESTON_COMMIT=15.0.2 -- "$deps"
expect "tag name as pin refused" 1 "WESTON_COMMIT must be a full 40-hex"
run LIBSEAT_COMMIT=$short -- "$deps"
expect "39-hex pin refused" 1 "LIBSEAT_COMMIT must be a full 40-hex"
run METAAGL_COMMIT=3CB893411904A7FE1FF27E9C76011C8210F012CE -- "$deps"
expect "uppercase pin refused" 1 "METAAGL_COMMIT must be a full 40-hex"
run DISPLAYINFO_COMMIT= -- "$deps"
expect "empty pin means the default pin (passes the pin check)" 1 "missing host tool"

# ---- options ----
run WESTON_FD_FIX=2 -- "$deps"
expect "WESTON_FD_FIX other than 0/1 refused" 1 "WESTON_FD_FIX must be 0 or 1"
run WL_PREFIX=tmp/wl -- "$deps"
expect "relative WL_PREFIX refused" 1 "WL_PREFIX must be an absolute path"
run WL_PREFIX='/tmp/w$l' -- "$deps"
expect "WL_PREFIX with shell characters refused" 1 "WL_PREFIX may only contain"
run WL_PREFIX=/ -- "$deps"
expect "WL_PREFIX=/ refused" 1 "WL_PREFIX must not be /"
run WL_JOBS=many -- "$deps"
expect "non-numeric WL_JOBS refused" 1 "WL_JOBS must be a number"

# ---- directories ----
run --
expect "no source directory" 1 "no source directory"
run -- /tmp/wl-deps
expect "deps under /tmp refused" 1 "source directory must not be under /tmp"
run -- /var/tmp/x/../wl-deps
expect "deps under /var/tmp refused" 1 "source directory must not be under /tmp"
run CONNECTED_DEPS_DIR=/tmp/d --
expect "CONNECTED_DEPS_DIR under /tmp refused" 1 "source directory must not be under /tmp"
run BUILD_DIR=/tmp/wl-b -- "$deps"
expect "BUILD_DIR under /tmp refused" 1 "build directory must not be under /tmp"
run TMPDIR=/tmp -- "$deps"
expect "default build dir follows TMPDIR=/tmp and is refused" 1 "build directory must not be under /tmp"
run WL_PREFIX=/tmp/wl BUILD_DIR="$tmp/b" -- "$deps"
expect "WL_PREFIX=/tmp/wl (a board path) is not refused as a build dir" 1 "missing host tool"

# ---- host tools ----
run TMPDIR="$tmp/t" -- "$deps"
expect "missing host tools listed" 1 "missing host tool\\(s\\): git meson ninja"
if [ -e "$deps" ] || [ -e "$tmp/t" ]; then
  echo "FAIL: a failed host-tool check created a directory"; fails=$((fails + 1))
else
  echo "pass: failed host-tool check creates nothing"
fi
for t in git ninja pkg-config cmake cc clang clang++ python3 ar zstd xz file readelf objdump; do
  printf '#!/bin/sh\nexit 0\n' >"$bin/$t"; chmod +x "$bin/$t"
done
run TMPDIR="$tmp/t" -- "$deps"
expect "only meson missing" 1 "missing host tool\\(s\\): meson \\("
printf '#!/bin/sh\necho 0.63.0\n' >"$bin/meson"; chmod +x "$bin/meson"
run TMPDIR="$tmp/t" -- "$deps"
expect "meson 0.63 refused" 1 "meson 0.63.0 is too old"
printf '#!/bin/sh\necho 1.0.2\n' >"$bin/meson"
run TMPDIR="$tmp/t" -- "$deps"
expect "meson 1.0 refused" 1 "meson 1.0.2 is too old"
if [ -e "$deps" ]; then
  echo "FAIL: a refused meson created the deps dir"; fails=$((fails + 1))
else
  echo "pass: refused meson leaves the deps dir absent"
fi

if [ "$fails" -eq 0 ]; then echo "all passed"; else echo "$fails failed"; exit 1; fi
