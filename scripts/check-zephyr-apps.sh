#!/bin/sh
# Lint the layout of the Zephyr board-test apps under tests/board/*/ and
# tests/zephyr/*/. Usage: check-zephyr-apps.sh [repo-root]
# An app is a directory directly under one of those parents that holds
# CMakeLists.txt, prj.conf or a src/ directory. Only apps get the layout
# checks (required files, a source file, a west build line). Every directory
# under those parents still gets the content checks (no IPv4 address, no
# /dev/tty path, no password), so a directory that is not an app -- for
# example the out-of-tree board root tests/board/boards/, which holds
# board.yml, board.cmake and a device tree and has no prj.conf -- is not
# reported as a broken app while its files stay scanned for board
# addresses. See scripts/check-board-apps-index.sh for the same rule. The
# same holds for a SoC root (tests/board/soc: soc.yml under it, a
# CMakeLists.txt, no prj.conf and no src/).
# Prints "ok <dir>" or "fail <dir>: <reason>" per directory; exits 1 on any
# failure.
set -u

root=${1:-$(cd "$(dirname "$0")/.." && pwd)}
status=0

is_app() {
    # A Zephyr SoC root (tests/board/soc: a CMakeLists.txt that Zephyr adds
    # for an extended SoC, and soc.yml below it) is not an app.
    if [ ! -f "$1/prj.conf" ] && [ ! -d "$1/src" ] &&
        [ -n "$(find "$1" -name soc.yml -type f | head -n 1)" ]; then
        return 1
    fi
    [ -f "$1/CMakeLists.txt" ] || [ -f "$1/prj.conf" ] || [ -d "$1/src" ]
}

check_app() {
    app=$1
    reasons=""
    if is_app "$app"; then
        for f in CMakeLists.txt prj.conf README.md; do
            [ -f "$app/$f" ] || reasons="$reasons missing $f;"
        done
        if [ ! -d "$app/src" ]; then
            reasons="$reasons missing src/;"
        elif [ -z "$(find "$app/src" -type f \( -name '*.c' -o -name '*.cpp' -o -name '*.cc' -o -name '*.S' -o -name '*.rs' \) | head -n 1)" ]; then
            reasons="$reasons src/ has no source file;"
        fi
        if [ -f "$app/README.md" ] && ! grep -q 'west build' "$app/README.md"; then
            reasons="$reasons README.md has no west build command;"
        fi
    fi
    if grep -rIqE '(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}([^0-9.]|$)' "$app" 2>/dev/null; then
        reasons="$reasons contains an IPv4 address;"
    fi
    # /dev/ttyRPMSG* is the Linux rpmsg_tty node, not a UART path.
    if grep -rIhoE '/dev/tty[A-Za-z0-9_]*' "$app" 2>/dev/null |
        grep -qvE '^/dev/ttyRPMSG'; then
        reasons="$reasons contains /dev/tty;"
    fi
    if grep -rIqi 'password' "$app" 2>/dev/null; then
        reasons="$reasons contains password;"
    fi
    if [ -n "$reasons" ]; then
        reasons=${reasons# }
        reasons=${reasons%;}
        echo "fail $app: $reasons"
        status=1
    else
        echo "ok $app"
    fi
}

for parent in "$root/tests/board" "$root/tests/zephyr"; do
    [ -d "$parent" ] || continue
    for app in "$parent"/*/; do
        [ -d "$app" ] || continue
        check_app "${app%/}"
    done
done
exit "$status"
