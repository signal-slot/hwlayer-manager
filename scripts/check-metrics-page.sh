#!/bin/sh
# Mechanical check of observed board-metrics pages (grep only).
# Usage: sh scripts/check-metrics-page.sh docs/observed/<soc>-metrics-YYYY-MM-DD.md ...
# Prints PASS/FAIL <page> <check> per check; exit 1 if any FAIL, 2 on usage.
# A page with a line "Session: not run (<reason>)" (the marker rule of
# check-observed-metrics-layout.sh) gets one NOT-RUN line and skips the checks
# that need a session that was run.
[ $# -ge 1 ] || { echo "usage: $0 PAGE.md [PAGE.md ...]" >&2; exit 2; }
rc=0
res() { # status page check
  echo "$1 $2 $3"
  [ "$1" = PASS ] || rc=1
}
has() { # page check regex (case-insensitive ERE)
  if [ -f "$1" ] && grep -Eiq -e "$3" "$1"; then res PASS "$1" "$2"; else res FAIL "$1" "$2"; fi
}
tagged() { # page: every row of every table with a "Tag" header column has a tag and a date
  # Exit 0 = ok, 1 = a row lacks tag or date, 3 = no tagged row at all.
  awk '
    function istag(l) { return tolower(l) ~ /(observed|inferred|not measured)/ }
    function isdate(l) { return l ~ /[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/ }
    /^[ \t]*\|/ {
      if (!intab) { intab = 1; hastag = (tolower($0) ~ /\|[ \t]*tag[ \t]*\|[ \t]*$/); sep = 0; next }
      if (!sep) { sep = 1; next }
      if (hastag) { n++; if (!istag($0) || !isdate($0)) bad++ }
      next
    }
    { intab = 0 }
    END { if (bad) exit 1; if (!n) exit 3; exit 0 }
  ' "$1"
}
for page in "$@"; do
  case $page in
    *-metrics-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md) res PASS "$page" filename ;;
    *) res FAIL "$page" filename ;;
  esac
  if [ -d "${page%.md}" ]; then res PASS "$page" logdir; else res FAIL "$page" logdir; fi
  # "=<reason>" when the page has the not-run marker, else empty.
  marker=
  [ -f "$page" ] && marker=$(LC_ALL=C sed -n 's/^Session: not run (\(.*\))[^)]*$/=\1/p' "$page" | head -n 1)
  if [ -n "$marker" ]; then
    echo "NOT-RUN $page not-run page, checks for measured figures skipped"
    case ${marker#=} in
      *[![:space:]]*) res PASS "$page" not-run-reason ;;
      *) res FAIL "$page" not-run-reason ;;
    esac
  else
    has "$page" kernel 'kernel'
    has "$page" driver 'driver'
    has "$page" mode 'mode'
    has "$page" refresh 'refresh'
    has "$page" median 'median'
    has "$page" spread 'spread'
  fi
  has "$page" not-measured 'not measured|not available'
  has "$page" non-milestone 'non-milestone|say nothing about M1'
  # (i) every figure row carries a tag (docs/platform-capabilities.md measured) and a
  # YYYY-MM-DD date, and the page says how N (the number of runs) was chosen.
  if [ -f "$page" ] && tagged "$page"; then res PASS "$page" "tag-date (i)"; else res FAIL "$page" "tag-date (i)"; fi
  [ -n "$marker" ] || has "$page" "n-choice (i)" '(how|why) (N|the number of (repeated )?runs|the runs)|(^|[^A-Za-z])N (was|is|were) (chosen|picked|fixed|set|decided)|number of (repeated )?runs (was|is|were) (chosen|picked|fixed|set|decided)|runs? (was|were) (chosen|picked)'
  # Guarded session (board-metrics-run.sh -g): the raw directory holds restore.log,
  # so the page links it and carries a tagged restore statement.
  # A restore.log without DISPLAY-GUARD lines (a hand-written restore check) is not a
  # guarded session and gets no extra checks.
  if [ -f "${page%.md}/restore.log" ] && grep -q '^DISPLAY-GUARD' "${page%.md}/restore.log"; then
    has "$page" "restore-link" '\]\([^)]*restore\.log[^)]*\)'
    if [ -f "$page" ] && grep -Ei -e 'active again|restore-failed|restore failed' "$page" |
      grep -Ei -e '(observed|inferred|read from source|not measured)' |
      grep -Eq -e '[0-9]{4}-[0-9]{2}-[0-9]{2}'; then
      res PASS "$page" "restore-statement"
    else
      res FAIL "$page" "restore-statement"
    fi
  fi
done
exit $rc
