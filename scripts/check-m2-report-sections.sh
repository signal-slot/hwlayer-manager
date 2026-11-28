#!/usr/bin/env bash
# Minimal structural check of an M2 i.MX95 board report.
# Usage: scripts/check-m2-report-sections.sh FILE.md
# Exit 0: structure ok. Exit 1: one line per failure. Exit 2: usage error.
# Host only; reads FILE and nothing else.

# Required level-2 headings, in this order. Edit here.
REQUIRED_HEADINGS=(
  '## Summary'
  '## Board and software'
  '## Ownership'
  '## Scanout'
  '## VSYNC and latch'
  '## Overlay'
  '## Linux vs Zephyr comparison'
  '## Board restored'
  '## Blockers'
)
RESTORED_HEADING='## Board restored'
FORBIDDEN_RE='([0-9]{1,3}\.){3}[0-9]{1,3}|/dev/tty|password|@[a-z0-9-]+\.'

if [ "$#" -ne 1 ]; then
  echo "usage: $0 FILE.md" >&2
  exit 2
fi
file=$1
if [ ! -f "$file" ] || [ ! -r "$file" ]; then
  echo "usage: $0 FILE.md (cannot read the file)" >&2
  exit 2
fi

fails=0
fail() { echo "$file: $*"; fails=$((fails + 1)); }

mapfile -t lines < "$file"

# (1) headings present and in order
pos=0
for h in "${REQUIRED_HEADINGS[@]}"; do
  found=0
  for ((i = 0; i < ${#lines[@]}; i++)); do
    l=${lines[$i]%$'\r'}
    if [ "$l" = "$h" ]; then found=$((i + 1)); break; fi
  done
  if [ "$found" -eq 0 ]; then
    fail "missing heading: $h"
  elif [ "$found" -lt "$pos" ]; then
    fail "heading out of order: $h (line $found)"
  else
    pos=$found
  fi
done

# (2) 'observed' lines carry a date; (3) forbidden strings
n=0
for l in "${lines[@]}"; do
  n=$((n + 1))
  if printf '%s\n' "$l" | grep -qi 'observed' &&
     ! printf '%s\n' "$l" | grep -qE '[0-9]{4}-[0-9]{2}-[0-9]{2}'; then
    fail "line $n: 'observed' without a YYYY-MM-DD date"
  fi
  if printf '%s\n' "$l" | grep -qiE "$FORBIDDEN_RE"; then
    fail "line $n: forbidden address, tty path, password or host string"
  fi
done

# (4) restored section mentions weston and remoteproc
section=$(awk -v h="$RESTORED_HEADING" '
  { sub(/\r$/, "") }
  $0 == h { on = 1; next }
  on && /^## / { exit }
  on { print }' "$file")
for w in weston remoteproc; do
  if ! printf '%s\n' "$section" | grep -qi "$w"; then
    fail "'$RESTORED_HEADING' section does not mention $w"
  fi
done

[ "$fails" -eq 0 ]
