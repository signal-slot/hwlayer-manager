#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Build every tests/board/rt1170_* Zephyr app for both revisions of the
# i.MX RT1170 EVK (cm7). Builds only: nothing is flashed and no device is
# touched. See build-rt1170-apps-README.md.

set -u

# The table: the extra "west build" arguments each app's README requires.
# An app that is not listed needs none.
extra_args() {
    case $1 in
        rt1170_vsync_probe) echo "--shield rk055hdmipi4ma0" ;;
        *) echo "" ;;
    esac
}

revisions="A B"

usage() {
    echo "usage: build-rt1170-apps.sh [--list] [--app NAME] [--out DIR]"
}

die() {
    echo "build-rt1170-apps: $*" >&2
    exit 2
}

in_tmp() {
    case $1 in
        /tmp | /tmp/* | /var/tmp | /var/tmp/*) return 0 ;;
    esac
    return 1
}

list=0
only=
out=
while [ $# -gt 0 ]; do
    case $1 in
        --list) list=1 ;;
        --app)
            [ $# -ge 2 ] && [ -n "$2" ] || die "--app needs a name"
            only=$2
            shift
            ;;
        --out)
            [ $# -ge 2 ] && [ -n "$2" ] || die "--out needs a directory"
            out=$2
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *)
            usage >&2
            exit 2
            ;;
    esac
    shift
done

root=$(cd "$(dirname "$0")/.." && pwd) || die "cannot find the repository root"

apps=
for f in "$root"/tests/board/rt1170_*/CMakeLists.txt; do
    [ -f "$f" ] || continue
    d=${f%/CMakeLists.txt}
    name=${d##*/}
    [ -z "$only" ] || [ "$name" = "$only" ] || continue
    apps="$apps $name"
done
if [ -z "$apps" ]; then
    [ -z "$only" ] || die "unknown app: $only"
    die "no app under $root/tests/board/rt1170_*"
fi

if [ "$list" -eq 1 ]; then
    for app in $apps; do
        args=$(extra_args "$app")
        for rev in $revisions; do
            echo "$app $rev mimxrt1170_evk@$rev/mimxrt1176/cm7${args:+ $args}"
        done
    done
    exit 0
fi

command -v west >/dev/null 2>&1 || die "west not found on PATH"
[ -n "${ZEPHYR_WORKSPACE:-}" ] || die "ZEPHYR_WORKSPACE is not set"
[ -d "$ZEPHYR_WORKSPACE" ] || die "ZEPHYR_WORKSPACE is not a directory: $ZEPHYR_WORKSPACE"

if [ -n "$out" ]; then
    case $out in
        /*) ;;
        *) out=$PWD/$out ;;
    esac
    in_tmp "$out" && die "--out must not be under /tmp or /var/tmp: $out"
    mkdir -p -- "$out" || die "cannot create $out"
else
    [ -n "${TMPDIR:-}" ] || die "TMPDIR is not set; give --out"
    in_tmp "$TMPDIR" && die "TMPDIR is under /tmp or /var/tmp; give --out"
    out=$(mktemp -d "${TMPDIR%/}/rt1170-apps.XXXXXX") || die "cannot create a directory under $TMPDIR"
fi
# Absolute and without symlinks: west runs from the workspace.
out=$(cd -- "$out" && pwd -P) || die "cannot enter $out"
in_tmp "$out" && die "the build directory is under /tmp or /var/tmp: $out"
echo "build-rt1170-apps: build directory $out" >&2

# The FLASH line of the linker's memory report ("FLASH:  61100 B  64 MB ..."),
# in bytes. Prints nothing when the log has no such line.
flash_bytes() {
    awk '$1 == "FLASH:" {
        m = 0
        if ($3 == "B") m = 1
        else if ($3 == "KB") m = 1024
        else if ($3 == "MB") m = 1048576
        else if ($3 == "GB") m = 1073741824
        if (m) n = $2 * m
        if (m) seen = 1
    }
    END { if (seen) printf "%.0f\n", n }' "$1"
}

status=0
for app in $apps; do
    # Split into words on purpose; no globbing.
    args=$(extra_args "$app")
    for rev in $revisions; do
        build=$out/${app}_$rev
        log=$build.log
        flash=
        set -f
        # shellcheck disable=SC2086
        if (cd -- "$ZEPHYR_WORKSPACE" &&
            west build -p always -b "mimxrt1170_evk@$rev/mimxrt1176/cm7" \
                -d "$build" "$root/tests/board/$app" $args) >"$log" 2>&1 </dev/null; then
            flash=$(flash_bytes "$log")
            [ -n "$flash" ] ||
                echo "build-rt1170-apps: no FLASH line in $log" >>"$log"
        fi
        set +f
        if [ -n "$flash" ]; then
            echo "ok $app $rev flash=$flash"
        else
            echo "fail $app $rev $log"
            status=1
        fi
    done
done
exit $status
