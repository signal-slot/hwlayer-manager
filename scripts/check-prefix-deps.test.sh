#!/bin/sh
# Test for check-prefix-deps.sh. Real fixture ELFs if a compiler exists, else a stubbed READELF.
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-.}/cpdt.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT HUP INT TERM
fail=0
expect() { # name, wanted-last-line-prefix, grep-pattern-or-empty
    out=$(sh "$here/check-prefix-deps.sh" "$PFX" "$LIST" 2>&1); rc=$?
    last=$(printf '%s\n' "$out" | tail -n 1)
    case $last in "$2"*) ;; *) echo "FAIL $1: last line '$last'"; fail=1; return;; esac
    if [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q "$3"; then echo "FAIL $1: no '$3'"; fail=1; return; fi
    case $2 in PREFIX-DEPS-OK) [ $rc -eq 0 ] || { echo "FAIL $1: rc $rc"; fail=1; return; };; *) [ $rc -ne 0 ] || { echo "FAIL $1: rc 0"; fail=1; return; };; esac
    echo "ok $1"
}
PFX=$T/prefix; mkdir -p "$PFX/bin" "$PFX/lib"
CC=${CC:-}
[ -n "$CC" ] || for c in aarch64-linux-gnu-gcc gcc cc; do command -v "$c" >/dev/null 2>&1 && { CC=$c; break; }; done
if [ -n "$CC" ] && command -v readelf >/dev/null 2>&1; then
    echo "mode: real ELF fixtures ($CC, readelf)"
    printf 'int helper(void){return 1;}\n' > "$T/h.c"
    printf 'int helper(void);\nint main(void){return helper();}\n' > "$T/m.c"
    "$CC" -shared -fPIC -Wl,-soname,libhelper.so.1 -o "$PFX/lib/libhelper.so.1" "$T/h.c" || exit 1
    "$CC" -o "$PFX/bin/app" "$T/m.c" -L"$PFX/lib" -l:libhelper.so.1 || exit 1
    glibcmax=$(readelf -V "$PFX/bin/app" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -t. -k1,1n -k2,2n -k3,3n | tail -n 1)
    printf 'libc.so.6\n' > "$T/ok.txt"
    LIST=$T/ok.txt; expect ok PREFIX-DEPS-OK ""
    printf 'libother.so.9\n' > "$T/nolibc.txt"
    LIST=$T/nolibc.txt; expect missing-soname "PREFIX-DEPS-MISSING 1" 'MISSING-SONAME libc.so.6'
    if [ -n "$glibcmax" ]; then
        printf 'libc.so.6 GLIBC_1.0\n' > "$T/old.txt"
        LIST=$T/old.txt; expect too-new-glibc "PREFIX-DEPS-MISSING" 'TOO-NEW-GLIBC'
        printf 'libc.so.6 GLIBC_%s\n' "$glibcmax" > "$T/exact.txt"
        LIST=$T/exact.txt; expect glibc-exact PREFIX-DEPS-OK ""
    fi
else
    echo "mode: stubbed READELF (no compiler)"
    printf '\177ELFxxxx' > "$PFX/bin/app"
    cat > "$T/readelf" <<'STUB'
#!/bin/sh
case $1 in
-d) echo " 0x0000000000000001 (NEEDED)             Shared library: [libc.so.6]"
    case ${STUB_EXTRA:-} in missing) echo " 0x0000000000000001 (NEEDED)             Shared library: [libnope.so.3]";; esac;;
-V) echo "  0x0010:   Name: GLIBC_${STUB_GLIBC:-2.17}  Flags: none  Version: 5";;
esac
STUB
    chmod +x "$T/readelf"; READELF=$T/readelf; export READELF
    printf 'libc.so.6 GLIBC_2.40\n' > "$T/ok.txt"; LIST=$T/ok.txt
    expect ok PREFIX-DEPS-OK ""
    STUB_EXTRA=missing; export STUB_EXTRA
    expect missing-soname "PREFIX-DEPS-MISSING 1" 'MISSING-SONAME libnope.so.3'
    unset STUB_EXTRA; STUB_GLIBC=2.41; export STUB_GLIBC
    expect too-new-glibc "PREFIX-DEPS-MISSING 1" 'TOO-NEW-GLIBC GLIBC_2.41'
fi
[ $fail -eq 0 ] && echo "ALL OK"
exit $fail
