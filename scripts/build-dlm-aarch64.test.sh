#!/usr/bin/env bash
# Host tests for scripts/build-dlm-aarch64.sh. Offline: no network, no cross
# toolchain; tools on PATH are stubs in a temp dir under $TMPDIR.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
script=$here/build-dlm-aarch64.sh
base=${TMPDIR:-$root/target}
mkdir -p "$base"
tmp=$(mktemp -d "$base/dlm-build-test.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
BASH=$(command -v bash)

# Minimal PATH: only the basics the script's early stages use, plus stubs.
bin=$tmp/bin
mkdir -p "$bin"
for t in dirname realpath cat mkdir rm cp ls grep sed head; do
    p=$(command -v "$t") && ln -s "$p" "$bin/$t"
done

fails=0
rc=0
out=
# run NAME=VALUE... -- ARGS...: sets $out and $rc
run() {
    envs=()
    while [ "$1" != "--" ]; do envs+=("$1"); shift; done
    shift
    rc=0
    out=$(env -i PATH="$bin" ${envs[@]+"${envs[@]}"} "$BASH" "$script" "$@" 2>&1) || rc=$?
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
good=0123456789abcdef0123456789abcdef01234567
short=0123456789abcdef0123456789abcdef0123456

run DLM_COMMIT=v0.1.0 -- "$deps"
expect "tag name as pin refused" 1 "DLM_COMMIT must be a full 40-hex"
run LIBDRM_COMMIT=$short -- "$deps"
expect "39-hex pin refused" 1 "LIBDRM_COMMIT must be a full 40-hex"
run TOML_COMMIT=0123456789ABCDEF0123456789ABCDEF01234567 -- "$deps"
expect "uppercase pin refused" 1 "TOML_COMMIT must be a full 40-hex"

run --
expect "no source directory" 1 "no source directory"

run -- /tmp/dlm-deps
expect "deps under /tmp refused" 1 "source directory must not be under /tmp"
run -- /var/tmp/x/../dlm-deps
expect "deps under /var/tmp refused" 1 "source directory must not be under /tmp"
run CONNECTED_DEPS_DIR=/tmp/d --
expect "CONNECTED_DEPS_DIR under /tmp refused" 1 "source directory must not be under /tmp"
run BUILD_DIR=/tmp/dlm-b -- "$deps"
expect "BUILD_DIR under /tmp refused" 1 "build directory must not be under /tmp"
run TMPDIR=/tmp -- "$deps"
expect "default build dir follows TMPDIR=/tmp and is refused" 1 "build directory must not be under /tmp"

run TMPDIR="$tmp/t" -- "$deps"
expect "no toolchain: exit 2, nothing fetched" 2 "no usable aarch64 Linux cross toolchain"
if [ -e "$deps" ]; then
    echo "FAIL: no toolchain created the deps dir"; fails=$((fails + 1))
else
    echo "pass: no toolchain leaves the deps dir absent"
fi

# DLM_CC set, but a host tool (meson) missing: clear error before any fetch.
for t in git ninja pkg-config file cc; do
    printf '#!/bin/sh\nexit 0\n' >"$bin/$t"; chmod +x "$bin/$t"
done
run TMPDIR="$tmp/t" DLM_CC=cc -- "$deps"
expect "missing host tool named" 1 "missing host tool: meson"
if [ -e "$deps" ]; then
    echo "FAIL: missing tool created the deps dir"; fails=$((fails + 1))
else
    echo "pass: missing tool leaves the deps dir absent"
fi

# Stub git that logs and can never fetch: the script must ask for the pinned
# hash and then fail clearly.
printf '#!/bin/sh\nexit 0\n' >"$bin/meson"; chmod +x "$bin/meson"
cat >"$bin/git" <<'G'
#!/bin/sh
echo "git $*" >>"$GIT_LOG"
case "$*" in
  init*) for d; do :; done; mkdir -p "$d/.git" ;;
  *is-shallow-repository*) echo false; exit 0 ;;
  *cat-file*|*fetch*) exit 1 ;;
esac
exit 0
G
chmod +x "$bin/git"
GIT_LOG=$tmp/git.log
: >"$GIT_LOG"
run TMPDIR="$tmp/t" DLM_CC=cc GIT_LOG="$GIT_LOG" -- "$deps"
pin=$(sed -n 's/^DLM_COMMIT=.*:-\([0-9a-f]\{40\}\)}.*/\1/p' "$script")
expect "unfetchable commit: falls back to full fetch, then fails" 1 "fetch by hash refused; fetching all branches and tags"
if grep -q "fetch -q --depth 1 origin $pin" "$GIT_LOG"; then
    echo "pass: fetch asks for the pinned hash"
else
    echo "FAIL: no fetch of $pin in git log"; fails=$((fails + 1))
fi
if grep 'fetch' "$GIT_LOG" | grep -Eq ' (v?[0-9]+\.[0-9]+|master|main)( |$)'; then
    echo "FAIL: a tag or branch name was fetched"; fails=$((fails + 1))
else
    echo "pass: no tag or branch name fetched"
fi

# Pins in the script equal those in docs/dlm-aarch64.md.
doc=$root/docs/dlm-aarch64.md
for v in DLM LIBDRM TOML; do
    h=$(sed -n "s/^${v}_COMMIT=.*:-\([0-9a-f]\{40\}\)}.*/\1/p" "$script")
    if [ -n "$h" ] && grep -q "\`$h\`" "$doc"; then
        echo "pass: ${v}_COMMIT pin is named in docs/dlm-aarch64.md"
    else
        echo "FAIL: ${v}_COMMIT pin '$h' not found in docs/dlm-aarch64.md"
        fails=$((fails + 1))
    fi
done

# Source-level: no build-dir default under /tmp.
if grep '^BUILD=' "$script" | grep -q '/tmp'; then
    echo "FAIL: script defaults a build dir under /tmp"; fails=$((fails + 1))
else
    echo "pass: no build default under /tmp"
fi

[ "$fails" = 0 ] || { echo "$fails failure(s)"; exit 1; }
echo "all passed"
