#!/bin/sh
# Check dated board pages docs/fences/in-fence-*-YYYY-MM-DD.md (in-fence rules)
# and docs/fences/out-fence-*-YYYY-MM-DD.md (separate out-fence rules).
# Usage: sh scripts/check-fence-board-page.sh [PAGE...]
# Output: 'file:line: reason' per problem, else 'ok'. Exit 0 ok, 1 fail, 2 usage.
# See check-fence-board-page-README.md. The M1/M2/M3 rule matches
# scripts/check-fence-claims.sh rule (a) (that script is not changed).

here=$(cd "$(dirname "$0")" && pwd) || exit 2
case ${1:-} in -*) echo "usage: check-fence-board-page.sh [PAGE...]" >&2; exit 2 ;; esac

if [ $# -eq 0 ]; then
    for f in "$here"/../docs/fences/in-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/out-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
        [ -f "$f" ] && set -- "$@" "$f"
    done
    if [ $# -eq 0 ]; then
        echo "check-fence-board-page.sh: no in-fence or out-fence pages present, nothing to check"
        exit 0
    fi
fi
for f in "$@"; do
    [ -f "$f" ] && [ -r "$f" ] || { echo "check-fence-board-page.sh: cannot read $f" >&2; exit 2; }
done

# Out-fence rule set: outfence_page FILE STEM DATE. Returns 1 on any problem.
outfence_page() {
    of_f=$1; of_stem=$2; of_date=$3
    of_dir=$(dirname "$of_f")/$of_stem
    of_miss=
    if [ ! -d "$of_dir" ]; then
        of_miss="$of_f:1: raw output directory $of_stem/ does not exist next to the page
"
    else
        for of_n in fence-caps.txt out-fence-timing.txt; do
            [ -f "$of_dir/$of_n" ] || of_miss="$of_miss$of_f:1: $of_stem/$of_n is missing
"
        done
    fi
    of_out=$(awk -v F="$of_f" -v D="$of_date" -v S="$of_stem" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    function verdict(name, key,    line, n, w, r) {
        line = $0; sub(/^[ \t]*/, "", line)
        cnt[key]++
        if (cnt[key] > 1) { fail(NR, "duplicate VERDICT " name); return }
        n = split(line, w, /[ \t]+/)
        if (w[3] !~ /^(PASS|FAIL|BLOCKED)$/) { fail(NR, "VERDICT " name " has no PASS, FAIL or BLOCKED"); return }
        r = line; sub(/^VERDICT[ \t]+[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
        if (r == "") fail(NR, "VERDICT " name " has an empty reason")
    }
    { sub(/\r$/, "") }
    /^[ \t]*VERDICT[ \t]+out-fence-timing([ \t]|$)/ { verdict("out-fence-timing", "t") }
    /^[ \t]*VERDICT[ \t]+fence-chain([ \t]|$)/ { verdict("fence-chain", "c") }
    /portability evidence only/ { port = 1 }
    index($0, "observed " D) { obs = 1 }
    index($0, "](" S "/") || index($0, "](./" S "/") || index($0, "`" S "/") || index($0, "`./" S "/") { link = 1 }
    {
        l = tolower($0)
        if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|met|reached|done|verified)([^a-z0-9]|$)/ ||
            l ~ /milestone[^a-z0-9]+(met|reached)([^a-z0-9]|$)/)
            fail(NR, "milestone claimed as reached")
    }
    END {
        if (!cnt["t"]) fail(1, "no VERDICT out-fence-timing <PASS|FAIL|BLOCKED> <reason> line")
        if (!cnt["c"]) fail(1, "no VERDICT fence-chain <PASS|FAIL|BLOCKED> <reason> line")
        if (!port) fail(1, "missing the phrase \"portability evidence only\"")
        if (!obs) fail(1, "date " D " does not appear as \"observed " D "\"")
        if (!link) fail(1, "no link to the raw output directory " S "/")
    }' "$of_f")
    of_all=$of_out
    if [ -n "$of_miss" ]; then
        of_all=$(printf '%s\n%s' "$of_miss" "$of_out" | sed '/^$/d')
    fi
    if [ -n "$of_all" ]; then
        printf '%s\n' "$of_all"
        return 1
    fi
    return 0
}

rc=0
for f in "$@"; do
    base=${f##*/}
    date=
    case $base in
    out-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        outfence_page "$f" "$stem" "$date" || rc=1
        continue
        ;;
    in-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        ;;
    esac
    out=$(awk -v F="$f" -v D="$date" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    BEGIN {
        split("hold signal error badfd timeout", S, " ")
        for (i = 1; i <= 5; i++) cnt[S[i]] = 0
    }
    { sub(/\r$/, "") }
    /^[ \t]*VERDICT[ \t]+fence-/ {
        line = $0; sub(/^[ \t]*/, "", line)
        n = split(line, w, /[ \t]+/)
        s = w[2]; sub(/^fence-/, "", s)
        known = 0
        for (i = 1; i <= 5; i++) if (s == S[i]) known = 1
        if (!known) { fail(NR, "unknown scenario in VERDICT line: " w[2]); next }
        if (w[3] !~ /^(PASS|FAIL|BLOCKED)$/) { fail(NR, "VERDICT fence-" s " has no PASS, FAIL or BLOCKED"); next }
        r = line; sub(/^VERDICT[ \t]+[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
        if (r == "") { fail(NR, "VERDICT fence-" s " has an empty reason"); next }
        cnt[s]++
        if (cnt[s] > 1) fail(NR, "duplicate VERDICT fence-" s)
        if (w[3] == "PASS" && (s == "hold" || s == "signal")) pass[s] = NR
        next
    }
    /^[ \t]*FENCE-SOURCE/ {
        if (!fs) fs = NR
        l = tolower($0)
        if (l ~ /sw_sync/) swsync = 1
    }
    /portability evidence only/ { port = 1 }
    index($0, "observed " D) && D != "" { obs = 1 }
    /not a producer/ { notprod = 1 }
    {
        l = tolower($0)
        if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|met|reached|done|verified)([^a-z0-9]|$)/ ||
            l ~ /milestone[^a-z0-9]+(met|reached)([^a-z0-9]|$)/)
            fail(NR, "milestone claimed as reached")
    }
    END {
        for (i = 1; i <= 5; i++)
            if (cnt[S[i]] == 0) fail(1, "no VERDICT fence-" S[i] " <PASS|FAIL|BLOCKED> <reason> line")
        if (!fs) fail(1, "no FENCE-SOURCE line")
        if (!port) fail(1, "missing the phrase \"portability evidence only\"")
        if (D == "") fail(1, "file name does not match in-fence-<board>-YYYY-MM-DD.md")
        else if (!obs) fail(1, "date " D " does not appear as \"observed " D "\"")
        if (swsync && !notprod)
            for (k in pass) fail(pass[k], "PASS on fence-" k " with FENCE-SOURCE sw_sync but no sentence \"not a producer\"")
    }' "$f")
    if [ -n "$out" ]; then
        printf '%s\n' "$out"
        rc=1
    fi
done
[ $rc -eq 0 ] && echo ok
exit $rc
