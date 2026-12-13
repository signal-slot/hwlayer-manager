#!/bin/sh
# Check dated board pages docs/fences/{in-fence,out-fence,implicit-sync,release-producer}-<board>-YYYY-MM-DD.md;
# the file name selects one of four separate rule sets.
# Usage: sh scripts/check-fence-board-page.sh [PAGE...]
# Output: 'file:line: reason' per problem, else 'ok'. Exit 0 ok, 1 fail, 2 usage.
# See check-fence-board-page-README.md. The M1/M2/M3 rule matches
# scripts/check-fence-claims.sh rule (a) (that script is not changed).

here=$(cd "$(dirname "$0")" && pwd) || exit 2
case ${1:-} in -*) echo "usage: check-fence-board-page.sh [PAGE...]" >&2; exit 2 ;; esac

if [ $# -eq 0 ]; then
    for f in "$here"/../docs/fences/in-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/out-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/implicit-sync-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/release-producer-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
        [ -f "$f" ] && set -- "$@" "$f"
    done
    if [ $# -eq 0 ]; then
        echo "check-fence-board-page.sh: no in-fence, out-fence, implicit-sync or release-producer pages present, nothing to check"
        exit 0
    fi
fi
for f in "$@"; do
    [ -f "$f" ] && [ -r "$f" ] || { echo "check-fence-board-page.sh: cannot read $f" >&2; exit 2; }
done

# Shared awk fragments: the milestone rule (as check-fence-claims.sh rule (a)).
# Out-fence rule set: outfence_page FILE DATE.
outfence_page() {
    awk -v F="$1" -v D="$2" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    /^[ \t]*VERDICT[ \t]+out-fence-timing([ \t]|$)/ {
        nt++
        line = $0; sub(/^[ \t]*/, "", line)
        split(line, w, /[ \t]+/)
        if (w[3] !~ /^(PASS|FAIL|BLOCKED)$/) fail(NR, "VERDICT out-fence-timing has no PASS, FAIL or BLOCKED")
        else {
            r = line; sub(/^VERDICT[ \t]+[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
            if (r == "") fail(NR, "VERDICT out-fence-timing has an empty reason")
        }
    }
    /portability evidence only/ { port = 1 }
    index($0, "observed " D) { obs = 1 }
    {
        l = tolower($0)
        if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|met|reached|done|verified)([^a-z0-9]|$)/ ||
            l ~ /milestone[^a-z0-9]+(met|reached)([^a-z0-9]|$)/)
            fail(NR, "milestone claimed as reached")
    }
    END {
        if (!nt) fail(1, "no VERDICT out-fence-timing <PASS|FAIL|BLOCKED> <reason> line")
        if (!port) fail(1, "missing the phrase \"portability evidence only\"")
        if (!obs) fail(1, "date " D " does not appear as \"observed " D "\"")
    }' "$1"
}

# Release-producer rule set: release_page FILE DATE. A verdict line holds
# RELEASE_PRODUCER_VERDICT, whitespace, PASS|FAIL|BLOCKED, whitespace and a
# reason; prose mentions such as `RELEASE_PRODUCER_VERDICT PASS`. (no reason
# after the status) are not verdict lines. VERDICT out-fence-timing lines
# are not looked at.
release_page() {
    awk -v F="$1" -v D="$2" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    /RELEASE_PRODUCER_VERDICT[ \t]+(PASS|FAIL|BLOCKED)[ \t]+[^ \t]/ {
        nv++
        if (nv > 1) fail(NR, "duplicate RELEASE_PRODUCER_VERDICT line")
    }
    /portability evidence only/ { port = 1 }
    index($0, "observed " D) { obs = 1 }
    {
        l = tolower($0)
        if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|met|reached|done|verified)([^a-z0-9]|$)/ ||
            l ~ /milestone[^a-z0-9]+(met|reached)([^a-z0-9]|$)/)
            fail(NR, "milestone claimed as reached")
    }
    END {
        if (!nv) fail(1, "no RELEASE_PRODUCER_VERDICT <PASS|FAIL|BLOCKED> <reason> line")
        if (!port) fail(1, "missing the phrase \"portability evidence only\"")
        if (!obs) fail(1, "date " D " does not appear as \"observed " D "\"")
    }' "$1"
}

# Implicit-sync rule set: implicit_page FILE DATE.
implicit_page() {
    awk -v F="$1" -v D="$2" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    /^[ \t]*VERDICT[ \t]+implicit-/ {
        line = $0; sub(/^[ \t]*/, "", line)
        split(line, w, /[ \t]+/)
        s = w[2]; sub(/^implicit-/, "", s)
        if (s != "hold" && s != "override") { fail(NR, "unknown scenario in VERDICT line: " w[2]); next }
        if (w[3] !~ /^(PASS|FAIL|BLOCKED)$/) { fail(NR, "VERDICT implicit-" s " has no PASS, FAIL or BLOCKED"); next }
        r = line; sub(/^VERDICT[ \t]+[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
        if (r == "") { fail(NR, "VERDICT implicit-" s " has an empty reason"); next }
        cnt[s]++
        if (cnt[s] > 1) fail(NR, "duplicate VERDICT implicit-" s)
        if (w[3] == "PASS") pass[s] = NR
        next
    }
    /^[ \t]*FENCE-SOURCE/ {
        if (!fs) fs = NR
        if (tolower($0) ~ /sw_sync/) hsrc = hsrc ? hsrc : "sw_sync"
        if (tolower($0) ~ /vgem/) hsrc = hsrc ? hsrc : "vgem"
    }
    /portability evidence only/ { port = 1 }
    index($0, "observed " D) { obs = 1 }
    /not a producer/ { notprod = 1 }
    {
        l = tolower($0)
        if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|met|reached|done|verified)([^a-z0-9]|$)/ ||
            l ~ /milestone[^a-z0-9]+(met|reached)([^a-z0-9]|$)/)
            fail(NR, "milestone claimed as reached")
    }
    END {
        if (!cnt["hold"]) fail(1, "no VERDICT implicit-hold <PASS|FAIL|BLOCKED> <reason> line")
        if (!cnt["override"]) fail(1, "no VERDICT implicit-override <PASS|FAIL|BLOCKED> <reason> line")
        if (!fs) fail(1, "no FENCE-SOURCE line")
        if (!port) fail(1, "missing the phrase \"portability evidence only\"")
        if (!obs) fail(1, "date " D " does not appear as \"observed " D "\"")
        if (hsrc && !notprod)
            for (k in pass) fail(pass[k], "PASS on implicit-" k " with FENCE-SOURCE " hsrc " but no sentence \"not a producer\"")
    }' "$1"
}

rc=0
for f in "$@"; do
    base=${f##*/}
    date=
    case $base in
    out-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        out=$(outfence_page "$f" "$date")
        if [ -n "$out" ]; then printf '%s\n' "$out"; rc=1; fi
        continue
        ;;
    release-producer-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        out=$(release_page "$f" "$date")
        if [ -n "$out" ]; then printf '%s\n' "$out"; rc=1; fi
        continue
        ;;
    implicit-sync-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        out=$(implicit_page "$f" "$date")
        if [ -n "$out" ]; then printf '%s\n' "$out"; rc=1; fi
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
        if (l ~ /sw_sync/) hsrc = hsrc ? hsrc : "sw_sync"
        if (l ~ /vgem/) hsrc = hsrc ? hsrc : "vgem"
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
        if (hsrc && !notprod)
            for (k in pass) fail(pass[k], "PASS on fence-" k " with FENCE-SOURCE " hsrc " but no sentence \"not a producer\"")
    }' "$f")
    if [ -n "$out" ]; then
        printf '%s\n' "$out"
        rc=1
    fi
done
[ $rc -eq 0 ] && echo ok
exit $rc
