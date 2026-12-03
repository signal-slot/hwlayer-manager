#!/usr/bin/env bash
# Tests the ELF-header fallback of scripts/cross-aarch64.sh (no file(1) needed).
# Builds no binaries: the aarch64 ELF header is synthesised from printf bytes.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/../../cross-aarch64.sh
t=$(mktemp -d "${TMPDIR:-.}/xfb.XXXXXX"); trap 'rm -rf "$t"' EXIT
eval "$(sed -n '/^# BEGIN elf_check/,/^# END elf_check/p' "$script")"
mk() { # name machine-lo type-lo class data
    printf "\\177ELF\\$4\\$5\\001\\000\\000\\000\\000\\000\\000\\000\\000\\000\\$3\\000\\$2\\000" >"$t/$1"
}
fail=0
expect() { # want(0/1) name
    if elf_check "$t/$2" >"$t/out"; then got=0; else got=1; fi
    if [ "$got" = "$1" ]; then echo "ok   $2: $(cat "$t/out")"; else echo "FAIL $2: $(cat "$t/out")"; fail=1; fi
}
mk exec 267 002 002 001; expect 0 exec
mk dyn 267 003 002 001; expect 0 dyn
mk x86 076 002 002 001; expect 1 x86
mk be 267 002 002 002; expect 1 be
mk c32 267 002 001 001; expect 1 c32
mk rel 267 001 002 001; expect 1 rel
echo "just text, not a binary" >"$t/text"; expect 1 text
: >"$t/empty"; expect 1 empty
[ -r /bin/sh ] && { cp /bin/sh "$t/sh"; expect 1 sh; }
exit $fail
