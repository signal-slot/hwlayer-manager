#!/bin/bash
# Fixture test: scripts/check-doc-tags.sh on STM32MP257-shaped docs.
# Fixtures live in a mktemp dir under $TMPDIR, never in the repository.
set -u
here=$(cd "$(dirname "$0")" && pwd) || exit 2
script=$here/check-doc-tags.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/doctags-stm32.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT
fail=0

# expect NAME RC FILE: run the checker and compare the exit status.
expect() {
    local name=$1 want=$2 f=$3 rc
    sh "$script" "$f" >"$tmp/out" 2>&1
    rc=$?
    if [ "$rc" -eq "$want" ]; then
        echo "ok   $name (rc=$rc)"
    else
        echo "FAIL $name: want rc=$want got rc=$rc"
        sed 's/^/     /' "$tmp/out"
        fail=1
    fi
}

# --- good fixtures ---------------------------------------------------------
cat >"$tmp/good-session.md" <<'EOM'
# STM32MP257 session C (LTDC)

## Session 2026-11-28

| Claim | Evidence | Note |
| --- | --- | --- |
| Plane 34 present | observed | 2026-11-28 modetest |
| Plane 42 takes NV12 | read from source | drivers/gpu/drm/stm/ltdc.c |
| Plane 49 rotates | inferred | from the LTDC variant |
| vblank to flip latency | not measured | no timing run |
EOM
expect good-dated-session 0 "$tmp/good-session.md"

# A date in the section heading covers observed rows below it.
cat >"$tmp/good-heading-date.md" <<'EOM'
## Session A 2026-11-27

| Claim | Evidence |
| --- | --- |
| Two planes enumerate | observed |
| Alpha property exposed | observed |
EOM
expect good-heading-date 0 "$tmp/good-heading-date.md"

cat >"$tmp/good-url.md" <<'EOM'
# Source pins (read from source)

Read from source: https://github.com/example/linux/blob/0123456789abcdef0123456789abcdef01234567/drivers/gpu/drm/stm/ltdc.c
EOM
expect good-url-sha 0 "$tmp/good-url.md"

# --- bad fixtures ----------------------------------------------------------
cat >"$tmp/bad-undated.md" <<'EOM'
# STM32MP257 session

## Results

| Claim | Evidence |
| --- | --- |
| Plane 34 present | observed |
EOM
expect bad-observed-undated 1 "$tmp/bad-undated.md"

cat >"$tmp/bad-notag.md" <<'EOM'
# STM32MP257 session 2026-11-28

Plane 34 is present and the NV12 colours are correct.
EOM
expect bad-no-tag-anywhere 1 "$tmp/bad-notag.md"

cat >"$tmp/bad-url.md" <<'EOM'
# Source (read from source)

See https://github.com/example/linux/blob/master/drivers/gpu/drm/stm/ltdc.c
EOM
expect bad-url-no-sha 1 "$tmp/bad-url.md"

# A date must not leak across headings.
cat >"$tmp/bad-heading-leak.md" <<'EOM'
## Session A 2026-11-27

| Claim | Evidence |
| --- | --- |
| x | observed |

## Session B

| Claim | Evidence |
| --- | --- |
| y | observed |
EOM
expect bad-date-not-across-headings 1 "$tmp/bad-heading-leak.md"

# --- known gaps (current behaviour, not desired) ---------------------------
# KNOWN GAP: tag presence is checked per file, not per row. A claim row with
# no tag passes as long as any other line carries a tag. Expected-current
# behaviour is rc=0; if the script is tightened this must flip to 1.
cat >"$tmp/gap-untagged-row.md" <<'EOM'
## Session 2026-11-28

| Claim | Evidence |
| --- | --- |
| Plane 34 present | observed |
| Plane 49 rotates 90 degrees correctly | |
EOM
expect known-gap-untagged-row-accepted 0 "$tmp/gap-untagged-row.md"

# KNOWN GAP: a timing row without any tag passes (same per-file reason);
# only "not measured" rows are honest, and the script cannot tell them apart.
cat >"$tmp/gap-timing.md" <<'EOM'
## Session 2026-11-28

| Claim | Evidence |
| --- | --- |
| Recovery after underrun | inferred |
| Flip latency 16.7 ms | |
EOM
expect known-gap-untagged-timing-accepted 0 "$tmp/gap-timing.md"

exit "$fail"
