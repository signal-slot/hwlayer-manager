#!/usr/bin/env bash
# Build a pinned upstream libdrm (core library only) into a user-space prefix
# for the liftoff-crosscheck C self-tests. No sudo, no apt, nothing system-wide.
# Usage: scripts/prepare-libdrm.sh [PREFIX]
#   PREFIX defaults to "$CONNECTED_DEPS_DIR/libdrm-<tag>". An existing install
#   (libdrm.pc present) is reused. See prepare-libdrm-README.md.
set -euo pipefail

readonly LIBDRM_TAG=libdrm-2.4.124
readonly LIBDRM_URL=https://gitlab.freedesktop.org/mesa/drm.git

die() { echo "prepare-libdrm: $*" >&2; exit 1; }
log() { echo "prepare-libdrm: $*" >&2; }

if [ $# -ge 1 ]; then
	prefix="$1"
else
	[ -n "${CONNECTED_DEPS_DIR:-}" ] || die "CONNECTED_DEPS_DIR unset and no PREFIX argument"
	prefix="$CONNECTED_DEPS_DIR/$LIBDRM_TAG"
fi
case "$prefix" in
/tmp | /tmp/* | /var/tmp | /var/tmp/*) die "refusing to build under /tmp or /var/tmp: $prefix" ;;
esac
mkdir -p "$prefix"
prefix="$(cd "$prefix" && pwd)"

print_env() {
	local libdir
	libdir="$(dirname "$(find "$prefix" -name libdrm.pc -print -quit)")"
	libdir="$(dirname "$libdir")"
	cat <<ENV
# libdrm $LIBDRM_TAG in $prefix
export PKG_CONFIG_PATH="$libdir/pkgconfig\${PKG_CONFIG_PATH:+:\$PKG_CONFIG_PATH}"
# No LD_LIBRARY_PATH line on purpose: the pkg-config Libs line carries -L$libdir,
# and the C self-tests link a fake libdrm.so that a real libdrm on
# LD_LIBRARY_PATH would shadow. Only a program linked against this real libdrm
# needs LD_LIBRARY_PATH=$libdir or -Wl,-rpath,$libdir.
ENV
}

if find "$prefix" -name libdrm.pc -print -quit 2>/dev/null | grep -q .; then
	log "reusing existing install in $prefix"
	print_env
	exit 0
fi

command -v git >/dev/null || die "git missing"
command -v ninja >/dev/null || die "ninja missing"
command -v pkg-config >/dev/null || die "pkg-config missing"

# meson: use the one on PATH, else a pip venv beside the install (not system-wide).
if command -v meson >/dev/null; then
	meson=meson
else
	venv="$(dirname "$prefix")/meson-venv"
	if [ ! -x "$venv/bin/meson" ]; then
		log "meson not found; installing into venv $venv"
		python3 -m venv "$venv"
		"$venv/bin/pip" install --quiet meson
	fi
	meson="$venv/bin/meson"
fi

work="$(mktemp -d "$prefix/.build.XXXXXX")"
trap 'rm -rf "$work"' EXIT
log "fetching $LIBDRM_TAG from $LIBDRM_URL"
git clone --quiet --depth 1 --branch "$LIBDRM_TAG" "$LIBDRM_URL" "$work/src" ||
	die "could not clone $LIBDRM_URL (no network access to gitlab.freedesktop.org?)"

"$meson" setup "$work/build" "$work/src" --prefix="$prefix" --libdir=lib \
	--buildtype=release \
	-Dintel=disabled -Dradeon=disabled -Damdgpu=disabled -Dnouveau=disabled \
	-Dvmwgfx=disabled -Domap=disabled -Dexynos=disabled -Dfreedreno=disabled \
	-Dtegra=disabled -Detnaviv=disabled -Dvc4=disabled \
	-Dcairo-tests=disabled -Dvalgrind=disabled -Dman-pages=disabled \
	-Dtests=false -Dinstall-test-programs=false >&2
"$meson" compile -C "$work/build" >&2
"$meson" install -C "$work/build" >&2
log "installed $LIBDRM_TAG into $prefix"
print_env
