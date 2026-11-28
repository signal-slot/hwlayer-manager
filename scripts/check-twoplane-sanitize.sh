#!/bin/sh
# Builds the two-plane C backend's host programs with AddressSanitizer and
# UndefinedBehaviorSanitizer and runs them:
#   twoplane_test  backends/twoplane/tests/c/twoplane_test.c + ce_twoplane.c
#   board_scenes   tests/board/am62p_r5f/src/scenes.c + host/fake_panel.c
#                  + ce_twoplane.c
# The sources, include paths and libraries are those of
# backends/twoplane/tests/twoplane.rs. The Rust static library is not
# instrumented; only the C is.
#
# Output: "SANITIZE <name> PASS|FAIL" per program, then "SANITIZE PASS|FAIL".
# "SANITIZE SKIP: <reason>" with exit 0 when no compiler supports the
# sanitizers. Needs no device. Variables: CC (compiler to try first),
# SANITIZE_WORK (build directory; default $TMPDIR or target/ in the repo).
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
work=${SANITIZE_WORK:-${TMPDIR:-$root/target}/twoplane-sanitize}
case $work in
/tmp | /tmp/* | /var/tmp | /var/tmp/*)
    echo "SANITIZE FAIL: work directory $work is under /tmp" >&2
    exit 1
    ;;
esac
mkdir -p "$work" || exit 1

SAN="-fsanitize=address,undefined -fno-omit-frame-pointer -g"

# Pick a compiler that can compile and link a sanitized program.
probe_c=$work/probe.c
printf 'int main(void) { return 0; }\n' > "$probe_c"
cc=
for cand in "${CC:-}" clang gcc cc; do
    [ -n "$cand" ] || continue
    command -v "$cand" > /dev/null 2>&1 || continue
    # shellcheck disable=SC2086
    if "$cand" $SAN "$probe_c" -o "$work/probe" > /dev/null 2>&1; then
        cc=$cand
        break
    fi
done
if [ -z "$cc" ]; then
    echo "SANITIZE SKIP: no C compiler with -fsanitize=address,undefined support"
    exit 0
fi
echo "SANITIZE compiler: $cc"

if ! command -v cargo > /dev/null 2>&1; then
    echo "SANITIZE FAIL: cargo not found"
    exit 1
fi
target=$work/target
if ! (cd "$root" && cargo build --lib -p composition-ffi-staticlib \
    --target-dir "$target" > "$work/cargo.log" 2>&1); then
    cat "$work/cargo.log"
    echo "SANITIZE FAIL: cargo build of composition-ffi-staticlib"
    exit 1
fi
lib=$target/debug/libcomposition_engine.a
if [ ! -f "$lib" ]; then
    echo "SANITIZE FAIL: $lib not found"
    exit 1
fi

inc="-I $root/crates/composition-ffi/include -I $root/backends/twoplane"
board=$root/tests/board/am62p_r5f
overall=PASS

UBSAN_OPTIONS=halt_on_error=1:print_stacktrace=1
ASAN_OPTIONS=detect_leaks=1
export UBSAN_OPTIONS ASAN_OPTIONS

# run_one <name> <sources and flags...>
run_one() {
    name=$1
    shift
    exe=$work/$name
    # shellcheck disable=SC2086
    if ! "$cc" -std=c11 -Wall -Wextra -pedantic $SAN $inc "$@" "$lib" \
        -lpthread -ldl -lm -o "$exe" > "$work/$name.build.log" 2>&1; then
        cat "$work/$name.build.log"
        echo "SANITIZE $name FAIL (build)"
        overall=FAIL
        return
    fi
    if "$exe" > "$work/$name.out" 2>&1; then
        echo "SANITIZE $name PASS"
    else
        cat "$work/$name.out"
        echo "SANITIZE $name FAIL"
        overall=FAIL
    fi
}

run_one twoplane_test "$root/backends/twoplane/ce_twoplane.c" \
    "$root/backends/twoplane/tests/c/twoplane_test.c"
run_one board_scenes "$root/backends/twoplane/ce_twoplane.c" \
    "$board/src/scenes.c" "$board/host/fake_panel.c" -I "$board/src"

echo "SANITIZE $overall"
[ "$overall" = PASS ]
