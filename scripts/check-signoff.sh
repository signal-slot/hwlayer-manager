#!/bin/sh
# Report commits in a revision range whose message lacks a
# 'Signed-off-by: Name <email>' trailer matching the commit author.
# Usage: sh scripts/check-signoff.sh <rev-range>
# Exit: 0 every commit has a matching sign-off, 1 findings,
#       2 usage error or a range git cannot resolve.
# It checks the trailer only; it does not judge who wrote the change.
# See check-signoff-README.md.
set -u
if [ $# -ne 1 ] || [ -z "$1" ]; then
    echo "usage: check-signoff.sh <rev-range>" >&2
    exit 2
fi
range=$1
if ! revs=$(git rev-list "$range" --); then
    echo "check-signoff: cannot resolve range: $range" >&2
    exit 2
fi
lc() { printf '%s' "$1" | tr '[:upper:]' '[:lower:]'; }
bad=0
for c in $revs; do
    author=$(git log -1 --format='%an <%ae>' "$c")
    aname=$(git log -1 --format='%an' "$c")
    aemail=$(lc "$(git log -1 --format='%ae' "$c")")
    sobs=$(git log -1 --format='%(trailers:key=Signed-off-by,valueonly,unfold)' "$c")
    found=0 any=0
    # One trailer value per line: 'Name <email>'.
    while IFS= read -r v; do
        [ -n "$v" ] || continue
        any=1
        case $v in
            *'<'*'>') ;;
            *) continue ;;
        esac
        vname=${v%%<*}
        vname=$(printf '%s' "$vname" | sed 's/[[:space:]]*$//')
        vemail=${v##*<}
        vemail=$(lc "${vemail%>}")
        if [ "$vname" = "$aname" ] && [ "$vemail" = "$aemail" ]; then
            found=1
        fi
    done <<EOF
$sobs
EOF
    if [ "$found" = 0 ]; then
        short=$(git log -1 --format='%h %s' "$c")
        if [ "$any" = 1 ]; then
            echo "no matching sign-off: $short (author $author)"
        else
            echo "missing sign-off: $short (author $author)"
        fi
        bad=1
    fi
done
exit $bad
