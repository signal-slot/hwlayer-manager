#!/bin/sh
# Check that NOTICE names every component listed in docs/third-party-licences.md.
# Usage: sh scripts/check-notice-coverage.sh [licences-doc] [notice-file]
# Exit: 0 all covered, 1 findings, 2 missing input file.
# See check-notice-coverage-README.md for the extraction rule.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
doc=${1:-$here/../docs/third-party-licences.md}
notice=${2:-$here/../NOTICE}
for f in "$doc" "$notice"; do
    [ -f "$f" ] || { echo "check-notice-coverage: no such file: $f" >&2; exit 2; }
done
tmp=$(mktemp "${TMPDIR:-.}/ncc.XXXXXX") || exit 2
trap 'rm -f "$tmp"' EXIT HUP INT TERM
awk '
function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
function emit(n) { n = trim(n); if (n != "" && !(n in seen)) { seen[n] = 1; print n } }
/^## / { sec = 0; if ($0 ~ /^## (2|3)\./) sec = 1; tcol = ""; next }
/^### / && sec {
    h = $0; sub(/^### +[0-9.]+ +/, "", h); sub(/ +\(.*$/, "", h)
    n = split(h, parts, / and /)
    for (i = 1; i <= n; i++) emit(parts[i])
    tcol = ""; next
}
/^\|/ && sec {
    line = $0; sub(/^\| */, "", line)
    cell = line; sub(/ *\|.*$/, "", cell)
    if (cell ~ /^[-: ]+$/) next
    if (tcol == "") { tcol = cell; next }
    if (tcol != "Crate" && tcol != "Component") next
    gsub(/`/, "", cell); sub(/ +\(.*$/, "", cell)
    emit(cell); next
}
/^[^|]/ { tcol = "" }
' "$doc" > "$tmp"
status=0
while IFS= read -r name; do
    if ! grep -qiF -- "$name" "$notice"; then
        echo "missing in NOTICE: $name"
        status=1
    fi
done < "$tmp"
exit $status
