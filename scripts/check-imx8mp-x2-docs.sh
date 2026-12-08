#!/usr/bin/env bash
# Check the i.MX8M Plus Armadillo-X2 result docs for dates, A1-A6 rows,
# milestone claims, leftover "Not started" and board addresses.
# Usage: check-imx8mp-x2-docs.sh [--after-profile] [FILE...]
# Default files: docs/imx8mp-x2-board.md and docs/imx8mp-x2-board-scenarios.md
# of the repository holding the script. A missing default file prints
# "skip <file>: not written yet" and is not a failure. A missing file given on
# the command line is an error (exit 2). Findings print as "file:line: reason"
# and exit 1; otherwise "ok" and exit 0.
# The script uses arrays and process substitution; under sh (dash) run it
# again under bash so both give the same status and output.
[ -z "${BASH_VERSION:-}" ] && exec bash "$0" "$@"
set -u

here=$(cd "$(dirname "$0")" && pwd) || exit 2
after=0
files=()
for a in "$@"; do
    case $a in
    --after-profile) after=1 ;;
    -*) echo "usage: $0 [--after-profile] [FILE...]" >&2; exit 2 ;;
    *) files+=("$a") ;;
    esac
done

if [ ${#files[@]} -eq 0 ]; then
    for f in docs/imx8mp-x2-board.md docs/imx8mp-x2-board-scenarios.md; do
        if [ -f "$here/../$f" ]; then
            files+=("$here/../$f")
        else
            echo "skip $f: not written yet"
        fi
    done
else
    for f in "${files[@]}"; do
        [ -f "$f" ] || { echo "$0: not a file: $f" >&2; exit 2; }
    done
fi

status=0
fail() { echo "$1:$2: $3"; status=1; }

octet='(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])'
ip_re="(^|[^0-9.])($octet\\.){3}$octet([^0-9.]|\$)"
claim_re='(met|achieved|accepted|claimed|satisf|deliver|complete|clos(e|ed)|done|passes|passed|fulfil|counts? (as|for|toward)|counted)'
neg_re='(^|[^a-z])(not|no|none|never|neither|nor|without|outside|cannot|unclaimed|n.t)([^a-z]|$)'

for f in "${files[@]}"; do
    name=$(basename "$f")
    # (e) addresses and tty device paths
    while IFS=: read -r n _; do
        fail "$name" "$n" "looks like an IPv4 address"
    done < <(grep -nE -- "$ip_re" "$f")
    while IFS=: read -r n _; do
        fail "$name" "$n" "names a /dev/tty path"
    done < <(grep -nE -- '/dev/tty' "$f")

    # (a) every use of the word "observed" carries a date, on the line or the
    # next one. "observed/" (a directory), "not observed" and "unobserved"
    # are not tags.
    while IFS= read -r n; do
        fail "$name" "$n" "observed tag without a date (observed YYYY-MM-DD)"
    done < <(awk '
        function dated(r) {
            return r ~ /^[^0-9a-z]{0,4}[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/ ||
                   r ~ /^ +(on|at) [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/
        }
        { line[NR] = $0 }
        END {
            for (i = 1; i <= NR; i++) {
                s = tolower(line[i]); before = ""
                while ((p = match(s, /(^|[^a-z])observed/)) > 0) {
                    end = p + RLENGTH
                    before = before substr(s, 1, end - 9)
                    rest = substr(s, end)
                    s = rest
                    if (substr(rest, 1, 1) == "/") continue
                    if (before ~ /not[ ]*$/) continue
                    if (i < NR && rest ~ /^[^a-z0-9]*$/) rest = rest " " tolower(line[i + 1])
                    if (!dated(rest)) { print i; break }
                    before = ""
                }
            }
        }' "$f")

    # (c) milestone claims (line by line; a claim word, M1/M2/M3, no negation)
    n=0
    while IFS= read -r line || [ -n "$line" ]; do
        n=$((n + 1))
        l=$(printf '%s' "$line" | tr 'A-Z' 'a-z')
        printf '%s\n' "$l" | grep -qE '(^|[^a-z0-9])m[123]([^a-z0-9]|$)' || continue
        printf '%s\n' "$l" | grep -qE -- "$claim_re" || continue
        printf '%s\n' "$l" | grep -qE -- "$neg_re" && continue
        fail "$name" "$n" "claims a milestone (M1/M2/M3); §5.3 is outside M1-M3"
    done < "$f"

    case $name in
    *scenarios*)
        # (b) one row per A1..A6, each dated-observed or not runnable + reason
        row_re="^[[:space:]]*(\\|[ *]*|#+ +|[-*] +\\**)A"
        for s in 1 2 3 4 5 6; do
            hit=$(grep -nE -m1 -- "${row_re}${s}([^0-9]|\$)" "$f")
            if [ -z "$hit" ]; then
                fail "$name" 1 "no row for A$s"
                continue
            fi
            n=${hit%%:*}
            l=$(printf '%s' "${hit#*:}" | tr 'A-Z' 'a-z')
            if printf '%s\n' "$l" | grep -qE 'observed[^0-9a-z]{0,4}[0-9]{4}-[0-9]{2}-[0-9]{2}'; then
                continue
            elif printf '%s\n' "$l" | grep -qE 'not runnable[^a-z0-9]*[a-z0-9]+([^a-z0-9]+[a-z0-9]+)+'; then
                continue
            fi
            fail "$name" "$n" "A$s is neither 'observed YYYY-MM-DD' nor 'not runnable' with a reason"
        done
        ;;
    esac

    # (d) the profile has landed
    if [ "$after" -eq 1 ]; then
        case $name in
        imx8mp-x2-board.md)
            while IFS=: read -r n _; do
                fail "$name" "$n" "still says 'Not started' (--after-profile)"
            done < <(grep -niE 'not started' "$f")
            ;;
        esac
    fi
done

[ "$status" -eq 0 ] && echo ok
exit "$status"
