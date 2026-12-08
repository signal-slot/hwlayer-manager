#!/bin/sh
# Check relative Markdown links and anchors under the given paths.
# Usage: scripts/check-md-links.sh [PATH...]
# Default PATHs: README.md CONTRIBUTING.md SoW.md docs scripts tests
# zephyr-drivers (those that exist, relative to the current directory).
# Finds every *.md file (skipping directories named testdata); checks inline [text](target) links outside fenced
# code blocks and inline code. Skips URLs with a scheme (http:, mailto:, ...).
# A pure #anchor is checked against the same file; file#anchor against the
# target when it is a .md file, using GitHub heading slugs (lowercase, spaces
# to '-', punctuation except '-' and '_' removed, duplicates get -1, -2).
# Prints "file:line: missing target <target>" or "file:line: missing anchor
# <target>". Exit 0 all resolve, 1 any broken, 2 usage error.

usage() { echo "usage: $0 [PATH...]" >&2; exit 2; }

case ${1:-} in
    -?*) usage ;;
esac

if [ $# -eq 0 ]; then
    for p in README.md CONTRIBUTING.md SoW.md docs scripts tests zephyr-drivers; do
        [ -e "$p" ] && set -- "$@" "$p"
    done
    [ $# -gt 0 ] || exit 0
fi
for p in "$@"; do
    [ -e "$p" ] || { echo "$0: no such path: $p" >&2; exit 2; }
done

out=$(mktemp "${TMPDIR:-/tmp}/md-links.XXXXXX") || exit 2
list=$(mktemp "${TMPDIR:-/tmp}/md-links-list.XXXXXX") || exit 2
trap 'rm -f "$out" "$list"' EXIT HUP INT TERM

extract_links() {
    awk '
    /^ ? ? ?(```|~~~)/ { fence = !fence; next }
    fence { next }
    {
        line = $0
        gsub(/`[^`]*`/, "", line)
        while (match(line, /\]\([^)]*\)/)) {
            t = substr(line, RSTART + 2, RLENGTH - 3)
            line = substr(line, RSTART + RLENGTH)
            sub(/^[ \t]+/, "", t)
            if (t ~ /^</) { sub(/^</, "", t); sub(/>.*$/, "", t) }
            else sub(/[ \t].*$/, "", t)
            print NR "\t" t
        }
    }' "$1"
}

slugs() {
    awk '
    /^ ? ? ?(```|~~~)/ { fence = !fence; next }
    fence { next }
    /^ ? ? ?(#|##|###|####|#####|######)[ \t]/ {
        h = $0
        sub(/^ ? ? ?#+[ \t]+/, "", h)
        sub(/[ \t]+#+[ \t]*$/, "", h)
        gsub(/`/, "", h)
        gsub(/\]\([^)]*\)/, "", h)
        gsub(/[][]/, "", h)
        h = tolower(h)
        gsub(/[^[:alnum:] _-]/, "", h)
        gsub(/ /, "-", h)
        n = seen[h]++
        print (n ? h "-" n : h)
    }' "$1"
}

tab=$(printf '\t')

# testdata directories below a given path hold deliberately broken fixtures.
find "$@" -name testdata -type d -prune -o -type f -name '*.md' -print | sort > "$list"

while IFS= read -r f; do
    dir=$(dirname "$f")
    extract_links "$f" | while IFS=$tab read -r ln target; do
        case $target in
            '' | [A-Za-z]*:*) continue ;;
        esac
        frag=
        case $target in
            *'#'*) frag=${target#*'#'} ;;
        esac
        path=${target%%'#'*}
        path=${path%%'?'*}
        path=$(printf '%s' "$path" | sed 's/%20/ /g')
        if [ -z "$path" ]; then
            dest=$f
        else
            dest=$dir/$path
            if [ ! -e "$dest" ]; then
                echo "$f:$ln: missing target $target"
                continue
            fi
        fi
        if [ -n "$frag" ] && [ -f "$dest" ]; then
            case $dest in
                *.md)
                    want=$(printf '%s' "$frag" | tr 'A-Z' 'a-z')
                    slugs "$dest" | grep -Fxq -- "$want" ||
                        echo "$f:$ln: missing anchor $target"
                    ;;
            esac
        fi
    done >> "$out"
done < "$list"

if [ -s "$out" ]; then
    cat "$out"
    exit 1
fi
exit 0
