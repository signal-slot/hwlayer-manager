#!/bin/sh
# Check that repository paths and cargo names mentioned in a Markdown file exist.
# Usage: sh scripts/check-demo-paths.sh [FILE]      (default docs/wp5-demo.md)
# Env:   DEMO_ROOT  repository root to check against (default: parent of scripts/)
# Prints "missing <kind>: <name> (<file>)" per missing reference; exit 1 if any, 2 on usage error.
# See scripts/check-demo-paths-README.md.

here=$(cd "$(dirname "$0")" && pwd)
root=${DEMO_ROOT:-$(dirname "$here")}
file=${1:-docs/wp5-demo.md}
[ -f "$file" ] || [ ! -f "$root/$file" ] || file=$root/$file
[ -f "$file" ] || { echo "check-demo-paths: no such file: $file" >&2; exit 2; }
[ -f "$root/Cargo.toml" ] || { echo "check-demo-paths: no Cargo.toml in $root" >&2; exit 2; }

# Workspace package names: the name of every member listed in Cargo.toml.
members=$(sed -n '/^members/,/\]/p' "$root/Cargo.toml" | grep -o '"[^"]*"' | tr -d '"')
pkgs=
for m in $members; do
    [ -f "$root/$m/Cargo.toml" ] || continue
    n=$(sed -n 's/^name *= *"\([^"]*\)".*/\1/p' "$root/$m/Cargo.toml" | head -n 1)
    pkgs="$pkgs $n"
done

# Inline code spans and fenced blocks are split into words; a word after -p,
# --example or --bin is a cargo name, a word starting with a repository
# directory is a path. Placeholders (<x>, $x, globs, "...") are skipped.
refs=$(awk '
function emit(text,    n, w, i, t, prev) {
    n = split(text, w, /[ \t`"\047(),;=<>|]+/)
    prev = ""
    for (i = 1; i <= n; i++) {
        t = w[i]
        if (t == "") continue
        if ((prev == "-p" || prev == "--package") && text ~ /cargo|cross-aarch64/) print "C " t
        else if (prev == "--example") print "E " t
        else if (prev == "--bin") print "B " t
        else if (t ~ /^(scripts|crates|tools|docs|backends|include|examples|tests)\//) {
            sub(/#.*/, "", t); sub(/:[0-9]+(-[0-9]+)?$/, "", t)
            sub(/[.:]+$/, "", t)
            if (t !~ /[*$]/ && t !~ /\.\.\./) print "P " t
        }
        prev = t
    }
}
/^[ \t]*(```|~~~)/ { fence = !fence; next }
fence { emit($0); next }
{
    s = $0
    while (match(s, /`[^`]+`/)) {
        emit(substr(s, RSTART + 1, RLENGTH - 2))
        s = substr(s, RSTART + RLENGTH)
    }
}' "$file" | sort -u)

dirs="$root/crates $root/tools $root/backends"
tomls=$(ls "$root"/crates/*/Cargo.toml "$root"/tools/*/Cargo.toml "$root"/backends/*/Cargo.toml 2>/dev/null)
out=
nl='
'
for line in $(echo "$refs" | tr ' ' '~'); do
    kind=${line%%~*}
    name=${line#*~}
    [ -n "$name" ] || continue
    case $kind in
    P) [ -e "$root/$name" ] || out="${out}missing path: $name ($file)$nl" ;;
    C) case " $pkgs " in *" $name "*) ;; *) out="${out}missing crate: $name ($file)$nl" ;; esac ;;
    E) [ -n "$(find $dirs -path "*/examples/$name.rs" 2>/dev/null)" ] ||
         { [ -n "$tomls" ] && grep -qs "name *= *\"$name\"" $tomls; } ||
         out="${out}missing example: $name ($file)$nl" ;;
    B) { [ -n "$tomls" ] && grep -qs "name *= *\"$name\"" $tomls; } ||
         [ -n "$(find $dirs -path "*/src/bin/$name.rs" 2>/dev/null)" ] ||
         out="${out}missing bin: $name ($file)$nl" ;;
    esac
done
[ -z "$out" ] || { printf '%s' "$out"; exit 1; }
exit 0
