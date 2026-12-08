#!/bin/sh
# Static guard for the vkms CI workflow (.github/workflows/vkms.yml).
# Usage: scripts/check-vkms-workflow.sh [WORKFLOW.yml]
# Checks with grep/awk only (no YAML parser). Prints one "FAIL (x): ..."
# line per failed check and exits 1 if any fails. A missing file prints
# "SKIP: <path> not present" and exits 0, so this script can land before the
# workflow does. Details: scripts/check-vkms-workflow-README.md.
set -u

case ${1:-} in
    -*) echo "usage: $0 [WORKFLOW.yml]" >&2; exit 2 ;;
esac

root=$(cd "$(dirname "$0")/.." && pwd)
f=${1:-$root/.github/workflows/vkms.yml}

if [ ! -f "$f" ]; then
    echo "SKIP: $f not present"
    exit 0
fi

# Work on a copy with full-line comments blanked (line numbers are kept), so
# a comment never satisfies or trips a check.
tmp=$(mktemp "${TMPDIR:-.}/vkms-wf.XXXXXX") || exit 2
trap 'rm -f "$tmp"' EXIT HUP INT TERM
sed 's/^[[:space:]]*#.*$//' "$f" > "$tmp"

rc=0
fail() {
    echo "FAIL ($1): $2"
    rc=1
}

# (a) pull_request trigger (not pull_request_target) that names main, either
# as "branches: [main, ...]", "branches: main" or a "- main" list item.
a=$(awk '
    function indent(s) { match(s, /^ */); return RLENGTH }
    /^[ ]*pull_request:/ && !inpr { inpr = 1; base = indent($0); next }
    inpr {
        if ($0 ~ /^[[:space:]]*$/) next
        if (indent($0) <= base) { inpr = 0; next }
        if ($0 ~ /branches:[[:space:]]*\[([^]]*[ ,])?main[ ]*([],]|$)/) ok = 1
        if ($0 ~ /^[[:space:]]*-[[:space:]]*["\047]?main["\047]?[[:space:]]*$/) ok = 1
        if ($0 ~ /branches:[[:space:]]*["\047]?main["\047]?[[:space:]]*$/) ok = 1
    }
    END { print ok + 0 }' "$tmp")
[ "$a" = 1 ] || fail a "no pull_request trigger naming the main branch"

# (b) a step runs ci-vkms-kernel.sh and a LATER step runs vkms-vm-test.sh.
b=$(awk '
    /^[[:space:]]*-[[:space:]]+(name|uses|run|id|if|env|shell|with):/ { step++ }
    /ci-vkms-kernel\.sh/ { if (!k) k = step }
    /vkms-vm-test\.sh/ { v = step }
    END { print (k && v && v > k) ? 1 : 0 }' "$tmp")
[ "$b" = 1 ] || fail b "need a step running scripts/ci-vkms-kernel.sh followed by a later step running scripts/vkms-vm-test.sh"

# (c) VKMS_KERNEL and VKMS_MODULES are set or exported.
for v in VKMS_KERNEL VKMS_MODULES; do
    grep -Eq "(^|[^A-Za-z0-9_])${v}[[:space:]]*[:=]|export[[:space:]]+$v" "$tmp" ||
        fail c "$v is neither set nor exported"
done

# (d) every uses: pins a full 40-hex commit SHA (local ./ actions are exempt).
d=$(awk '
    /^[[:space:]]*(-[[:space:]]+)?uses:/ {
        s = $0; sub(/^[^:]*:[[:space:]]*/, "", s); sub(/[[:space:]]+#.*$/, "", s)
        gsub(/["\047]/, "", s)
        if (s ~ /^\.\//) next
        if (s !~ /@[0-9a-f][0-9a-f]*$/ || length(s) - index(s, "@") != 40) printf "%d:%s ", NR, s
    }' "$tmp")
[ -z "$d" ] || fail d "uses: not pinned to a 40-hex commit SHA (line:value): $d"

# (e) every job has a job-level timeout-minutes.
grep -q '^jobs:' "$tmp" || fail e "no jobs: section"
e=$(awk '
    function indent(s) { match(s, /^ */); return RLENGTH }
    function close_job() { if (job != "" && !has) printf "%s ", job; job = ""; has = 0 }
    /^[[:space:]]*$/ { next }
    /^jobs:/ { injobs = 1; ji = -1; ki = -1; next }
    injobs && indent($0) == 0 { close_job(); injobs = 0; next }
    injobs {
        i = indent($0)
        if (ji < 0) ji = i
        if (i == ji) { close_job(); job = $0; sub(/^ */, "", job); sub(/:.*/, "", job); ki = -1; next }
        if (ki < 0) ki = i
        if (i == ki && $0 ~ /^[[:space:]]*timeout-minutes:[[:space:]]*[^[:space:]]/) has = 1
    }
    END { close_job() }' "$tmp")
[ -z "$e" ] || fail e "job without job-level timeout-minutes: $e"

# (f) runs-on is not ubuntu-slim.
if grep -Eq 'runs-on:.*ubuntu-slim' "$tmp"; then fail f "runs-on uses ubuntu-slim"; fi

# (g) no self-hosted runner.
if grep -q 'self-hosted' "$tmp"; then fail g "self-hosted runner is not allowed"; fi

# (h) no literal ' /tmp/' (use $RUNNER_TEMP); lenient on purpose.
if grep -q ' /tmp/' "$tmp"; then fail h "literal ' /tmp/' path; use RUNNER_TEMP"; fi

if [ "$rc" -eq 0 ]; then echo "check-vkms-workflow: ok ($f)"; fi
exit "$rc"
