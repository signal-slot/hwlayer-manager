#!/bin/sh
# Run a pinned actionlint (v1.7.12, linux amd64) on workflow files.
# Usage: scripts/run-actionlint.sh [CACHE_DIR [FILE...]]
# CACHE_DIR defaults to ${RUNNER_TEMP:-$TMPDIR}/actionlint; FILE defaults to
# .github/workflows/vkms.yml. Exits with actionlint's status, 2 on a setup
# error (wrong architecture, download failure, sha256 mismatch).
# Test overrides: ACTIONLINT_URL, ACTIONLINT_SHA256.
# Details: scripts/run-actionlint-README.md.
set -u

version=1.7.12
tarball=actionlint_${version}_linux_amd64.tar.gz
url=${ACTIONLINT_URL:-https://github.com/rhysd/actionlint/releases/download/v$version/$tarball}
want=${ACTIONLINT_SHA256:-8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8}

die() { echo "run-actionlint: $*" >&2; exit 2; }

os=$(uname -s)
arch=$(uname -m)
case "$os/$arch" in
    Linux/x86_64|Linux/amd64) ;;
    *) die "unsupported platform $os/$arch: only linux amd64 is supported" ;;
esac

if [ $# -gt 0 ]; then
    cache=$1
    shift
else
    base=${RUNNER_TEMP:-${TMPDIR:-}}
    [ -n "$base" ] || die "no cache dir: pass one or set RUNNER_TEMP or TMPDIR"
    cache=$base/actionlint
fi
case "$cache" in
    /tmp|/tmp/*|/var/tmp|/var/tmp/*) die "refusing cache dir under /tmp: $cache" ;;
esac
[ $# -gt 0 ] || set -- .github/workflows/vkms.yml

mkdir -p "$cache" || die "cannot create $cache"
bin=$cache/actionlint
stamp=$cache/verified-sha256

# Reuse a binary only if it was extracted from a tarball with the wanted sha.
if [ ! -x "$bin" ] || [ "$(cat "$stamp" 2>/dev/null)" != "$want" ]; then
    rm -f "$bin" "$stamp"
    tgz=$cache/$tarball
    case "$url" in
        file://*) cp "${url#file://}" "$tgz" || die "cannot copy $url" ;;
        *) curl -fsSL --retry 3 -o "$tgz" "$url" || die "download failed: $url" ;;
    esac
    got=$(sha256sum "$tgz" | cut -d' ' -f1)
    if [ "$got" != "$want" ]; then
        rm -f "$tgz"
        die "sha256 mismatch for $tarball: got $got, want $want"
    fi
    tar -xzf "$tgz" -C "$cache" actionlint || die "cannot extract actionlint"
    echo "$want" > "$stamp"
fi

exec "$bin" "$@"
