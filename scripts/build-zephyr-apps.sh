#!/bin/sh
# West-build every Zephyr app of the repository from ZEPHYR_WORKSPACE.
#
# An app is a directory tests/board/* or tests/zephyr/* holding CMakeLists.txt
# and prj.conf. Its board is the first '-b <board>' of a 'west build' line in
# its README.md. Each app is built with
#   west build -p always -b <board> -d <build-root>/<app> <app>
# run inside ZEPHYR_WORKSPACE.
#
# The default list is found by that rule, not spelled out: it includes
# tests/board/imx95_m7 and tests/board/imx95_m7_dpu_probe, both built for
# imx95_evk/mimx9596/m7 (the board of their README 'west build' line).
#
# Opt-in extra builds (--verdin-imx95): the ten i.MX95 M7 programs for the
# out-of-tree board verdin_imx95/mimx9596/m7, each with
# -DBOARD_ROOT=<ROOT>/tests/board, after the apps above, in this order:
# tests/board/imx95_m7, imx95_m7_scanout, imx95_m7_dpu_probe, imx95_m7_engine,
# imx95_m7_latch, imx95_m7_overlay, imx95_m7_scene, imx95_m7_rpmsg_echo,
# imx95_m7_scmi_probe (build dirs board_<name>_verdin), then
# zephyr-drivers/imx95_ldb/samples/probe (imx95_ldb_probe_verdin, also with
# -DZEPHYR_EXTRA_MODULES=<ROOT>/zephyr-drivers/imx95_ldb). The engine and scene
# apps run cargo themselves, so cargo must be found (else 'fail <name>: ...').
#
# Pin guard: before building, $ZEPHYR_WORKSPACE/zephyr must describe exactly as
# the ZEPHYR_TAG that scripts/prepare-zephyr.sh pins (read with sed, never
# sourced). Otherwise the build is refused (exit 3) unless --allow-drift or
# ZEPHYR_ALLOW_DRIFT=1 turns that into a warning. The summary prints
# 'zephyr: <git describe --tags>'.
#
# Usage: build-zephyr-apps.sh [--dry-run] [--build-root DIR] [--keep-going]
#                             [--verdin-imx95] [--allow-drift] [ROOT]
#   --dry-run       print the commands, run nothing (needs no environment)
#   --build-root D  build directory root (default: $TMPDIR, else <ROOT>/target;
#                   never /tmp)
#   --keep-going    build the remaining apps after a failure
#   --verdin-imx95  also build the ten Verdin iMX95 M7 programs (off by default)
#   --allow-drift   warn instead of exit 3 when the Zephyr checkout is not at
#                   the pinned tag (also ZEPHYR_ALLOW_DRIFT=1)
#   ROOT            repository root (default: the one holding this script)
# Exit: 0 all built, 1 a build failed, 2 missing environment or bad usage,
#       3 Zephyr checkout is not at the pinned tag.
set -u

dry=0
keep=0
verdin=0
drift_ok=0
[ "${ZEPHYR_ALLOW_DRIFT:-0}" = 1 ] && drift_ok=1
build_root=
root=
while [ $# -gt 0 ]; do
    case $1 in
    --dry-run) dry=1 ;;
    --keep-going) keep=1 ;;
    --verdin-imx95) verdin=1 ;;
    --allow-drift) drift_ok=1 ;;
    --build-root)
        [ $# -ge 2 ] || { echo "error: --build-root needs a directory" >&2; exit 2; }
        build_root=$2
        shift
        ;;
    -h | --help)
        sed -n '2,40p' "$0" | sed 's/^# \{0,1\}//'
        exit 0
        ;;
    -*) echo "error: unknown option $1" >&2; exit 2 ;;
    *) root=$1 ;;
    esac
    shift
done

if [ -z "$root" ]; then
    root=$(cd "$(dirname "$0")/.." && pwd)
else
    root=$(cd "$root" 2> /dev/null && pwd) || { echo "error: no such root" >&2; exit 2; }
fi

if [ -z "$build_root" ]; then
    case ${TMPDIR:-} in
    '' | /tmp | /tmp/* | /var/tmp | /var/tmp/*) build_root=$root/target/zephyr-apps ;;
    *) build_root=$TMPDIR/zephyr-apps ;;
    esac
fi

if [ "$dry" -eq 0 ]; then
    missing=
    [ -n "${ZEPHYR_WORKSPACE:-}" ] || missing="$missing ZEPHYR_WORKSPACE is not set."
    [ -n "${ZEPHYR_SDK_INSTALL_DIR:-}" ] || missing="$missing ZEPHYR_SDK_INSTALL_DIR is not set."
    command -v west > /dev/null 2>&1 || missing="$missing west not found on PATH."
    if [ -n "$missing" ]; then
        echo "error: missing environment:$missing" >&2
        echo "see scripts/prepare-zephyr.sh to prepare a workspace and SDK" >&2
        exit 2
    fi
    [ -d "$ZEPHYR_WORKSPACE" ] || { echo "error: ZEPHYR_WORKSPACE is not a directory" >&2; exit 2; }

    pin_file=$(dirname "$0")/prepare-zephyr.sh
    pin=$(sed -n 's/^ZEPHYR_TAG=\([^ #]*\).*/\1/p' "$pin_file" 2> /dev/null | sed -n 1p | tr -d '"')
    [ -n "$pin" ] || { echo "error: no ZEPHYR_TAG= line in prepare-zephyr.sh" >&2; exit 2; }
    zdesc=
    if [ -e "$ZEPHYR_WORKSPACE/zephyr/.git" ]; then
        zdesc=$(git -C "$ZEPHYR_WORKSPACE/zephyr" describe --tags 2> /dev/null)
    fi
    if [ -z "$zdesc" ]; then
        echo "error: cannot run 'git describe --tags' in the zephyr checkout of ZEPHYR_WORKSPACE" >&2
        echo "run scripts/prepare-zephyr.sh into a fresh workspace" >&2
        exit 2
    fi
    if [ "$zdesc" != "$pin" ]; then
        msg="Zephyr checkout is '$zdesc', pinned tag is '$pin'"
        if [ "$drift_ok" -eq 1 ]; then
            echo "warning: $msg; results do not reflect the pin" >&2
        else
            echo "error: $msg" >&2
            echo "run scripts/prepare-zephyr.sh into a fresh workspace, or pass --allow-drift" >&2
            exit 3
        fi
    fi
else
    zdesc="not checked (--dry-run)"
fi

built=0
failed=0
for app in "$root"/tests/board/* "$root"/tests/zephyr/*; do
    [ -f "$app/CMakeLists.txt" ] && [ -f "$app/prj.conf" ] || continue
    name=${app#"$root"/tests/}
    name=$(printf '%s' "$name" | tr '/' '_')
    board=$(sed -n 's/.*west build.* -b \{1,\}\([^ ]*\).*/\1/p' "$app/README.md" 2> /dev/null | sed -n 1p)
    if [ -z "$board" ]; then
        echo "fail $name: no 'west build -b <board>' line in README.md" >&2
        failed=$((failed + 1))
        [ "$keep" -eq 1 ] || break
        continue
    fi
    if [ "$dry" -eq 1 ]; then
        echo "west build -p always -b $board -d $build_root/$name $app"
        continue
    fi
    echo "build $name ($board)"
    if (cd "$ZEPHYR_WORKSPACE" && west build -p always -b "$board" -d "$build_root/$name" "$app"); then
        built=$((built + 1))
    else
        echo "fail $name: west build failed" >&2
        failed=$((failed + 1))
        [ "$keep" -eq 1 ] || break
    fi
done

# One out-of-tree Verdin build: <rel-path> <name> [extra cmake argument].
# imx95_m7_engine and imx95_m7_scene link a Rust staticlib that their
# CMakeLists.txt builds itself with cargo (needs cargo and the
# thumbv7em-none-eabihf target; no YAKOGL_DIR), so cargo is checked first.
verdin_build() {
    vrel=$1
    vname=$2
    vextra=${3:-}
    vapp=$root/$vrel
    if [ ! -f "$vapp/CMakeLists.txt" ]; then
        echo "fail $vname: no $vrel app" >&2
        failed=$((failed + 1))
        return
    fi
    if [ "$dry" -eq 1 ]; then
        echo "west build -p always -b $vboard -d $build_root/$vname $vapp -- -DBOARD_ROOT=$root/tests/board${vextra:+ $vextra}"
        return
    fi
    case $vrel in
    */imx95_m7_engine | */imx95_m7_scene)
        if ! command -v cargo > /dev/null 2>&1 && [ ! -x "${HOME:-}/.cargo/bin/cargo" ]; then
            echo "fail $vname: cargo not found (the app builds its Rust staticlib with cargo)" >&2
            failed=$((failed + 1))
            return
        fi
        ;;
    esac
    echo "build $vname ($vboard)"
    # shellcheck disable=SC2086
    if (cd "$ZEPHYR_WORKSPACE" && west build -p always -b "$vboard" -d "$build_root/$vname" "$vapp" -- -DBOARD_ROOT="$root/tests/board" $vextra); then
        built=$((built + 1))
    else
        echo "fail $vname: west build failed" >&2
        failed=$((failed + 1))
    fi
}

if [ "$verdin" -eq 1 ] && { [ "$failed" -eq 0 ] || [ "$keep" -eq 1 ]; }; then
    vboard=verdin_imx95/mimx9596/m7
    for vrel in imx95_m7 imx95_m7_scanout imx95_m7_dpu_probe imx95_m7_engine \
        imx95_m7_latch imx95_m7_overlay imx95_m7_scene imx95_m7_rpmsg_echo \
        imx95_m7_scmi_probe; do
        [ "$failed" -eq 0 ] || [ "$keep" -eq 1 ] || break
        verdin_build "tests/board/$vrel" "board_${vrel}_verdin"
    done
    if [ "$failed" -eq 0 ] || [ "$keep" -eq 1 ]; then
        verdin_build zephyr-drivers/imx95_ldb/samples/probe imx95_ldb_probe_verdin \
            "-DZEPHYR_EXTRA_MODULES=$root/zephyr-drivers/imx95_ldb"
    fi
fi

if [ "$dry" -eq 1 ]; then
    echo "zephyr: $zdesc"
    [ "$failed" -eq 0 ]
    exit
fi
echo "zephyr: $zdesc"
echo "built $built, failed $failed"
[ "$failed" -eq 0 ]
