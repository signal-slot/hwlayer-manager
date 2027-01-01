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

# The table of named variants, built after the app's default configuration:
# "<app> <variant> <size> <further west build arguments>", one per line.
# <size> is flash, or ram for an image linked into internal RAM, which writes
# no flash. @APP@ stands for the app's directory. A --shield here takes the
# place of the app's own.
variants='
rt1170_blend_bench 720x1280 flash -- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y
rt1170_blend_bench ram ram -- -DEXTRA_DTC_OVERLAY_FILE=@APP@/ram.overlay -DEXTRA_CONF_FILE=@APP@/ram.conf
rt1170_blend_check ram ram -- -DEXTRA_DTC_OVERLAY_FILE=@APP@/ram.overlay -DEXTRA_CONF_FILE=@APP@/ram.conf
rt1170_elcdif_underflow_probe rk055hdmipi4m flash --shield rk055hdmipi4m
rt1170_elcdif_underflow_probe fb2 flash -- -DCONFIG_MCUX_ELCDIF_FB_NUM=2
rt1170_latch_probe rk055hdmipi4m flash --shield rk055hdmipi4m
rt1170_latch_probe fb2 flash -- -DCONFIG_MCUX_ELCDIF_FB_NUM=2
rt1170_tcm_bench itcm flash -- -DCONFIG_TCM_BENCH_CODE_ITCM=y
rt1170_vsync_probe rk055hdmipi4m flash --shield rk055hdmipi4m
rt1170_vsync_probe fb2 flash -- -DCONFIG_MCUX_ELCDIF_FB_NUM=2
'

# variant_names APP: the names of its variants, in table order.
variant_names() {
    while read -r a v _; do
        [ "$a" != "$1" ] || echo "$v"
    done <<EOF
$variants
EOF
}

# find_variant APP VARIANT: sets size and more from the table.
find_variant() {
    while read -r a v s rest; do
        if [ "$a" = "$1" ] && [ "$v" = "$2" ]; then
            size=$s
            more=$rest
        fi
    done <<EOF
$variants
EOF
}

# drop_shield WORD...: the words without "--shield <name>".
drop_shield() {
    kept=
    while [ $# -gt 0 ]; do
        if [ "$1" = --shield ]; then
            shift
        else
            kept="$kept $1"
        fi
        [ $# -eq 0 ] || shift
    done
    echo "$kept"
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

# for_each_build FUNCTION: calls it once per build, with app, variant (empty
# for the default configuration), rev and size set and the further west build
# arguments as its positional parameters.
for_each_build() {
    call=$1
    for app in $apps; do
        # "-" is the default configuration.
        for variant in - $(variant_names "$app"); do
            size=flash
            more=
            if [ "$variant" = - ]; then
                variant=
            else
                find_variant "$app" "$variant"
            fi
            extra=$(extra_args "$app")
            # One shield per build: the variant's, if it names one.
            case " $more " in
                # shellcheck disable=SC2086
                *" --shield "*) extra=$(drop_shield $extra) ;;
            esac
            for rev in $revisions; do
                # Split into words on purpose; no globbing. @APP@ is replaced
                # afterwards, so a path with spaces stays one word.
                set -f
                set --
                # shellcheck disable=SC2086
                for w in $extra $more; do
                    case $w in
                        *@APP@*) w=${w%%@APP@*}$root/tests/board/$app${w#*@APP@} ;;
                    esac
                    set -- "$@" "$w"
                done
                set +f
                "$call" "$@"
            done
        done
    done
}

list_build() {
    args=$*
    echo "$app${variant:+ $variant} $rev mimxrt1170_evk@$rev/mimxrt1176/cm7${args:+ $args}"
}

if [ "$list" -eq 1 ]; then
    for_each_build list_build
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

run_build() {
    build=$out/${app}_$rev${variant:+_$variant}
    log=$build.log
    name="$app${variant:+ $variant} $rev"
    bytes=
    if (cd -- "$ZEPHYR_WORKSPACE" &&
        west build -p always -b "mimxrt1170_evk@$rev/mimxrt1176/cm7" \
            -d "$build" "$root/tests/board/$app" "$@") >"$log" 2>&1 </dev/null; then
        # In a RAM image the linker's "FLASH" region is internal RAM (ITCM).
        bytes=$(flash_bytes "$log")
        [ -n "$bytes" ] ||
            echo "build-rt1170-apps: no FLASH line in $log" >>"$log"
    fi
    if [ -z "$bytes" ]; then
        echo "fail $name $log"
        status=1
    elif [ "$size" = ram ]; then
        echo "ok $name ram-image=$bytes"
    else
        echo "ok $name flash=$bytes"
    fi
}

status=0
for_each_build run_build
exit $status
