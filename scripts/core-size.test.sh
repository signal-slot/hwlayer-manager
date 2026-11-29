#!/bin/sh
# Self-test for core-size.sh: runs it on stub artifacts with a stub size tool
# and checks the key=value output format, a missing tool and a missing
# artifact.
# Run: scripts/core-size.test.sh
here=$(cd "$(dirname "$0")" && pwd)
script=$here/core-size.sh
root=$(mktemp -d "${TMPDIR:-.}/core-size-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0

: >"$root/libcomposition_core.rlib"
: >"$root/libcomposition_engine.a"
cat >"$root/fakesize" <<'EOS'
#!/bin/sh
cat <<'EOT'
a.o   (ex x):
section        size   addr
.text             0      0
.text.f1        100      0
.text.f2         50      0
.rodata.s1       16      0
.data.d           4      0
.bss.b            8      0
.ARM.exidx.text.f1  8   0
.comment         45      0
Total           231

b.o   (ex x):
section        size   addr
.text.g          10      0
.rodata           2      0
EOT
EOS
chmod +x "$root/fakesize"

out=$(CORE_SIZE_NO_BUILD=1 CORE_SIZE_RELEASE_DIR=$root CORE_SIZE_TOOL=$root/fakesize sh "$script") ||
    { echo "FAIL: stub run exited non-zero"; fail=1; }
want="core.text=160
core.rodata=18
core.data=4
core.bss=8
staticlib.text=160
staticlib.rodata=18
staticlib.data=4
staticlib.bss=8"
if [ "$out" != "$want" ]; then
    echo "FAIL: stub output differs"
    echo "$out"
    fail=1
fi

# Default output is the same with an explicit default target, and the option
# is parsed in both spellings and for armv7r.
for a in "--target thumbv7em-none-eabihf" "--target=thumbv7em-none-eabihf" "--target armv7r-none-eabihf" "--target=armv7r-none-eabihf"; do
    # shellcheck disable=SC2086
    o=$(CORE_SIZE_NO_BUILD=1 CORE_SIZE_RELEASE_DIR=$root CORE_SIZE_TOOL=$root/fakesize sh "$script" $a 2>&1)
    [ "$o" = "$want" ] || { echo "FAIL: output differs with $a"; fail=1; }
done
for a in "--target" "--target x86_64-unknown-linux-gnu" "--bogus"; do
    # shellcheck disable=SC2086
    CORE_SIZE_NO_BUILD=1 CORE_SIZE_RELEASE_DIR=$root CORE_SIZE_TOOL=$root/fakesize sh "$script" $a >/dev/null 2>&1
    [ $? = 2 ] || { echo "FAIL: '$a' not exit 2"; fail=1; }
done

# Not-installed target: exit 2 without building (fake rustc with an empty sysroot).
mkdir -p "$root/bin" "$root/sysroot/lib/rustlib"
printf '#!/bin/sh\necho %s\n' "$root/sysroot" >"$root/bin/rustc"
chmod +x "$root/bin/rustc"
PATH=$root/bin:$PATH CORE_SIZE_TOOL=$root/fakesize sh "$script" --target armv7r-none-eabihf >/dev/null 2>"$root/err"
[ $? = 2 ] && grep -q 'not installed' "$root/err" || { echo "FAIL: missing target not exit 2"; fail=1; }

# No usable tool: non-zero exit.
if CORE_SIZE_NO_BUILD=1 CORE_SIZE_RELEASE_DIR=$root CORE_SIZE_TOOL=$root/nonexistent sh "$script" >/dev/null 2>&1; then
    echo "FAIL: nonexistent tool accepted"
    fail=1
fi

# Missing artifact: exit 2.
rm "$root/libcomposition_engine.a"
CORE_SIZE_NO_BUILD=1 CORE_SIZE_RELEASE_DIR=$root CORE_SIZE_TOOL=$root/fakesize sh "$script" >/dev/null 2>&1
[ $? = 2 ] || { echo "FAIL: missing artifact not exit 2"; fail=1; }

[ $fail = 0 ] && echo "core-size.test.sh: ok"
exit $fail
