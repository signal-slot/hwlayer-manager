#!/bin/sh
# Lint the fence docs for claims they must not make (host / vkms / source only).
# Usage: scripts/check-fence-claims.sh [FILE...]
# Default files: docs/fences/*.md of the repository this script lives in.
# A line fails when it
#   (a) claims a milestone as reached: "M1|M2|M3 (passed|met|reached|done|
#       verified)" or "milestone (met|reached)" (case-insensitive); or
#   (b) says "measured" or "observed on (hardware|board|target)" without a
#       YYYY-MM-DD date on the same line. A negated "measured" (not/never
#       measured, not-measured (the skeleton's NOT-MEASURED token, any case),
#       unmeasured, no/nothing ... measured) is not a claim.
# A line opts out with the HTML comment <!-- claims-ok -->.
# Prints "file:line: reason" and exits 1 on findings, 2 on usage errors, else 0.

here=$(cd "$(dirname "$0")" && pwd) || exit 2

case ${1:-} in
    -*) echo "usage: $0 [FILE...]" >&2; exit 2 ;;
esac

if [ $# -eq 0 ]; then
    for f in "$here"/../docs/fences/*.md; do
        [ -f "$f" ] && set -- "$@" "$f"
    done
    [ $# -gt 0 ] || { echo "usage: $0 [FILE...] (no docs/fences/*.md found)" >&2; exit 2; }
fi

for f in "$@"; do
    [ -f "$f" ] || { echo "$0: not a file: $f" >&2; exit 2; }
done

rc=0
for f in "$@"; do
    out=$(awk -v F="$f" '
    {
        l = tolower($0)
        if (l ~ /<!-- *claims-ok *-->/) next
        if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|met|reached|done|verified)([^a-z0-9]|$)/ ||
            l ~ /milestone[^a-z0-9]+(met|reached)([^a-z0-9]|$)/)
            printf "%s:%d: milestone claimed as reached\n", F, NR
        # Drop negated wording first: "not/never measured", "unmeasured",
        # "no/nothing/none ... measured" (same clause, no . ; : ! ?).
        m = l
        gsub(/(un-?|not-)measured/, " ", m)
        gsub(/(^|[^a-z0-9])(not|never)[ ]+((was|is|were|are|been|be|yet|being|actually|directly|really)[ ]+)*measured/, " ", m)
        gsub(/(^|[^a-z0-9])(no|nothing|none)([^a-z0-9][^.;:!?]*)?measured/, " ", m)
        if ((m ~ /measured/ || l ~ /observed on (the )?(hardware|board|target)/) &&
            $0 !~ /[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/)
            printf "%s:%d: measured/observed on hardware without a date\n", F, NR
    }' "$f")
    if [ -n "$out" ]; then
        printf '%s\n' "$out"
        rc=1
    fi
done
exit $rc
