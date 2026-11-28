#!/bin/sh
# Mechanical check of observed board-metrics pages (grep only).
# Usage: sh scripts/check-metrics-page.sh docs/observed/<soc>-metrics-YYYY-MM-DD.md ...
# Prints PASS/FAIL <page> <check> per check; exit 1 if any FAIL, 2 on usage.
[ $# -ge 1 ] || { echo "usage: $0 PAGE.md [PAGE.md ...]" >&2; exit 2; }
rc=0
res() { # status page check
  echo "$1 $2 $3"
  [ "$1" = PASS ] || rc=1
}
has() { # page check regex (case-insensitive ERE)
  if [ -f "$1" ] && grep -Eiq -e "$3" "$1"; then res PASS "$1" "$2"; else res FAIL "$1" "$2"; fi
}
for page in "$@"; do
  case $page in
    *-metrics-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md) res PASS "$page" filename ;;
    *) res FAIL "$page" filename ;;
  esac
  if [ -d "${page%.md}" ]; then res PASS "$page" logdir; else res FAIL "$page" logdir; fi
  has "$page" kernel 'kernel'
  has "$page" driver 'driver'
  has "$page" mode 'mode'
  has "$page" refresh 'refresh'
  has "$page" median 'median'
  has "$page" spread 'spread'
  has "$page" not-measured 'not measured|not available'
  has "$page" non-milestone 'non-milestone|say nothing about M1'
done
exit $rc
