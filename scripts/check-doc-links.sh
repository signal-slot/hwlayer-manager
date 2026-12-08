#!/bin/sh
# Check relative links in the repository's tracked Markdown files.
# Usage: scripts/check-doc-links.sh [--anchors] [FILE...]
# With no FILE every tracked Markdown file is checked. With FILEs (paths relative
# to the current directory, each must exist and lie inside the work tree, else
# exit 2) only those files are checked, even untracked ones or ones under
# testdata/; links still resolve relative to each file's own directory.
# Run inside a git work tree (any subdirectory). Checks inline [t](target) and
# reference-definition "[label]: target" links; skips http(s), mailto and pure
# #anchor links. With --anchors, #fragments (including pure #anchor links) are
# also checked against the target file's headings (GitHub slug style).
# Markdown under any testdata/ directory (test fixtures) is skipped.
# Prints "file:line: missing target" and exits 1 on any miss.

anchors=0
while [ $# -gt 0 ]; do
    case $1 in
        --anchors) anchors=1; shift ;;
        --) shift; break ;;
        -*) echo "usage: $0 [--anchors] [FILE...]" >&2; exit 2 ;;
        *) break ;;
    esac
done

# Resolve FILE arguments against the caller's current directory before cd'ing
# away below, so relative paths work from any subdirectory. Each path must be
# an existing file inside the repository; the list holds the paths relative
# to the repository root.
root=$(git rev-parse --show-toplevel) || exit 2
root=$(cd -- "$root" && pwd -P) || exit 2

list=
explicit=0
for a in "$@"; do
    if [ ! -f "$a" ]; then
        echo "$0: no such file: $a" >&2
        exit 2
    fi
    d=$(cd -- "$(dirname -- "$a")" && pwd -P) || exit 2
    abs=$d/$(basename -- "$a")
    case $abs in
        "$root"/*) ;;
        *) echo "$0: outside the repository: $a" >&2; exit 2 ;;
    esac
    list="$list${abs#"$root"/}
"
    explicit=1
done

cd "$root" || exit 2

if [ "$explicit" = 1 ]; then
    files=$(printf '%s' "$list")
else
    files=$(git ls-files '*.md')
fi

out=$(mktemp "${TMPDIR:-/tmp}/doc-links.XXXXXX") || exit 2
tmp=$(mktemp "${TMPDIR:-/tmp}/doc-links.XXXXXX") || exit 2
err=$(mktemp "${TMPDIR:-/tmp}/doc-links.XXXXXX") || exit 2
trap 'rm -f "$out" "$tmp" "$err"' EXIT HUP INT TERM
# No awk regex below uses an interval expression ({n,m}): mawk 1.3.4 panics on
# them.  Up to three leading spaces are stripped by hand instead.

# Print "line<TAB>target" for each link outside fenced code blocks.
extract_links() {
    awk '
    {
        s = $0
        if (match(s, /^ +/) && RLENGTH <= 3) s = substr(s, RLENGTH + 1)
    }
    s ~ /^(```|~~~)/ { fence = !fence; next }
    fence { next }
    {
        line = $0
        gsub(/``([^`]|`[^`])*``/, "", line)
        gsub(/`[^`]*`/, "", line)
        if (match(line, /^ ? ? ?\[[^]]+\]:[ \t]*/)) {
            t = substr(line, RLENGTH + 1)
            sub(/[ \t].*$/, "", t)
            print NR "\t" t
        }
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

# Print the GitHub-style anchor slug of every heading in file $1.
slugs() {
    awk '
    {
        s = $0
        if (match(s, /^ +/) && RLENGTH <= 3) s = substr(s, RLENGTH + 1)
    }
    s ~ /^(```|~~~)/ { fence = !fence; next }
    fence { next }
    match(s, /^#+[ \t]/) && RLENGTH <= 7 {
        h = s
        sub(/^#+[ \t]+/, "", h)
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

printf '%s\n' "$files" | while IFS= read -r f; do
    [ -f "$f" ] || continue
    # Files under a testdata directory are fixtures for the script tests (some
    # have broken links on purpose), not documentation; do not check them.
    # A file named explicitly on the command line is checked anyway.
    [ "$explicit" = 1 ] || case $f in testdata/* | */testdata/*) continue ;; esac
    dir=$(dirname "$f")
    if ! extract_links "$f" > "$tmp"; then
        echo "$f: awk failed while extracting links" >> "$err"
        continue
    fi
    while IFS=$tab read -r ln target; do
        case $target in
            '' | http://* | https://* | mailto:*) continue ;;
            '#'*) [ "$anchors" = 1 ] || continue ;;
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
            case $path in
                /*) dest=$root$path ;;
                *) dest=$dir/$path ;;
            esac
            if [ ! -e "$dest" ]; then
                echo "$f:$ln: missing target $target"
                continue
            fi
        fi
        if [ "$anchors" = 1 ] && [ -n "$frag" ] && [ -f "$dest" ]; then
            case $dest in
                *.md)
                    want=$(printf '%s' "$frag" | tr 'A-Z' 'a-z')
                    if ! sl=$(slugs "$dest"); then
                        echo "$dest: awk failed while reading headings" >> "$err"
                    else
                        printf '%s\n' "$sl" | grep -Fxq -- "$want" ||
                            echo "$f:$ln: missing anchor $target"
                    fi
                    ;;
            esac
        fi
    done < "$tmp" >> "$out"
done

if [ -s "$err" ]; then
    cat "$err" >&2
    exit 2
fi

if [ -s "$out" ]; then
    cat "$out"
    exit 1
fi
exit 0
