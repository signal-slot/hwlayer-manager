#!/bin/sh
# Every workspace crate root (lib, bin, proc-macro targets) must carry
# #![forbid(unsafe_code)], except the crates listed below.
# Usage: check-forbid-unsafe-min.sh [workspace dir]   (default: current dir)
# Exit: 0 all fine, 1 a root is MISSING, 2 cargo metadata failed.

# Exempt crates, one "name|reason" per line. The reason is the one stated
# in a comment in the crate itself.
EXEMPT_LIST='composition-ffi|C ABI crate: exports extern "C" functions and takes raw pointers from C
composition-fd|adopts the descriptor the kernel installs for OUT_FENCE_PTR (one from_raw_fd call)
am62p-display|AM62P display drivers (zephyr-drivers/am62p_display): device register access, called from C'

dir=${1:-.}
cd "$dir" || exit 2
meta=$(cargo metadata --no-deps --format-version 1) || {
    echo "cargo metadata failed" >&2
    exit 2
}
root=$(pwd -P)

# One line per crate root: "<crate> <path relative to the workspace>".
roots=$(printf '%s' "$meta" | python3 -c '
import json, os, sys
m = json.load(sys.stdin)
root = sys.argv[1]
seen = set()
for p in m["packages"]:
    for t in p["targets"]:
        if set(t["kind"]) & {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro", "bin"}:
            key = (p["name"], os.path.relpath(t["src_path"], root))
            if key not in seen:
                seen.add(key)
                print(*key)
' "$root") || exit 2

status=0
while read -r crate path; do
    [ -n "$crate" ] || continue
    reason=$(printf '%s\n' "$EXEMPT_LIST" | sed -n "s/^$crate|//p")
    if [ -n "$reason" ]; then
        echo "EXEMPT $crate $reason"
    elif grep -q '^#!\[forbid(unsafe_code)\]' "$path"; then
        echo "OK $crate $path"
    else
        echo "MISSING $crate $path"
        status=1
    fi
done <<EOT
$roots
EOT
exit $status
