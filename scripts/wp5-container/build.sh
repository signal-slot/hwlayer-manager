#!/bin/sh
# Containerised clean-checkout build of the M1 demo binaries (WP5-08).
# See README.md.
#
#   scripts/wp5-container/build.sh -o OUTDIR [-c COMMIT] [-i IMAGE]
#
# Host side: builds the image from the Dockerfile next to this script, then
# runs it with the repository mounted read-only. Inside the container
# (--inner, used by this script only) a fresh clone of COMMIT is made, the
# documented cross-build runs, and binaries plus SHA256SUMS go to /out.
set -eu

usage() {
    cat <<'USAGE'
usage: build.sh -o OUTDIR [-c COMMIT] [-i IMAGE]
  -o OUTDIR  output directory (required; created if missing; must not be
             under /tmp or /var/tmp)
  -c COMMIT  commit to build (default HEAD); must exist in this repository
  -i IMAGE   image tag to build and use (default hwl-wp5-build:local)
  -h, --help show this help
Output: probe, drm-harness, drm-lease-manager, dlm-client-test, SHA256SUMS.
Needs docker and network access. Nothing is pushed to any registry.
USAGE
}
die() { echo "build.sh: $*" >&2; exit 2; }

if [ "${1:-}" = "--inner" ]; then
    # Runs inside the container. /src: repository (read-only), /out: output.
    commit=${2:?}
    git config --global --add safe.directory '*'
    rm -rf /work/checkout /work/deps /work/dlm-build
    git clone -q --no-hardlinks /src /work/checkout
    git -C /work/checkout checkout -q --detach "$commit"
    echo "building $(git -C /work/checkout rev-parse HEAD)"
    cd /work/checkout
    paths=$(bash scripts/cross-aarch64.sh)
    mkdir -p /work/deps
    BUILD_DIR=/work/dlm-build bash scripts/build-dlm-aarch64.sh /work/deps
    mkdir -p /out
    for p in $paths; do cp "$p" /out/; done
    cp /work/dlm-build/out/bin/drm-lease-manager /work/dlm-build/out/bin/dlm-client-test /out/
    (cd /out && sha256sum probe drm-harness drm-lease-manager dlm-client-test > SHA256SUMS)
    [ -z "${HOST_UID:-}" ] || chown -R "$HOST_UID:${HOST_GID:-$HOST_UID}" /out
    cat /out/SHA256SUMS
    exit 0
fi

out=""; commit=HEAD; image=hwl-wp5-build:local
while [ $# -gt 0 ]; do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        -o) [ $# -ge 2 ] || die "-o needs a value"; out=$2; shift 2 ;;
        -c) [ $# -ge 2 ] || die "-c needs a value"; commit=$2; shift 2 ;;
        -i) [ $# -ge 2 ] || die "-i needs a value"; image=$2; shift 2 ;;
        *) usage >&2; die "unknown argument: $1" ;;
    esac
done
[ -n "$out" ] || { usage >&2; die "-o OUTDIR is required"; }
case "$out" in /tmp|/tmp/*|/var/tmp|/var/tmp/*) die "OUTDIR must not be under /tmp or /var/tmp" ;; esac
case "$commit" in -*) die "bad commit: $commit" ;; esac
case "$image" in -*|*" "*) die "bad image tag: $image" ;; esac

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
full=$(git -C "$root" rev-parse --verify "$commit^{commit}" 2>/dev/null) || die "not a commit in this repository: $commit"
command -v docker >/dev/null 2>&1 || die "docker not found"
mkdir -p "$out"
out=$(cd "$out" && pwd)

docker build -t "$image" "$here"
docker run --rm \
    -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" \
    -v "$root:/src:ro" -v "$out:/out" \
    "$image" sh /src/scripts/wp5-container/build.sh --inner "$full"
