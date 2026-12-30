#!/bin/bash
# Tests for check-zephyr-apps.sh using fixture apps in a temporary directory.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-zephyr-apps.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/zapps.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

expect() { # name want_rc pattern root
    local out rc
    out=$(sh "$script" "$4"); rc=$?
    if [ "$rc" -ne "$2" ] || ! printf '%s\n' "$out" | grep -qE -- "$3"; then
        echo "FAIL $1 (rc=$rc): $out"
        fails=$((fails + 1))
    else
        echo "pass $1"
    fi
}

mkapp() { # dir
    mkdir -p "$1/src"
    : > "$1/CMakeLists.txt"
    : > "$1/prj.conf"
    echo 'int main(void) { return 0; }' > "$1/src/main.c"
    echo 'west build -b board .' > "$1/README.md"
}

# no apps at all
mkdir -p "$tmp/empty"
expect empty 0 '^$' "$tmp/empty"
mkdir -p "$tmp/empty2/tests/board"
expect empty-parent 0 '^$' "$tmp/empty2"

# passing apps in both locations
r=$tmp/good
mkapp "$r/tests/board/a"
mkapp "$r/tests/zephyr/b"
expect good-board 0 'ok .*/tests/board/a$' "$r"
expect good-zephyr 0 'ok .*/tests/zephyr/b$' "$r"

# failing variants: mutate a good app, expect a matching fail line
variant() { # name pattern command...
    local name=$1 pat=$2
    shift 2
    local d=$tmp/$name
    mkapp "$d/tests/board/x"
    (cd "$d/tests/board/x" && "$@")
    expect "$name" 1 "fail .*x: .*$pat" "$d"
}
variant no-cmake 'CMakeLists.txt' rm CMakeLists.txt
variant no-prjconf 'prj.conf' rm prj.conf
variant no-readme 'README.md' rm README.md
variant no-src 'src/' rm -r src
variant empty-src 'no source file' rm src/main.c
variant no-west 'west build' sh -c 'echo hi > README.md'
variant ipv4 'IPv4' sh -c 'echo "host 192.168.1.5" >> src/main.c'
variant tty '/dev/tty' sh -c 'echo "/dev/ttyUSB0" >> prj.conf'
variant tty-with-rpmsg '/dev/tty' sh -c 'echo "/dev/ttyRPMSG0 /dev/ttyUSB0" >> prj.conf'
variant password 'password' sh -c 'echo "Password=x" >> README.md'

# An app without src/ may compile a sibling app's sources, named by a relative
# path in its CMakeLists.txt, directly or through a variable.
mksibling() { # root source-name
    mkapp "$1/tests/board/base"
    mkapp "$1/tests/board/x"
    rm -r "$1/tests/board/x/src"
    cat > "$1/tests/board/x/CMakeLists.txt" <<EOF
# Not copied: target_sources(app PRIVATE ../gone/src/comment.c)
get_filename_component(BASE_SRC
  \${CMAKE_CURRENT_SOURCE_DIR}/../base/src ABSOLUTE)
target_sources(app PRIVATE \${BASE_SRC}/$2)
EOF
}
d=$tmp/sibling
mksibling "$d" main.c
expect sibling-source 0 '^ok .*/x$' "$d"
echo 'target_sources(app PRIVATE "../base/src/main.c")' > "$d/tests/board/x/CMakeLists.txt"
expect sibling-source-literal 0 '^ok .*/x$' "$d"

# A variable may refer to itself, directly or through another, while unset
# (CMake reads that as empty). The check must end and still see the sources.
selfref() { # name cmake-line...
    local name=$1
    shift
    d=$tmp/$name
    mksibling "$d" main.c
    printf '%s\n' "$@" > "$d/tests/board/x/CMakeLists.txt"
    expect "$name" 0 '^ok .*/x$' "$d"
}
selfref sibling-append 'set(SRCS ${SRCS} ../base/src/main.c)' \
    'target_sources(app PRIVATE ${SRCS})'
selfref sibling-append-quoted 'set(SRCS "${SRCS};../base/src/main.c")' \
    'target_sources(app PRIVATE ${SRCS})'
selfref sibling-cycle 'set(A ${B})' 'set(B ${A} ../base/src/main.c)' \
    'target_sources(app PRIVATE ${B})'
selfref sibling-self-path 'get_filename_component(D ${D}/x ABSOLUTE)' \
    'target_sources(app PRIVATE ${D} ../base/src/main.c)'
# an unknown reference does not stop a later one from being expanded
selfref sibling-after-unknown 'set(S ../base/src/main.c)' \
    'target_sources(app PRIVATE "${NOPE};${S}")'

d=$tmp/sibling-gone
mksibling "$d" gone.c
expect sibling-source-gone 1 \
    'fail .*/x: missing src/ and source file not found: tests/board/base/src/gone\.c$' "$d"
# one that exists does not excuse one that does not
echo 'target_sources(app PRIVATE ../base/src/main.c ../base/src/gone.c)' \
    > "$d/tests/board/x/CMakeLists.txt"
expect sibling-source-one-gone 1 'fail .*/x: .*not found: tests/board/base/src/gone\.c$' "$d"

# no src/ and no source outside the app: an empty CMakeLists.txt, and one that
# only names a path inside the app
d=$tmp/no-sibling
mksibling "$d" main.c
: > "$d/tests/board/x/CMakeLists.txt"
expect no-src-no-sibling 1 'fail .*/x: missing src/ and CMakeLists.txt names no source file' "$d"
echo 'target_sources(app PRIVATE ../x/main.c)' > "$d/tests/board/x/CMakeLists.txt"
expect no-src-own-path 1 'fail .*/x: missing src/ and CMakeLists.txt names no source file' "$d"

# mixed: one good, one bad -> non-zero, both reported
d=$tmp/mixed
mkapp "$d/tests/board/good"
mkapp "$d/tests/zephyr/bad"
rm "$d/tests/zephyr/bad/prj.conf"
out=$(sh "$script" "$d")
rc=$?
if [ "$rc" -eq 1 ] && echo "$out" | grep -q '^ok .*good$' && echo "$out" | grep -q '^fail .*bad:'; then
    echo "pass mixed"
else
    echo "FAIL mixed: $out"
    fails=$((fails + 1))
fi

# version-like numbers are not IPv4
d=$tmp/ver
mkapp "$d/tests/board/v"
echo 'version 1.2.3' >> "$d/tests/board/v/prj.conf"
expect version-not-ip 0 '^ok ' "$d"

# the rpmsg_tty node is not a UART path
d=$tmp/rpmsg
mkapp "$d/tests/board/r"
echo 'open /dev/ttyRPMSG0 and /dev/ttyRPMSG1' >> "$d/tests/board/r/README.md"
expect rpmsg-allowed 0 '^ok ' "$d"

# A Zephyr BOARD_ROOT is not an application. tests/board/boards/ holds
# board.yml, board.cmake, a device tree and a README without a west build
# line, and no CMakeLists.txt, prj.conf or src/: it used to be reported as
# "fail .../boards: missing CMakeLists.txt; missing prj.conf; missing src/".
mkboardroot() { # dir
    mkdir -p "$1/tests/board/boards/toradex/verdin_imx95"
    b=$1/tests/board/boards/toradex/verdin_imx95
    echo 'board:' > "$b/board.yml"
    echo '# no west flash runner' > "$b/board.cmake"
    echo '&soc {};' > "$b/verdin_imx95_mimx9596_m7.dts"
    echo '# Out-of-tree Zephyr boards. Not an application.' \
        > "$1/tests/board/boards/README.md"
}
d=$tmp/boardroot
mkapp "$d/tests/board/imx95_m7"
mkboardroot "$d"
expect board-root-not-an-app 0 '^ok .*/boards$' "$d"

# A Zephyr SoC root is not an application either: tests/board/soc/ holds a
# CMakeLists.txt (Zephyr adds it for an extended SoC) and soc.yml below it,
# no prj.conf and no src/. Its files stay scanned.
d=$tmp/socroot
mkapp "$d/tests/board/imx95_m7"
mkdir -p "$d/tests/board/soc/ti/k3"
echo 'add_subdirectory_ifdef(CONFIG_X ti/k3/x)' > "$d/tests/board/soc/CMakeLists.txt"
echo 'socs:' > "$d/tests/board/soc/ti/k3/soc.yml"
expect soc-root-not-an-app 0 '^ok .*/soc$' "$d"
echo '/dev/ttyUSB0' >> "$d/tests/board/soc/ti/k3/soc.yml"
expect soc-root-secret 1 'fail .*/soc: contains /dev/tty' "$d"

# The layout checks do not apply to it, but the content checks still do: a
# UART path in a board file is reported, and so is an app next to it.
d=$tmp/boardroot-secret
mkapp "$d/tests/board/imx95_m7"
mkboardroot "$d"
echo 'console = <&lpuart3>;' >> \
    "$d/tests/board/boards/toradex/verdin_imx95/verdin_imx95_mimx9596_m7.dts"
echo '/dev/ttyUSB0' >> "$d/tests/board/boards/toradex/verdin_imx95/verdin_imx95_mimx9596_m7.dts"
expect board-root-secret 1 'fail .*/boards: contains /dev/tty' "$d"

# The false positive and a real failure in one tree: the board root passes,
# the app that lost prj.conf still fails.
d=$tmp/boardroot-plus-bad-app
mkapp "$d/tests/board/imx95_m7"
rm "$d/tests/board/imx95_m7/prj.conf"
mkboardroot "$d"
out=$(sh "$script" "$d")
rc=$?
if [ "$rc" -eq 1 ] && echo "$out" | grep -q '^ok .*/boards$' &&
    echo "$out" | grep -q 'fail .*/imx95_m7: missing prj.conf$'; then
    echo "pass board-root-plus-bad-app"
else
    echo "FAIL board-root-plus-bad-app (rc=$rc): $out"
    fails=$((fails + 1))
fi

# Only a directory with none of CMakeLists.txt, prj.conf and src/ loses the
# layout checks: an app missing just one of them is still reported.
for keep in CMakeLists.txt prj.conf src; do
    d=$tmp/only-$keep
    mkapp "$d/tests/board/x"
    case $keep in
    src) rm -r "$d/tests/board/x/src" ;;
    *) rm "$d/tests/board/x/$keep" ;;
    esac
    expect "keeps-$keep" 1 "fail .*/x: missing" "$d"
done

# Shared source: an app without src/ may name a sibling's src/ under
# tests/board.
mkshared() { # root cmake-line
    mkapp "$1/tests/board/base"
    mkapp "$1/tests/board/x"
    rm -r "$1/tests/board/x/src"
    printf '%s\n' "$2" > "$1/tests/board/x/CMakeLists.txt"
}
# shellcheck disable=SC2016 # CMake variables, not shell ones
{
    d=$tmp/shared
    mkshared "$d" 'get_filename_component(S
  ${CMAKE_CURRENT_SOURCE_DIR}/../base/src ABSOLUTE)'
    expect shared-source 0 '^ok .*/x$' "$d"
    d=$tmp/shared-file
    mkshared "$d" 'set(S ../base/src)'
    expect shared-source-dir 0 '^ok .*/x$' "$d"
    rm "$d/tests/board/base/src/main.c"
    expect shared-source-empty 1 'fail .*/x: missing src/ and \.\./base/src ' "$d"

    d=$tmp/shared-gone
    mkshared "$d" 'set(S ../gone/src)'
    expect shared-source-missing-dir 1 'fail .*/x: missing src/ and \.\./gone/src is missing' "$d"
    # one that exists does not excuse one that does not
    echo 'set(S ../base/src ../gone/src)' \
        > "$d/tests/board/x/CMakeLists.txt"
    expect shared-source-one-missing 1 'fail .*/x: missing src/ and \.\./gone/src ' "$d"

    # no src/ and nothing shared: empty, a comment, the app itself, a
    # directory that is not a sibling's
    d=$tmp/shared-none
    mkshared "$d" ''
    none='fail .*/x: missing src/ and CMakeLists.txt names no source file outside the app$'
    expect shared-source-none 1 "$none" "$d"
    for line in '# builds ../base/src/main.c' \
        'target_sources(app PRIVATE ../x/src/main.c)' \
        'target_sources(app PRIVATE ${OTHER}/../base/src/main.c)' \
        'set(S ../base/other)'; do
        echo "$line" > "$d/tests/board/x/CMakeLists.txt"
        expect "shared-source-not: $line" 1 "$none" "$d"
    done

    # the directory case is for tests/board only
    d=$tmp/shared-zephyr
    mkshared "$d" 'set(S ../base/src)'
    mv "$d/tests/board" "$d/tests/zephyr"
    expect shared-source-zephyr 1 "$none" "$d"
}

if command -v shellcheck > /dev/null 2>&1; then
    shellcheck "$script" "$0" || fails=$((fails + 1))
fi
if [ "$fails" -eq 0 ]; then
    echo "all passed"
    exit 0
fi
exit 1
