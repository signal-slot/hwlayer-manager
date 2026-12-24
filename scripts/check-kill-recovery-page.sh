#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Check dated Q7 kill-recovery pages docs/fences/kill-recovery-<board>-YYYY-MM-DD.md
# and their evidence directory of the same stem.
# Usage: sh scripts/check-kill-recovery-page.sh PAGE [PAGE...]
# Output: 'file:line: reason' per problem, else 'ok'. Exit 0 ok, 1 fail, 2 usage.
# See check-kill-recovery-page-README.md. Separate from check-fence-board-page.sh.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
if [ $# -eq 0 ]; then
    echo "usage: check-kill-recovery-page.sh PAGE [PAGE...]" >&2; exit 2
fi
for f in "$@"; do
    case $f in -*) echo "usage: check-kill-recovery-page.sh PAGE [PAGE...]" >&2; exit 2 ;; esac
    [ -f "$f" ] && [ -r "$f" ] || { echo "check-kill-recovery-page.sh: cannot read $f" >&2; exit 2; }
done

rc=0
for f in "$@"; do
    base=${f##*/}
    dir=${f%"$base"}
    stem=${base%.md}
    # (1) name and evidence directory
    if ! printf '%s\n' "$base" | grep -Eq '^kill-recovery-[a-z0-9][a-z0-9-]*-[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])\.md$'; then
        echo "$f:1: name is not kill-recovery-<board>-YYYY-MM-DD.md"; rc=1
        continue
    fi
    if [ ! -d "${dir}${stem}" ]; then
        echo "$f:1: evidence directory $stem/ does not exist next to the page"; rc=1
    fi
    out=$(awk -v F="$f" -v S="$stem" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    # a heading carrying a tag covers the result rows of the tables under it
    /^#/ { htag = (tolower($0) ~ /(observed[ \t]+[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]|not measured|read from source|inferred)/) }
    index($0, S "/") { link = 1 }
    /portability evidence only/ { port = 1 }
    {
        l = tolower($0)
        # (2) milestone claimed as reached (as check-fence-claims.sh rule (a), widened)
        if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|pass|met|reached|done|verified|achieved|complete|completed|satisfied)([^a-z0-9]|$)/ ||
            l ~ /milestone[^a-z0-9]+(met|reached|passed)([^a-z0-9]|$)/)
            fail(NR, "milestone claimed as reached")
    }
    # (3) result rows of tables with a Tag, Result, Results or Outcome column
    /^[ \t]*\|/ {
        row = $0
        if (!intab) {
            intab = 1; res = 0
            n = split(row, c, "|")
            for (i = 1; i <= n; i++) {
                h = tolower(c[i]); gsub(/^[ \t*`]+|[ \t*`]+$/, "", h)
                if (h == "tag" || h == "result" || h == "results" || h == "outcome") res = 1
            }
            hdr = 1
            next
        }
        if (hdr) { hdr = 0; next }          # the |---| separator line
        if (res) {
            r = tolower(row)
            if (!htag && r !~ /observed[ \t]+[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/ &&
                r !~ /not measured/ && r !~ /read from source/ && r !~ /inferred/)
                fail(NR, "result row has no tag (observed YYYY-MM-DD, not measured, read from source or inferred)")
        }
        next
    }
    { intab = 0; hdr = 0 }
    # (4) verdict line
    /^KILL-RECOVERY[ \t]/ {
        nv++
        w = $0; sub(/^KILL-RECOVERY[ \t]+/, "", w)
        v = w; sub(/[ \t].*$/, "", v)
        rest = w; sub(/^[^ \t]*[ \t]*/, "", rest)
        if (v !~ /^(recovered|stuck|BLOCKED|HARNESS-CHANGE-NEEDED)$/)
            fail(NR, "KILL-RECOVERY verdict is not recovered, stuck, BLOCKED or HARNESS-CHANGE-NEEDED")
        else {
            if ((v == "BLOCKED" || v == "HARNESS-CHANGE-NEEDED") && rest !~ /[^ \t]/)
                fail(NR, "KILL-RECOVERY " v " has no reason")
            if (v == "stuck") stuck = 1
            if (seen != "" && seen != v) fail(NR, "conflicting KILL-RECOVERY verdicts (" seen " and " v ")")
            seen = v
        }
    }
    /Recovered by:[ \t]*[^ \t]/ { recby = 1 }
    END {
        if (!nv) fail(1, "no line starting \"KILL-RECOVERY <recovered|stuck|BLOCKED|HARNESS-CHANGE-NEEDED>\"")
        if (stuck && !recby) fail(1, "verdict stuck needs a \"Recovered by:\" line saying what recovered the board")
        if (!port) fail(1, "missing the phrase \"portability evidence only\"")
        if (!link) fail(1, "page does not link the evidence directory " S "/")
    }' "$f")
    if [ -n "$out" ]; then printf '%s\n' "$out"; rc=1; fi
    # (5) secrets: page and evidence directory, through the shared scanner
    paths=$f
    [ -d "${dir}${stem}" ] && paths="$f ${dir}${stem}"
    # shellcheck disable=SC2086
    if ! sec=$(sh "$here/check-no-board-secrets.sh" -- $paths 2>&1); then
        printf '%s\n' "$sec" | sed 's/^/secrets: /'
        rc=1
    fi
done
[ "$rc" -eq 0 ] && echo ok
exit $rc
