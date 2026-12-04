#!/bin/sh
# Test for check-wp5-acceptance.sh against fixture trees built under $TMPDIR.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-wp5-acceptance.sh
fail=0
ok() { echo "ok: $1"; }
ng() { echo "FAIL: $1" >&2; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-$here}/check-wp5-acceptance.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

mk() { # dir: a fixture tree that passes c1-c6
    d=$1
    mkdir -p "$d/docs"
    printf '%s\n' libliftoff meta-agl-drm-lease ce_advise DriverProfile 'Not Measured' dco MIT >"$d/docs/wp5-proposal.md"
    printf '%s\n' 'drm-lease-manager read from source (2026-11-30)' >"$d/docs/third-party-licences.md"
    printf '%s\n' 'observed 2026-11-28' L8 >"$d/docs/weston-imx-lease.md"
    printf '%s\n' scripts/cross-aarch64.sh 'Walk-Through 2026-11-30' >"$d/docs/wp5-demo.md"
    printf '%s\n' '| Coexistence with a compositor | x | observed 2026-11-28 (record) |' >"$d/docs/platform-capabilities.md"
    printf '%s\n' wp5-proposal.md wp5-demo.md >"$d/README.md"
    printf '%s\n' wp5-proposal.md wp5-demo.md '| WP5 | Other | Done |' >"$d/docs/sow-traceability.md"
    printf '%s\n' wp5-demo.md >"$d/docs/open-issues.md"
}

mk "$tmp/pass"
rc=0; out=$(sh "$s" "$tmp/pass") || rc=$?
exp=$(printf 'c%s PASS\n' 1 2 3 4 5 6)
if [ "$rc" = 0 ] && [ "$out" = "$exp" ]; then ok "pass fixture"; else ng "pass fixture rc=$rc: $out"; fi

# name|mutation
failcase() { # crit mutation-command
    c=$1; shift
    mk "$tmp/$c"
    ( cd "$tmp/$c" && eval "$*" )
    rc=0; out=$(sh "$s" "$tmp/$c") || rc=$?
    n=$(printf '%s\n' "$out" | grep -c "^$c FAIL: ") || true
    o=$(printf '%s\n' "$out" | grep -c ' PASS$') || true
    if [ "$rc" = 1 ] && [ "$n" = 1 ] && [ "$o" = 5 ]; then ok "$c fails alone"; else ng "$c: rc=$rc n=$n pass=$o: $out"; fi
}
failcase c1 "grep -v DriverProfile docs/wp5-proposal.md >x; mv x docs/wp5-proposal.md"
failcase c2 "echo nothing >docs/third-party-licences.md"
failcase c3 "grep -v L8 docs/weston-imx-lease.md >x; mv x docs/weston-imx-lease.md"
failcase c4 "rm docs/wp5-demo.md"
failcase c5 "rm docs/platform-capabilities.md"
failcase c6 "echo '| WP5 | Reproducible demo | None |' >>docs/sow-traceability.md"

mk "$tmp/c1msg"; rm "$tmp/c1msg/docs/wp5-proposal.md"
out=$(sh "$s" "$tmp/c1msg" || true)
if printf '%s\n' "$out" | grep -q '^c1 FAIL: test -f docs/wp5-proposal.md$'; then ok "c1 message names the check"; else ng "c1 message: $out"; fi
rc=0; sh "$s" "$tmp/nonexistent" >/dev/null 2>&1 || rc=$?
if [ "$rc" = 2 ]; then ok "bad root exits 2"; else ng "bad root rc=$rc"; fi
exit $fail
