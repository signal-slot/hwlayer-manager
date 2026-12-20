#!/usr/bin/env bash
# Builds libdrm 2.4.125 (core library only: no tests, no vendor drivers) from
# its upstream release tarball into
#   ${CONNECTED_DEPS_DIR:-$HOME/.cache/hwlayer-deps}/libdrm-2.4.125
# and prints that prefix on stdout (all other output goes to stderr).
# Idempotent: an existing build (its libdrm.pc) is reused. Needs cc, ninja,
# curl, xz, sha256sum and python3; meson comes from PATH or from a venv at
# <deps dir>/meson-venv (created with pip, which needs network). Never builds
# in /tmp or /var/tmp; scratch goes to <deps dir>/build-tmp, removed at the end.
set -euo pipefail

readonly VERSION=2.4.125
readonly URL="https://dri.freedesktop.org/libdrm/libdrm-$VERSION.tar.xz"
readonly SHA256=d4bae92797a50f81a93524762e0410a49cd84cfa0f997795bc0172ac8fb1d96a

die() {
	echo "build-libdrm.sh: $*" >&2
	exit 1
}
log() { echo "build-libdrm.sh: $*" >&2; }

deps="${CONNECTED_DEPS_DIR:-$HOME/.cache/hwlayer-deps}"
mkdir -p "$deps"
deps="$(cd "$deps" && pwd -P)"
case "$deps/" in
/tmp/* | /var/tmp/*) die "deps dir $deps is under /tmp or /var/tmp" ;;
esac
prefix="$deps/libdrm-$VERSION"

found() {
	local d
	for d in lib/pkgconfig lib/x86_64-linux-gnu/pkgconfig lib/aarch64-linux-gnu/pkgconfig; do
		[ -f "$prefix/$d/libdrm.pc" ] && return 0
	done
	return 1
}
if found; then
	log "reusing $prefix"
	echo "$prefix"
	exit 0
fi

for t in cc ninja curl xz sha256sum python3; do
	command -v "$t" >/dev/null || die "needs $t on PATH"
done

meson=meson
if ! command -v meson >/dev/null; then
	venv="$deps/meson-venv"
	if [ ! -x "$venv/bin/meson" ]; then
		log "meson not found; creating $venv"
		python3 -m venv "$venv" >&2 || die "python3 -m venv failed"
		"$venv/bin/python" -m pip install --quiet meson >&2 || die "pip install meson failed (network?)"
	fi
	meson="$venv/bin/meson"
fi

work="$deps/build-tmp-libdrm"
rm -rf "$work"
mkdir -p "$work"
trap 'rm -rf "$work"' EXIT
log "fetching $URL"
curl -fsSL -o "$work/libdrm.tar.xz" "$URL" || die "could not fetch $URL"
echo "$SHA256  $work/libdrm.tar.xz" | sha256sum -c --quiet - >&2 || die "checksum mismatch for $URL"
tar -C "$work" -xf "$work/libdrm.tar.xz"
src="$work/libdrm-$VERSION"
opts=(-Dtests=false -Dinstall-test-programs=false -Dman-pages=disabled -Dvalgrind=disabled
	-Dcairo-tests=disabled -Dudev=false)
for d in intel radeon amdgpu nouveau vmwgfx omap exynos freedreno tegra vc4 etnaviv; do
	opts+=("-D$d=disabled")
done
"$meson" setup "$work/b" "$src" --prefix="$prefix" --buildtype=release "${opts[@]}" >&2 || die "meson setup failed"
ninja -C "$work/b" >&2 || die "ninja failed"
ninja -C "$work/b" install >&2 || die "ninja install failed"
found || die "install finished but no libdrm.pc under $prefix"
log "built $prefix"
echo "$prefix"
