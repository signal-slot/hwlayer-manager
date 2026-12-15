#!/bin/bash
# Tests for build-zephyr-apps.sh with fake apps and a fake west; no Zephyr needed.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/build-zephyr-apps.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/zbuild.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fails=0

check() { # name rc (0 = pass)
    if [ "$2" -eq 0 ]; then echo "pass $1"; else echo "FAIL $1"; fails=$((fails + 1)); fi
}

mkapp() { # dir readme-line
    mkdir -p "$1"
    : > "$1/CMakeLists.txt"
    : > "$1/prj.conf"
    printf '%s\n' "$2" > "$1/README.md"
}

root=$tmp/repo
mkapp "$root/tests/board/a" 'west build -p -b board_a/m7 tests/board/a'
mkapp "$root/tests/zephyr/b" 'west build -b board_b .'
mkdir -p "$root/tests/board/notapp"
echo 'west build -b nope' > "$root/tests/board/notapp/README.md"

# fake west: records its working directory and arguments; FAIL_ON makes a
# build whose arguments contain that word fail
mkdir -p "$tmp/bin"
cat > "$tmp/bin/west" <<'EOS'
#!/bin/sh
echo "$PWD $*" >> "$FAKE_LOG"
case "$*" in
*board_a*) [ "${FAIL_A:-0}" = 1 ] && exit 1 ;;
esac
exit 0
EOS
chmod +x "$tmp/bin/west"
# stub Zephyr checkouts: a git repo whose HEAD is tagged with the pin read from
# prepare-zephyr.sh (like the script does), and one a commit past it
pin=$(sed -n 's/^ZEPHYR_TAG=\([^ #]*\).*/\1/p' "$here/prepare-zephyr.sh" | sed -n 1p)
mkzephyr() { # workspace [extra-commit]
    mkdir -p "$1/zephyr"
    git -C "$1/zephyr" init -q
    git -C "$1/zephyr" -c user.name=t -c user.email=t@example.invalid \
        commit -q --allow-empty -m base
    git -C "$1/zephyr" tag "$pin"
    if [ -n "${2:-}" ]; then
        git -C "$1/zephyr" -c user.name=t -c user.email=t@example.invalid \
            commit -q --allow-empty -m extra
    fi
}
ws=$tmp/ws
mkzephyr "$ws"
wsdrift=$tmp/wsdrift
mkzephyr "$wsdrift" extra
export FAKE_LOG=$tmp/log

# dry run: prints both commands, board parsed, runs nothing, needs no env
out=$(env -u ZEPHYR_WORKSPACE -u ZEPHYR_SDK_INSTALL_DIR PATH="$tmp/bin:$PATH" \
    sh "$script" --dry-run --build-root /bb "$root")
check dry-rc $?
echo "$out" | grep -qx "west build -p always -b board_a/m7 -d /bb/board_a $root/tests/board/a"
check dry-board-a $?
echo "$out" | grep -qx "west build -p always -b board_b -d /bb/zephyr_b $root/tests/zephyr/b"
check dry-board-b $?
! echo "$out" | grep -q notapp
check dry-skips-nonapp $?
[ ! -e "$FAKE_LOG" ]
check dry-runs-nothing $?

# missing environment -> 2
out=$(env -u ZEPHYR_WORKSPACE ZEPHYR_SDK_INSTALL_DIR=$ws PATH="$tmp/bin:$PATH" sh "$script" "$root" 2>&1)
rc=$?
[ "$rc" -eq 2 ] && echo "$out" | grep -q 'ZEPHYR_WORKSPACE is not set'
check missing-workspace $?
out=$(env -u ZEPHYR_SDK_INSTALL_DIR ZEPHYR_WORKSPACE=$ws PATH="$tmp/bin:$PATH" sh "$script" "$root" 2>&1)
rc=$?
[ "$rc" -eq 2 ] && echo "$out" | grep -q 'ZEPHYR_SDK_INSTALL_DIR is not set'
check missing-sdk $?
# no west: an empty bin directory with only the tools the script needs
mkdir -p "$tmp/nowest"
for t in sh sed tr dirname printf; do
    p=$(command -v "$t") && ln -sf "$p" "$tmp/nowest/$t"
done
out=$(ZEPHYR_WORKSPACE=$ws ZEPHYR_SDK_INSTALL_DIR=$ws PATH="$tmp/nowest" "$tmp/nowest/sh" "$script" "$root" 2>&1)
rc=$?
[ "$rc" -eq 2 ] && echo "$out" | grep -q 'west not found'
check missing-west $?

run() { # extra args...
    rm -f "$FAKE_LOG"
    ZEPHYR_WORKSPACE=$ws ZEPHYR_SDK_INSTALL_DIR=$ws PATH="$tmp/bin:$PATH" \
        sh "$script" --build-root "$tmp/out" "$@" "$root" 2>&1
}

# all build: two west calls, each run inside the workspace
out=$(run)
rc=$?
[ "$rc" -eq 0 ] && [ "$(wc -l < "$FAKE_LOG")" -eq 2 ] &&
    [ "$(grep -c "^$ws build -p always -b " "$FAKE_LOG")" -eq 2 ]
check build-all $?

# pin guard: match prints the describe line; drift fails with 3 naming both
# values; --allow-drift and ZEPHYR_ALLOW_DRIFT=1 warn and build; a missing
# workspace or a workspace without a zephyr checkout is exit 2
[ -n "$pin" ]
check pin-read $?
out=$(run)
echo "$out" | grep -qx "zephyr: $pin"
check pin-match-summary $?
drift=$(git -C "$wsdrift/zephyr" describe --tags)
rm -f "$FAKE_LOG"
out=$(ZEPHYR_WORKSPACE=$wsdrift ZEPHYR_SDK_INSTALL_DIR=$ws PATH="$tmp/bin:$PATH" \
    sh "$script" --build-root "$tmp/out" "$root" 2>&1)
rc=$?
[ "$rc" -eq 3 ] && [ ! -e "$FAKE_LOG" ] && echo "$out" | grep -q "$drift" &&
    echo "$out" | grep -q "pinned tag is '$pin'" && echo "$out" | grep -q 'prepare-zephyr.sh'
check drift-fails $?
out=$(ZEPHYR_WORKSPACE=$wsdrift ZEPHYR_SDK_INSTALL_DIR=$ws PATH="$tmp/bin:$PATH" \
    sh "$script" --allow-drift --build-root "$tmp/out" "$root" 2>&1)
rc=$?
[ "$rc" -eq 0 ] && [ "$(wc -l < "$FAKE_LOG")" -eq 2 ] && echo "$out" | grep -q "^warning: .*$drift" &&
    echo "$out" | grep -qx "zephyr: $drift"
check drift-allowed-flag $?
out=$(ZEPHYR_ALLOW_DRIFT=1 ZEPHYR_WORKSPACE=$wsdrift ZEPHYR_SDK_INSTALL_DIR=$ws PATH="$tmp/bin:$PATH" \
    sh "$script" --build-root "$tmp/out" "$root" 2>&1)
rc=$?
[ "$rc" -eq 0 ] && echo "$out" | grep -q '^warning: '
check drift-allowed-env $?
out=$(ZEPHYR_WORKSPACE=$tmp/nonexistent ZEPHYR_SDK_INSTALL_DIR=$ws PATH="$tmp/bin:$PATH" \
    sh "$script" "$root" 2>&1)
rc=$?
[ "$rc" -eq 2 ] && echo "$out" | grep -q 'not a directory'
check missing-workspace-dir $?
mkdir -p "$tmp/wsnogit"
out=$(ZEPHYR_WORKSPACE=$tmp/wsnogit ZEPHYR_SDK_INSTALL_DIR=$ws PATH="$tmp/bin:$PATH" \
    sh "$script" "$root" 2>&1)
rc=$?
[ "$rc" -eq 2 ] && echo "$out" | grep -q 'git describe'
check workspace-without-zephyr $?

# failure stops without --keep-going, continues with it
out=$(FAIL_A=1 run)
rc=$?
[ "$rc" -eq 1 ] && [ "$(wc -l < "$FAKE_LOG")" -eq 1 ]
check fail-stops $?
out=$(FAIL_A=1 run --keep-going)
rc=$?
[ "$rc" -eq 1 ] && [ "$(wc -l < "$FAKE_LOG")" -eq 2 ] && echo "$out" | grep -q 'built 1, failed 1'
check keep-going $?

# an app without a board line fails
mkapp "$root/tests/board/c" 'no build line here'
out=$(run --keep-going)
rc=$?
[ "$rc" -eq 1 ] && echo "$out" | grep -q 'fail board_c: no '
check no-board-line $?

rm -rf "$root/tests/board/c"
# the i.MX95 M7 DPU probe app is in the default list, on the same board as imx95_m7
mkapp "$root/tests/board/imx95_m7_dpu_probe" 'west build -b imx95_evk/mimx9596/m7 .'
out=$(sh "$script" --dry-run --build-root /bb "$root")
echo "$out" | grep -qx "west build -p always -b imx95_evk/mimx9596/m7 -d /bb/board_imx95_m7_dpu_probe $root/tests/board/imx95_m7_dpu_probe"
check dpu-probe-default $?

# --verdin-imx95: off by default; opt-in adds ten builds with BOARD_ROOT
mkapp "$root/tests/board/imx95_m7" 'west build -b imx95_evk/mimx9596/m7 .'
out=$(sh "$script" --dry-run --build-root /bb "$root")
! echo "$out" | grep -q -e verdin -e BOARD_ROOT
check verdin-off-by-default $?
vnames="imx95_m7 imx95_m7_scanout imx95_m7_dpu_probe imx95_m7_engine imx95_m7_latch imx95_m7_overlay imx95_m7_scene imx95_m7_rpmsg_echo imx95_m7_scmi_probe"
for n in $vnames; do
    # no prj.conf: not part of the default list, only of the Verdin one
    if [ ! -d "$root/tests/board/$n" ]; then
        mkdir -p "$root/tests/board/$n"
        : > "$root/tests/board/$n/CMakeLists.txt"
    fi
done
mkdir -p "$root/zephyr-drivers/imx95_ldb/samples/probe"
: > "$root/zephyr-drivers/imx95_ldb/samples/probe/CMakeLists.txt"
expect=
for n in $vnames; do
    expect="$expect
west build -p always -b verdin_imx95/mimx9596/m7 -d /bb/board_${n}_verdin $root/tests/board/$n -- -DBOARD_ROOT=$root/tests/board"
done
expect="$expect
west build -p always -b verdin_imx95/mimx9596/m7 -d /bb/imx95_ldb_probe_verdin $root/zephyr-drivers/imx95_ldb/samples/probe -- -DBOARD_ROOT=$root/tests/board -DZEPHYR_EXTRA_MODULES=$root/zephyr-drivers/imx95_ldb"
out=$(sh "$script" --dry-run --build-root /bb --verdin-imx95 "$root")
[ "$(echo "$out" | grep -- '-b verdin_imx95/mimx9596/m7')" = "$(echo "$expect" | sed 1d)" ]
check verdin-dry-run-ten-in-order $?
[ "$(echo "$out" | grep -c -- 'ZEPHYR_EXTRA_MODULES')" -eq 1 ]
check verdin-extra-module-only-ldb $?
out=$(run --verdin-imx95)
rc=$?
[ "$rc" -eq 0 ] && [ "$(grep -c "^$ws build -p always -b verdin_imx95/mimx9596/m7 .* -- -DBOARD_ROOT=$root/tests/board" "$FAKE_LOG")" -eq 10 ] &&
    grep -q "^$ws build .* -- -DBOARD_ROOT=$root/tests/board -DZEPHYR_EXTRA_MODULES=$root/zephyr-drivers/imx95_ldb\$" "$FAKE_LOG" &&
    echo "$out" | grep -q 'built 14, failed 0'
check verdin-build $?
# a failure of a default app skips the Verdin list; --keep-going still builds all ten
out=$(FAIL_A=1 run --verdin-imx95)
rc=$?
[ "$rc" -eq 1 ] && ! grep -q verdin "$FAKE_LOG"
check verdin-skipped-after-failure $?
out=$(FAIL_A=1 run --verdin-imx95 --keep-going)
rc=$?
[ "$rc" -eq 1 ] && echo "$out" | grep -q 'built 13, failed 1'
check verdin-keep-going $?
# cargo missing: the two Rust apps fail with a clear line, the others build
mkdir -p "$tmp/nocargo"
for t in sh sed tr dirname printf git; do
    p=$(command -v "$t") && ln -sf "$p" "$tmp/nocargo/$t"
done
ln -sf "$tmp/bin/west" "$tmp/nocargo/west"
out=$(env HOME=/nonexistent PATH="$tmp/nocargo" ZEPHYR_WORKSPACE=$ws ZEPHYR_SDK_INSTALL_DIR=$ws \
    "$tmp/nocargo/sh" "$script" --build-root "$tmp/out" --verdin-imx95 --keep-going "$root" 2>&1)
echo "$out" | grep -q 'fail board_imx95_m7_engine_verdin: cargo not found' &&
    echo "$out" | grep -q 'fail board_imx95_m7_scene_verdin: cargo not found' &&
    echo "$out" | grep -q 'built 12, failed 2'
check verdin-cargo-missing $?

# default build root is never /tmp
out=$(TMPDIR=/tmp sh "$script" --dry-run "$root" 2>&1)
! echo "$out" | grep -q -- '-d /tmp/'
check default-root-not-tmp $?

if command -v shellcheck > /dev/null 2>&1; then
    shellcheck "$script" "$0" || fails=$((fails + 1))
fi
if [ "$fails" -eq 0 ]; then
    echo "all passed"
    exit 0
fi
exit 1
