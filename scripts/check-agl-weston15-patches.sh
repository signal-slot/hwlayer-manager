#!/bin/sh
# Check that the AGL drm-lease patches (meta-agl, layer meta-agl-drm-lease,
# recipes-graphics/weston) apply to a pinned Weston 15.0.x commit.
# See scripts/check-agl-weston15-patches-README.md.
#
# Usage: scripts/check-agl-weston15-patches.sh DIR
#   DIR  where sources are fetched (e.g. under $CONNECTED_DEPS_DIR).
#        Never /tmp or /var/tmp.
# Environment (each commit must be a full 40-hex hash; URLs may be mirrors):
#   META_AGL_URL, META_AGL_COMMIT   default: meta-agl 3cb893411904...
#   WESTON_URL, WESTON_COMMIT       default: tag 15.0.2 (peeled commit)
#   DLM_URL, DLM_COMMIT, TOML_URL, TOML_COMMIT
#                                   pins of scripts/build-dlm-aarch64.sh
#   WESTON_NATIVE=0                 skip the optional native configure
# Output: one "PATCH <name> APPLIES|FAILS" line per patch in SRC_URI order,
# "NATIVE-CONFIGURE PASSED|FAILED|SKIPPED ..." and "OVERALL PASS|FAIL".
# Exit: 0 all patches apply (and a native configure, if run, passed);
# 1 a patch or the configure failed; 2 usage error or fetch problem.
#
# POSIX sh; no `local`.
set -eu

META_AGL_URL=${META_AGL_URL:-https://gerrit.automotivelinux.org/gerrit/AGL/meta-agl}
META_AGL_COMMIT=${META_AGL_COMMIT:-3cb893411904a7fe1ff27e9c76011c8210f012ce}
WESTON_URL=${WESTON_URL:-https://gitlab.freedesktop.org/wayland/weston.git}
# tag 15.0.2 (peeled commit); the bbappend names only 15.0.%
WESTON_COMMIT=${WESTON_COMMIT:-de09947fc128d4c7af3d8e292a1044a812aee954}
DLM_URL=${DLM_URL:-https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager}
DLM_COMMIT=${DLM_COMMIT:-68c48758c46d93c8e83abb2fb1ec168fa13d1a53}
TOML_URL=${TOML_URL:-https://github.com/cktan/tomlc99}
TOML_COMMIT=${TOML_COMMIT:-62ce93ceb713dc49909d0fef1411f9d37bef83f2}
LAYER_DIR=meta-agl-drm-lease/recipes-graphics/weston

die() { echo "check-agl-weston15-patches: $*" >&2; exit 2; }
say() { echo "check-agl-weston15-patches: $*" >&2; }
have() { command -v "$1" >/dev/null 2>&1; }

check_pin() { # NAME VALUE: exactly 40 lowercase hex digits
  case $2 in
    *[!0-9a-f]*) ;;
    *) [ ${#2} -eq 40 ] && return 0 ;;
  esac
  die "$1 must be a full 40-hex commit hash, got '$2'"
}

[ $# -eq 1 ] || die "usage: $0 DIR (one argument: the source directory)"
case $1 in -*) die "usage: $0 DIR (got option '$1')" ;; esac
check_pin META_AGL_COMMIT "$META_AGL_COMMIT"
check_pin WESTON_COMMIT "$WESTON_COMMIT"
check_pin DLM_COMMIT "$DLM_COMMIT"
check_pin TOML_COMMIT "$TOML_COMMIT"
DEPS=$1
case "$(realpath -m "$DEPS")" in
  /tmp|/tmp/*|/var/tmp|/var/tmp/*) die "DIR must not be under /tmp or /var/tmp: $DEPS" ;;
esac
have git || die "missing host tool: git"
mkdir -p "$DEPS"
DEPS=$(cd "$DEPS" && pwd)

fetch() { # name url commit
  name=$1 url=$2 want=$3 dir=$DEPS/$1
  if [ ! -d "$dir/.git" ]; then
    [ ! -e "$dir" ] || die "$dir exists and is not a git checkout"
    git init -q "$dir"
    git -C "$dir" remote add origin "$url"
  fi
  git -C "$dir" remote set-url origin "$url"
  if ! git -C "$dir" cat-file -e "$want^{commit}" 2>/dev/null; then
    say "$name: fetching $want"
    if ! git -C "$dir" fetch -q --depth 1 origin "$want" 2>/dev/null; then
      say "$name: fetch by hash refused; fetching all branches and tags"
      deepen=
      [ "$(git -C "$dir" rev-parse --is-shallow-repository)" = false ] || deepen=--unshallow
      # shellcheck disable=SC2086 # $deepen is empty or one word
      git -C "$dir" fetch -q $deepen origin \
        '+refs/heads/*:refs/remotes/origin/*' '+refs/tags/*:refs/tags/*' ||
        die "$name: fetch from $url failed"
    fi
    git -C "$dir" cat-file -e "$want^{commit}" 2>/dev/null ||
      die "$name: commit $want is not available from $url"
  fi
  git -C "$dir" checkout -q --detach -f "$want"
  git -C "$dir" clean -fdxq
  [ "$(git -C "$dir" rev-parse HEAD)" = "$want" ] || die "$name is not at $want"
  say "$name at $want"
}
fetch meta-agl "$META_AGL_URL" "$META_AGL_COMMIT"
fetch weston "$WESTON_URL" "$WESTON_COMMIT"

# ---- patches in SRC_URI order ------------------------------------------------
INC=$DEPS/meta-agl/$LAYER_DIR/weston_agl-drm-lease.inc
[ -f "$INC" ] || die "no $LAYER_DIR/weston_agl-drm-lease.inc at $META_AGL_COMMIT"
PATCHES=$(sed -n 's/.*file:\/\/\([^ \\"]*\.patch\).*/\1/p' "$INC")
[ -n "$PATCHES" ] || die "no .patch entries in SRC_URI of $INC"

echo "META_AGL $META_AGL_COMMIT"
echo "WESTON $WESTON_COMMIT"
W=$DEPS/weston
fail=0
for p in $PATCHES; do
  f=$DEPS/meta-agl/$LAYER_DIR/weston/$p
  if [ ! -f "$f" ]; then
    echo "PATCH $p FAILS"; echo "NOTE $p: file missing in the layer"; fail=1; continue
  fi
  if git -C "$W" apply --check "$f" 2>/dev/null; then
    git -C "$W" apply --whitespace=nowarn "$f"
    echo "PATCH $p APPLIES"
  else
    # a 3-way apply needs the blobs of the patch's base; it often cannot help
    git -C "$W" reset -q
    if git -C "$W" apply --3way "$f" >/dev/null 2>&1 &&
       [ -z "$(git -C "$W" diff --name-only --diff-filter=U)" ]; then
      echo "PATCH $p APPLIES"; echo "NOTE $p: needed --3way"
    else
      git -C "$W" checkout -q -f . 2>/dev/null || true
      echo "PATCH $p FAILS"
      git -C "$W" apply --check "$f" 2>&1 | sed "s/^/NOTE $p: /" | head -5
      fail=1
    fi
  fi
done

# ---- optional native configure -----------------------------------------------
native=SKIPPED
reason=
if [ "${WESTON_NATIVE:-1}" = 0 ]; then
  reason="WESTON_NATIVE=0"
elif [ "$fail" -ne 0 ]; then
  reason="a patch failed"
else
  missing=
  for t in meson ninja pkg-config cc; do have "$t" || missing="$missing $t"; done
  if [ -n "$missing" ]; then
    reason="missing host tools:$missing"
  elif ! pkg-config --exists libdrm; then
    reason="missing host libdrm (pkg-config)"
  fi
fi
if [ -z "$reason" ] && [ "$native" = SKIPPED ]; then
  fetch drm-lease-manager "$DLM_URL" "$DLM_COMMIT"
  fetch tomlc99 "$TOML_URL" "$TOML_COMMIT"
  P=$DEPS/native-prefix
  B=$DEPS/native-build
  rm -rf "$P" "$B"; mkdir -p "$P/lib/pkgconfig" "$P/include" "$B/toml"
  # shellcheck disable=SC2015
  if cc -std=c99 -O2 -c "$DEPS/tomlc99/toml.c" -o "$B/toml/toml.o" &&
     ar rcs "$P/lib/libtoml.a" "$B/toml/toml.o" &&
     cp "$DEPS/tomlc99/toml.h" "$P/include/" &&
     printf 'prefix=%s\nName: libtoml\nDescription: tomlc99\nVersion: 1.0\nLibs: -L${prefix}/lib -ltoml\nCflags: -I${prefix}/include\n' "$P" >"$P/lib/pkgconfig/libtoml.pc" &&
     PKG_CONFIG_PATH=$P/lib/pkgconfig meson setup "$B/dlm" "$DEPS/drm-lease-manager" \
       --prefix "$P" --libdir lib --localstatedir var \
       -Denable-docs=false -Denable-tests=false -Denable-systemd=false >"$B/dlm.log" 2>&1 &&
     { DESTDIR=$B/stage ninja -C "$B/dlm" install >>"$B/dlm.log" 2>&1 &&
       cp -a "$B/stage$P/." "$P/"; }; then
    if PKG_CONFIG_PATH=$P/lib/pkgconfig meson setup "$B/weston" "$W" --prefix "$P" \
         -Ddrm-lease=true -Dbackend-drm=true -Drenderer-gl=false \
         -Dbackend-default=drm >"$B/weston.log" 2>&1; then
      native=PASSED; reason="meson setup -Ddrm-lease=true"
    else
      native=FAILED; reason="meson setup failed; last lines: $(tail -n 3 "$B/weston.log" | tr '\n' ' ')"
    fi
  else
    reason="host build of libdlmclient failed (see $B/dlm.log)"
  fi
fi
echo "NATIVE-CONFIGURE $native $reason"

# leave the Weston checkout clean
git -C "$W" reset -q --hard
git -C "$W" clean -fdq

if [ "$fail" -eq 0 ] && [ "$native" != FAILED ]; then
  echo "OVERALL PASS"; exit 0
fi
echo "OVERALL FAIL"; exit 1
