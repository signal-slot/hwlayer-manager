#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Report each commit in a range that lacks a 'Signed-off-by: Name <email>'
# trailer whose identity matches the commit author.  It checks trailer
# presence only and never judges who wrote a change; see
# check-signoff-README.md.
#
# Usage: scripts/check-signoff.sh <rev-range>     e.g. origin/main..HEAD
# Exit:  0 every commit carries a matching sign-off (an empty range too),
#        1 at least one does not, 2 usage or git error.  POSIX sh.
set -eu

if [ "$#" -ne 1 ] || [ -z "$1" ]; then
    echo "usage: $0 <rev-range>" >&2
    exit 2
fi
range=$1
case $range in
-*) echo "check-signoff: a range may not start with '-': $range" >&2; exit 2 ;;
esac

revs=$(git rev-list --reverse "$range" --) || {
    echo "check-signoff: cannot list '$range'" >&2
    exit 2
}

lc() { printf '%s' "$1" | tr 'A-Z' 'a-z'; }

total=0
bad=0
for c in $revs; do
    total=$((total + 1))
    # %an/%ae: the recorded author, without .mailmap rewriting.
    name=$(git log -1 --format=%an "$c")
    email=$(git log -1 --format=%ae "$c")
    want="$name <$(lc "$email")>"
    # Only the trailer block counts; the name must match exactly, the email
    # case-insensitively.
    sobs=$(git log -1 --format=%B "$c" | git interpret-trailers --parse |
        sed -n 's/^[Ss][Ii][Gg][Nn][Ee][Dd]-[Oo][Ff][Ff]-[Bb][Yy]:[[:space:]]*//p')
    found=0
    while IFS= read -r v; do
        case $v in
        *" <"*">") ;;
        *) continue ;;
        esac
        got="${v%% <*} <$(lc "${v#* <}")"
        if [ "$got" = "$want" ]; then
            found=1
            break
        fi
    done <<EOT
$sobs
EOT
    if [ "$found" -eq 0 ]; then
        bad=$((bad + 1))
        if [ -z "$sobs" ]; then
            why="no Signed-off-by trailer"
        else
            why="no Signed-off-by matches the author"
        fi
        printf '%s %s: %s (author %s <%s>)\n' "$(git rev-parse --short "$c")" \
            "$(git log -1 --format=%s "$c")" "$why" "$name" "$email"
    fi
done

echo "check-signoff: $total commit(s) checked, $bad without a matching sign-off" >&2
[ "$bad" -eq 0 ]
