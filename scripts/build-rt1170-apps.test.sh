#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Test of build-rt1170-apps.sh with a fake west on PATH and a fake repository
# tree. Nothing is built; every size printed here is invented.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)

# Never /tmp: fall back to the ignored .selftest-tmp/ of the repository.
base=${TMPDIR:-}
case $base in
    '' | /tmp | /tmp/* | /var/tmp | /var/tmp/*) base=$root/.selftest-tmp ;;
esac
mkdir -p "$base"
work=$(mktemp -d "${base%/}/build-rt1170.XXXXXX")
work=$(cd "$work" && pwd -P)
trap 'rm -rf "$work"' EXIT HUP INT TERM

fail() {
    echo "FAIL: $*" >&2
    exit 1
}

# A repository with four apps (three of them with variants), one directory
# without CMakeLists.txt and one directory of another board. The space in its
# path shows that a variant's file arguments stay one word each.
repo="$work/re po"
mkdir -p "$repo/scripts" "$repo/tests/board/rt1170_alpha" \
    "$repo/tests/board/rt1170_vsync_probe" "$repo/tests/board/rt1170_notes" \
    "$repo/tests/board/other_app"
cp "$here/build-rt1170-apps.sh" "$repo/scripts/"
mkdir -p "$repo/tests/board/rt1170_blend_bench" "$repo/tests/board/rt1170_blend_check"
: >"$repo/tests/board/rt1170_blend_bench/CMakeLists.txt"
: >"$repo/tests/board/rt1170_blend_bench/ram.overlay"
: >"$repo/tests/board/rt1170_blend_bench/ram.conf"
: >"$repo/tests/board/rt1170_blend_check/CMakeLists.txt"
: >"$repo/tests/board/rt1170_blend_check/ram.overlay"
: >"$repo/tests/board/rt1170_blend_check/ram.conf"
: >"$repo/tests/board/rt1170_alpha/CMakeLists.txt"
: >"$repo/tests/board/rt1170_vsync_probe/CMakeLists.txt"
: >"$repo/tests/board/other_app/CMakeLists.txt"
script=$repo/scripts/build-rt1170-apps.sh

# Only these tools, so that a real west on this machine is never found.
tools=$work/tools
mkdir -p "$tools" "$work/fake" "$work/ws" "$work/tmpdir"
for t in sh dirname mkdir mktemp awk cat; do
    p=$(command -v "$t") || fail "$t not found"
    ln -s "$p" "$tools/$t"
done

# The fake west records its directory and arguments. FAKE_FAIL names the
# "<app>_<revision>[_<variant>]" build that fails, FAKE_NOFLASH the one
# without a report. An EXTRA_*_FILE argument must name an existing file.
cat >"$work/fake/west" <<'EOW'
#!/bin/sh
echo "$PWD: $*" >>"$FAKE_CALLS"
build=
while [ $# -gt 0 ]; do
    [ "$1" = -d ] && build=${2##*/}
    case $1 in
        -DEXTRA_*_FILE=*)
            [ -f "${1#*=}" ] || { echo "FAKE no such file: ${1#*=}" >&2; exit 1; }
            ;;
    esac
    shift
done
if [ "$build" = "${FAKE_FAIL:-}" ]; then
    echo "FAKE compile error" >&2
    exit 1
fi
[ "$build" = "${FAKE_NOFLASH:-}" ] && exit 0
echo "Memory region         Used Size  Region Size  %age Used"
case $build in
    *_A | *_A_*) echo "           FLASH:       61100 B        16 MB      0.36%" ;;
    *) echo "           FLASH:          64 KB        64 MB      0.10%" ;;
esac
echo "             RAM:        7222 KB        64 MB     11.02%"
EOW
chmod +x "$work/fake/west"

export FAKE_CALLS="$work/calls"
export ZEPHYR_WORKSPACE="$work/ws"
export TMPDIR="$work/tmpdir"

# run PATH ARGS...: sets rc, $work/stdout and $work/stderr.
run() {
    p=$1
    shift
    rc=0
    : >"$FAKE_CALLS"
    PATH=$p sh "$script" "$@" >"$work/stdout" 2>"$work/stderr" || rc=$?
}
with_west=$work/fake:$tools

expect_rc() {
    [ "$rc" -eq "$1" ] ||
        fail "$2: exit $rc, expected $1: $(cat "$work/stdout" "$work/stderr")"
}
expect_out() {
    printf '%s\n' "$1" >"$work/expected"
    [ "$(cat "$work/stdout")" = "$(cat "$work/expected")" ] ||
        fail "$2: stdout: $(cat "$work/stdout")"
}
no_calls() {
    [ ! -s "$FAKE_CALLS" ] || fail "$1: west was run"
}

# Success, into --out.
run "$with_west" --out "$work/out"
expect_rc 0 success
expect_out "ok rt1170_alpha A flash=61100
ok rt1170_alpha B flash=65536
ok rt1170_blend_bench A flash=61100
ok rt1170_blend_bench B flash=65536
ok rt1170_blend_bench 720x1280 A flash=61100
ok rt1170_blend_bench 720x1280 B flash=65536
ok rt1170_blend_bench ram A ram-image=61100
ok rt1170_blend_bench ram B ram-image=65536
ok rt1170_blend_check A flash=61100
ok rt1170_blend_check B flash=65536
ok rt1170_blend_check ram A ram-image=61100
ok rt1170_blend_check ram B ram-image=65536
ok rt1170_vsync_probe A flash=61100
ok rt1170_vsync_probe B flash=65536
ok rt1170_vsync_probe rk055hdmipi4m A flash=61100
ok rt1170_vsync_probe rk055hdmipi4m B flash=65536
ok rt1170_vsync_probe fb2 A flash=61100
ok rt1170_vsync_probe fb2 B flash=65536" success
# call BUILD-DIR REVISION APP [ARGS]: the expected line of one west call.
call() {
    echo "$work/ws: build -p always -b mimxrt1170_evk@$2/mimxrt1176/cm7 -d $work/out/$1 $repo/tests/board/$3${4:+ $4}"
}
bench=rt1170_blend_bench
check=rt1170_blend_check
# ram_args APP: the further arguments of its RAM image.
ram_args() {
    echo "-- -DEXTRA_DTC_OVERLAY_FILE=$repo/tests/board/$1/ram.overlay -DEXTRA_CONF_FILE=$repo/tests/board/$1/ram.conf"
}
{
    for rev in A B; do
        call "rt1170_alpha_$rev" $rev rt1170_alpha
    done
    for rev in A B; do
        call "${bench}_$rev" $rev $bench
    done
    for rev in A B; do
        call "${bench}_${rev}_720x1280" $rev $bench "-- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y"
    done
    for rev in A B; do
        call "${bench}_${rev}_ram" $rev $bench "$(ram_args $bench)"
    done
    for rev in A B; do
        call "${check}_$rev" $rev $check
    done
    for rev in A B; do
        call "${check}_${rev}_ram" $rev $check "$(ram_args $check)"
    done
    for rev in A B; do
        call "rt1170_vsync_probe_$rev" $rev rt1170_vsync_probe "--shield rk055hdmipi4ma0"
    done
    for rev in A B; do
        call "rt1170_vsync_probe_${rev}_rk055hdmipi4m" $rev rt1170_vsync_probe "--shield rk055hdmipi4m"
    done
    for rev in A B; do
        call "rt1170_vsync_probe_${rev}_fb2" $rev rt1170_vsync_probe \
            "--shield rk055hdmipi4ma0 -- -DCONFIG_MCUX_ELCDIF_FB_NUM=2"
    done
} >"$work/expected_calls"
[ "$(cat "$FAKE_CALLS")" = "$(cat "$work/expected_calls")" ] ||
    fail "success: west calls: $(cat "$FAKE_CALLS")"

# Without --out: a new directory under $TMPDIR.
run "$with_west" --app rt1170_alpha
expect_rc 0 default-out
grep -q " -d $work/tmpdir/rt1170-apps\.[^/]*/rt1170_alpha_A " "$FAKE_CALLS" ||
    fail "default-out: west calls: $(cat "$FAKE_CALLS")"
expect_out "ok rt1170_alpha A flash=61100
ok rt1170_alpha B flash=65536" default-out

# One failing build: the others still run, exit 1, the log is named.
FAKE_FAIL=rt1170_alpha_B
export FAKE_FAIL
run "$with_west" --out "$work/out-fail"
unset FAKE_FAIL
expect_rc 1 one-fail
expect_out "ok rt1170_alpha A flash=61100
fail rt1170_alpha B $work/out-fail/rt1170_alpha_B.log
ok rt1170_blend_bench A flash=61100
ok rt1170_blend_bench B flash=65536
ok rt1170_blend_bench 720x1280 A flash=61100
ok rt1170_blend_bench 720x1280 B flash=65536
ok rt1170_blend_bench ram A ram-image=61100
ok rt1170_blend_bench ram B ram-image=65536
ok rt1170_blend_check A flash=61100
ok rt1170_blend_check B flash=65536
ok rt1170_blend_check ram A ram-image=61100
ok rt1170_blend_check ram B ram-image=65536
ok rt1170_vsync_probe A flash=61100
ok rt1170_vsync_probe B flash=65536
ok rt1170_vsync_probe rk055hdmipi4m A flash=61100
ok rt1170_vsync_probe rk055hdmipi4m B flash=65536
ok rt1170_vsync_probe fb2 A flash=61100
ok rt1170_vsync_probe fb2 B flash=65536" one-fail
grep -q "FAKE compile error" "$work/out-fail/rt1170_alpha_B.log" ||
    fail "one-fail: the log lacks the compiler output"

# --app builds the app with its variants. A failing variant is named after its
# app; the other builds still run.
FAKE_FAIL=rt1170_blend_check_A_ram
export FAKE_FAIL
run "$with_west" --out "$work/out-var" --app rt1170_blend_check
unset FAKE_FAIL
expect_rc 1 variant-fail
expect_out "ok rt1170_blend_check A flash=61100
ok rt1170_blend_check B flash=65536
fail rt1170_blend_check ram A $work/out-var/rt1170_blend_check_A_ram.log
ok rt1170_blend_check ram B ram-image=65536" variant-fail
grep -q "FAKE compile error" "$work/out-var/rt1170_blend_check_A_ram.log" ||
    fail "variant-fail: the log lacks the compiler output"

# A build that exits 0 without a FLASH line is not reported as ok.
FAKE_NOFLASH=rt1170_alpha_A
export FAKE_NOFLASH
run "$with_west" --out "$work/out-noflash" --app rt1170_alpha
unset FAKE_NOFLASH
expect_rc 1 no-flash
expect_out "fail rt1170_alpha A $work/out-noflash/rt1170_alpha_A.log
ok rt1170_alpha B flash=65536" no-flash

# --list prints the builds, runs nothing and needs no west.
run "$tools" --list
expect_rc 0 list
expect_out "rt1170_alpha A mimxrt1170_evk@A/mimxrt1176/cm7
rt1170_alpha B mimxrt1170_evk@B/mimxrt1176/cm7
rt1170_blend_bench A mimxrt1170_evk@A/mimxrt1176/cm7
rt1170_blend_bench B mimxrt1170_evk@B/mimxrt1176/cm7
rt1170_blend_bench 720x1280 A mimxrt1170_evk@A/mimxrt1176/cm7 -- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y
rt1170_blend_bench 720x1280 B mimxrt1170_evk@B/mimxrt1176/cm7 -- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y
rt1170_blend_bench ram A mimxrt1170_evk@A/mimxrt1176/cm7 $(ram_args $bench)
rt1170_blend_bench ram B mimxrt1170_evk@B/mimxrt1176/cm7 $(ram_args $bench)
rt1170_blend_check A mimxrt1170_evk@A/mimxrt1176/cm7
rt1170_blend_check B mimxrt1170_evk@B/mimxrt1176/cm7
rt1170_blend_check ram A mimxrt1170_evk@A/mimxrt1176/cm7 $(ram_args $check)
rt1170_blend_check ram B mimxrt1170_evk@B/mimxrt1176/cm7 $(ram_args $check)
rt1170_vsync_probe A mimxrt1170_evk@A/mimxrt1176/cm7 --shield rk055hdmipi4ma0
rt1170_vsync_probe B mimxrt1170_evk@B/mimxrt1176/cm7 --shield rk055hdmipi4ma0
rt1170_vsync_probe rk055hdmipi4m A mimxrt1170_evk@A/mimxrt1176/cm7 --shield rk055hdmipi4m
rt1170_vsync_probe rk055hdmipi4m B mimxrt1170_evk@B/mimxrt1176/cm7 --shield rk055hdmipi4m
rt1170_vsync_probe fb2 A mimxrt1170_evk@A/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -- -DCONFIG_MCUX_ELCDIF_FB_NUM=2
rt1170_vsync_probe fb2 B mimxrt1170_evk@B/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -- -DCONFIG_MCUX_ELCDIF_FB_NUM=2" list

# --app with an unknown name, with and without --list.
run "$with_west" --app rt1170_missing --out "$work/out-unknown"
expect_rc 2 unknown-app
grep -q "unknown app: rt1170_missing" "$work/stderr" || fail "unknown-app: message"
no_calls unknown-app
run "$with_west" --list --app rt1170_notes
expect_rc 2 unknown-app-list

# Missing west.
run "$tools" --out "$work/out-nowest"
expect_rc 2 missing-west
grep -q "west not found" "$work/stderr" || fail "missing-west: message"

# Usage errors, and /tmp is refused.
run "$with_west" --bogus
expect_rc 2 bad-option
run "$with_west" --app
expect_rc 2 app-without-name
run "$with_west" --out /tmp/rt1170-apps-selftest
expect_rc 2 out-in-tmp
no_calls out-in-tmp
TMPDIR=/tmp
run "$with_west"
TMPDIR=$work/tmpdir
expect_rc 2 tmpdir-is-tmp
no_calls tmpdir-is-tmp
ZEPHYR_WORKSPACE=
run "$with_west" --out "$work/out-nows"
ZEPHYR_WORKSPACE=$work/ws
expect_rc 2 no-workspace

echo "build-rt1170-apps.test.sh: ok"
