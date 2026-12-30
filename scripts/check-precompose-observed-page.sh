#!/bin/sh
# Check a docs/observed/<board>-precompose-fill-multi-YYYY-MM-DD.md page or a
# docs/observed/precompose-bench-<board>-YYYY-MM-DD.md page (shape chosen by name).
# Usage: sh scripts/check-precompose-observed-page.sh <page.md>
# Output: one 'CHECK <rule> ok|FAIL ...' line per rule. Exit 0 all ok, 1 any
# FAIL, 2 usage error. See check-precompose-observed-page-README.md.

[ $# -eq 1 ] || { echo "usage: check-precompose-observed-page.sh <page.md>" >&2; exit 2; }
f=$1
case $f in -*) echo "usage: check-precompose-observed-page.sh <page.md>" >&2; exit 2 ;; esac
[ -f "$f" ] && [ -r "$f" ] || { echo "check-precompose-observed-page.sh: cannot read $f" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
status=0

res() { # rule ok|FAIL detail
    if [ "$2" = ok ]; then printf 'CHECK %s ok\n' "$1"
    else printf 'CHECK %s FAIL: %s\n' "$1" "$3"; status=1; fi
}

# 1. file name carries a date
base=${f##*/}
shape=fill
case $base in precompose-bench-*) shape=bench ;; esac
case $base in
precompose-bench-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
    b=${base#precompose-bench-}; b=${b%-????-??-??.md}
    case $b in
    ''|*[!a-z0-9-]*) res name-date FAIL "board in precompose-bench-<board>-YYYY-MM-DD.md must be [a-z0-9-]+" ;;
    *) res name-date ok ;;
    esac ;;
precompose-bench-*) res name-date FAIL "file name must be precompose-bench-<board>-YYYY-MM-DD.md" ;;
*-precompose-fill-multi-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
    res name-date ok ;;
*) res name-date FAIL "file name must end -precompose-fill-multi-YYYY-MM-DD.md" ;;
esac

# 2. non-milestone CPU blend statement
if grep -qi 'non-milestone' "$f" && grep -qi 'cpu blend' "$f" &&
    grep -qi 'not hardware composition' "$f"; then
    res cpu-blend-statement ok
else
    res cpu-blend-statement FAIL "page must say composed frames are non-milestone CPU blends and 'not hardware composition'"
fi

# 3. observed <date> tag
if grep -Eqi 'observed[: ]+[0-9]{4}-[0-9]{2}-[0-9]{2}' "$f"; then
    res observed-tag ok
else
    res observed-tag FAIL "no 'observed YYYY-MM-DD' tag"
fi

# 4b. bench shape: shadow table with blend+sync, or bench not measured (the blend
# line of every shadow path, shadow-frame-copysrc-blend included, names both)
if [ "$shape" = bench ]; then
    if awk '{ l = tolower($0)
        if (l ~ /^[ \t]*\|/ && l ~ /shadow/ && (l ~ /blend\+sync/ || l ~ /blend/)) ok = 1
        if ((l ~ /bench/ || l ~ /shadow/) && l ~ /not measured/) ok = 1 }
        END { exit !ok }' "$f"; then
        res bench-rows ok
    else
        res bench-rows FAIL "need a table line naming shadow and blend+sync (or blend), or a bench/shadow line saying 'not measured'"
    fi
else
# 4. rows A1-A6 and fill row, each with VERDICT or 'not run'
missing=$(awk '
{ sub(/\r$/, ""); l = $0
  sub(/^[ \t]*[|*+>-]*[ \t*`]*/, "", l)
  key = ""
  if (match(l, /^A[1-6]([^0-9A-Za-z]|$)/)) key = substr(l, 1, 2)
  else if (tolower(l) ~ /^(fill|stopped-producer)/) key = "fill"
  if (key == "") next
  seen[key] = 1
  if ($0 ~ /VERDICT/ || tolower($0) ~ /not run/) ok[key] = 1
}
END { for (i = 1; i <= 7; i++) { k = (i < 7) ? "A" i : "fill"
  if (!(k in seen)) printf "%s(absent) ", k
  else if (!(k in ok)) printf "%s(no VERDICT or not run) ", k } }' "$f")
if [ -z "$missing" ]; then res rows ok; else res rows FAIL "$missing"; fi
fi

# 5. no claim that M1, M2 or M3 is met
claims=$(grep -n -E '(^|[^A-Za-z0-9])M[123]([^0-9]|$)' "$f" |
    grep -i -E '(met|achieved|reached|satisfied|passed|complete|done)' |
    grep -v -i -E "(not|no|never|nor|without|n't|unmet|neither|until|before)" |
    cut -d: -f1 | tr '\n' ' ')
if [ -z "$claims" ]; then res no-milestone-claim ok
else res no-milestone-claim FAIL "line(s) ${claims}claim M1/M2/M3 as met"; fi

# 6. no board secrets
if sh "$here/check-no-board-secrets.sh" "$f" >/dev/null 2>&1; then
    res no-secrets ok
else
    res no-secrets FAIL "check-no-board-secrets.sh reports hits"
fi
exit $status
