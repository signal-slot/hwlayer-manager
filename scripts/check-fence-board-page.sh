#!/bin/sh
# Check dated board pages docs/fences/{readiness-latch,in-fence,out-fence,implicit-sync,release-producer,v3d-producer-run}-<board>-YYYY-MM-DD.md
# and docs/fences/panthor-cpu-release-separation-<board>-YYYY-MM-DD.md;
# the file name selects one of seven separate rule sets.
# Usage: sh scripts/check-fence-board-page.sh [--cpu-release] [PAGE...]
#   --cpu-release: apply the non-in-fence (cpu-release) rule set to every named PAGE.
# Output: 'file:line: reason' per problem, else 'ok'. Exit 0 ok, 1 fail, 2 usage.
# See check-fence-board-page-README.md. The M1/M2/M3 rule matches
# scripts/check-fence-claims.sh rule (a) (that script is not changed).

here=$(cd "$(dirname "$0")" && pwd) || exit 2
mode=
case ${1:-} in
--cpu-release) mode=cpu; shift ;;
-*) echo "usage: check-fence-board-page.sh [--cpu-release] [PAGE...]" >&2; exit 2 ;;
esac
if [ -n "$mode" ] && [ $# -eq 0 ]; then
    echo "usage: check-fence-board-page.sh [--cpu-release] [PAGE...]" >&2; exit 2
fi

if [ $# -eq 0 ]; then
    for f in "$here"/../docs/fences/in-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/out-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/implicit-sync-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/release-producer-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/v3d-producer-run-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/panthor-cpu-release-separation-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/readiness-latch-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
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

# Non-in-fence (cpu-release separation) rule set: cpu_page FILE DATE. No
# VERDICT or FENCE-SOURCE lines are needed. A page fails without: a kernel
# line (a line naming "kernel" and a version number), the phrase "portability
# evidence only", "observed <date>", at least one more claim tag (inferred,
# read from source or not measured) and an end-state line (a line naming ssh
# together with "end state", "end-state", "over ssh only" or "read-only").
# PANTHOR-PROBE lines, if present, need a known check, PASS|FAIL|BLOCKED and
# a reason (duplicates are allowed: a series repeats checks).
cpu_page() {
    awk -v F="$1" -v D="$2" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    /^[ \t]*PANTHOR-PROBE([ \t]|$)/ {
        line = $0; sub(/^[ \t]*/, "", line)
        split(line, w, /[ \t]+/)
        if (w[2] !~ /^(hold|gpu-release|cpu-release|destroy-status|timeout-hold)$/) { fail(NR, "unknown check in PANTHOR-PROBE line: " w[2]); next }
        if (w[3] !~ /^(PASS|FAIL|BLOCKED)$/) { fail(NR, "PANTHOR-PROBE " w[2] " has no PASS, FAIL or BLOCKED"); next }
        r = line; sub(/^PANTHOR-PROBE[ \t]+[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
        if (r == "") fail(NR, "PANTHOR-PROBE " w[2] " has an empty reason")
        next
    }
    /portability evidence only/ { port = 1 }
    index($0, "observed " D) && D != "" { obs = 1 }
    {
        l = tolower($0)
        if (l ~ /kernel/ && l ~ /[0-9]+\.[0-9]+/) kern = 1
        if (l ~ /inferred|read from source|not measured/) tag = 1
        if (l ~ /ssh/ && l ~ /end[ -]state|over ssh only|read-only/) endst = 1
        if (l ~ /(^|[^a-z0-9])m[123][^a-z0-9]+(passed|met|reached|done|verified)([^a-z0-9]|$)/ ||
            l ~ /milestone[^a-z0-9]+(met|reached)([^a-z0-9]|$)/)
            fail(NR, "milestone claimed as reached")
    }
    END {
        if (D == "") fail(1, "file name does not end in -YYYY-MM-DD.md")
        else if (!obs) fail(1, "date " D " does not appear as \"observed " D "\"")
        if (!kern) fail(1, "no kernel/environment line (a line naming the kernel and its version)")
        if (!port) fail(1, "missing the phrase \"portability evidence only\"")
        if (!tag) fail(1, "no claim tag besides observed (inferred, read from source or not measured)")
        if (!endst) fail(1, "no end-state line mentioning ssh (end state, over ssh only or read-only)")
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

# Screen rules for in-fence-screen-* pages, on top of the in-fence rules:
# screen_page FILE DATE STEM. STEM is the file name without .md; the raw
# directory is STEM/.
screen_page() {
    awk -v F="$1" -v D="$2" -v STEM="$3" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    /^SCREEN-/ {
        line = $0
        n = split(line, w, /[ \t]+/)
        tag = w[1]
        kind = ""
        if (tag == "SCREEN-HELD" || tag == "SCREEN-SIGNALLED") kind = tag
        else if (tag ~ /^SCREEN-F4-[A-Za-z0-9._-]+$/) kind = "f4"
        else { fail(NR, "unknown SCREEN- line: " tag); next }
        if (w[2] !~ /^(FRAME-A|FRAME-B|NO-PICTURE|UNKNOWN|NOT-MEASURED)$/) {
            fail(NR, tag " has no FRAME-A, FRAME-B, NO-PICTURE, UNKNOWN or NOT-MEASURED"); next
        }
        r = line; sub(/^SCREEN-[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
        if (r == "") { fail(NR, tag " has an empty reason"); next }
        if (index(line, "observed " D) == 0 && index(line, "not measured") == 0)
            fail(NR, tag " line has neither \"observed " D "\" nor \"not measured\"")
        if (kind != "f4") {
            cnt[kind]++
            if (cnt[kind] > 1) fail(NR, "duplicate " tag " line")
            if (kind == "SCREEN-HELD") held = w[2]
        }
        next
    }
    index($0, "harness log") { hl = 1 }
    index($0, STEM "/") {
        t = $0
        while ((i = index(t, STEM "/")) > 0) {
            t = substr(t, i + length(STEM) + 1)
            if (match(t, /^[A-Za-z0-9._\/-]*\.[jJ][pP][gG]/)) jpg = 1
        }
    }
    END {
        if (!cnt["SCREEN-HELD"]) fail(1, "no SCREEN-HELD <FRAME-A|FRAME-B|NO-PICTURE|UNKNOWN|NOT-MEASURED> <reason> line")
        if (!cnt["SCREEN-SIGNALLED"]) fail(1, "no SCREEN-SIGNALLED <FRAME-A|FRAME-B|NO-PICTURE|UNKNOWN|NOT-MEASURED> <reason> line")
        if (!hl) fail(1, "missing the phrase \"harness log\"")
        if (!jpg && held != "NO-PICTURE" && held != "NOT-MEASURED")
            fail(1, "no reference to a .jpg under " STEM "/ (needed unless SCREEN-HELD is NO-PICTURE or NOT-MEASURED)")
    }' "$1"
}

# Panthor rules, on top of the in-fence and implicit-sync rules (no effect on
# pages that name neither a panthor source nor a PANTHOR-PROBE line):
# panthor_page FILE.
panthor_page() {
    awk -v F="$1" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    /^[ \t]*FENCE-SOURCE[ \t]/ {
        line = $0; sub(/^[ \t]*/, "", line)
        n = split(line, w, /[ \t]+/)
        reason = ""
        for (i = 2; i <= n; i++) if (w[i] ~ /^reason=/) { reason = w[i]; sub(/^reason=/, "", reason); break }
        if (w[2] == "panthor") {
            if (reason == "opened") nopen++
            else fail(NR, "FENCE-SOURCE panthor needs reason=opened")
            next
        }
        if (reason ~ /^panthor-/) {
            if (reason ~ /^panthor-(not-present|permission-denied|no-syncobj|group-unusable)$/ ||
                reason ~ /^panthor-(lookup-failed|open-failed)-[A-Za-z0-9_]+$/ ||
                reason ~ /^panthor-setup-failed-(dev-query|vm-create|bo-create|vm-bind|mmap|group-create)$/)
                nnone++
            else fail(NR, "unknown panthor reason in FENCE-SOURCE line: reason=" reason)
        }
        next
    }
    /^[ \t]*PANTHOR-PROBE([ \t]|$)/ {
        line = $0; sub(/^[ \t]*/, "", line)
        split(line, w, /[ \t]+/)
        c = w[2]; st = w[3]
        if (c !~ /^(hold|gpu-release|cpu-release|destroy-status|timeout-hold)$/) { fail(NR, "unknown check in PANTHOR-PROBE line: " c); next }
        if (st !~ /^(PASS|FAIL|BLOCKED)$/) { fail(NR, "PANTHOR-PROBE " c " has no PASS, FAIL or BLOCKED"); next }
        r = line; sub(/^PANTHOR-PROBE[ \t]+[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
        if (r == "") { fail(NR, "PANTHOR-PROBE " c " has an empty reason"); next }
        cnt[c]++; probes++
        if (cnt[c] > 1) fail(NR, "duplicate PANTHOR-PROBE " c)
        if (st == "PASS") pp[++np] = NR
        if (tolower(line) ~ /hold[ _-]?limit/) hl[++nh] = NR " " st " " (line ~ /4000/ ? 1 : 0)
        next
    }
    /^[ \t]*VERDICT[ \t]/ {
        line = $0; sub(/^[ \t]*/, "", line)
        split(line, w, /[ \t]+/)
        if (w[3] == "PASS" && w[2] ~ /^(fence-(hold|signal|error)|implicit-(hold|override))$/) pp[++np] = NR
        if (tolower(line) ~ /hold[ _-]?limit/) hl[++nh] = NR " " w[3] " " (line ~ /4000/ ? 1 : 0)
    }
    END {
        if (probes && !nopen && !nnone) fail(1, "PANTHOR-PROBE line but no panthor FENCE-SOURCE line")
        if (nnone && !nopen)
            for (i = 1; i <= np; i++) fail(pp[i], "PASS although FENCE-SOURCE none reason=panthor-... (no panthor source was opened)")
        if (nopen || nnone)
            for (i = 1; i <= nh; i++) {
                split(hl[i], h, " ")
                if (h[2] == "PASS") fail(h[1], "hold-limit reason with PASS (a hold over the panthor limit is BLOCKED, never a pass)")
                else if (h[3] == 0) fail(h[1], "panthor hold-limit reason does not name the 4000 ms limit")
            }
    }' "$1"
}

# v3d rules (docs/fences/v3d-producer-design.md section 6), same shape as the panthor
# ones; no effect on pages that name neither a v3d source nor a V3D-PROBE line:
# v3d_page FILE.
v3d_page() {
    awk -v F="$1" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    /^[ \t]*FENCE-SOURCE[ \t]/ {
        line = $0; sub(/^[ \t]*/, "", line)
        n = split(line, w, /[ \t]+/)
        reason = ""
        for (i = 2; i <= n; i++) if (w[i] ~ /^reason=/) { reason = w[i]; sub(/^reason=/, "", reason); break }
        if (w[2] == "v3d") {
            if (reason == "opened") nopen++
            else fail(NR, "FENCE-SOURCE v3d needs reason=opened")
            next
        }
        if (reason ~ /^v3d-/) {
            if (reason ~ /^v3d-(not-tried|not-present|permission-denied|no-syncobj)$/ ||
                reason ~ /^v3d-(lookup-failed|open-failed)-[A-Za-z0-9_]+$/ ||
                reason ~ /^v3d-unknown-gen-[0-9]+$/ ||
                reason ~ /^v3d-setup-failed-(get-param|bo-create|bo-offset|mmap|syncobj)$/ ||
                reason ~ /^v3d-calibration-failed-(submit|export|timeout|status|too-fast)$/ ||
                reason ~ /^v3d-self-test-failed-(hold|release|status)$/)
                nnone++
            else fail(NR, "unknown v3d reason in FENCE-SOURCE line: reason=" reason)
        }
        next
    }
    /^[ \t]*V3D-PROBE([ \t]|$)/ {
        line = $0; sub(/^[ \t]*/, "", line)
        split(line, w, /[ \t]+/)
        c = w[2]; st = w[3]
        if (c !~ /^(ident|calibrate|hold|cpu-release|progress|runout|stall-status|after-stall)$/) { fail(NR, "unknown check in V3D-PROBE line: " c); next }
        if (st !~ /^(PASS|FAIL|BLOCKED)$/) { fail(NR, "V3D-PROBE " c " has no PASS, FAIL or BLOCKED"); next }
        r = line; sub(/^V3D-PROBE[ \t]+[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
        if (r == "") { fail(NR, "V3D-PROBE " c " has an empty reason"); next }
        cnt[c]++; probes++
        if (cnt[c] > 1) fail(NR, "duplicate V3D-PROBE " c)
        if (st == "PASS") pp[++np] = NR
        if (tolower(line) ~ /hold[ _-]?limit/) hl[++nh] = NR " " st " " (line ~ /10000/ ? 1 : 0)
        next
    }
    /^[ \t]*VERDICT[ \t]/ {
        line = $0; sub(/^[ \t]*/, "", line)
        split(line, w, /[ \t]+/)
        if (w[3] == "PASS" && w[2] ~ /^(fence-(hold|signal|error)|implicit-(hold|override))$/) pp[++np] = NR
        if (tolower(line) ~ /hold[ _-]?limit/) hl[++nh] = NR " " w[3] " " (line ~ /10000/ ? 1 : 0)
    }
    END {
        if (probes && !nopen && !nnone) fail(1, "V3D-PROBE line but no v3d FENCE-SOURCE line")
        if (nnone && !nopen)
            for (i = 1; i <= np; i++) fail(pp[i], "PASS although FENCE-SOURCE none reason=v3d-... (no v3d source was opened)")
        if (nopen || nnone)
            for (i = 1; i <= nh; i++) {
                split(hl[i], h, " ")
                if (h[2] == "PASS") fail(h[1], "hold-limit reason with PASS (a hold over the v3d limit is BLOCKED, never a pass)")
                else if (h[3] == 0) fail(h[1], "v3d hold-limit reason does not name the 10000 ms limit")
            }
    }' "$1"
}

# Readiness-latch rule set (drm-harness scenario F5): readiness_page FILE DATE.
# Exactly one VERDICT readiness-latch-<case> line per case below-latch,
# above-latch, above-hold; plus FENCE-SOURCE, phrase, date, milestone rules and
# the "not a producer" rule for PASS on a harness-controlled source.
readiness_page() {
    awk -v F="$1" -v D="$2" '
    function fail(n, why) { printf "%s:%d: %s\n", F, n, why }
    { sub(/\r$/, "") }
    /^[ \t]*VERDICT[ \t]+readiness-latch-/ {
        line = $0; sub(/^[ \t]*/, "", line)
        split(line, w, /[ \t]+/)
        s = w[2]; sub(/^readiness-latch-/, "", s)
        if (s != "below-latch" && s != "above-latch" && s != "above-hold") { fail(NR, "unknown case in VERDICT line: " w[2]); next }
        if (w[3] !~ /^(PASS|FAIL|BLOCKED)$/) { fail(NR, "VERDICT readiness-latch-" s " has no PASS, FAIL or BLOCKED"); next }
        r = line; sub(/^VERDICT[ \t]+[^ \t]+[ \t]+[^ \t]+[ \t]*/, "", r)
        if (r == "") { fail(NR, "VERDICT readiness-latch-" s " has an empty reason"); next }
        cnt[s]++
        if (cnt[s] > 1) fail(NR, "duplicate VERDICT readiness-latch-" s)
        if (w[3] == "PASS") pass[s] = NR
        next
    }
    /^[ \t]*FENCE-SOURCE/ {
        if (!fs) fs = NR
        l = tolower($0)
        if (l ~ /sw_sync/) hsrc = hsrc ? hsrc : "sw_sync"
        if (l ~ /vgem/) hsrc = hsrc ? hsrc : "vgem"
        if (l ~ /pvr-sw/) hsrc = hsrc ? hsrc : "pvr-sw"
        if (l ~ /galcore/) hsrc = hsrc ? hsrc : "galcore"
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
        if (!cnt["below-latch"]) fail(1, "no VERDICT readiness-latch-below-latch <PASS|FAIL|BLOCKED> <reason> line")
        if (!cnt["above-latch"]) fail(1, "no VERDICT readiness-latch-above-latch <PASS|FAIL|BLOCKED> <reason> line")
        if (!cnt["above-hold"]) fail(1, "no VERDICT readiness-latch-above-hold <PASS|FAIL|BLOCKED> <reason> line")
        if (!fs) fail(1, "no FENCE-SOURCE line")
        if (!port) fail(1, "missing the phrase \"portability evidence only\"")
        if (D == "") fail(1, "file name does not end in -YYYY-MM-DD.md")
        else if (!obs) fail(1, "date " D " does not appear as \"observed " D "\"")
        if (hsrc && !notprod)
            for (k in pass) fail(pass[k], "PASS on readiness-latch-" k " with FENCE-SOURCE " hsrc " but no sentence \"not a producer\"")
    }' "$1"
}

rc=0
for f in "$@"; do
    base=${f##*/}
    date=
    case $mode:$base in
    cpu:* | *:panthor-cpu-release-separation-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        case $date in [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]) ;; *) date= ;; esac
        out=$(cpu_page "$f" "$date")
        if [ -n "$out" ]; then printf '%s\n' "$out"; rc=1; fi
        continue
        ;;
    esac
    case $base in
    out-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        out=$(outfence_page "$f" "$date")
        if [ -n "$out" ]; then printf '%s\n' "$out"; rc=1; fi
        continue
        ;;
    readiness-latch-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        out=$(readiness_page "$f" "$date")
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
        pout=$(panthor_page "$f")
        if [ -n "$pout" ]; then out=${out:+$out
}$pout; fi
        if [ -n "$out" ]; then printf '%s\n' "$out"; rc=1; fi
        continue
        ;;
    in-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md | v3d-producer-run-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md | panthor-producer-run-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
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
        if (l ~ /pvr-sw/) hsrc = hsrc ? hsrc : "pvr-sw"
        if (l ~ /galcore/) hsrc = hsrc ? hsrc : "galcore"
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
    pout=$(panthor_page "$f")
    if [ -n "$pout" ]; then out=${out:+$out
}$pout; fi
    vout=$(v3d_page "$f")
    if [ -n "$vout" ]; then out=${out:+$out
}$vout; fi
    case $base in
    in-fence-screen-*)
        sout=$(screen_page "$f" "$date" "${base%.md}")
        if [ -n "$sout" ]; then out=${out:+$out
}$sout; fi
        ;;
    esac
    if [ -n "$out" ]; then
        printf '%s\n' "$out"
        rc=1
    fi
done
[ $rc -eq 0 ] && echo ok
exit $rc
