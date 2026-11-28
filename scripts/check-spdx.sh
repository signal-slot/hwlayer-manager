#!/bin/sh
# Report git-tracked *.rs, *.c, *.h, *.sh files without an SPDX header.
# Report-only: exit 0 unless --strict is given. See check-spdx-README.md.
usage() {
    echo "usage: check-spdx.sh [--strict] [path...]" >&2
}
strict=0
case "${1:-}" in
    --strict) strict=1; shift ;;
    -*) usage; exit 2 ;;
esac
for a in "$@"; do
    case "$a" in -*) usage; exit 2 ;; esac
done

files=$(git ls-files -- '*.rs' '*.c' '*.h' '*.sh') || exit 2
total=0
missing=0
while IFS= read -r f; do
    [ -n "$f" ] || continue
    if [ $# -gt 0 ]; then
        keep=0
        for p in "$@"; do
            p=$(printf '%s' "$p" | sed 's|^\./||; s|/*$||')
            case "$f" in
                "$p"|"$p"/*) keep=1 ;;
            esac
        done
        [ "$keep" -eq 1 ] || continue
    fi
    total=$((total + 1))
    if ! head -n 10 -- "$f" | grep -q 'SPDX-License-Identifier:'; then
        echo "missing SPDX: $f"
        missing=$((missing + 1))
    fi
done <<EOT
$files
EOT
echo "check-spdx: $missing of $total files missing an SPDX header"
if [ "$strict" -eq 1 ] && [ "$missing" -gt 0 ]; then
    exit 1
fi
exit 0
